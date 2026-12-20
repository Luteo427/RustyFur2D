# Записи 1976001–1977000

[По модулям](README.md) · [Предыдущий том](symbols-1976.md) · [Следующий том](symbols-1978.md)

<a id="sym-1976001"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderArea

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166346 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderArea(Rect2D const & renderArea_)
```

Границы Ctags · строки 166346–166350

```
166348 Записывает в renderArea значение renderArea_
166349 Возвращает std::move( *this )
```

<a id="sym-1976002"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setClearValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166352 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setClearValueCount(uint32_t clearValueCount_)
```

Границы Ctags · строки 166352–166356

```
166354 Записывает в clearValueCount значение clearValueCount_
166355 Возвращает *this
```

<a id="sym-1976003"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setClearValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166358 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setClearValueCount(uint32_t clearValueCount_)
```

Границы Ctags · строки 166358–166362

```
166360 Записывает в clearValueCount значение clearValueCount_
166361 Возвращает std::move( *this )
```

<a id="sym-1976004"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPClearValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166364 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPClearValues(const ClearValue * pClearValues_)
```

Границы Ctags · строки 166364–166368

```
166366 Записывает в pClearValues значение pClearValues_
166367 Возвращает *this
```

<a id="sym-1976005"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPClearValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166370 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPClearValues(const ClearValue * pClearValues_)
```

Границы Ctags · строки 166370–166374

```
166372 Записывает в pClearValues значение pClearValues_
166373 Возвращает std::move( *this )
```

<a id="sym-1976006"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setClearValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166377 · function

```
RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setClearValues(ArrayProxyNoTemporaries<const ClearValue> const & clearValues_)
```

Границы Ctags · строки 166377–166382

```
166379 Записывает в clearValueCount значение static_cast<uint32_t>( clearValues_.size() )
166380 Записывает в pClearValues значение clearValues_.data()
166381 Возвращает *this
```

<a id="sym-1976007"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166386 · function

```
VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo const&() const
```

Границы Ctags · строки 166386–166389

```
166388 Возвращает *reinterpret_cast<const VkRenderPassBeginInfo *>( this )
```

<a id="sym-1976008"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166391 · function

```
VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo&()
```

Границы Ctags · строки 166391–166394

```
166393 Возвращает *reinterpret_cast<VkRenderPassBeginInfo *>( this )
```

<a id="sym-1976009"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166396 · function

```
VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo const*() const
```

Границы Ctags · строки 166396–166399

```
166398 Возвращает reinterpret_cast<const VkRenderPassBeginInfo *>( this )
```

<a id="sym-1976010"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166401 · function

```
VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator VkRenderPassBeginInfo*()
```

Границы Ctags · строки 166401–166404

```
166403 Возвращает reinterpret_cast<VkRenderPassBeginInfo *>( this )
```

<a id="sym-1976011"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166409 · function

```
VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, renderPass, framebuffer, renderArea, clearValueCount, pClearValues . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166409–166412

```
166411 Возвращает std::tie( sType, pNext, renderPass, framebuffer, renderArea, clearValueCount, pClearValues )
```

<a id="sym-1976012"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166416 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator <=>(RenderPassBeginInfo const &) const
```

Явное объявление · строки 166416–166416

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976013"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166418 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator ==(RenderPassBeginInfo const & rhs) const
```

AST · строки 166418–166426

```
166420 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
166421   Возвращает this->reflect() == rhs.reflect()
166422   Ветка препроцессора — # else
166423     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( renderPass == rhs.renderPass ) && ( framebuffer == rhs.framebuffer ) && ( renderArea == rhs.renderArea ) && ( clearValueCount == rhs.clearValueCount ) && ( pClearValues == rhs.pClearValues )
```

<a id="sym-1976014"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166428 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator !=(RenderPassBeginInfo const & rhs) const
```

AST · строки 166428–166431

```
166430 Возвращает !operator==( rhs )
```

<a id="sym-1976015"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166464 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription(SubpassDescriptionFlags flags_={},PipelineBindPoint pipelineBindPoint_=PipelineBindPoint::eGraphics,uint32_t inputAttachmentCount_={},const AttachmentReference * pInputAttachments_={},uint32_t colorAttachmentCount_={},const AttachmentReference * pColorAttachments_={},const AttachmentReference * pResolveAttachments_={},const AttachmentReference * pDepthStencilAttachment_={},uint32_t preserveAttachmentCount_={},const uint32_t * pPreserveAttachments_={} )
```

Границы Ctags · строки 166464–166485

```
166484 Пустое тело функции.
```

<a id="sym-1976016"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166487 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription(SubpassDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976017"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166489 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription(VkSubpassDescription const & rhs)
```

AST · строки 166489–166489

```
166489 Инициализирует — : SubpassDescription( *reinterpret_cast<SubpassDescription const *>( &rhs ) )
166489 Пустое тело функции.
```

<a id="sym-1976018"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166492 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription::SubpassDescription(SubpassDescriptionFlags flags_,PipelineBindPoint pipelineBindPoint_,ArrayProxyNoTemporaries<const AttachmentReference> const & inputAttachments_,ArrayProxyNoTemporaries<const AttachmentReference> const & colorAttachments_={},ArrayProxyNoTemporaries<const AttachmentReference> const & resolveAttachments_={},const AttachmentReference * pDepthStencilAttachment_={},ArrayProxyNoTemporaries<const uint32_t> const & preserveAttachments_={} )
```

AST · строки 166492–166520

```
166499 Инициализирует — : flags( flags_ ) , pipelineBindPoint( pipelineBindPoint_ ) , inputAttachmentCount( static_cast<uint32_t>( inputAttachments_.size() ) ) , pInputAttachments( inputAttachments_.data() ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachments_.size() ) ) , pColorAttachments( colorAttachments_.data() ) , pResolveAttachments( resolveAttachments_.data() ) , pDepthStencilAttachment( pDepthStencilAttachment_ ) , preserveAttachmentCount( static_cast<uint32_t>( preserveAttachments_.size() ) ) , pPreserveAttachments( preserveAttachments_.data() )
166510 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
166511   Вызывает VULKAN_HPP_ASSERT( resolveAttachments_.empty() || ( colorAttachments_.size() == resolveAttachments_.size() ) )
166512   Ветка препроцессора — # else
166513     Если ( !resolveAttachments_.empty() && ( colorAttachments_.size() != resolveAttachments_.size() ) )
166515       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::SubpassDescription::SubpassDescription: !resolveAttachments_.empty() && ( colorAttachments_.size() != resolveAttachments_.size() )" );
```

<a id="sym-1976019"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166523 · prototype

```
SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::operator =(SubpassDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976020"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166526 · function

```
SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::operator =(VkSubpassDescription const & rhs)
```

Границы Ctags · строки 166526–166530

```
166528 Записывает в *this значение *reinterpret_cast<SubpassDescription const *>( &rhs )
166529 Возвращает *this
```

<a id="sym-1976021"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166533 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setFlags(SubpassDescriptionFlags flags_)
```

Границы Ctags · строки 166533–166537

```
166535 Записывает в flags значение flags_
166536 Возвращает *this
```

<a id="sym-1976022"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166539 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setFlags(SubpassDescriptionFlags flags_)
```

Границы Ctags · строки 166539–166543

```
166541 Записывает в flags значение flags_
166542 Возвращает std::move( *this )
```

<a id="sym-1976023"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166545 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 166545–166549

```
166547 Записывает в pipelineBindPoint значение pipelineBindPoint_
166548 Возвращает *this
```

<a id="sym-1976024"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166551 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 166551–166555

```
166553 Записывает в pipelineBindPoint значение pipelineBindPoint_
166554 Возвращает std::move( *this )
```

<a id="sym-1976025"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setInputAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166557 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setInputAttachmentCount(uint32_t inputAttachmentCount_)
```

Границы Ctags · строки 166557–166561

```
166559 Записывает в inputAttachmentCount значение inputAttachmentCount_
166560 Возвращает *this
```

<a id="sym-1976026"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setInputAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166563 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setInputAttachmentCount(uint32_t inputAttachmentCount_)
```

Границы Ctags · строки 166563–166567

```
166565 Записывает в inputAttachmentCount значение inputAttachmentCount_
166566 Возвращает std::move( *this )
```

<a id="sym-1976027"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166569 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPInputAttachments(const AttachmentReference * pInputAttachments_)
```

Границы Ctags · строки 166569–166573

```
166571 Записывает в pInputAttachments значение pInputAttachments_
166572 Возвращает *this
```

<a id="sym-1976028"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166575 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setPInputAttachments(const AttachmentReference * pInputAttachments_)
```

Границы Ctags · строки 166575–166579

```
166577 Записывает в pInputAttachments значение pInputAttachments_
166578 Возвращает std::move( *this )
```

<a id="sym-1976029"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166582 · function

```
SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setInputAttachments(ArrayProxyNoTemporaries<const AttachmentReference> const & inputAttachments_)
```

Границы Ctags · строки 166582–166587

```
166584 Записывает в inputAttachmentCount значение static_cast<uint32_t>( inputAttachments_.size() )
166585 Записывает в pInputAttachments значение inputAttachments_.data()
166586 Возвращает *this
```

<a id="sym-1976030"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166590 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 166590–166594

```
166592 Записывает в colorAttachmentCount значение colorAttachmentCount_
166593 Возвращает *this
```

<a id="sym-1976031"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166596 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 166596–166600

```
166598 Записывает в colorAttachmentCount значение colorAttachmentCount_
166599 Возвращает std::move( *this )
```

<a id="sym-1976032"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166602 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPColorAttachments(const AttachmentReference * pColorAttachments_)
```

Границы Ctags · строки 166602–166606

```
166604 Записывает в pColorAttachments значение pColorAttachments_
166605 Возвращает *this
```

<a id="sym-1976033"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166608 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setPColorAttachments(const AttachmentReference * pColorAttachments_)
```

Границы Ctags · строки 166608–166612

```
166610 Записывает в pColorAttachments значение pColorAttachments_
166611 Возвращает std::move( *this )
```

<a id="sym-1976034"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166615 · function

```
SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setColorAttachments(ArrayProxyNoTemporaries<const AttachmentReference> const & colorAttachments_)
```

Границы Ctags · строки 166615–166620

```
166617 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachments_.size() )
166618 Записывает в pColorAttachments значение colorAttachments_.data()
166619 Возвращает *this
```

<a id="sym-1976035"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPResolveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166623 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPResolveAttachments(const AttachmentReference * pResolveAttachments_)
```

Границы Ctags · строки 166623–166627

```
166625 Записывает в pResolveAttachments значение pResolveAttachments_
166626 Возвращает *this
```

<a id="sym-1976036"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPResolveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166629 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setPResolveAttachments(const AttachmentReference * pResolveAttachments_)
```

Границы Ctags · строки 166629–166633

```
166631 Записывает в pResolveAttachments значение pResolveAttachments_
166632 Возвращает std::move( *this )
```

<a id="sym-1976037"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setResolveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166636 · function

```
SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setResolveAttachments(ArrayProxyNoTemporaries<const AttachmentReference> const & resolveAttachments_)
```

Границы Ctags · строки 166636–166641

```
166638 Записывает в colorAttachmentCount значение static_cast<uint32_t>( resolveAttachments_.size() )
166639 Записывает в pResolveAttachments значение resolveAttachments_.data()
166640 Возвращает *this
```

<a id="sym-1976038"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPDepthStencilAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166644 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPDepthStencilAttachment(const AttachmentReference * pDepthStencilAttachment_)
```

Границы Ctags · строки 166644–166648

```
166646 Записывает в pDepthStencilAttachment значение pDepthStencilAttachment_
166647 Возвращает *this
```

<a id="sym-1976039"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPDepthStencilAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166650 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setPDepthStencilAttachment(const AttachmentReference * pDepthStencilAttachment_)
```

Границы Ctags · строки 166650–166654

```
166652 Записывает в pDepthStencilAttachment значение pDepthStencilAttachment_
166653 Возвращает std::move( *this )
```

<a id="sym-1976040"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPreserveAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166656 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPreserveAttachmentCount(uint32_t preserveAttachmentCount_)
```

Границы Ctags · строки 166656–166660

```
166658 Записывает в preserveAttachmentCount значение preserveAttachmentCount_
166659 Возвращает *this
```

<a id="sym-1976041"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPreserveAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166662 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setPreserveAttachmentCount(uint32_t preserveAttachmentCount_)
```

Границы Ctags · строки 166662–166666

```
166664 Записывает в preserveAttachmentCount значение preserveAttachmentCount_
166665 Возвращает std::move( *this )
```

<a id="sym-1976042"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPPreserveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166668 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPPreserveAttachments(const uint32_t * pPreserveAttachments_)
```

Границы Ctags · строки 166668–166672

```
166670 Записывает в pPreserveAttachments значение pPreserveAttachments_
166671 Возвращает *this
```

<a id="sym-1976043"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPPreserveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166674 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription && VULKAN_HPP_NAMESPACE::SubpassDescription::setPPreserveAttachments(const uint32_t * pPreserveAttachments_)
```

Границы Ctags · строки 166674–166678

```
166676 Записывает в pPreserveAttachments значение pPreserveAttachments_
166677 Возвращает std::move( *this )
```

<a id="sym-1976044"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::setPreserveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166681 · function

```
SubpassDescription & VULKAN_HPP_NAMESPACE::SubpassDescription::setPreserveAttachments(ArrayProxyNoTemporaries<const uint32_t> const & preserveAttachments_)
```

Границы Ctags · строки 166681–166686

```
166683 Записывает в preserveAttachmentCount значение static_cast<uint32_t>( preserveAttachments_.size() )
166684 Записывает в pPreserveAttachments значение preserveAttachments_.data()
166685 Возвращает *this
```

<a id="sym-1976045"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166690 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription const&() const
```

Границы Ctags · строки 166690–166693

```
166692 Возвращает *reinterpret_cast<const VkSubpassDescription *>( this )
```

<a id="sym-1976046"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166695 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription&()
```

Границы Ctags · строки 166695–166698

```
166697 Возвращает *reinterpret_cast<VkSubpassDescription *>( this )
```

<a id="sym-1976047"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166700 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription const*() const
```

Границы Ctags · строки 166700–166703

```
166702 Возвращает reinterpret_cast<const VkSubpassDescription *>( this )
```

<a id="sym-1976048"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166705 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription::operator VkSubpassDescription*()
```

Границы Ctags · строки 166705–166708

```
166707 Возвращает reinterpret_cast<VkSubpassDescription *>( this )
```

<a id="sym-1976049"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166721 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription::reflect() const
```

Возвращает результат std::tie с аргументами  flags, pipelineBindPoint, inputAttachmentCount, pInputAttachments, colorAttachmentCount, pColorAttachments, pResolveAttachments, pDepthStencilAttachment, preserveAttachmentCount, pPreserveAttachments . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166721–166733

```
166723 Возвращает std::tie( flags, pipelineBindPoint, inputAttachmentCount, pInputAttachments, colorAttachmentCount, pColorAttachments, pResolveAttachments, pDepthStencilAttachment, preserveAttachmentCount, pPreserveAttachments )
```

<a id="sym-1976050"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166737 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassDescription::operator <=>(SubpassDescription const &) const
```

Явное объявление · строки 166737–166737

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976051"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166739 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDescription::operator ==(SubpassDescription const & rhs) const
```

AST · строки 166739–166750

```
166741 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
166742   Возвращает this->reflect() == rhs.reflect()
166743   Ветка препроцессора — # else
166744     Возвращает ( flags == rhs.flags ) && ( pipelineBindPoint == rhs.pipelineBindPoint ) && ( inputAttachmentCount == rhs.inputAttachmentCount ) && ( pInputAttachments == rhs.pInputAttachments ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachments == rhs.pColorAttachments ) && ( pResolveAttachments == rhs.pResolveAttachments ) && ( pDepthStencilAttachment == rhs.pDepthStencilAttachment ) && ( preserveAttachmentCount == rhs.preserveAttachmentCount ) && ( pPreserveAttachments == rhs.pPreserveAttachments )
```

<a id="sym-1976052"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166752 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDescription::operator !=(SubpassDescription const & rhs) const
```

AST · строки 166752–166755

```
166754 Возвращает !operator==( rhs )
```

<a id="sym-1976053"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::SubpassDependency

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166785 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDependency::SubpassDependency(uint32_t srcSubpass_={},uint32_t dstSubpass_={},PipelineStageFlags srcStageMask_={},PipelineStageFlags dstStageMask_={},AccessFlags srcAccessMask_={},AccessFlags dstAccessMask_={},DependencyFlags dependencyFlags_={} )
```

Границы Ctags · строки 166785–166800

```
166799 Пустое тело функции.
```

<a id="sym-1976054"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::SubpassDependency

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166802 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDependency::SubpassDependency(SubpassDependency const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976055"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::SubpassDependency

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166804 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency::SubpassDependency(VkSubpassDependency const & rhs)
```

AST · строки 166804–166804

```
166804 Инициализирует — : SubpassDependency( *reinterpret_cast<SubpassDependency const *>( &rhs ) )
166804 Пустое тело функции.
```

<a id="sym-1976056"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166806 · prototype

```
SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::operator =(SubpassDependency const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976057"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166809 · function

```
SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::operator =(VkSubpassDependency const & rhs)
```

Границы Ctags · строки 166809–166813

```
166811 Записывает в *this значение *reinterpret_cast<SubpassDependency const *>( &rhs )
166812 Возвращает *this
```

<a id="sym-1976058"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166816 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcSubpass(uint32_t srcSubpass_)
```

Границы Ctags · строки 166816–166820

```
166818 Записывает в srcSubpass значение srcSubpass_
166819 Возвращает *this
```

<a id="sym-1976059"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166822 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency && VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcSubpass(uint32_t srcSubpass_)
```

Границы Ctags · строки 166822–166826

```
166824 Записывает в srcSubpass значение srcSubpass_
166825 Возвращает std::move( *this )
```

<a id="sym-1976060"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDstSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166828 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::setDstSubpass(uint32_t dstSubpass_)
```

Границы Ctags · строки 166828–166832

```
166830 Записывает в dstSubpass значение dstSubpass_
166831 Возвращает *this
```

<a id="sym-1976061"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDstSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166834 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency && VULKAN_HPP_NAMESPACE::SubpassDependency::setDstSubpass(uint32_t dstSubpass_)
```

Границы Ctags · строки 166834–166838

```
166836 Записывает в dstSubpass значение dstSubpass_
166837 Возвращает std::move( *this )
```

<a id="sym-1976062"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166840 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcStageMask(PipelineStageFlags srcStageMask_)
```

Границы Ctags · строки 166840–166844

```
166842 Записывает в srcStageMask значение srcStageMask_
166843 Возвращает *this
```

<a id="sym-1976063"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166846 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency && VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcStageMask(PipelineStageFlags srcStageMask_)
```

Границы Ctags · строки 166846–166850

```
166848 Записывает в srcStageMask значение srcStageMask_
166849 Возвращает std::move( *this )
```

<a id="sym-1976064"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166852 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::setDstStageMask(PipelineStageFlags dstStageMask_)
```

Границы Ctags · строки 166852–166856

```
166854 Записывает в dstStageMask значение dstStageMask_
166855 Возвращает *this
```

<a id="sym-1976065"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166858 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency && VULKAN_HPP_NAMESPACE::SubpassDependency::setDstStageMask(PipelineStageFlags dstStageMask_)
```

Границы Ctags · строки 166858–166862

```
166860 Записывает в dstStageMask значение dstStageMask_
166861 Возвращает std::move( *this )
```

<a id="sym-1976066"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166864 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 166864–166868

```
166866 Записывает в srcAccessMask значение srcAccessMask_
166867 Возвращает *this
```

<a id="sym-1976067"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166870 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency && VULKAN_HPP_NAMESPACE::SubpassDependency::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 166870–166874

```
166872 Записывает в srcAccessMask значение srcAccessMask_
166873 Возвращает std::move( *this )
```

<a id="sym-1976068"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166876 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 166876–166880

```
166878 Записывает в dstAccessMask значение dstAccessMask_
166879 Возвращает *this
```

<a id="sym-1976069"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166882 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency && VULKAN_HPP_NAMESPACE::SubpassDependency::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 166882–166886

```
166884 Записывает в dstAccessMask значение dstAccessMask_
166885 Возвращает std::move( *this )
```

<a id="sym-1976070"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDependencyFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166888 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency & VULKAN_HPP_NAMESPACE::SubpassDependency::setDependencyFlags(DependencyFlags dependencyFlags_)
```

Границы Ctags · строки 166888–166892

```
166890 Записывает в dependencyFlags значение dependencyFlags_
166891 Возвращает *this
```

<a id="sym-1976071"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::setDependencyFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166894 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency && VULKAN_HPP_NAMESPACE::SubpassDependency::setDependencyFlags(DependencyFlags dependencyFlags_)
```

Границы Ctags · строки 166894–166898

```
166896 Записывает в dependencyFlags значение dependencyFlags_
166897 Возвращает std::move( *this )
```

<a id="sym-1976072"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166901 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency const&() const
```

Границы Ctags · строки 166901–166904

```
166903 Возвращает *reinterpret_cast<const VkSubpassDependency *>( this )
```

<a id="sym-1976073"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166906 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency&()
```

Границы Ctags · строки 166906–166909

```
166908 Возвращает *reinterpret_cast<VkSubpassDependency *>( this )
```

<a id="sym-1976074"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166911 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency const*() const
```

Границы Ctags · строки 166911–166914

```
166913 Возвращает reinterpret_cast<const VkSubpassDependency *>( this )
```

<a id="sym-1976075"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166916 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency::operator VkSubpassDependency*()
```

Границы Ctags · строки 166916–166919

```
166918 Возвращает reinterpret_cast<VkSubpassDependency *>( this )
```

<a id="sym-1976076"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166929 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency::reflect() const
```

Возвращает результат std::tie с аргументами  srcSubpass, dstSubpass, srcStageMask, dstStageMask, srcAccessMask, dstAccessMask, dependencyFlags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166929–166932

```
166931 Возвращает std::tie( srcSubpass, dstSubpass, srcStageMask, dstStageMask, srcAccessMask, dstAccessMask, dependencyFlags )
```

<a id="sym-1976077"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166936 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassDependency::operator <=>(SubpassDependency const &) const
```

Явное объявление · строки 166936–166936

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976078"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166938 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDependency::operator ==(SubpassDependency const & rhs) const
```

AST · строки 166938–166947

```
166940 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
166941   Возвращает this->reflect() == rhs.reflect()
166942   Ветка препроцессора — # else
166943     Возвращает ( srcSubpass == rhs.srcSubpass ) && ( dstSubpass == rhs.dstSubpass ) && ( srcStageMask == rhs.srcStageMask ) && ( dstStageMask == rhs.dstStageMask ) && ( srcAccessMask == rhs.srcAccessMask ) && ( dstAccessMask == rhs.dstAccessMask ) && ( dependencyFlags == rhs.dependencyFlags )
```

<a id="sym-1976079"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166949 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDependency::operator !=(SubpassDependency const & rhs) const
```

AST · строки 166949–166952

```
166951 Возвращает !operator==( rhs )
```

<a id="sym-1976080"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166982 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo(RenderPassCreateFlags flags_={},uint32_t attachmentCount_={},const AttachmentDescription * pAttachments_={},uint32_t subpassCount_={},const SubpassDescription * pSubpasses_={},uint32_t dependencyCount_={},const SubpassDependency * pDependencies_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 166982–166999

```
166998 Пустое тело функции.
```

<a id="sym-1976081"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167001 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo(RenderPassCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976082"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167003 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo(VkRenderPassCreateInfo const & rhs)
```

AST · строки 167003–167006

```
167004 Инициализирует — : RenderPassCreateInfo( *reinterpret_cast<RenderPassCreateInfo const *>( &rhs ) )
167005 Пустое тело функции.
```

<a id="sym-1976083"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167009 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::RenderPassCreateInfo(RenderPassCreateFlags flags_,ArrayProxyNoTemporaries<const AttachmentDescription> const & attachments_,ArrayProxyNoTemporaries<const SubpassDescription> const & subpasses_={},ArrayProxyNoTemporaries<const SubpassDependency> const & dependencies_={},const void * pNext_=nullptr)
```

AST · строки 167009–167023

```
167014 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , attachmentCount( static_cast<uint32_t>( attachments_.size() ) ) , pAttachments( attachments_.data() ) , subpassCount( static_cast<uint32_t>( subpasses_.size() ) ) , pSubpasses( subpasses_.data() ) , dependencyCount( static_cast<uint32_t>( dependencies_.size() ) ) , pDependencies( dependencies_.data() )
167022 Пустое тело функции.
```

<a id="sym-1976084"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167026 · prototype

```
RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator =(RenderPassCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976085"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167029 · function

```
RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator =(VkRenderPassCreateInfo const & rhs)
```

Границы Ctags · строки 167029–167033

```
167031 Записывает в *this значение *reinterpret_cast<RenderPassCreateInfo const *>( &rhs )
167032 Возвращает *this
```

<a id="sym-1976086"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167036 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 167036–167040

```
167038 Записывает в pNext значение pNext_
167039 Возвращает *this
```

<a id="sym-1976087"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167042 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 167042–167046

```
167044 Записывает в pNext значение pNext_
167045 Возвращает std::move( *this )
```

<a id="sym-1976088"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167048 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setFlags(RenderPassCreateFlags flags_)
```

Границы Ctags · строки 167048–167052

```
167050 Записывает в flags значение flags_
167051 Возвращает *this
```

<a id="sym-1976089"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167054 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setFlags(RenderPassCreateFlags flags_)
```

Границы Ctags · строки 167054–167058

```
167056 Записывает в flags значение flags_
167057 Возвращает std::move( *this )
```

<a id="sym-1976090"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167060 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 167060–167064

```
167062 Записывает в attachmentCount значение attachmentCount_
167063 Возвращает *this
```

<a id="sym-1976091"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167066 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 167066–167070

```
167068 Записывает в attachmentCount значение attachmentCount_
167069 Возвращает std::move( *this )
```

<a id="sym-1976092"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167072 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPAttachments(const AttachmentDescription * pAttachments_)
```

Границы Ctags · строки 167072–167076

```
167074 Записывает в pAttachments значение pAttachments_
167075 Возвращает *this
```

<a id="sym-1976093"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167078 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPAttachments(const AttachmentDescription * pAttachments_)
```

Границы Ctags · строки 167078–167082

```
167080 Записывает в pAttachments значение pAttachments_
167081 Возвращает std::move( *this )
```

<a id="sym-1976094"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167085 · function

```
RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setAttachments(ArrayProxyNoTemporaries<const AttachmentDescription> const & attachments_)
```

Границы Ctags · строки 167085–167090

```
167087 Записывает в attachmentCount значение static_cast<uint32_t>( attachments_.size() )
167088 Записывает в pAttachments значение attachments_.data()
167089 Возвращает *this
```

<a id="sym-1976095"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setSubpassCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167093 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setSubpassCount(uint32_t subpassCount_)
```

Границы Ctags · строки 167093–167097

```
167095 Записывает в subpassCount значение subpassCount_
167096 Возвращает *this
```

<a id="sym-1976096"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setSubpassCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167099 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setSubpassCount(uint32_t subpassCount_)
```

Границы Ctags · строки 167099–167103

```
167101 Записывает в subpassCount значение subpassCount_
167102 Возвращает std::move( *this )
```

<a id="sym-1976097"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPSubpasses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167105 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPSubpasses(const SubpassDescription * pSubpasses_)
```

Границы Ctags · строки 167105–167109

```
167107 Записывает в pSubpasses значение pSubpasses_
167108 Возвращает *this
```

<a id="sym-1976098"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPSubpasses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167111 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPSubpasses(const SubpassDescription * pSubpasses_)
```

Границы Ctags · строки 167111–167115

```
167113 Записывает в pSubpasses значение pSubpasses_
167114 Возвращает std::move( *this )
```

<a id="sym-1976099"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setSubpasses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167118 · function

```
RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setSubpasses(ArrayProxyNoTemporaries<const SubpassDescription> const & subpasses_)
```

Границы Ctags · строки 167118–167123

```
167120 Записывает в subpassCount значение static_cast<uint32_t>( subpasses_.size() )
167121 Записывает в pSubpasses значение subpasses_.data()
167122 Возвращает *this
```

<a id="sym-1976100"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setDependencyCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167126 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setDependencyCount(uint32_t dependencyCount_)
```

Границы Ctags · строки 167126–167130

```
167128 Записывает в dependencyCount значение dependencyCount_
167129 Возвращает *this
```

<a id="sym-1976101"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setDependencyCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167132 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setDependencyCount(uint32_t dependencyCount_)
```

Границы Ctags · строки 167132–167136

```
167134 Записывает в dependencyCount значение dependencyCount_
167135 Возвращает std::move( *this )
```

<a id="sym-1976102"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPDependencies

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167138 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPDependencies(const SubpassDependency * pDependencies_)
```

Границы Ctags · строки 167138–167142

```
167140 Записывает в pDependencies значение pDependencies_
167141 Возвращает *this
```

<a id="sym-1976103"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPDependencies

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167144 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setPDependencies(const SubpassDependency * pDependencies_)
```

Границы Ctags · строки 167144–167148

```
167146 Записывает в pDependencies значение pDependencies_
167147 Возвращает std::move( *this )
```

<a id="sym-1976104"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setDependencies

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167151 · function

```
RenderPassCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::setDependencies(ArrayProxyNoTemporaries<const SubpassDependency> const & dependencies_)
```

Границы Ctags · строки 167151–167156

```
167153 Записывает в dependencyCount значение static_cast<uint32_t>( dependencies_.size() )
167154 Записывает в pDependencies значение dependencies_.data()
167155 Возвращает *this
```

<a id="sym-1976105"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167160 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo const&() const
```

Границы Ctags · строки 167160–167163

```
167162 Возвращает *reinterpret_cast<const VkRenderPassCreateInfo *>( this )
```

<a id="sym-1976106"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167165 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo&()
```

Границы Ctags · строки 167165–167168

```
167167 Возвращает *reinterpret_cast<VkRenderPassCreateInfo *>( this )
```

<a id="sym-1976107"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167170 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo const*() const
```

Границы Ctags · строки 167170–167173

```
167172 Возвращает reinterpret_cast<const VkRenderPassCreateInfo *>( this )
```

<a id="sym-1976108"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167175 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator VkRenderPassCreateInfo*()
```

Границы Ctags · строки 167175–167178

```
167177 Возвращает reinterpret_cast<VkRenderPassCreateInfo *>( this )
```

<a id="sym-1976109"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167190 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, attachmentCount, pAttachments, subpassCount, pSubpasses, dependencyCount, pDependencies . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167190–167193

```
167192 Возвращает std::tie( sType, pNext, flags, attachmentCount, pAttachments, subpassCount, pSubpasses, dependencyCount, pDependencies )
```

<a id="sym-1976110"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167197 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator <=>(RenderPassCreateInfo const &) const
```

Явное объявление · строки 167197–167197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976111"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167199 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator ==(RenderPassCreateInfo const & rhs) const
```

AST · строки 167199–167208

```
167201 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
167202   Возвращает this->reflect() == rhs.reflect()
167203   Ветка препроцессора — # else
167204     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( attachmentCount == rhs.attachmentCount ) && ( pAttachments == rhs.pAttachments ) && ( subpassCount == rhs.subpassCount ) && ( pSubpasses == rhs.pSubpasses ) && ( dependencyCount == rhs.dependencyCount ) && ( pDependencies == rhs.pDependencies )
```

<a id="sym-1976112"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167210 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreateInfo::operator !=(RenderPassCreateInfo const & rhs) const
```

AST · строки 167210–167213

```
167212 Возвращает !operator==( rhs )
```

<a id="sym-1976113"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167251 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2(SubpassDescriptionFlags flags_={},PipelineBindPoint pipelineBindPoint_=PipelineBindPoint::eGraphics,uint32_t viewMask_={},uint32_t inputAttachmentCount_={},const AttachmentReference2 * pInputAttachments_={},uint32_t colorAttachmentCount_={},const AttachmentReference2 * pColorAttachments_={},const AttachmentReference2 * pResolveAttachments_={},const AttachmentReference2 * pDepthStencilAttachment_={},uint32_t preserveAttachmentCount_={},const uint32_t * pPreserveAttachments_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 167251–167276

```
167275 Пустое тело функции.
```

<a id="sym-1976114"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167278 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2(SubpassDescription2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976115"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167280 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2(VkSubpassDescription2 const & rhs)
```

AST · строки 167280–167282

```
167280 Инициализирует — : SubpassDescription2( *reinterpret_cast<SubpassDescription2 const *>( &rhs ) )
167281 Пустое тело функции.
```

<a id="sym-1976116"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167285 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription2::SubpassDescription2(SubpassDescriptionFlags flags_,PipelineBindPoint pipelineBindPoint_,uint32_t viewMask_,ArrayProxyNoTemporaries<const AttachmentReference2> const & inputAttachments_,ArrayProxyNoTemporaries<const AttachmentReference2> const & colorAttachments_={},ArrayProxyNoTemporaries<const AttachmentReference2> const & resolveAttachments_={},const AttachmentReference2 * pDepthStencilAttachment_={},ArrayProxyNoTemporaries<const uint32_t> const & preserveAttachments_={},const void * pNext_=nullptr)
```

AST · строки 167285–167317

```
167294 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , pipelineBindPoint( pipelineBindPoint_ ) , viewMask( viewMask_ ) , inputAttachmentCount( static_cast<uint32_t>( inputAttachments_.size() ) ) , pInputAttachments( inputAttachments_.data() ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachments_.size() ) ) , pColorAttachments( colorAttachments_.data() ) , pResolveAttachments( resolveAttachments_.data() ) , pDepthStencilAttachment( pDepthStencilAttachment_ ) , preserveAttachmentCount( static_cast<uint32_t>( preserveAttachments_.size() ) ) , pPreserveAttachments( preserveAttachments_.data() )
167307 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
167308   Вызывает VULKAN_HPP_ASSERT( resolveAttachments_.empty() || ( colorAttachments_.size() == resolveAttachments_.size() ) )
167309   Ветка препроцессора — # else
167310     Если ( !resolveAttachments_.empty() && ( colorAttachments_.size() != resolveAttachments_.size() ) )
167312       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::SubpassDescription2::SubpassDescription2: !resolveAttachments_.empty() && ( colorAttachments_.size() != resolveAttachments_.size() )" );
```

<a id="sym-1976117"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167320 · prototype

```
SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::operator =(SubpassDescription2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976118"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167323 · function

```
SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::operator =(VkSubpassDescription2 const & rhs)
```

Границы Ctags · строки 167323–167327

```
167325 Записывает в *this значение *reinterpret_cast<SubpassDescription2 const *>( &rhs )
167326 Возвращает *this
```

<a id="sym-1976119"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167330 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPNext(const void * pNext_)
```

Границы Ctags · строки 167330–167334

```
167332 Записывает в pNext значение pNext_
167333 Возвращает *this
```

<a id="sym-1976120"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167336 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPNext(const void * pNext_)
```

Границы Ctags · строки 167336–167340

```
167338 Записывает в pNext значение pNext_
167339 Возвращает std::move( *this )
```

<a id="sym-1976121"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167342 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setFlags(SubpassDescriptionFlags flags_)
```

Границы Ctags · строки 167342–167346

```
167344 Записывает в flags значение flags_
167345 Возвращает *this
```

<a id="sym-1976122"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167348 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setFlags(SubpassDescriptionFlags flags_)
```

Границы Ctags · строки 167348–167352

```
167350 Записывает в flags значение flags_
167351 Возвращает std::move( *this )
```

<a id="sym-1976123"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167354 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 167354–167358

```
167356 Записывает в pipelineBindPoint значение pipelineBindPoint_
167357 Возвращает *this
```

<a id="sym-1976124"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167360 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 167360–167364

```
167362 Записывает в pipelineBindPoint значение pipelineBindPoint_
167363 Возвращает std::move( *this )
```

<a id="sym-1976125"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setViewMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167366 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setViewMask(uint32_t viewMask_)
```

Границы Ctags · строки 167366–167370

```
167368 Записывает в viewMask значение viewMask_
167369 Возвращает *this
```

<a id="sym-1976126"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setViewMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167372 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setViewMask(uint32_t viewMask_)
```

Границы Ctags · строки 167372–167376

```
167374 Записывает в viewMask значение viewMask_
167375 Возвращает std::move( *this )
```

<a id="sym-1976127"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setInputAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167378 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setInputAttachmentCount(uint32_t inputAttachmentCount_)
```

Границы Ctags · строки 167378–167382

```
167380 Записывает в inputAttachmentCount значение inputAttachmentCount_
167381 Возвращает *this
```

<a id="sym-1976128"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setInputAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167384 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setInputAttachmentCount(uint32_t inputAttachmentCount_)
```

Границы Ctags · строки 167384–167388

```
167386 Записывает в inputAttachmentCount значение inputAttachmentCount_
167387 Возвращает std::move( *this )
```

<a id="sym-1976129"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167390 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPInputAttachments(const AttachmentReference2 * pInputAttachments_)
```

Границы Ctags · строки 167390–167394

```
167392 Записывает в pInputAttachments значение pInputAttachments_
167393 Возвращает *this
```

<a id="sym-1976130"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167396 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPInputAttachments(const AttachmentReference2 * pInputAttachments_)
```

Границы Ctags · строки 167396–167400

```
167398 Записывает в pInputAttachments значение pInputAttachments_
167399 Возвращает std::move( *this )
```

<a id="sym-1976131"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167403 · function

```
SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setInputAttachments(ArrayProxyNoTemporaries<const AttachmentReference2> const & inputAttachments_)
```

Границы Ctags · строки 167403–167408

```
167405 Записывает в inputAttachmentCount значение static_cast<uint32_t>( inputAttachments_.size() )
167406 Записывает в pInputAttachments значение inputAttachments_.data()
167407 Возвращает *this
```

<a id="sym-1976132"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167411 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 167411–167415

```
167413 Записывает в colorAttachmentCount значение colorAttachmentCount_
167414 Возвращает *this
```

<a id="sym-1976133"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167417 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 167417–167421

```
167419 Записывает в colorAttachmentCount значение colorAttachmentCount_
167420 Возвращает std::move( *this )
```

<a id="sym-1976134"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167423 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPColorAttachments(const AttachmentReference2 * pColorAttachments_)
```

Границы Ctags · строки 167423–167427

```
167425 Записывает в pColorAttachments значение pColorAttachments_
167426 Возвращает *this
```

<a id="sym-1976135"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167429 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPColorAttachments(const AttachmentReference2 * pColorAttachments_)
```

Границы Ctags · строки 167429–167433

```
167431 Записывает в pColorAttachments значение pColorAttachments_
167432 Возвращает std::move( *this )
```

<a id="sym-1976136"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167436 · function

```
SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setColorAttachments(ArrayProxyNoTemporaries<const AttachmentReference2> const & colorAttachments_)
```

Границы Ctags · строки 167436–167441

```
167438 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachments_.size() )
167439 Записывает в pColorAttachments значение colorAttachments_.data()
167440 Возвращает *this
```

<a id="sym-1976137"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPResolveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167444 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPResolveAttachments(const AttachmentReference2 * pResolveAttachments_)
```

Границы Ctags · строки 167444–167448

```
167446 Записывает в pResolveAttachments значение pResolveAttachments_
167447 Возвращает *this
```

<a id="sym-1976138"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPResolveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167450 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPResolveAttachments(const AttachmentReference2 * pResolveAttachments_)
```

Границы Ctags · строки 167450–167454

```
167452 Записывает в pResolveAttachments значение pResolveAttachments_
167453 Возвращает std::move( *this )
```

<a id="sym-1976139"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setResolveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167457 · function

```
SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setResolveAttachments(ArrayProxyNoTemporaries<const AttachmentReference2> const & resolveAttachments_)
```

Границы Ctags · строки 167457–167462

```
167459 Записывает в colorAttachmentCount значение static_cast<uint32_t>( resolveAttachments_.size() )
167460 Записывает в pResolveAttachments значение resolveAttachments_.data()
167461 Возвращает *this
```

<a id="sym-1976140"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPDepthStencilAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167465 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPDepthStencilAttachment(const AttachmentReference2 * pDepthStencilAttachment_)
```

Границы Ctags · строки 167465–167469

```
167467 Записывает в pDepthStencilAttachment значение pDepthStencilAttachment_
167468 Возвращает *this
```

<a id="sym-1976141"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPDepthStencilAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167471 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPDepthStencilAttachment(const AttachmentReference2 * pDepthStencilAttachment_)
```

Границы Ctags · строки 167471–167475

```
167473 Записывает в pDepthStencilAttachment значение pDepthStencilAttachment_
167474 Возвращает std::move( *this )
```

<a id="sym-1976142"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPreserveAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167477 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPreserveAttachmentCount(uint32_t preserveAttachmentCount_)
```

Границы Ctags · строки 167477–167481

```
167479 Записывает в preserveAttachmentCount значение preserveAttachmentCount_
167480 Возвращает *this
```

<a id="sym-1976143"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPreserveAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167483 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPreserveAttachmentCount(uint32_t preserveAttachmentCount_)
```

Границы Ctags · строки 167483–167487

```
167485 Записывает в preserveAttachmentCount значение preserveAttachmentCount_
167486 Возвращает std::move( *this )
```

<a id="sym-1976144"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPPreserveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167489 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPPreserveAttachments(const uint32_t * pPreserveAttachments_)
```

Границы Ctags · строки 167489–167493

```
167491 Записывает в pPreserveAttachments значение pPreserveAttachments_
167492 Возвращает *this
```

<a id="sym-1976145"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPPreserveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167495 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescription2 && VULKAN_HPP_NAMESPACE::SubpassDescription2::setPPreserveAttachments(const uint32_t * pPreserveAttachments_)
```

Границы Ctags · строки 167495–167499

```
167497 Записывает в pPreserveAttachments значение pPreserveAttachments_
167498 Возвращает std::move( *this )
```

<a id="sym-1976146"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::setPreserveAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167502 · function

```
SubpassDescription2 & VULKAN_HPP_NAMESPACE::SubpassDescription2::setPreserveAttachments(ArrayProxyNoTemporaries<const uint32_t> const & preserveAttachments_)
```

Границы Ctags · строки 167502–167507

```
167504 Записывает в preserveAttachmentCount значение static_cast<uint32_t>( preserveAttachments_.size() )
167505 Записывает в pPreserveAttachments значение preserveAttachments_.data()
167506 Возвращает *this
```

<a id="sym-1976147"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167511 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2 const&() const
```

Границы Ctags · строки 167511–167514

```
167513 Возвращает *reinterpret_cast<const VkSubpassDescription2 *>( this )
```

<a id="sym-1976148"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167516 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2&()
```

Границы Ctags · строки 167516–167519

```
167518 Возвращает *reinterpret_cast<VkSubpassDescription2 *>( this )
```

<a id="sym-1976149"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167521 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2 const*() const
```

Границы Ctags · строки 167521–167524

```
167523 Возвращает reinterpret_cast<const VkSubpassDescription2 *>( this )
```

<a id="sym-1976150"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167526 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription2::operator VkSubpassDescription2*()
```

Границы Ctags · строки 167526–167529

```
167528 Возвращает reinterpret_cast<VkSubpassDescription2 *>( this )
```

<a id="sym-1976151"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167545 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescription2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pipelineBindPoint, viewMask, inputAttachmentCount, pInputAttachments, colorAttachmentCount, pColorAttachments, pResolveAttachments, pDepthStencilAttachment, preserveAttachmentCount, pPreserveAttachments . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167545–167560

```
167547 Возвращает std::tie( sType, pNext, flags, pipelineBindPoint, viewMask, inputAttachmentCount, pInputAttachments, colorAttachmentCount, pColorAttachments, pResolveAttachments, pDepthStencilAttachment, preserveAttachmentCount, pPreserveAttachments )
```

<a id="sym-1976152"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167564 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassDescription2::operator <=>(SubpassDescription2 const &) const
```

Явное объявление · строки 167564–167564

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976153"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167566 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDescription2::operator ==(SubpassDescription2 const & rhs) const
```

AST · строки 167566–167577

```
167568 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
167569   Возвращает this->reflect() == rhs.reflect()
167570   Ветка препроцессора — # else
167571     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( pipelineBindPoint == rhs.pipelineBindPoint ) && ( viewMask == rhs.viewMask ) && ( inputAttachmentCount == rhs.inputAttachmentCount ) && ( pInputAttachments == rhs.pInputAttachments ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachments == rhs.pColorAttachments ) && ( pResolveAttachments == rhs.pResolveAttachments ) && ( pDepthStencilAttachment == rhs.pDepthStencilAttachment ) && ( preserveAttachmentCount == rhs.preserveAttachmentCount ) && ( pPreserveAttachments == rhs.pPreserveAttachments )
```

<a id="sym-1976154"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescription2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167579 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDescription2::operator !=(SubpassDescription2 const & rhs) const
```

AST · строки 167579–167582

```
167581 Возвращает !operator==( rhs )
```

<a id="sym-1976155"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::SubpassDependency2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167626 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDependency2::SubpassDependency2(uint32_t srcSubpass_={},uint32_t dstSubpass_={},PipelineStageFlags srcStageMask_={},PipelineStageFlags dstStageMask_={},AccessFlags srcAccessMask_={},AccessFlags dstAccessMask_={},DependencyFlags dependencyFlags_={},int32_t viewOffset_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 167626–167645

```
167644 Пустое тело функции.
```

<a id="sym-1976156"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::SubpassDependency2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167647 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDependency2::SubpassDependency2(SubpassDependency2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976157"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::SubpassDependency2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167649 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency2::SubpassDependency2(VkSubpassDependency2 const & rhs)
```

AST · строки 167649–167649

```
167649 Инициализирует — : SubpassDependency2( *reinterpret_cast<SubpassDependency2 const *>( &rhs ) )
167649 Пустое тело функции.
```

<a id="sym-1976158"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167651 · prototype

```
SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::operator =(SubpassDependency2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976159"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167654 · function

```
SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::operator =(VkSubpassDependency2 const & rhs)
```

Границы Ctags · строки 167654–167658

```
167656 Записывает в *this значение *reinterpret_cast<SubpassDependency2 const *>( &rhs )
167657 Возвращает *this
```

<a id="sym-1976160"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167661 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setPNext(const void * pNext_)
```

Границы Ctags · строки 167661–167665

```
167663 Записывает в pNext значение pNext_
167664 Возвращает *this
```

<a id="sym-1976161"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167667 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setPNext(const void * pNext_)
```

Границы Ctags · строки 167667–167671

```
167669 Записывает в pNext значение pNext_
167670 Возвращает std::move( *this )
```

<a id="sym-1976162"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167673 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcSubpass(uint32_t srcSubpass_)
```

Границы Ctags · строки 167673–167677

```
167675 Записывает в srcSubpass значение srcSubpass_
167676 Возвращает *this
```

<a id="sym-1976163"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167679 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcSubpass(uint32_t srcSubpass_)
```

Границы Ctags · строки 167679–167683

```
167681 Записывает в srcSubpass значение srcSubpass_
167682 Возвращает std::move( *this )
```

<a id="sym-1976164"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167685 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstSubpass(uint32_t dstSubpass_)
```

Границы Ctags · строки 167685–167689

```
167687 Записывает в dstSubpass значение dstSubpass_
167688 Возвращает *this
```

<a id="sym-1976165"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167691 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstSubpass(uint32_t dstSubpass_)
```

Границы Ctags · строки 167691–167695

```
167693 Записывает в dstSubpass значение dstSubpass_
167694 Возвращает std::move( *this )
```

<a id="sym-1976166"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167697 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcStageMask(PipelineStageFlags srcStageMask_)
```

Границы Ctags · строки 167697–167701

```
167699 Записывает в srcStageMask значение srcStageMask_
167700 Возвращает *this
```

<a id="sym-1976167"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167703 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcStageMask(PipelineStageFlags srcStageMask_)
```

Границы Ctags · строки 167703–167707

```
167705 Записывает в srcStageMask значение srcStageMask_
167706 Возвращает std::move( *this )
```

<a id="sym-1976168"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167709 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstStageMask(PipelineStageFlags dstStageMask_)
```

Границы Ctags · строки 167709–167713

```
167711 Записывает в dstStageMask значение dstStageMask_
167712 Возвращает *this
```

<a id="sym-1976169"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167715 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstStageMask(PipelineStageFlags dstStageMask_)
```

Границы Ctags · строки 167715–167719

```
167717 Записывает в dstStageMask значение dstStageMask_
167718 Возвращает std::move( *this )
```

<a id="sym-1976170"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167721 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 167721–167725

```
167723 Записывает в srcAccessMask значение srcAccessMask_
167724 Возвращает *this
```

<a id="sym-1976171"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167727 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 167727–167731

```
167729 Записывает в srcAccessMask значение srcAccessMask_
167730 Возвращает std::move( *this )
```

<a id="sym-1976172"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167733 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 167733–167737

```
167735 Записывает в dstAccessMask значение dstAccessMask_
167736 Возвращает *this
```

<a id="sym-1976173"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167739 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 167739–167743

```
167741 Записывает в dstAccessMask значение dstAccessMask_
167742 Возвращает std::move( *this )
```

<a id="sym-1976174"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDependencyFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167745 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setDependencyFlags(DependencyFlags dependencyFlags_)
```

Границы Ctags · строки 167745–167749

```
167747 Записывает в dependencyFlags значение dependencyFlags_
167748 Возвращает *this
```

<a id="sym-1976175"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setDependencyFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167751 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setDependencyFlags(DependencyFlags dependencyFlags_)
```

Границы Ctags · строки 167751–167755

```
167753 Записывает в dependencyFlags значение dependencyFlags_
167754 Возвращает std::move( *this )
```

<a id="sym-1976176"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setViewOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167757 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 & VULKAN_HPP_NAMESPACE::SubpassDependency2::setViewOffset(int32_t viewOffset_)
```

Границы Ctags · строки 167757–167761

```
167759 Записывает в viewOffset значение viewOffset_
167760 Возвращает *this
```

<a id="sym-1976177"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::setViewOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167763 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDependency2 && VULKAN_HPP_NAMESPACE::SubpassDependency2::setViewOffset(int32_t viewOffset_)
```

Границы Ctags · строки 167763–167767

```
167765 Записывает в viewOffset значение viewOffset_
167766 Возвращает std::move( *this )
```

<a id="sym-1976178"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167770 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2 const&() const
```

Границы Ctags · строки 167770–167773

```
167772 Возвращает *reinterpret_cast<const VkSubpassDependency2 *>( this )
```

<a id="sym-1976179"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167775 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2&()
```

Границы Ctags · строки 167775–167778

```
167777 Возвращает *reinterpret_cast<VkSubpassDependency2 *>( this )
```

<a id="sym-1976180"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167780 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2 const*() const
```

Границы Ctags · строки 167780–167783

```
167782 Возвращает reinterpret_cast<const VkSubpassDependency2 *>( this )
```

<a id="sym-1976181"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167785 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency2::operator VkSubpassDependency2*()
```

Границы Ctags · строки 167785–167788

```
167787 Возвращает reinterpret_cast<VkSubpassDependency2 *>( this )
```

<a id="sym-1976182"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167801 · function

```
VULKAN_HPP_NAMESPACE::SubpassDependency2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcSubpass, dstSubpass, srcStageMask, dstStageMask, srcAccessMask, dstAccessMask, dependencyFlags, viewOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167801–167804

```
167803 Возвращает std::tie( sType, pNext, srcSubpass, dstSubpass, srcStageMask, dstStageMask, srcAccessMask, dstAccessMask, dependencyFlags, viewOffset )
```

<a id="sym-1976183"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167808 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassDependency2::operator <=>(SubpassDependency2 const &) const
```

Явное объявление · строки 167808–167808

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976184"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167810 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDependency2::operator ==(SubpassDependency2 const & rhs) const
```

AST · строки 167810–167819

```
167812 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
167813   Возвращает this->reflect() == rhs.reflect()
167814   Ветка препроцессора — # else
167815     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcSubpass == rhs.srcSubpass ) && ( dstSubpass == rhs.dstSubpass ) && ( srcStageMask == rhs.srcStageMask ) && ( dstStageMask == rhs.dstStageMask ) && ( srcAccessMask == rhs.srcAccessMask ) && ( dstAccessMask == rhs.dstAccessMask ) && ( dependencyFlags == rhs.dependencyFlags ) && ( viewOffset == rhs.viewOffset )
```

<a id="sym-1976185"></a>

## VULKAN_HPP_NAMESPACE::SubpassDependency2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167821 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDependency2::operator !=(SubpassDependency2 const & rhs) const
```

AST · строки 167821–167824

```
167823 Возвращает !operator==( rhs )
```

<a id="sym-1976186"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167865 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2(RenderPassCreateFlags flags_={},uint32_t attachmentCount_={},const AttachmentDescription2 * pAttachments_={},uint32_t subpassCount_={},const SubpassDescription2 * pSubpasses_={},uint32_t dependencyCount_={},const SubpassDependency2 * pDependencies_={},uint32_t correlatedViewMaskCount_={},const uint32_t * pCorrelatedViewMasks_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 167865–167886

```
167885 Пустое тело функции.
```

<a id="sym-1976187"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167888 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2(RenderPassCreateInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976188"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167890 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2(VkRenderPassCreateInfo2 const & rhs)
```

AST · строки 167890–167893

```
167891 Инициализирует — : RenderPassCreateInfo2( *reinterpret_cast<RenderPassCreateInfo2 const *>( &rhs ) )
167892 Пустое тело функции.
```

<a id="sym-1976189"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167896 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::RenderPassCreateInfo2(RenderPassCreateFlags flags_,ArrayProxyNoTemporaries<const AttachmentDescription2> const & attachments_,ArrayProxyNoTemporaries<const SubpassDescription2> const & subpasses_={},ArrayProxyNoTemporaries<const SubpassDependency2> const & dependencies_={},ArrayProxyNoTemporaries<const uint32_t> const & correlatedViewMasks_={},const void * pNext_=nullptr)
```

AST · строки 167896–167913

```
167902 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , attachmentCount( static_cast<uint32_t>( attachments_.size() ) ) , pAttachments( attachments_.data() ) , subpassCount( static_cast<uint32_t>( subpasses_.size() ) ) , pSubpasses( subpasses_.data() ) , dependencyCount( static_cast<uint32_t>( dependencies_.size() ) ) , pDependencies( dependencies_.data() ) , correlatedViewMaskCount( static_cast<uint32_t>( correlatedViewMasks_.size() ) ) , pCorrelatedViewMasks( correlatedViewMasks_.data() )
167912 Пустое тело функции.
```

<a id="sym-1976190"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167916 · prototype

```
RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator =(RenderPassCreateInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976191"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167919 · function

```
RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator =(VkRenderPassCreateInfo2 const & rhs)
```

Границы Ctags · строки 167919–167923

```
167921 Записывает в *this значение *reinterpret_cast<RenderPassCreateInfo2 const *>( &rhs )
167922 Возвращает *this
```

<a id="sym-1976192"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167926 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 167926–167930

```
167928 Записывает в pNext значение pNext_
167929 Возвращает *this
```

<a id="sym-1976193"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167932 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 167932–167936

```
167934 Записывает в pNext значение pNext_
167935 Возвращает std::move( *this )
```

<a id="sym-1976194"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167938 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setFlags(RenderPassCreateFlags flags_)
```

Границы Ctags · строки 167938–167942

```
167940 Записывает в flags значение flags_
167941 Возвращает *this
```

<a id="sym-1976195"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167944 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setFlags(RenderPassCreateFlags flags_)
```

Границы Ctags · строки 167944–167948

```
167946 Записывает в flags значение flags_
167947 Возвращает std::move( *this )
```

<a id="sym-1976196"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167950 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 167950–167954

```
167952 Записывает в attachmentCount значение attachmentCount_
167953 Возвращает *this
```

<a id="sym-1976197"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167956 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 167956–167960

```
167958 Записывает в attachmentCount значение attachmentCount_
167959 Возвращает std::move( *this )
```

<a id="sym-1976198"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167962 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPAttachments(const AttachmentDescription2 * pAttachments_)
```

Границы Ctags · строки 167962–167966

```
167964 Записывает в pAttachments значение pAttachments_
167965 Возвращает *this
```

<a id="sym-1976199"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167968 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPAttachments(const AttachmentDescription2 * pAttachments_)
```

Границы Ctags · строки 167968–167972

```
167970 Записывает в pAttachments значение pAttachments_
167971 Возвращает std::move( *this )
```

<a id="sym-1976200"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167975 · function

```
RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setAttachments(ArrayProxyNoTemporaries<const AttachmentDescription2> const & attachments_)
```

Границы Ctags · строки 167975–167980

```
167977 Записывает в attachmentCount значение static_cast<uint32_t>( attachments_.size() )
167978 Записывает в pAttachments значение attachments_.data()
167979 Возвращает *this
```

<a id="sym-1976201"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setSubpassCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167983 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setSubpassCount(uint32_t subpassCount_)
```

Границы Ctags · строки 167983–167987

```
167985 Записывает в subpassCount значение subpassCount_
167986 Возвращает *this
```

<a id="sym-1976202"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setSubpassCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167989 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setSubpassCount(uint32_t subpassCount_)
```

Границы Ctags · строки 167989–167993

```
167991 Записывает в subpassCount значение subpassCount_
167992 Возвращает std::move( *this )
```

<a id="sym-1976203"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPSubpasses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 167995 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPSubpasses(const SubpassDescription2 * pSubpasses_)
```

Границы Ctags · строки 167995–167999

```
167997 Записывает в pSubpasses значение pSubpasses_
167998 Возвращает *this
```

<a id="sym-1976204"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPSubpasses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168001 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPSubpasses(const SubpassDescription2 * pSubpasses_)
```

Границы Ctags · строки 168001–168005

```
168003 Записывает в pSubpasses значение pSubpasses_
168004 Возвращает std::move( *this )
```

<a id="sym-1976205"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setSubpasses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168008 · function

```
RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setSubpasses(ArrayProxyNoTemporaries<const SubpassDescription2> const & subpasses_)
```

Границы Ctags · строки 168008–168013

```
168010 Записывает в subpassCount значение static_cast<uint32_t>( subpasses_.size() )
168011 Записывает в pSubpasses значение subpasses_.data()
168012 Возвращает *this
```

<a id="sym-1976206"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setDependencyCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168016 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setDependencyCount(uint32_t dependencyCount_)
```

Границы Ctags · строки 168016–168020

```
168018 Записывает в dependencyCount значение dependencyCount_
168019 Возвращает *this
```

<a id="sym-1976207"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setDependencyCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168022 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setDependencyCount(uint32_t dependencyCount_)
```

Границы Ctags · строки 168022–168026

```
168024 Записывает в dependencyCount значение dependencyCount_
168025 Возвращает std::move( *this )
```

<a id="sym-1976208"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPDependencies

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168028 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPDependencies(const SubpassDependency2 * pDependencies_)
```

Границы Ctags · строки 168028–168032

```
168030 Записывает в pDependencies значение pDependencies_
168031 Возвращает *this
```

<a id="sym-1976209"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPDependencies

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168034 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPDependencies(const SubpassDependency2 * pDependencies_)
```

Границы Ctags · строки 168034–168038

```
168036 Записывает в pDependencies значение pDependencies_
168037 Возвращает std::move( *this )
```

<a id="sym-1976210"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setDependencies

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168041 · function

```
RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setDependencies(ArrayProxyNoTemporaries<const SubpassDependency2> const & dependencies_)
```

Границы Ctags · строки 168041–168046

```
168043 Записывает в dependencyCount значение static_cast<uint32_t>( dependencies_.size() )
168044 Записывает в pDependencies значение dependencies_.data()
168045 Возвращает *this
```

<a id="sym-1976211"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setCorrelatedViewMaskCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168049 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setCorrelatedViewMaskCount(uint32_t correlatedViewMaskCount_)
```

Границы Ctags · строки 168049–168053

```
168051 Записывает в correlatedViewMaskCount значение correlatedViewMaskCount_
168052 Возвращает *this
```

<a id="sym-1976212"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setCorrelatedViewMaskCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168055 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setCorrelatedViewMaskCount(uint32_t correlatedViewMaskCount_)
```

Границы Ctags · строки 168055–168059

```
168057 Записывает в correlatedViewMaskCount значение correlatedViewMaskCount_
168058 Возвращает std::move( *this )
```

<a id="sym-1976213"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPCorrelatedViewMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168061 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPCorrelatedViewMasks(const uint32_t * pCorrelatedViewMasks_)
```

Границы Ctags · строки 168061–168065

```
168063 Записывает в pCorrelatedViewMasks значение pCorrelatedViewMasks_
168064 Возвращает *this
```

<a id="sym-1976214"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPCorrelatedViewMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168067 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreateInfo2 && VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setPCorrelatedViewMasks(const uint32_t * pCorrelatedViewMasks_)
```

Границы Ctags · строки 168067–168071

```
168069 Записывает в pCorrelatedViewMasks значение pCorrelatedViewMasks_
168070 Возвращает std::move( *this )
```

<a id="sym-1976215"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setCorrelatedViewMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168074 · function

```
RenderPassCreateInfo2 & VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::setCorrelatedViewMasks(ArrayProxyNoTemporaries<const uint32_t> const & correlatedViewMasks_)
```

Границы Ctags · строки 168074–168079

```
168076 Записывает в correlatedViewMaskCount значение static_cast<uint32_t>( correlatedViewMasks_.size() )
168077 Записывает в pCorrelatedViewMasks значение correlatedViewMasks_.data()
168078 Возвращает *this
```

<a id="sym-1976216"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168083 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2 const&() const
```

Границы Ctags · строки 168083–168086

```
168085 Возвращает *reinterpret_cast<const VkRenderPassCreateInfo2 *>( this )
```

<a id="sym-1976217"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168088 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2&()
```

Границы Ctags · строки 168088–168091

```
168090 Возвращает *reinterpret_cast<VkRenderPassCreateInfo2 *>( this )
```

<a id="sym-1976218"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168093 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2 const*() const
```

Границы Ctags · строки 168093–168096

```
168095 Возвращает reinterpret_cast<const VkRenderPassCreateInfo2 *>( this )
```

<a id="sym-1976219"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168098 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator VkRenderPassCreateInfo2*()
```

Границы Ctags · строки 168098–168101

```
168100 Возвращает reinterpret_cast<VkRenderPassCreateInfo2 *>( this )
```

<a id="sym-1976220"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168115 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, attachmentCount, pAttachments, subpassCount, pSubpasses, dependencyCount, pDependencies, correlatedViewMaskCount, pCorrelatedViewMasks . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168115–168128

```
168117 Возвращает std::tie( sType, pNext, flags, attachmentCount, pAttachments, subpassCount, pSubpasses, dependencyCount, pDependencies, correlatedViewMaskCount, pCorrelatedViewMasks )
```

<a id="sym-1976221"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168132 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator <=>(RenderPassCreateInfo2 const &) const
```

Явное объявление · строки 168132–168132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976222"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168134 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator ==(RenderPassCreateInfo2 const & rhs) const
```

AST · строки 168134–168144

```
168136 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
168137   Возвращает this->reflect() == rhs.reflect()
168138   Ветка препроцессора — # else
168139     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( attachmentCount == rhs.attachmentCount ) && ( pAttachments == rhs.pAttachments ) && ( subpassCount == rhs.subpassCount ) && ( pSubpasses == rhs.pSubpasses ) && ( dependencyCount == rhs.dependencyCount ) && ( pDependencies == rhs.pDependencies ) && ( correlatedViewMaskCount == rhs.correlatedViewMaskCount ) && ( pCorrelatedViewMasks == rhs.pCorrelatedViewMasks )
```

<a id="sym-1976223"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168146 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2::operator !=(RenderPassCreateInfo2 const & rhs) const
```

AST · строки 168146–168149

```
168148 Возвращает !operator==( rhs )
```

<a id="sym-1976224"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::RenderPassCreationControlEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168191 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::RenderPassCreationControlEXT(Bool32 disallowMerging_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 168191–168195

```
168194 Пустое тело функции.
```

<a id="sym-1976225"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::RenderPassCreationControlEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168197 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::RenderPassCreationControlEXT(RenderPassCreationControlEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976226"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::RenderPassCreationControlEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168199 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::RenderPassCreationControlEXT(VkRenderPassCreationControlEXT const & rhs)
```

AST · строки 168199–168202

```
168200 Инициализирует — : RenderPassCreationControlEXT( *reinterpret_cast<RenderPassCreationControlEXT const *>( &rhs ) )
168201 Пустое тело функции.
```

<a id="sym-1976227"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168204 · prototype

```
RenderPassCreationControlEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator =(RenderPassCreationControlEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976228"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168207 · function

```
RenderPassCreationControlEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator =(VkRenderPassCreationControlEXT const & rhs)
```

Границы Ctags · строки 168207–168211

```
168209 Записывает в *this значение *reinterpret_cast<RenderPassCreationControlEXT const *>( &rhs )
168210 Возвращает *this
```

<a id="sym-1976229"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168214 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationControlEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168214–168218

```
168216 Записывает в pNext значение pNext_
168217 Возвращает *this
```

<a id="sym-1976230"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168220 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationControlEXT && VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168220–168224

```
168222 Записывает в pNext значение pNext_
168223 Возвращает std::move( *this )
```

<a id="sym-1976231"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setDisallowMerging

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168226 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationControlEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setDisallowMerging(Bool32 disallowMerging_)
```

Границы Ctags · строки 168226–168230

```
168228 Записывает в disallowMerging значение disallowMerging_
168229 Возвращает *this
```

<a id="sym-1976232"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setDisallowMerging

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168232 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationControlEXT && VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::setDisallowMerging(Bool32 disallowMerging_)
```

Границы Ctags · строки 168232–168236

```
168234 Записывает в disallowMerging значение disallowMerging_
168235 Возвращает std::move( *this )
```

<a id="sym-1976233"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168239 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT const&() const
```

Границы Ctags · строки 168239–168242

```
168241 Возвращает *reinterpret_cast<const VkRenderPassCreationControlEXT *>( this )
```

<a id="sym-1976234"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168244 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT&()
```

Границы Ctags · строки 168244–168247

```
168246 Возвращает *reinterpret_cast<VkRenderPassCreationControlEXT *>( this )
```

<a id="sym-1976235"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168249 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT const*() const
```

Границы Ctags · строки 168249–168252

```
168251 Возвращает reinterpret_cast<const VkRenderPassCreationControlEXT *>( this )
```

<a id="sym-1976236"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168254 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator VkRenderPassCreationControlEXT*()
```

Границы Ctags · строки 168254–168257

```
168256 Возвращает reinterpret_cast<VkRenderPassCreationControlEXT *>( this )
```

<a id="sym-1976237"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168260 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, disallowMerging . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168260–168263

```
168262 Возвращает std::tie( sType, pNext, disallowMerging )
```

<a id="sym-1976238"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168267 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator <=>(RenderPassCreationControlEXT const &) const
```

Явное объявление · строки 168267–168267

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976239"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168269 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator ==(RenderPassCreationControlEXT const & rhs) const
```

AST · строки 168269–168276

```
168271 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
168272   Возвращает this->reflect() == rhs.reflect()
168273   Ветка препроцессора — # else
168274     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( disallowMerging == rhs.disallowMerging )
```

<a id="sym-1976240"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168278 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT::operator !=(RenderPassCreationControlEXT const & rhs) const
```

AST · строки 168278–168281

```
168280 Возвращает !operator==( rhs )
```

<a id="sym-1976241"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::RenderPassCreationFeedbackInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168311 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::RenderPassCreationFeedbackInfoEXT(uint32_t postMergeSubpassCount_={} )
```

Границы Ctags · строки 168311–168314

```
168313 Пустое тело функции.
```

<a id="sym-1976242"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::RenderPassCreationFeedbackInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168316 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::RenderPassCreationFeedbackInfoEXT(RenderPassCreationFeedbackInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976243"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::RenderPassCreationFeedbackInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168318 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::RenderPassCreationFeedbackInfoEXT(VkRenderPassCreationFeedbackInfoEXT const & rhs)
```

AST · строки 168318–168321

```
168319 Инициализирует — : RenderPassCreationFeedbackInfoEXT( *reinterpret_cast<RenderPassCreationFeedbackInfoEXT const *>( &rhs ) )
168320 Пустое тело функции.
```

<a id="sym-1976244"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168323 · prototype

```
RenderPassCreationFeedbackInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator =(RenderPassCreationFeedbackInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976245"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168326 · function

```
RenderPassCreationFeedbackInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator =(VkRenderPassCreationFeedbackInfoEXT const & rhs)
```

Границы Ctags · строки 168326–168330

```
168328 Записывает в *this значение *reinterpret_cast<RenderPassCreationFeedbackInfoEXT const *>( &rhs )
168329 Возвращает *this
```

<a id="sym-1976246"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168332 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT const&() const
```

Границы Ctags · строки 168332–168335

```
168334 Возвращает *reinterpret_cast<const VkRenderPassCreationFeedbackInfoEXT *>( this )
```

<a id="sym-1976247"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168337 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT&()
```

Границы Ctags · строки 168337–168340

```
168339 Возвращает *reinterpret_cast<VkRenderPassCreationFeedbackInfoEXT *>( this )
```

<a id="sym-1976248"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168342 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT const*() const
```

Границы Ctags · строки 168342–168345

```
168344 Возвращает reinterpret_cast<const VkRenderPassCreationFeedbackInfoEXT *>( this )
```

<a id="sym-1976249"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168347 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator VkRenderPassCreationFeedbackInfoEXT*()
```

Границы Ctags · строки 168347–168350

```
168349 Возвращает reinterpret_cast<VkRenderPassCreationFeedbackInfoEXT *>( this )
```

<a id="sym-1976250"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168353 · function

```
std::tuple<uint32_t const &> VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  postMergeSubpassCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168353–168356

```
168355 Возвращает std::tie( postMergeSubpassCount )
```

<a id="sym-1976251"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168360 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator <=>(RenderPassCreationFeedbackInfoEXT const &) const
```

Явное объявление · строки 168360–168360

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976252"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168362 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator ==(RenderPassCreationFeedbackInfoEXT const & rhs) const
```

AST · строки 168362–168369

```
168364 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
168365   Возвращает this->reflect() == rhs.reflect()
168366   Ветка препроцессора — # else
168367     Возвращает ( postMergeSubpassCount == rhs.postMergeSubpassCount )
```

<a id="sym-1976253"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168371 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT::operator !=(RenderPassCreationFeedbackInfoEXT const & rhs) const
```

AST · строки 168371–168374

```
168373 Возвращает !operator==( rhs )
```

<a id="sym-1976254"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::RenderPassCreationFeedbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168399 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::RenderPassCreationFeedbackCreateInfoEXT(RenderPassCreationFeedbackInfoEXT * pRenderPassFeedback_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 168399–168404

```
168403 Пустое тело функции.
```

<a id="sym-1976255"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::RenderPassCreationFeedbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168406 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::RenderPassCreationFeedbackCreateInfoEXT(RenderPassCreationFeedbackCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976256"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::RenderPassCreationFeedbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168408 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::RenderPassCreationFeedbackCreateInfoEXT(VkRenderPassCreationFeedbackCreateInfoEXT const & rhs)
```

AST · строки 168408–168411

```
168409 Инициализирует — : RenderPassCreationFeedbackCreateInfoEXT( *reinterpret_cast<RenderPassCreationFeedbackCreateInfoEXT const *>( &rhs ) )
168410 Пустое тело функции.
```

<a id="sym-1976257"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168413 · prototype

```
RenderPassCreationFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator =(RenderPassCreationFeedbackCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976258"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168416 · function

```
RenderPassCreationFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator =(VkRenderPassCreationFeedbackCreateInfoEXT const & rhs)
```

Границы Ctags · строки 168416–168420

```
168418 Записывает в *this значение *reinterpret_cast<RenderPassCreationFeedbackCreateInfoEXT const *>( &rhs )
168419 Возвращает *this
```

<a id="sym-1976259"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168423 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168423–168427

```
168425 Записывает в pNext значение pNext_
168426 Возвращает *this
```

<a id="sym-1976260"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168429 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationFeedbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168429–168433

```
168431 Записывает в pNext значение pNext_
168432 Возвращает std::move( *this )
```

<a id="sym-1976261"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPRenderPassFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168435 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPRenderPassFeedback(RenderPassCreationFeedbackInfoEXT * pRenderPassFeedback_)
```

Границы Ctags · строки 168435–168440

```
168438 Записывает в pRenderPassFeedback значение pRenderPassFeedback_
168439 Возвращает *this
```

<a id="sym-1976262"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPRenderPassFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168442 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassCreationFeedbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::setPRenderPassFeedback(RenderPassCreationFeedbackInfoEXT * pRenderPassFeedback_)
```

Границы Ctags · строки 168442–168447

```
168445 Записывает в pRenderPassFeedback значение pRenderPassFeedback_
168446 Возвращает std::move( *this )
```

<a id="sym-1976263"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168450 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT const&() const
```

Границы Ctags · строки 168450–168453

```
168452 Возвращает *reinterpret_cast<const VkRenderPassCreationFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976264"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168455 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT&()
```

Границы Ctags · строки 168455–168458

```
168457 Возвращает *reinterpret_cast<VkRenderPassCreationFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976265"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168460 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT const*() const
```

Границы Ctags · строки 168460–168463

```
168462 Возвращает reinterpret_cast<const VkRenderPassCreationFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976266"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168465 · function

```
VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator VkRenderPassCreationFeedbackCreateInfoEXT*()
```

Границы Ctags · строки 168465–168468

```
168467 Возвращает reinterpret_cast<VkRenderPassCreationFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976267"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168471 · function

```
std::tuple<StructureType const &,const void * const &,RenderPassCreationFeedbackInfoEXT * const &> VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pRenderPassFeedback . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168471–168474

```
168473 Возвращает std::tie( sType, pNext, pRenderPassFeedback )
```

<a id="sym-1976268"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168478 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator <=>(RenderPassCreationFeedbackCreateInfoEXT const &) const
```

Явное объявление · строки 168478–168478

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976269"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168480 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator ==(RenderPassCreationFeedbackCreateInfoEXT const & rhs) const
```

AST · строки 168480–168487

```
168482 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
168483   Возвращает this->reflect() == rhs.reflect()
168484   Ветка препроцессора — # else
168485     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pRenderPassFeedback == rhs.pRenderPassFeedback )
```

<a id="sym-1976270"></a>

## VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168489 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT::operator !=(RenderPassCreationFeedbackCreateInfoEXT const & rhs) const
```

AST · строки 168489–168492

```
168491 Возвращает !operator==( rhs )
```

<a id="sym-1976271"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::RenderPassFragmentDensityMapCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168525 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::RenderPassFragmentDensityMapCreateInfoEXT(AttachmentReference fragmentDensityMapAttachment_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 168525–168530

```
168529 Пустое тело функции.
```

<a id="sym-1976272"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::RenderPassFragmentDensityMapCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168532 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::RenderPassFragmentDensityMapCreateInfoEXT(RenderPassFragmentDensityMapCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976273"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::RenderPassFragmentDensityMapCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168534 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::RenderPassFragmentDensityMapCreateInfoEXT(VkRenderPassFragmentDensityMapCreateInfoEXT const & rhs)
```

AST · строки 168534–168537

```
168535 Инициализирует — : RenderPassFragmentDensityMapCreateInfoEXT( *reinterpret_cast<RenderPassFragmentDensityMapCreateInfoEXT const *>( &rhs ) )
168536 Пустое тело функции.
```

<a id="sym-1976274"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168539 · prototype

```
RenderPassFragmentDensityMapCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator =(RenderPassFragmentDensityMapCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976275"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168542 · function

```
RenderPassFragmentDensityMapCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator =(VkRenderPassFragmentDensityMapCreateInfoEXT const & rhs)
```

Границы Ctags · строки 168542–168546

```
168544 Записывает в *this значение *reinterpret_cast<RenderPassFragmentDensityMapCreateInfoEXT const *>( &rhs )
168545 Возвращает *this
```

<a id="sym-1976276"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168549 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168549–168553

```
168551 Записывает в pNext значение pNext_
168552 Возвращает *this
```

<a id="sym-1976277"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168555 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapCreateInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168555–168559

```
168557 Записывает в pNext значение pNext_
168558 Возвращает std::move( *this )
```

<a id="sym-1976278"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setFragmentDensityMapAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168562 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setFragmentDensityMapAttachment(AttachmentReference const & fragmentDensityMapAttachment_)
```

AST · строки 168562–168567

```
168565 Записывает в fragmentDensityMapAttachment значение fragmentDensityMapAttachment_
168566 Возвращает *this
```

<a id="sym-1976279"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setFragmentDensityMapAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168570 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapCreateInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::setFragmentDensityMapAttachment(AttachmentReference const & fragmentDensityMapAttachment_)
```

AST · строки 168570–168575

```
168573 Записывает в fragmentDensityMapAttachment значение fragmentDensityMapAttachment_
168574 Возвращает std::move( *this )
```

<a id="sym-1976280"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168578 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT const&() const
```

Границы Ctags · строки 168578–168581

```
168580 Возвращает *reinterpret_cast<const VkRenderPassFragmentDensityMapCreateInfoEXT *>( this )
```

<a id="sym-1976281"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168583 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT&()
```

Границы Ctags · строки 168583–168586

```
168585 Возвращает *reinterpret_cast<VkRenderPassFragmentDensityMapCreateInfoEXT *>( this )
```

<a id="sym-1976282"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168588 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT const*() const
```

Границы Ctags · строки 168588–168591

```
168590 Возвращает reinterpret_cast<const VkRenderPassFragmentDensityMapCreateInfoEXT *>( this )
```

<a id="sym-1976283"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168593 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator VkRenderPassFragmentDensityMapCreateInfoEXT*()
```

Границы Ctags · строки 168593–168596

```
168595 Возвращает reinterpret_cast<VkRenderPassFragmentDensityMapCreateInfoEXT *>( this )
```

<a id="sym-1976284"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168599 · function

```
std::tuple<StructureType const &,const void * const &,AttachmentReference const &> VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, fragmentDensityMapAttachment . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168599–168602

```
168601 Возвращает std::tie( sType, pNext, fragmentDensityMapAttachment )
```

<a id="sym-1976285"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168606 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator <=>(RenderPassFragmentDensityMapCreateInfoEXT const &) const
```

Явное объявление · строки 168606–168606

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976286"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168608 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator ==(RenderPassFragmentDensityMapCreateInfoEXT const & rhs) const
```

AST · строки 168608–168615

```
168610 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
168611   Возвращает this->reflect() == rhs.reflect()
168612   Ветка препроцессора — # else
168613     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( fragmentDensityMapAttachment == rhs.fragmentDensityMapAttachment )
```

<a id="sym-1976287"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168617 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT::operator !=(RenderPassFragmentDensityMapCreateInfoEXT const & rhs) const
```

AST · строки 168617–168620

```
168619 Возвращает !operator==( rhs )
```

<a id="sym-1976288"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168653 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT(uint32_t fragmentDensityOffsetCount_={},const Offset2D * pFragmentDensityOffsets_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 168653–168660

```
168659 Пустое тело функции.
```

<a id="sym-1976289"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168662 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT(RenderPassFragmentDensityMapOffsetEndInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976290"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168664 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT(VkRenderPassFragmentDensityMapOffsetEndInfoEXT const & rhs)
```

AST · строки 168664–168667

```
168665 Инициализирует — : RenderPassFragmentDensityMapOffsetEndInfoEXT( *reinterpret_cast<RenderPassFragmentDensityMapOffsetEndInfoEXT const *>( &rhs ) )
168666 Пустое тело функции.
```

<a id="sym-1976291"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168670 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::RenderPassFragmentDensityMapOffsetEndInfoEXT(ArrayProxyNoTemporaries<const Offset2D> const & fragmentDensityOffsets_,const void * pNext_=nullptr)
```

AST · строки 168670–168675

```
168671 Инициализирует — : pNext( pNext_ ) , fragmentDensityOffsetCount( static_cast<uint32_t>( fragmentDensityOffsets_.size() ) ) , pFragmentDensityOffsets( fragmentDensityOffsets_.data() )
168674 Пустое тело функции.
```

<a id="sym-1976292"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168678 · prototype

```
RenderPassFragmentDensityMapOffsetEndInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator =(RenderPassFragmentDensityMapOffsetEndInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976293"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168681 · function

```
RenderPassFragmentDensityMapOffsetEndInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator =(VkRenderPassFragmentDensityMapOffsetEndInfoEXT const & rhs)
```

Границы Ctags · строки 168681–168685

```
168683 Записывает в *this значение *reinterpret_cast<RenderPassFragmentDensityMapOffsetEndInfoEXT const *>( &rhs )
168684 Возвращает *this
```

<a id="sym-1976294"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168688 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapOffsetEndInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168688–168692

```
168690 Записывает в pNext значение pNext_
168691 Возвращает *this
```

<a id="sym-1976295"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168694 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapOffsetEndInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 168694–168698

```
168696 Записывает в pNext значение pNext_
168697 Возвращает std::move( *this )
```

<a id="sym-1976296"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setFragmentDensityOffsetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168700 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapOffsetEndInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setFragmentDensityOffsetCount(uint32_t fragmentDensityOffsetCount_)
```

Границы Ctags · строки 168700–168705

```
168703 Записывает в fragmentDensityOffsetCount значение fragmentDensityOffsetCount_
168704 Возвращает *this
```

<a id="sym-1976297"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setFragmentDensityOffsetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168707 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapOffsetEndInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setFragmentDensityOffsetCount(uint32_t fragmentDensityOffsetCount_)
```

Границы Ctags · строки 168707–168712

```
168710 Записывает в fragmentDensityOffsetCount значение fragmentDensityOffsetCount_
168711 Возвращает std::move( *this )
```

<a id="sym-1976298"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPFragmentDensityOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168714 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapOffsetEndInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPFragmentDensityOffsets(const Offset2D * pFragmentDensityOffsets_)
```

Границы Ctags · строки 168714–168719

```
168717 Записывает в pFragmentDensityOffsets значение pFragmentDensityOffsets_
168718 Возвращает *this
```

<a id="sym-1976299"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPFragmentDensityOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168721 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassFragmentDensityMapOffsetEndInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setPFragmentDensityOffsets(const Offset2D * pFragmentDensityOffsets_)
```

Границы Ctags · строки 168721–168726

```
168724 Записывает в pFragmentDensityOffsets значение pFragmentDensityOffsets_
168725 Возвращает std::move( *this )
```

<a id="sym-1976300"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setFragmentDensityOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168730 · function

```
RenderPassFragmentDensityMapOffsetEndInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::setFragmentDensityOffsets(ArrayProxyNoTemporaries<const Offset2D> const & fragmentDensityOffsets_)
```

AST · строки 168730–168735

```
168732 Записывает в fragmentDensityOffsetCount значение static_cast<uint32_t>( fragmentDensityOffsets_.size() )
168733 Записывает в pFragmentDensityOffsets значение fragmentDensityOffsets_.data()
168734 Возвращает *this
```

<a id="sym-1976301"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168739 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT const&() const
```

Границы Ctags · строки 168739–168742

```
168741 Возвращает *reinterpret_cast<const VkRenderPassFragmentDensityMapOffsetEndInfoEXT *>( this )
```

<a id="sym-1976302"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168744 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT&()
```

Границы Ctags · строки 168744–168747

```
168746 Возвращает *reinterpret_cast<VkRenderPassFragmentDensityMapOffsetEndInfoEXT *>( this )
```

<a id="sym-1976303"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168749 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT const*() const
```

Границы Ctags · строки 168749–168752

```
168751 Возвращает reinterpret_cast<const VkRenderPassFragmentDensityMapOffsetEndInfoEXT *>( this )
```

<a id="sym-1976304"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168754 · function

```
VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator VkRenderPassFragmentDensityMapOffsetEndInfoEXT*()
```

Границы Ctags · строки 168754–168757

```
168756 Возвращает reinterpret_cast<VkRenderPassFragmentDensityMapOffsetEndInfoEXT *>( this )
```

<a id="sym-1976305"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168760 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const Offset2D * const &> VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, fragmentDensityOffsetCount, pFragmentDensityOffsets . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168760–168763

```
168762 Возвращает std::tie( sType, pNext, fragmentDensityOffsetCount, pFragmentDensityOffsets )
```

<a id="sym-1976306"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168767 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator <=>(RenderPassFragmentDensityMapOffsetEndInfoEXT const &) const
```

Явное объявление · строки 168767–168767

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976307"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168769 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator ==(RenderPassFragmentDensityMapOffsetEndInfoEXT const & rhs) const
```

AST · строки 168769–168777

```
168771 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
168772   Возвращает this->reflect() == rhs.reflect()
168773   Ветка препроцессора — # else
168774     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( fragmentDensityOffsetCount == rhs.fragmentDensityOffsetCount ) && ( pFragmentDensityOffsets == rhs.pFragmentDensityOffsets )
```

<a id="sym-1976308"></a>

## VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168779 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT::operator !=(RenderPassFragmentDensityMapOffsetEndInfoEXT const & rhs) const
```

AST · строки 168779–168782

```
168781 Возвращает !operator==( rhs )
```

<a id="sym-1976309"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168818 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo(uint32_t aspectReferenceCount_={},const InputAttachmentAspectReference * pAspectReferences_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 168818–168825

```
168824 Пустое тело функции.
```

<a id="sym-1976310"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168827 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo(RenderPassInputAttachmentAspectCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976311"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168829 · function

```
VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo(VkRenderPassInputAttachmentAspectCreateInfo const & rhs)
```

AST · строки 168829–168832

```
168830 Инициализирует — : RenderPassInputAttachmentAspectCreateInfo( *reinterpret_cast<RenderPassInputAttachmentAspectCreateInfo const *>( &rhs ) )
168831 Пустое тело функции.
```

<a id="sym-1976312"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168835 · function

```
VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::RenderPassInputAttachmentAspectCreateInfo(ArrayProxyNoTemporaries<const InputAttachmentAspectReference> const & aspectReferences_,const void * pNext_=nullptr)
```

AST · строки 168835–168839

```
168837 Инициализирует — : pNext( pNext_ ), aspectReferenceCount( static_cast<uint32_t>( aspectReferences_.size() ) ), pAspectReferences( aspectReferences_.data() )
168838 Пустое тело функции.
```

<a id="sym-1976313"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168842 · prototype

```
RenderPassInputAttachmentAspectCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator =(RenderPassInputAttachmentAspectCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976314"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168845 · function

```
RenderPassInputAttachmentAspectCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator =(VkRenderPassInputAttachmentAspectCreateInfo const & rhs)
```

Границы Ctags · строки 168845–168849

```
168847 Записывает в *this значение *reinterpret_cast<RenderPassInputAttachmentAspectCreateInfo const *>( &rhs )
168848 Возвращает *this
```

<a id="sym-1976315"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168852 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassInputAttachmentAspectCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 168852–168856

```
168854 Записывает в pNext значение pNext_
168855 Возвращает *this
```

<a id="sym-1976316"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168858 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassInputAttachmentAspectCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 168858–168862

```
168860 Записывает в pNext значение pNext_
168861 Возвращает std::move( *this )
```

<a id="sym-1976317"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setAspectReferenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168864 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassInputAttachmentAspectCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setAspectReferenceCount(uint32_t aspectReferenceCount_)
```

Границы Ctags · строки 168864–168868

```
168866 Записывает в aspectReferenceCount значение aspectReferenceCount_
168867 Возвращает *this
```

<a id="sym-1976318"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setAspectReferenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168870 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassInputAttachmentAspectCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setAspectReferenceCount(uint32_t aspectReferenceCount_)
```

Границы Ctags · строки 168870–168874

```
168872 Записывает в aspectReferenceCount значение aspectReferenceCount_
168873 Возвращает std::move( *this )
```

<a id="sym-1976319"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPAspectReferences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168876 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassInputAttachmentAspectCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPAspectReferences(const InputAttachmentAspectReference * pAspectReferences_)
```

Границы Ctags · строки 168876–168881

```
168879 Записывает в pAspectReferences значение pAspectReferences_
168880 Возвращает *this
```

<a id="sym-1976320"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPAspectReferences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168883 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassInputAttachmentAspectCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setPAspectReferences(const InputAttachmentAspectReference * pAspectReferences_)
```

Границы Ctags · строки 168883–168888

```
168886 Записывает в pAspectReferences значение pAspectReferences_
168887 Возвращает std::move( *this )
```

<a id="sym-1976321"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setAspectReferences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168892 · function

```
RenderPassInputAttachmentAspectCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::setAspectReferences(ArrayProxyNoTemporaries<const InputAttachmentAspectReference> const & aspectReferences_)
```

AST · строки 168892–168897

```
168894 Записывает в aspectReferenceCount значение static_cast<uint32_t>( aspectReferences_.size() )
168895 Записывает в pAspectReferences значение aspectReferences_.data()
168896 Возвращает *this
```

<a id="sym-1976322"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168901 · function

```
VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo const&() const
```

Границы Ctags · строки 168901–168904

```
168903 Возвращает *reinterpret_cast<const VkRenderPassInputAttachmentAspectCreateInfo *>( this )
```

<a id="sym-1976323"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168906 · function

```
VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo&()
```

Границы Ctags · строки 168906–168909

```
168908 Возвращает *reinterpret_cast<VkRenderPassInputAttachmentAspectCreateInfo *>( this )
```

<a id="sym-1976324"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168911 · function

```
VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo const*() const
```

Границы Ctags · строки 168911–168914

```
168913 Возвращает reinterpret_cast<const VkRenderPassInputAttachmentAspectCreateInfo *>( this )
```

<a id="sym-1976325"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168916 · function

```
VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator VkRenderPassInputAttachmentAspectCreateInfo*()
```

Границы Ctags · строки 168916–168919

```
168918 Возвращает reinterpret_cast<VkRenderPassInputAttachmentAspectCreateInfo *>( this )
```

<a id="sym-1976326"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168923 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const InputAttachmentAspectReference * const &> VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, aspectReferenceCount, pAspectReferences . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168923–168926

```
168925 Возвращает std::tie( sType, pNext, aspectReferenceCount, pAspectReferences )
```

<a id="sym-1976327"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168930 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator <=>(RenderPassInputAttachmentAspectCreateInfo const &) const
```

Явное объявление · строки 168930–168930

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976328"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168932 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator ==(RenderPassInputAttachmentAspectCreateInfo const & rhs) const
```

AST · строки 168932–168940

```
168934 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
168935   Возвращает this->reflect() == rhs.reflect()
168936   Ветка препроцессора — # else
168937     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( aspectReferenceCount == rhs.aspectReferenceCount ) && ( pAspectReferences == rhs.pAspectReferences )
```

<a id="sym-1976329"></a>

## VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168942 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo::operator !=(RenderPassInputAttachmentAspectCreateInfo const & rhs) const
```

AST · строки 168942–168945

```
168944 Возвращает !operator==( rhs )
```

<a id="sym-1976330"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168981 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo(uint32_t subpassCount_={},const uint32_t * pViewMasks_={},uint32_t dependencyCount_={},const int32_t * pViewOffsets_={},uint32_t correlationMaskCount_={},const uint32_t * pCorrelationMasks_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 168981–168996

```
168995 Пустое тело функции.
```

<a id="sym-1976331"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168998 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo(RenderPassMultiviewCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976332"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169000 · function

```
VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo(VkRenderPassMultiviewCreateInfo const & rhs)
```

AST · строки 169000–169003

```
169001 Инициализирует — : RenderPassMultiviewCreateInfo( *reinterpret_cast<RenderPassMultiviewCreateInfo const *>( &rhs ) )
169002 Пустое тело функции.
```

<a id="sym-1976333"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169006 · function

```
VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::RenderPassMultiviewCreateInfo(ArrayProxyNoTemporaries<const uint32_t> const & viewMasks_,ArrayProxyNoTemporaries<const int32_t> const & viewOffsets_={},ArrayProxyNoTemporaries<const uint32_t> const & correlationMasks_={},const void * pNext_=nullptr)
```

AST · строки 169006–169018

```
169010 Инициализирует — : pNext( pNext_ ) , subpassCount( static_cast<uint32_t>( viewMasks_.size() ) ) , pViewMasks( viewMasks_.data() ) , dependencyCount( static_cast<uint32_t>( viewOffsets_.size() ) ) , pViewOffsets( viewOffsets_.data() ) , correlationMaskCount( static_cast<uint32_t>( correlationMasks_.size() ) ) , pCorrelationMasks( correlationMasks_.data() )
169017 Пустое тело функции.
```

<a id="sym-1976334"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169021 · prototype

```
RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator =(RenderPassMultiviewCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976335"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169024 · function

```
RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator =(VkRenderPassMultiviewCreateInfo const & rhs)
```

Границы Ctags · строки 169024–169028

```
169026 Записывает в *this значение *reinterpret_cast<RenderPassMultiviewCreateInfo const *>( &rhs )
169027 Возвращает *this
```

<a id="sym-1976336"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169031 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 169031–169035

```
169033 Записывает в pNext значение pNext_
169034 Возвращает *this
```

<a id="sym-1976337"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169037 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 169037–169041

```
169039 Записывает в pNext значение pNext_
169040 Возвращает std::move( *this )
```

<a id="sym-1976338"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setSubpassCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169043 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setSubpassCount(uint32_t subpassCount_)
```

Границы Ctags · строки 169043–169047

```
169045 Записывает в subpassCount значение subpassCount_
169046 Возвращает *this
```

<a id="sym-1976339"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setSubpassCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169049 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setSubpassCount(uint32_t subpassCount_)
```

Границы Ctags · строки 169049–169053

```
169051 Записывает в subpassCount значение subpassCount_
169052 Возвращает std::move( *this )
```

<a id="sym-1976340"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169055 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewMasks(const uint32_t * pViewMasks_)
```

Границы Ctags · строки 169055–169059

```
169057 Записывает в pViewMasks значение pViewMasks_
169058 Возвращает *this
```

<a id="sym-1976341"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169061 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewMasks(const uint32_t * pViewMasks_)
```

Границы Ctags · строки 169061–169065

```
169063 Записывает в pViewMasks значение pViewMasks_
169064 Возвращает std::move( *this )
```

<a id="sym-1976342"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setViewMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169068 · function

```
RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setViewMasks(ArrayProxyNoTemporaries<const uint32_t> const & viewMasks_)
```

Границы Ctags · строки 169068–169073

```
169070 Записывает в subpassCount значение static_cast<uint32_t>( viewMasks_.size() )
169071 Записывает в pViewMasks значение viewMasks_.data()
169072 Возвращает *this
```

<a id="sym-1976343"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setDependencyCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169076 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setDependencyCount(uint32_t dependencyCount_)
```

Границы Ctags · строки 169076–169080

```
169078 Записывает в dependencyCount значение dependencyCount_
169079 Возвращает *this
```

<a id="sym-1976344"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setDependencyCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169082 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setDependencyCount(uint32_t dependencyCount_)
```

Границы Ctags · строки 169082–169086

```
169084 Записывает в dependencyCount значение dependencyCount_
169085 Возвращает std::move( *this )
```

<a id="sym-1976345"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169088 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewOffsets(const int32_t * pViewOffsets_)
```

Границы Ctags · строки 169088–169092

```
169090 Записывает в pViewOffsets значение pViewOffsets_
169091 Возвращает *this
```

<a id="sym-1976346"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169094 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPViewOffsets(const int32_t * pViewOffsets_)
```

Границы Ctags · строки 169094–169098

```
169096 Записывает в pViewOffsets значение pViewOffsets_
169097 Возвращает std::move( *this )
```

<a id="sym-1976347"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setViewOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169101 · function

```
RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setViewOffsets(ArrayProxyNoTemporaries<const int32_t> const & viewOffsets_)
```

Границы Ctags · строки 169101–169106

```
169103 Записывает в dependencyCount значение static_cast<uint32_t>( viewOffsets_.size() )
169104 Записывает в pViewOffsets значение viewOffsets_.data()
169105 Возвращает *this
```

<a id="sym-1976348"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setCorrelationMaskCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169109 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setCorrelationMaskCount(uint32_t correlationMaskCount_)
```

Границы Ctags · строки 169109–169113

```
169111 Записывает в correlationMaskCount значение correlationMaskCount_
169112 Возвращает *this
```

<a id="sym-1976349"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setCorrelationMaskCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169115 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setCorrelationMaskCount(uint32_t correlationMaskCount_)
```

Границы Ctags · строки 169115–169119

```
169117 Записывает в correlationMaskCount значение correlationMaskCount_
169118 Возвращает std::move( *this )
```

<a id="sym-1976350"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPCorrelationMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169121 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPCorrelationMasks(const uint32_t * pCorrelationMasks_)
```

Границы Ctags · строки 169121–169125

```
169123 Записывает в pCorrelationMasks значение pCorrelationMasks_
169124 Возвращает *this
```

<a id="sym-1976351"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPCorrelationMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169127 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassMultiviewCreateInfo && VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setPCorrelationMasks(const uint32_t * pCorrelationMasks_)
```

Границы Ctags · строки 169127–169131

```
169129 Записывает в pCorrelationMasks значение pCorrelationMasks_
169130 Возвращает std::move( *this )
```

<a id="sym-1976352"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setCorrelationMasks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169134 · function

```
RenderPassMultiviewCreateInfo & VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::setCorrelationMasks(ArrayProxyNoTemporaries<const uint32_t> const & correlationMasks_)
```

Границы Ctags · строки 169134–169139

```
169136 Записывает в correlationMaskCount значение static_cast<uint32_t>( correlationMasks_.size() )
169137 Записывает в pCorrelationMasks значение correlationMasks_.data()
169138 Возвращает *this
```

<a id="sym-1976353"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169143 · function

```
VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo const&() const
```

Границы Ctags · строки 169143–169146

```
169145 Возвращает *reinterpret_cast<const VkRenderPassMultiviewCreateInfo *>( this )
```

<a id="sym-1976354"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169148 · function

```
VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo&()
```

Границы Ctags · строки 169148–169151

```
169150 Возвращает *reinterpret_cast<VkRenderPassMultiviewCreateInfo *>( this )
```

<a id="sym-1976355"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169153 · function

```
VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo const*() const
```

Границы Ctags · строки 169153–169156

```
169155 Возвращает reinterpret_cast<const VkRenderPassMultiviewCreateInfo *>( this )
```

<a id="sym-1976356"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169158 · function

```
VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator VkRenderPassMultiviewCreateInfo*()
```

Границы Ctags · строки 169158–169161

```
169160 Возвращает reinterpret_cast<VkRenderPassMultiviewCreateInfo *>( this )
```

<a id="sym-1976357"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169172 · function

```
VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, subpassCount, pViewMasks, dependencyCount, pViewOffsets, correlationMaskCount, pCorrelationMasks . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169172–169175

```
169174 Возвращает std::tie( sType, pNext, subpassCount, pViewMasks, dependencyCount, pViewOffsets, correlationMaskCount, pCorrelationMasks )
```

<a id="sym-1976358"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169179 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator <=>(RenderPassMultiviewCreateInfo const &) const
```

Явное объявление · строки 169179–169179

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976359"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169181 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator ==(RenderPassMultiviewCreateInfo const & rhs) const
```

AST · строки 169181–169190

```
169183 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
169184   Возвращает this->reflect() == rhs.reflect()
169185   Ветка препроцессора — # else
169186     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( subpassCount == rhs.subpassCount ) && ( pViewMasks == rhs.pViewMasks ) && ( dependencyCount == rhs.dependencyCount ) && ( pViewOffsets == rhs.pViewOffsets ) && ( correlationMaskCount == rhs.correlationMaskCount ) && ( pCorrelationMasks == rhs.pCorrelationMasks )
```

<a id="sym-1976360"></a>

## VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169192 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo::operator !=(RenderPassMultiviewCreateInfo const & rhs) const
```

AST · строки 169192–169195

```
169194 Возвращает !operator==( rhs )
```

<a id="sym-1976361"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::RenderPassPerformanceCountersByRegionBeginInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169235 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::RenderPassPerformanceCountersByRegionBeginInfoARM(uint32_t counterAddressCount_={},const DeviceAddress * pCounterAddresses_={},Bool32 serializeRegions_={},uint32_t counterIndexCount_={},uint32_t * pCounterIndices_={},void * pNext_=nullptr)
```

Границы Ctags · строки 169235–169248

```
169247 Пустое тело функции.
```

<a id="sym-1976362"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::RenderPassPerformanceCountersByRegionBeginInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169251 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::RenderPassPerformanceCountersByRegionBeginInfoARM(RenderPassPerformanceCountersByRegionBeginInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976363"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::RenderPassPerformanceCountersByRegionBeginInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169253 · function

```
VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::RenderPassPerformanceCountersByRegionBeginInfoARM(VkRenderPassPerformanceCountersByRegionBeginInfoARM const & rhs)
```

AST · строки 169253–169256

```
169254 Инициализирует — : RenderPassPerformanceCountersByRegionBeginInfoARM( *reinterpret_cast<RenderPassPerformanceCountersByRegionBeginInfoARM const *>( &rhs ) )
169255 Пустое тело функции.
```

<a id="sym-1976364"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169259 · prototype

```
RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator =(RenderPassPerformanceCountersByRegionBeginInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976365"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169262 · function

```
RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator =(VkRenderPassPerformanceCountersByRegionBeginInfoARM const & rhs)
```

Границы Ctags · строки 169262–169266

```
169264 Записывает в *this значение *reinterpret_cast<RenderPassPerformanceCountersByRegionBeginInfoARM const *>( &rhs )
169265 Возвращает *this
```

<a id="sym-1976366"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169269 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPNext(void * pNext_)
```

Границы Ctags · строки 169269–169273

```
169271 Записывает в pNext значение pNext_
169272 Возвращает *this
```

<a id="sym-1976367"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169275 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPNext(void * pNext_)
```

Границы Ctags · строки 169275–169279

```
169277 Записывает в pNext значение pNext_
169278 Возвращает std::move( *this )
```

<a id="sym-1976368"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterAddressCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169281 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterAddressCount(uint32_t counterAddressCount_)
```

Границы Ctags · строки 169281–169285

```
169283 Записывает в counterAddressCount значение counterAddressCount_
169284 Возвращает *this
```

<a id="sym-1976369"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterAddressCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169287 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterAddressCount(uint32_t counterAddressCount_)
```

Границы Ctags · строки 169287–169291

```
169289 Записывает в counterAddressCount значение counterAddressCount_
169290 Возвращает std::move( *this )
```

<a id="sym-1976370"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterAddresses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169293 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterAddresses(const DeviceAddress * pCounterAddresses_)
```

Границы Ctags · строки 169293–169298

```
169296 Записывает в pCounterAddresses значение pCounterAddresses_
169297 Возвращает *this
```

<a id="sym-1976371"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterAddresses

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169300 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterAddresses(const DeviceAddress * pCounterAddresses_)
```

Границы Ctags · строки 169300–169305

```
169303 Записывает в pCounterAddresses значение pCounterAddresses_
169304 Возвращает std::move( *this )
```

<a id="sym-1976372"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setSerializeRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169307 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setSerializeRegions(Bool32 serializeRegions_)
```

Границы Ctags · строки 169307–169311

```
169309 Записывает в serializeRegions значение serializeRegions_
169310 Возвращает *this
```

<a id="sym-1976373"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setSerializeRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169313 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setSerializeRegions(Bool32 serializeRegions_)
```

Границы Ctags · строки 169313–169317

```
169315 Записывает в serializeRegions значение serializeRegions_
169316 Возвращает std::move( *this )
```

<a id="sym-1976374"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169319 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterIndexCount(uint32_t counterIndexCount_)
```

Границы Ctags · строки 169319–169323

```
169321 Записывает в counterIndexCount значение counterIndexCount_
169322 Возвращает *this
```

<a id="sym-1976375"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169325 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setCounterIndexCount(uint32_t counterIndexCount_)
```

Границы Ctags · строки 169325–169329

```
169327 Записывает в counterIndexCount значение counterIndexCount_
169328 Возвращает std::move( *this )
```

<a id="sym-1976376"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169331 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterIndices(uint32_t * pCounterIndices_)
```

Границы Ctags · строки 169331–169335

```
169333 Записывает в pCounterIndices значение pCounterIndices_
169334 Возвращает *this
```

<a id="sym-1976377"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169337 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassPerformanceCountersByRegionBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::setPCounterIndices(uint32_t * pCounterIndices_)
```

Границы Ctags · строки 169337–169341

```
169339 Записывает в pCounterIndices значение pCounterIndices_
169340 Возвращает std::move( *this )
```

<a id="sym-1976378"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169344 · function

```
VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM const&() const
```

Границы Ctags · строки 169344–169347

```
169346 Возвращает *reinterpret_cast<const VkRenderPassPerformanceCountersByRegionBeginInfoARM *>( this )
```

<a id="sym-1976379"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169349 · function

```
VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM&()
```

Границы Ctags · строки 169349–169352

```
169351 Возвращает *reinterpret_cast<VkRenderPassPerformanceCountersByRegionBeginInfoARM *>( this )
```

<a id="sym-1976380"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169354 · function

```
VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM const*() const
```

Границы Ctags · строки 169354–169357

```
169356 Возвращает reinterpret_cast<const VkRenderPassPerformanceCountersByRegionBeginInfoARM *>( this )
```

<a id="sym-1976381"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169359 · function

```
VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator VkRenderPassPerformanceCountersByRegionBeginInfoARM*()
```

Границы Ctags · строки 169359–169362

```
169361 Возвращает reinterpret_cast<VkRenderPassPerformanceCountersByRegionBeginInfoARM *>( this )
```

<a id="sym-1976382"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169366 · function

```
VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, counterAddressCount, pCounterAddresses, serializeRegions, counterIndexCount, pCounterIndices . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169366–169369

```
169368 Возвращает std::tie( sType, pNext, counterAddressCount, pCounterAddresses, serializeRegions, counterIndexCount, pCounterIndices )
```

<a id="sym-1976383"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169373 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator <=>(RenderPassPerformanceCountersByRegionBeginInfoARM const &) const
```

Явное объявление · строки 169373–169373

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976384"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169375 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator ==(RenderPassPerformanceCountersByRegionBeginInfoARM const & rhs) const
```

AST · строки 169375–169384

```
169377 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
169378   Возвращает this->reflect() == rhs.reflect()
169379   Ветка препроцессора — # else
169380     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( counterAddressCount == rhs.counterAddressCount ) && ( pCounterAddresses == rhs.pCounterAddresses ) && ( serializeRegions == rhs.serializeRegions ) && ( counterIndexCount == rhs.counterIndexCount ) && ( pCounterIndices == rhs.pCounterIndices )
```

<a id="sym-1976385"></a>

## VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169386 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM::operator !=(RenderPassPerformanceCountersByRegionBeginInfoARM const & rhs) const
```

AST · строки 169386–169389

```
169388 Возвращает !operator==( rhs )
```

<a id="sym-1976386"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::SubpassSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169422 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::SubpassSampleLocationsEXT(uint32_t subpassIndex_={},SampleLocationsInfoEXT sampleLocationsInfo_={} )
```

Границы Ctags · строки 169422–169426

```
169425 Пустое тело функции.
```

<a id="sym-1976387"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::SubpassSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169428 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::SubpassSampleLocationsEXT(SubpassSampleLocationsEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976388"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::SubpassSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169430 · function

```
VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::SubpassSampleLocationsEXT(VkSubpassSampleLocationsEXT const & rhs)
```

AST · строки 169430–169433

```
169431 Инициализирует — : SubpassSampleLocationsEXT( *reinterpret_cast<SubpassSampleLocationsEXT const *>( &rhs ) )
169432 Пустое тело функции.
```

<a id="sym-1976389"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169435 · prototype

```
SubpassSampleLocationsEXT & VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator =(SubpassSampleLocationsEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976390"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169438 · function

```
SubpassSampleLocationsEXT & VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator =(VkSubpassSampleLocationsEXT const & rhs)
```

Границы Ctags · строки 169438–169442

```
169440 Записывает в *this значение *reinterpret_cast<SubpassSampleLocationsEXT const *>( &rhs )
169441 Возвращает *this
```

<a id="sym-1976391"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSubpassIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169445 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassSampleLocationsEXT & VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSubpassIndex(uint32_t subpassIndex_)
```

Границы Ctags · строки 169445–169449

```
169447 Записывает в subpassIndex значение subpassIndex_
169448 Возвращает *this
```

<a id="sym-1976392"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSubpassIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169451 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassSampleLocationsEXT && VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSubpassIndex(uint32_t subpassIndex_)
```

Границы Ctags · строки 169451–169455

```
169453 Записывает в subpassIndex значение subpassIndex_
169454 Возвращает std::move( *this )
```

<a id="sym-1976393"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSampleLocationsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169457 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassSampleLocationsEXT & VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSampleLocationsInfo(SampleLocationsInfoEXT const & sampleLocationsInfo_)
```

Границы Ctags · строки 169457–169461

```
169459 Записывает в sampleLocationsInfo значение sampleLocationsInfo_
169460 Возвращает *this
```

<a id="sym-1976394"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSampleLocationsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169463 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassSampleLocationsEXT && VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::setSampleLocationsInfo(SampleLocationsInfoEXT const & sampleLocationsInfo_)
```

Границы Ctags · строки 169463–169467

```
169465 Записывает в sampleLocationsInfo значение sampleLocationsInfo_
169466 Возвращает std::move( *this )
```

<a id="sym-1976395"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169470 · function

```
VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT const&() const
```

Границы Ctags · строки 169470–169473

```
169472 Возвращает *reinterpret_cast<const VkSubpassSampleLocationsEXT *>( this )
```

<a id="sym-1976396"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169475 · function

```
VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT&()
```

Границы Ctags · строки 169475–169478

```
169477 Возвращает *reinterpret_cast<VkSubpassSampleLocationsEXT *>( this )
```

<a id="sym-1976397"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169480 · function

```
VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT const*() const
```

Границы Ctags · строки 169480–169483

```
169482 Возвращает reinterpret_cast<const VkSubpassSampleLocationsEXT *>( this )
```

<a id="sym-1976398"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169485 · function

```
VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator VkSubpassSampleLocationsEXT*()
```

Границы Ctags · строки 169485–169488

```
169487 Возвращает reinterpret_cast<VkSubpassSampleLocationsEXT *>( this )
```

<a id="sym-1976399"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169491 · function

```
std::tuple<uint32_t const &,SampleLocationsInfoEXT const &> VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::reflect() const
```

Возвращает результат std::tie с аргументами  subpassIndex, sampleLocationsInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169491–169494

```
169493 Возвращает std::tie( subpassIndex, sampleLocationsInfo )
```

<a id="sym-1976400"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169498 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator <=>(SubpassSampleLocationsEXT const &) const
```

Явное объявление · строки 169498–169498

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976401"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169500 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator ==(SubpassSampleLocationsEXT const & rhs) const
```

AST · строки 169500–169507

```
169502 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
169503   Возвращает this->reflect() == rhs.reflect()
169504   Ветка препроцессора — # else
169505     Возвращает ( subpassIndex == rhs.subpassIndex ) && ( sampleLocationsInfo == rhs.sampleLocationsInfo )
```

<a id="sym-1976402"></a>

## VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169509 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT::operator !=(SubpassSampleLocationsEXT const & rhs) const
```

AST · строки 169509–169512

```
169511 Возвращает !operator==( rhs )
```

<a id="sym-1976403"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169538 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT(uint32_t attachmentInitialSampleLocationsCount_={},const AttachmentSampleLocationsEXT * pAttachmentInitialSampleLocations_={},uint32_t postSubpassSampleLocationsCount_={},const SubpassSampleLocationsEXT * pPostSubpassSampleLocations_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 169538–169549

```
169548 Пустое тело функции.
```

<a id="sym-1976404"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169551 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT(RenderPassSampleLocationsBeginInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976405"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169553 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT(VkRenderPassSampleLocationsBeginInfoEXT const & rhs)
```

AST · строки 169553–169556

```
169554 Инициализирует — : RenderPassSampleLocationsBeginInfoEXT( *reinterpret_cast<RenderPassSampleLocationsBeginInfoEXT const *>( &rhs ) )
169555 Пустое тело функции.
```

<a id="sym-1976406"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169559 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::RenderPassSampleLocationsBeginInfoEXT(ArrayProxyNoTemporaries<const AttachmentSampleLocationsEXT> const & attachmentInitialSampleLocations_,ArrayProxyNoTemporaries<const SubpassSampleLocationsEXT> const & postSubpassSampleLocations_={},const void * pNext_=nullptr)
```

AST · строки 169559–169568

```
169562 Инициализирует — : pNext( pNext_ ) , attachmentInitialSampleLocationsCount( static_cast<uint32_t>( attachmentInitialSampleLocations_.size() ) ) , pAttachmentInitialSampleLocations( attachmentInitialSampleLocations_.data() ) , postSubpassSampleLocationsCount( static_cast<uint32_t>( postSubpassSampleLocations_.size() ) ) , pPostSubpassSampleLocations( postSubpassSampleLocations_.data() )
169567 Пустое тело функции.
```

<a id="sym-1976407"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169571 · prototype

```
RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator =(RenderPassSampleLocationsBeginInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976408"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169574 · function

```
RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator =(VkRenderPassSampleLocationsBeginInfoEXT const & rhs)
```

Границы Ctags · строки 169574–169578

```
169576 Записывает в *this значение *reinterpret_cast<RenderPassSampleLocationsBeginInfoEXT const *>( &rhs )
169577 Возвращает *this
```

<a id="sym-1976409"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169581 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 169581–169585

```
169583 Записывает в pNext значение pNext_
169584 Возвращает *this
```

<a id="sym-1976410"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169587 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 169587–169591

```
169589 Записывает в pNext значение pNext_
169590 Возвращает std::move( *this )
```

<a id="sym-1976411"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setAttachmentInitialSampleLocationsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169594 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setAttachmentInitialSampleLocationsCount(uint32_t attachmentInitialSampleLocationsCount_)
```

AST · строки 169594–169599

```
169597 Записывает в attachmentInitialSampleLocationsCount значение attachmentInitialSampleLocationsCount_
169598 Возвращает *this
```

<a id="sym-1976412"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setAttachmentInitialSampleLocationsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169602 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setAttachmentInitialSampleLocationsCount(uint32_t attachmentInitialSampleLocationsCount_)
```

AST · строки 169602–169607

```
169605 Записывает в attachmentInitialSampleLocationsCount значение attachmentInitialSampleLocationsCount_
169606 Возвращает std::move( *this )
```

<a id="sym-1976413"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPAttachmentInitialSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169610 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPAttachmentInitialSampleLocations(const AttachmentSampleLocationsEXT * pAttachmentInitialSampleLocations_)
```

AST · строки 169610–169615

```
169613 Записывает в pAttachmentInitialSampleLocations значение pAttachmentInitialSampleLocations_
169614 Возвращает *this
```

<a id="sym-1976414"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPAttachmentInitialSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169618 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPAttachmentInitialSampleLocations(const AttachmentSampleLocationsEXT * pAttachmentInitialSampleLocations_)
```

AST · строки 169618–169623

```
169621 Записывает в pAttachmentInitialSampleLocations значение pAttachmentInitialSampleLocations_
169622 Возвращает std::move( *this )
```

<a id="sym-1976415"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setAttachmentInitialSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169626 · function

```
RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setAttachmentInitialSampleLocations(ArrayProxyNoTemporaries<const AttachmentSampleLocationsEXT> const & attachmentInitialSampleLocations_)
```

Границы Ctags · строки 169626–169632

```
169629 Записывает в attachmentInitialSampleLocationsCount значение static_cast<uint32_t>( attachmentInitialSampleLocations_.size() )
169630 Записывает в pAttachmentInitialSampleLocations значение attachmentInitialSampleLocations_.data()
169631 Возвращает *this
```

<a id="sym-1976416"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPostSubpassSampleLocationsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169635 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPostSubpassSampleLocationsCount(uint32_t postSubpassSampleLocationsCount_)
```

Границы Ctags · строки 169635–169640

```
169638 Записывает в postSubpassSampleLocationsCount значение postSubpassSampleLocationsCount_
169639 Возвращает *this
```

<a id="sym-1976417"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPostSubpassSampleLocationsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169642 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPostSubpassSampleLocationsCount(uint32_t postSubpassSampleLocationsCount_)
```

Границы Ctags · строки 169642–169647

```
169645 Записывает в postSubpassSampleLocationsCount значение postSubpassSampleLocationsCount_
169646 Возвращает std::move( *this )
```

<a id="sym-1976418"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPPostSubpassSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169650 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPPostSubpassSampleLocations(const SubpassSampleLocationsEXT * pPostSubpassSampleLocations_)
```

AST · строки 169650–169655

```
169653 Записывает в pPostSubpassSampleLocations значение pPostSubpassSampleLocations_
169654 Возвращает *this
```

<a id="sym-1976419"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPPostSubpassSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169658 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSampleLocationsBeginInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPPostSubpassSampleLocations(const SubpassSampleLocationsEXT * pPostSubpassSampleLocations_)
```

AST · строки 169658–169663

```
169661 Записывает в pPostSubpassSampleLocations значение pPostSubpassSampleLocations_
169662 Возвращает std::move( *this )
```

<a id="sym-1976420"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPostSubpassSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169667 · function

```
RenderPassSampleLocationsBeginInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::setPostSubpassSampleLocations(ArrayProxyNoTemporaries<const SubpassSampleLocationsEXT> const & postSubpassSampleLocations_)
```

AST · строки 169667–169672

```
169669 Записывает в postSubpassSampleLocationsCount значение static_cast<uint32_t>( postSubpassSampleLocations_.size() )
169670 Записывает в pPostSubpassSampleLocations значение postSubpassSampleLocations_.data()
169671 Возвращает *this
```

<a id="sym-1976421"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169676 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT const&() const
```

Границы Ctags · строки 169676–169679

```
169678 Возвращает *reinterpret_cast<const VkRenderPassSampleLocationsBeginInfoEXT *>( this )
```

<a id="sym-1976422"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169681 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT&()
```

Границы Ctags · строки 169681–169684

```
169683 Возвращает *reinterpret_cast<VkRenderPassSampleLocationsBeginInfoEXT *>( this )
```

<a id="sym-1976423"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169686 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT const*() const
```

Границы Ctags · строки 169686–169689

```
169688 Возвращает reinterpret_cast<const VkRenderPassSampleLocationsBeginInfoEXT *>( this )
```

<a id="sym-1976424"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169691 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator VkRenderPassSampleLocationsBeginInfoEXT*()
```

Границы Ctags · строки 169691–169694

```
169693 Возвращает reinterpret_cast<VkRenderPassSampleLocationsBeginInfoEXT *>( this )
```

<a id="sym-1976425"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169703 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, attachmentInitialSampleLocationsCount, pAttachmentInitialSampleLocations, postSubpassSampleLocationsCount, pPostSubpassSampleLocations . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169703–169707

```
169705 Возвращает std::tie( sType, pNext, attachmentInitialSampleLocationsCount, pAttachmentInitialSampleLocations, postSubpassSampleLocationsCount, pPostSubpassSampleLocations )
```

<a id="sym-1976426"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169711 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator <=>(RenderPassSampleLocationsBeginInfoEXT const &) const
```

Явное объявление · строки 169711–169711

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976427"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169713 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator ==(RenderPassSampleLocationsBeginInfoEXT const & rhs) const
```

AST · строки 169713–169722

```
169715 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
169716   Возвращает this->reflect() == rhs.reflect()
169717   Ветка препроцессора — # else
169718     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( attachmentInitialSampleLocationsCount == rhs.attachmentInitialSampleLocationsCount ) && ( pAttachmentInitialSampleLocations == rhs.pAttachmentInitialSampleLocations ) && ( postSubpassSampleLocationsCount == rhs.postSubpassSampleLocationsCount ) && ( pPostSubpassSampleLocations == rhs.pPostSubpassSampleLocations )
```

<a id="sym-1976428"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169724 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT::operator !=(RenderPassSampleLocationsBeginInfoEXT const & rhs) const
```

AST · строки 169724–169727

```
169726 Возвращает !operator==( rhs )
```

<a id="sym-1976429"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::RenderPassStripeInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169762 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::RenderPassStripeInfoARM(Rect2D stripeArea_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 169762–169766

```
169765 Пустое тело функции.
```

<a id="sym-1976430"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::RenderPassStripeInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169768 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::RenderPassStripeInfoARM(RenderPassStripeInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976431"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::RenderPassStripeInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169770 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::RenderPassStripeInfoARM(VkRenderPassStripeInfoARM const & rhs)
```

AST · строки 169770–169773

```
169771 Инициализирует — : RenderPassStripeInfoARM( *reinterpret_cast<RenderPassStripeInfoARM const *>( &rhs ) )
169772 Пустое тело функции.
```

<a id="sym-1976432"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169775 · prototype

```
RenderPassStripeInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator =(RenderPassStripeInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976433"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169778 · function

```
RenderPassStripeInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator =(VkRenderPassStripeInfoARM const & rhs)
```

Границы Ctags · строки 169778–169782

```
169780 Записывает в *this значение *reinterpret_cast<RenderPassStripeInfoARM const *>( &rhs )
169781 Возвращает *this
```

<a id="sym-1976434"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169785 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 169785–169789

```
169787 Записывает в pNext значение pNext_
169788 Возвращает *this
```

<a id="sym-1976435"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169791 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 169791–169795

```
169793 Записывает в pNext значение pNext_
169794 Возвращает std::move( *this )
```

<a id="sym-1976436"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setStripeArea

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169797 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setStripeArea(Rect2D const & stripeArea_)
```

Границы Ctags · строки 169797–169801

```
169799 Записывает в stripeArea значение stripeArea_
169800 Возвращает *this
```

<a id="sym-1976437"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setStripeArea

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169803 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::setStripeArea(Rect2D const & stripeArea_)
```

Границы Ctags · строки 169803–169807

```
169805 Записывает в stripeArea значение stripeArea_
169806 Возвращает std::move( *this )
```

<a id="sym-1976438"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169810 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM const&() const
```

Границы Ctags · строки 169810–169813

```
169812 Возвращает *reinterpret_cast<const VkRenderPassStripeInfoARM *>( this )
```

<a id="sym-1976439"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169815 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM&()
```

Границы Ctags · строки 169815–169818

```
169817 Возвращает *reinterpret_cast<VkRenderPassStripeInfoARM *>( this )
```

<a id="sym-1976440"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169820 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM const*() const
```

Границы Ctags · строки 169820–169823

```
169822 Возвращает reinterpret_cast<const VkRenderPassStripeInfoARM *>( this )
```

<a id="sym-1976441"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169825 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator VkRenderPassStripeInfoARM*()
```

Границы Ctags · строки 169825–169828

```
169827 Возвращает reinterpret_cast<VkRenderPassStripeInfoARM *>( this )
```

<a id="sym-1976442"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169831 · function

```
std::tuple<StructureType const &,const void * const &,Rect2D const &> VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stripeArea . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169831–169834

```
169833 Возвращает std::tie( sType, pNext, stripeArea )
```

<a id="sym-1976443"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169838 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator <=>(RenderPassStripeInfoARM const &) const
```

Явное объявление · строки 169838–169838

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976444"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169840 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator ==(RenderPassStripeInfoARM const & rhs) const
```

AST · строки 169840–169847

```
169842 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
169843   Возвращает this->reflect() == rhs.reflect()
169844   Ветка препроцессора — # else
169845     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stripeArea == rhs.stripeArea )
```

<a id="sym-1976445"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169849 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM::operator !=(RenderPassStripeInfoARM const & rhs) const
```

AST · строки 169849–169852

```
169851 Возвращает !operator==( rhs )
```

<a id="sym-1976446"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169884 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM(uint32_t stripeInfoCount_={},const RenderPassStripeInfoARM * pStripeInfos_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 169884–169891

```
169890 Пустое тело функции.
```

<a id="sym-1976447"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169893 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM(RenderPassStripeBeginInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976448"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169895 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM(VkRenderPassStripeBeginInfoARM const & rhs)
```

AST · строки 169895–169898

```
169896 Инициализирует — : RenderPassStripeBeginInfoARM( *reinterpret_cast<RenderPassStripeBeginInfoARM const *>( &rhs ) )
169897 Пустое тело функции.
```

<a id="sym-1976449"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169901 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::RenderPassStripeBeginInfoARM(ArrayProxyNoTemporaries<const RenderPassStripeInfoARM> const & stripeInfos_,const void * pNext_=nullptr)
```

AST · строки 169901–169904

```
169902 Инициализирует — : pNext( pNext_ ), stripeInfoCount( static_cast<uint32_t>( stripeInfos_.size() ) ), pStripeInfos( stripeInfos_.data() )
169903 Пустое тело функции.
```

<a id="sym-1976450"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169907 · prototype

```
RenderPassStripeBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator =(RenderPassStripeBeginInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976451"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169910 · function

```
RenderPassStripeBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator =(VkRenderPassStripeBeginInfoARM const & rhs)
```

Границы Ctags · строки 169910–169914

```
169912 Записывает в *this значение *reinterpret_cast<RenderPassStripeBeginInfoARM const *>( &rhs )
169913 Возвращает *this
```

<a id="sym-1976452"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169917 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 169917–169921

```
169919 Записывает в pNext значение pNext_
169920 Возвращает *this
```

<a id="sym-1976453"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169923 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 169923–169927

```
169925 Записывает в pNext значение pNext_
169926 Возвращает std::move( *this )
```

<a id="sym-1976454"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setStripeInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169929 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setStripeInfoCount(uint32_t stripeInfoCount_)
```

Границы Ctags · строки 169929–169933

```
169931 Записывает в stripeInfoCount значение stripeInfoCount_
169932 Возвращает *this
```

<a id="sym-1976455"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setStripeInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169935 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setStripeInfoCount(uint32_t stripeInfoCount_)
```

Границы Ctags · строки 169935–169939

```
169937 Записывает в stripeInfoCount значение stripeInfoCount_
169938 Возвращает std::move( *this )
```

<a id="sym-1976456"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPStripeInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169941 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPStripeInfos(const RenderPassStripeInfoARM * pStripeInfos_)
```

Границы Ctags · строки 169941–169945

```
169943 Записывает в pStripeInfos значение pStripeInfos_
169944 Возвращает *this
```

<a id="sym-1976457"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPStripeInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169947 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeBeginInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setPStripeInfos(const RenderPassStripeInfoARM * pStripeInfos_)
```

Границы Ctags · строки 169947–169951

```
169949 Записывает в pStripeInfos значение pStripeInfos_
169950 Возвращает std::move( *this )
```

<a id="sym-1976458"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setStripeInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169954 · function

```
RenderPassStripeBeginInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::setStripeInfos(ArrayProxyNoTemporaries<const RenderPassStripeInfoARM> const & stripeInfos_)
```

Границы Ctags · строки 169954–169959

```
169956 Записывает в stripeInfoCount значение static_cast<uint32_t>( stripeInfos_.size() )
169957 Записывает в pStripeInfos значение stripeInfos_.data()
169958 Возвращает *this
```

<a id="sym-1976459"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169963 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM const&() const
```

Границы Ctags · строки 169963–169966

```
169965 Возвращает *reinterpret_cast<const VkRenderPassStripeBeginInfoARM *>( this )
```

<a id="sym-1976460"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169968 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM&()
```

Границы Ctags · строки 169968–169971

```
169970 Возвращает *reinterpret_cast<VkRenderPassStripeBeginInfoARM *>( this )
```

<a id="sym-1976461"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169973 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM const*() const
```

Границы Ctags · строки 169973–169976

```
169975 Возвращает reinterpret_cast<const VkRenderPassStripeBeginInfoARM *>( this )
```

<a id="sym-1976462"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169978 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator VkRenderPassStripeBeginInfoARM*()
```

Границы Ctags · строки 169978–169981

```
169980 Возвращает reinterpret_cast<VkRenderPassStripeBeginInfoARM *>( this )
```

<a id="sym-1976463"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169984 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const RenderPassStripeInfoARM * const &> VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stripeInfoCount, pStripeInfos . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169984–169987

```
169986 Возвращает std::tie( sType, pNext, stripeInfoCount, pStripeInfos )
```

<a id="sym-1976464"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169991 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator <=>(RenderPassStripeBeginInfoARM const &) const
```

Явное объявление · строки 169991–169991

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976465"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 169993 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator ==(RenderPassStripeBeginInfoARM const & rhs) const
```

AST · строки 169993–170000

```
169995 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
169996   Возвращает this->reflect() == rhs.reflect()
169997   Ветка препроцессора — # else
169998     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stripeInfoCount == rhs.stripeInfoCount ) && ( pStripeInfos == rhs.pStripeInfos )
```

<a id="sym-1976466"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170002 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM::operator !=(RenderPassStripeBeginInfoARM const & rhs) const
```

AST · строки 170002–170005

```
170004 Возвращает !operator==( rhs )
```

<a id="sym-1976467"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::SemaphoreSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170038 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::SemaphoreSubmitInfo(Semaphore semaphore_={},uint64_t value_={},PipelineStageFlags2 stageMask_={},uint32_t deviceIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 170038–170049

```
170048 Пустое тело функции.
```

<a id="sym-1976468"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::SemaphoreSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170051 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::SemaphoreSubmitInfo(SemaphoreSubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976469"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::SemaphoreSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170053 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::SemaphoreSubmitInfo(VkSemaphoreSubmitInfo const & rhs)
```

AST · строки 170053–170055

```
170053 Инициализирует — : SemaphoreSubmitInfo( *reinterpret_cast<SemaphoreSubmitInfo const *>( &rhs ) )
170054 Пустое тело функции.
```

<a id="sym-1976470"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170057 · prototype

```
SemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator =(SemaphoreSubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976471"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170060 · function

```
SemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator =(VkSemaphoreSubmitInfo const & rhs)
```

Границы Ctags · строки 170060–170064

```
170062 Записывает в *this значение *reinterpret_cast<SemaphoreSubmitInfo const *>( &rhs )
170063 Возвращает *this
```

<a id="sym-1976472"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170067 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 170067–170071

```
170069 Записывает в pNext значение pNext_
170070 Возвращает *this
```

<a id="sym-1976473"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170073 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 170073–170077

```
170075 Записывает в pNext значение pNext_
170076 Возвращает std::move( *this )
```

<a id="sym-1976474"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170079 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 170079–170083

```
170081 Записывает в semaphore значение semaphore_
170082 Возвращает *this
```

<a id="sym-1976475"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170085 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 170085–170089

```
170087 Записывает в semaphore значение semaphore_
170088 Возвращает std::move( *this )
```

<a id="sym-1976476"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170091 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setValue(uint64_t value_)
```

Границы Ctags · строки 170091–170095

```
170093 Записывает в value значение value_
170094 Возвращает *this
```

<a id="sym-1976477"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170097 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setValue(uint64_t value_)
```

Границы Ctags · строки 170097–170101

```
170099 Записывает в value значение value_
170100 Возвращает std::move( *this )
```

<a id="sym-1976478"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170103 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setStageMask(PipelineStageFlags2 stageMask_)
```

Границы Ctags · строки 170103–170107

```
170105 Записывает в stageMask значение stageMask_
170106 Возвращает *this
```

<a id="sym-1976479"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170109 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setStageMask(PipelineStageFlags2 stageMask_)
```

Границы Ctags · строки 170109–170113

```
170111 Записывает в stageMask значение stageMask_
170112 Возвращает std::move( *this )
```

<a id="sym-1976480"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setDeviceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170115 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setDeviceIndex(uint32_t deviceIndex_)
```

Границы Ctags · строки 170115–170119

```
170117 Записывает в deviceIndex значение deviceIndex_
170118 Возвращает *this
```

<a id="sym-1976481"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setDeviceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170121 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::setDeviceIndex(uint32_t deviceIndex_)
```

Границы Ctags · строки 170121–170125

```
170123 Записывает в deviceIndex значение deviceIndex_
170124 Возвращает std::move( *this )
```

<a id="sym-1976482"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170128 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo const&() const
```

Границы Ctags · строки 170128–170131

```
170130 Возвращает *reinterpret_cast<const VkSemaphoreSubmitInfo *>( this )
```

<a id="sym-1976483"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170133 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo&()
```

Границы Ctags · строки 170133–170136

```
170135 Возвращает *reinterpret_cast<VkSemaphoreSubmitInfo *>( this )
```

<a id="sym-1976484"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170138 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo const*() const
```

Границы Ctags · строки 170138–170141

```
170140 Возвращает reinterpret_cast<const VkSemaphoreSubmitInfo *>( this )
```

<a id="sym-1976485"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170143 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator VkSemaphoreSubmitInfo*()
```

Границы Ctags · строки 170143–170146

```
170145 Возвращает reinterpret_cast<VkSemaphoreSubmitInfo *>( this )
```

<a id="sym-1976486"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170150 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,uint64_t const &,PipelineStageFlags2 const &,uint32_t const &> VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, value, stageMask, deviceIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170150–170153

```
170152 Возвращает std::tie( sType, pNext, semaphore, value, stageMask, deviceIndex )
```

<a id="sym-1976487"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170157 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator <=>(SemaphoreSubmitInfo const &) const
```

Явное объявление · строки 170157–170157

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976488"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170159 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator ==(SemaphoreSubmitInfo const & rhs) const
```

AST · строки 170159–170167

```
170161 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
170162   Возвращает this->reflect() == rhs.reflect()
170163   Ветка препроцессора — # else
170164     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( value == rhs.value ) && ( stageMask == rhs.stageMask ) && ( deviceIndex == rhs.deviceIndex )
```

<a id="sym-1976489"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170169 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo::operator !=(SemaphoreSubmitInfo const & rhs) const
```

AST · строки 170169–170172

```
170171 Возвращает !operator==( rhs )
```

<a id="sym-1976490"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170210 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM(uint32_t stripeSemaphoreInfoCount_={},const SemaphoreSubmitInfo * pStripeSemaphoreInfos_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 170210–170217

```
170216 Пустое тело функции.
```

<a id="sym-1976491"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170219 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM(RenderPassStripeSubmitInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976492"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170221 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM(VkRenderPassStripeSubmitInfoARM const & rhs)
```

AST · строки 170221–170224

```
170222 Инициализирует — : RenderPassStripeSubmitInfoARM( *reinterpret_cast<RenderPassStripeSubmitInfoARM const *>( &rhs ) )
170223 Пустое тело функции.
```

<a id="sym-1976493"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170227 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::RenderPassStripeSubmitInfoARM(ArrayProxyNoTemporaries<const SemaphoreSubmitInfo> const & stripeSemaphoreInfos_,const void * pNext_=nullptr)
```

AST · строки 170227–170232

```
170228 Инициализирует — : pNext( pNext_ ) , stripeSemaphoreInfoCount( static_cast<uint32_t>( stripeSemaphoreInfos_.size() ) ) , pStripeSemaphoreInfos( stripeSemaphoreInfos_.data() )
170231 Пустое тело функции.
```

<a id="sym-1976494"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170235 · prototype

```
RenderPassStripeSubmitInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator =(RenderPassStripeSubmitInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976495"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170238 · function

```
RenderPassStripeSubmitInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator =(VkRenderPassStripeSubmitInfoARM const & rhs)
```

Границы Ctags · строки 170238–170242

```
170240 Записывает в *this значение *reinterpret_cast<RenderPassStripeSubmitInfoARM const *>( &rhs )
170241 Возвращает *this
```

<a id="sym-1976496"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170245 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeSubmitInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 170245–170249

```
170247 Записывает в pNext значение pNext_
170248 Возвращает *this
```

<a id="sym-1976497"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170251 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeSubmitInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 170251–170255

```
170253 Записывает в pNext значение pNext_
170254 Возвращает std::move( *this )
```

<a id="sym-1976498"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setStripeSemaphoreInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170257 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeSubmitInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setStripeSemaphoreInfoCount(uint32_t stripeSemaphoreInfoCount_)
```

Границы Ctags · строки 170257–170261

```
170259 Записывает в stripeSemaphoreInfoCount значение stripeSemaphoreInfoCount_
170260 Возвращает *this
```

<a id="sym-1976499"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setStripeSemaphoreInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170263 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeSubmitInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setStripeSemaphoreInfoCount(uint32_t stripeSemaphoreInfoCount_)
```

Границы Ctags · строки 170263–170267

```
170265 Записывает в stripeSemaphoreInfoCount значение stripeSemaphoreInfoCount_
170266 Возвращает std::move( *this )
```

<a id="sym-1976500"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPStripeSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170269 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeSubmitInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPStripeSemaphoreInfos(const SemaphoreSubmitInfo * pStripeSemaphoreInfos_)
```

Границы Ctags · строки 170269–170273

```
170271 Записывает в pStripeSemaphoreInfos значение pStripeSemaphoreInfos_
170272 Возвращает *this
```

<a id="sym-1976501"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPStripeSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170275 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassStripeSubmitInfoARM && VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setPStripeSemaphoreInfos(const SemaphoreSubmitInfo * pStripeSemaphoreInfos_)
```

Границы Ctags · строки 170275–170280

```
170278 Записывает в pStripeSemaphoreInfos значение pStripeSemaphoreInfos_
170279 Возвращает std::move( *this )
```

<a id="sym-1976502"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setStripeSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170284 · function

```
RenderPassStripeSubmitInfoARM & VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::setStripeSemaphoreInfos(ArrayProxyNoTemporaries<const SemaphoreSubmitInfo> const & stripeSemaphoreInfos_)
```

AST · строки 170284–170289

```
170286 Записывает в stripeSemaphoreInfoCount значение static_cast<uint32_t>( stripeSemaphoreInfos_.size() )
170287 Записывает в pStripeSemaphoreInfos значение stripeSemaphoreInfos_.data()
170288 Возвращает *this
```

<a id="sym-1976503"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170293 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM const&() const
```

Границы Ctags · строки 170293–170296

```
170295 Возвращает *reinterpret_cast<const VkRenderPassStripeSubmitInfoARM *>( this )
```

<a id="sym-1976504"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170298 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM&()
```

Границы Ctags · строки 170298–170301

```
170300 Возвращает *reinterpret_cast<VkRenderPassStripeSubmitInfoARM *>( this )
```

<a id="sym-1976505"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170303 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM const*() const
```

Границы Ctags · строки 170303–170306

```
170305 Возвращает reinterpret_cast<const VkRenderPassStripeSubmitInfoARM *>( this )
```

<a id="sym-1976506"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170308 · function

```
VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator VkRenderPassStripeSubmitInfoARM*()
```

Границы Ctags · строки 170308–170311

```
170310 Возвращает reinterpret_cast<VkRenderPassStripeSubmitInfoARM *>( this )
```

<a id="sym-1976507"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170314 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const SemaphoreSubmitInfo * const &> VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stripeSemaphoreInfoCount, pStripeSemaphoreInfos . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170314–170317

```
170316 Возвращает std::tie( sType, pNext, stripeSemaphoreInfoCount, pStripeSemaphoreInfos )
```

<a id="sym-1976508"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170321 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator <=>(RenderPassStripeSubmitInfoARM const &) const
```

Явное объявление · строки 170321–170321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976509"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170323 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator ==(RenderPassStripeSubmitInfoARM const & rhs) const
```

AST · строки 170323–170331

```
170325 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
170326   Возвращает this->reflect() == rhs.reflect()
170327   Ветка препроцессора — # else
170328     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stripeSemaphoreInfoCount == rhs.stripeSemaphoreInfoCount ) && ( pStripeSemaphoreInfos == rhs.pStripeSemaphoreInfos )
```

<a id="sym-1976510"></a>

## VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170333 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM::operator !=(RenderPassStripeSubmitInfoARM const & rhs) const
```

AST · строки 170333–170336

```
170335 Возвращает !operator==( rhs )
```

<a id="sym-1976511"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::RenderPassSubpassFeedbackInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170367 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::RenderPassSubpassFeedbackInfoEXT(SubpassMergeStatusEXT subpassMergeStatus_=SubpassMergeStatusEXT::eMerged,std::array<char,VK_MAX_DESCRIPTION_SIZE> const & description_={},uint32_t postMergeIndex_={} )
```

Границы Ctags · строки 170367–170374

```
170373 Пустое тело функции.
```

<a id="sym-1976512"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::RenderPassSubpassFeedbackInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170376 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::RenderPassSubpassFeedbackInfoEXT(RenderPassSubpassFeedbackInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976513"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::RenderPassSubpassFeedbackInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170378 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::RenderPassSubpassFeedbackInfoEXT(VkRenderPassSubpassFeedbackInfoEXT const & rhs)
```

AST · строки 170378–170381

```
170379 Инициализирует — : RenderPassSubpassFeedbackInfoEXT( *reinterpret_cast<RenderPassSubpassFeedbackInfoEXT const *>( &rhs ) )
170380 Пустое тело функции.
```

<a id="sym-1976514"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170383 · prototype

```
RenderPassSubpassFeedbackInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator =(RenderPassSubpassFeedbackInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976515"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170386 · function

```
RenderPassSubpassFeedbackInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator =(VkRenderPassSubpassFeedbackInfoEXT const & rhs)
```

Границы Ctags · строки 170386–170390

```
170388 Записывает в *this значение *reinterpret_cast<RenderPassSubpassFeedbackInfoEXT const *>( &rhs )
170389 Возвращает *this
```

<a id="sym-1976516"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170392 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT const&() const
```

Границы Ctags · строки 170392–170395

```
170394 Возвращает *reinterpret_cast<const VkRenderPassSubpassFeedbackInfoEXT *>( this )
```

<a id="sym-1976517"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170397 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT&()
```

Границы Ctags · строки 170397–170400

```
170399 Возвращает *reinterpret_cast<VkRenderPassSubpassFeedbackInfoEXT *>( this )
```

<a id="sym-1976518"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170402 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT const*() const
```

Границы Ctags · строки 170402–170405

```
170404 Возвращает reinterpret_cast<const VkRenderPassSubpassFeedbackInfoEXT *>( this )
```

<a id="sym-1976519"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170407 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator VkRenderPassSubpassFeedbackInfoEXT*()
```

Границы Ctags · строки 170407–170410

```
170409 Возвращает reinterpret_cast<VkRenderPassSubpassFeedbackInfoEXT *>( this )
```

<a id="sym-1976520"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170413 · function

```
std::tuple<SubpassMergeStatusEXT const &,ArrayWrapper1D<char,VK_MAX_DESCRIPTION_SIZE> const &,uint32_t const &> VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  subpassMergeStatus, description, postMergeIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170413–170416

```
170415 Возвращает std::tie( subpassMergeStatus, description, postMergeIndex )
```

<a id="sym-1976521"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170420 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator <=>(RenderPassSubpassFeedbackInfoEXT const & rhs) const
```

AST · строки 170420–170430

```
170422 Если ( auto cmp = subpassMergeStatus <=> rhs.subpassMergeStatus; cmp != 0 )
170423   Возвращает cmp
170424 Если ( auto cmp = strcmp( description, rhs.description ); cmp != 0 )
170425   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
170426 Если ( auto cmp = postMergeIndex <=> rhs.postMergeIndex; cmp != 0 )
170427   Возвращает cmp
170429 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1976522"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170433 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator ==(RenderPassSubpassFeedbackInfoEXT const & rhs) const
```

AST · строки 170433–170436

```
170435 Возвращает ( subpassMergeStatus == rhs.subpassMergeStatus ) && ( strcmp( description, rhs.description ) == 0 ) && ( postMergeIndex == rhs.postMergeIndex )
```

<a id="sym-1976523"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170438 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT::operator !=(RenderPassSubpassFeedbackInfoEXT const & rhs) const
```

AST · строки 170438–170441

```
170440 Возвращает !operator==( rhs )
```

<a id="sym-1976524"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::RenderPassSubpassFeedbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170467 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::RenderPassSubpassFeedbackCreateInfoEXT(RenderPassSubpassFeedbackInfoEXT * pSubpassFeedback_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 170467–170472

```
170471 Пустое тело функции.
```

<a id="sym-1976525"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::RenderPassSubpassFeedbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170474 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::RenderPassSubpassFeedbackCreateInfoEXT(RenderPassSubpassFeedbackCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976526"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::RenderPassSubpassFeedbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170476 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::RenderPassSubpassFeedbackCreateInfoEXT(VkRenderPassSubpassFeedbackCreateInfoEXT const & rhs)
```

AST · строки 170476–170479

```
170477 Инициализирует — : RenderPassSubpassFeedbackCreateInfoEXT( *reinterpret_cast<RenderPassSubpassFeedbackCreateInfoEXT const *>( &rhs ) )
170478 Пустое тело функции.
```

<a id="sym-1976527"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170481 · prototype

```
RenderPassSubpassFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator =(RenderPassSubpassFeedbackCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976528"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170484 · function

```
RenderPassSubpassFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator =(VkRenderPassSubpassFeedbackCreateInfoEXT const & rhs)
```

Границы Ctags · строки 170484–170488

```
170486 Записывает в *this значение *reinterpret_cast<RenderPassSubpassFeedbackCreateInfoEXT const *>( &rhs )
170487 Возвращает *this
```

<a id="sym-1976529"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170491 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSubpassFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 170491–170495

```
170493 Записывает в pNext значение pNext_
170494 Возвращает *this
```

<a id="sym-1976530"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170497 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSubpassFeedbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 170497–170501

```
170499 Записывает в pNext значение pNext_
170500 Возвращает std::move( *this )
```

<a id="sym-1976531"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPSubpassFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170503 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSubpassFeedbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPSubpassFeedback(RenderPassSubpassFeedbackInfoEXT * pSubpassFeedback_)
```

Границы Ctags · строки 170503–170508

```
170506 Записывает в pSubpassFeedback значение pSubpassFeedback_
170507 Возвращает *this
```

<a id="sym-1976532"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPSubpassFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170510 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassSubpassFeedbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::setPSubpassFeedback(RenderPassSubpassFeedbackInfoEXT * pSubpassFeedback_)
```

Границы Ctags · строки 170510–170515

```
170513 Записывает в pSubpassFeedback значение pSubpassFeedback_
170514 Возвращает std::move( *this )
```

<a id="sym-1976533"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170518 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT const&() const
```

Границы Ctags · строки 170518–170521

```
170520 Возвращает *reinterpret_cast<const VkRenderPassSubpassFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976534"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170523 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT&()
```

Границы Ctags · строки 170523–170526

```
170525 Возвращает *reinterpret_cast<VkRenderPassSubpassFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976535"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170528 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT const*() const
```

Границы Ctags · строки 170528–170531

```
170530 Возвращает reinterpret_cast<const VkRenderPassSubpassFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976536"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170533 · function

```
VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator VkRenderPassSubpassFeedbackCreateInfoEXT*()
```

Границы Ctags · строки 170533–170536

```
170535 Возвращает reinterpret_cast<VkRenderPassSubpassFeedbackCreateInfoEXT *>( this )
```

<a id="sym-1976537"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170539 · function

```
std::tuple<StructureType const &,const void * const &,RenderPassSubpassFeedbackInfoEXT * const &> VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pSubpassFeedback . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170539–170542

```
170541 Возвращает std::tie( sType, pNext, pSubpassFeedback )
```

<a id="sym-1976538"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170546 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator <=>(RenderPassSubpassFeedbackCreateInfoEXT const &) const
```

Явное объявление · строки 170546–170546

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976539"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170548 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator ==(RenderPassSubpassFeedbackCreateInfoEXT const & rhs) const
```

AST · строки 170548–170555

```
170550 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
170551   Возвращает this->reflect() == rhs.reflect()
170552   Ветка препроцессора — # else
170553     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pSubpassFeedback == rhs.pSubpassFeedback )
```

<a id="sym-1976540"></a>

## VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170557 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT::operator !=(RenderPassSubpassFeedbackCreateInfoEXT const & rhs) const
```

AST · строки 170557–170560

```
170559 Возвращает !operator==( rhs )
```

<a id="sym-1976541"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::RenderPassTileShadingCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170593 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::RenderPassTileShadingCreateInfoQCOM(TileShadingRenderPassFlagsQCOM flags_={},Extent2D tileApronSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 170593–170600

```
170599 Пустое тело функции.
```

<a id="sym-1976542"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::RenderPassTileShadingCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170602 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::RenderPassTileShadingCreateInfoQCOM(RenderPassTileShadingCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976543"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::RenderPassTileShadingCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170604 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::RenderPassTileShadingCreateInfoQCOM(VkRenderPassTileShadingCreateInfoQCOM const & rhs)
```

AST · строки 170604–170607

```
170605 Инициализирует — : RenderPassTileShadingCreateInfoQCOM( *reinterpret_cast<RenderPassTileShadingCreateInfoQCOM const *>( &rhs ) )
170606 Пустое тело функции.
```

<a id="sym-1976544"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170609 · prototype

```
RenderPassTileShadingCreateInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator =(RenderPassTileShadingCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976545"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170612 · function

```
RenderPassTileShadingCreateInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator =(VkRenderPassTileShadingCreateInfoQCOM const & rhs)
```

Границы Ctags · строки 170612–170616

```
170614 Записывает в *this значение *reinterpret_cast<RenderPassTileShadingCreateInfoQCOM const *>( &rhs )
170615 Возвращает *this
```

<a id="sym-1976546"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170619 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTileShadingCreateInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 170619–170623

```
170621 Записывает в pNext значение pNext_
170622 Возвращает *this
```

<a id="sym-1976547"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170625 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTileShadingCreateInfoQCOM && VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 170625–170629

```
170627 Записывает в pNext значение pNext_
170628 Возвращает std::move( *this )
```

<a id="sym-1976548"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170631 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTileShadingCreateInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setFlags(TileShadingRenderPassFlagsQCOM flags_)
```

Границы Ctags · строки 170631–170635

```
170633 Записывает в flags значение flags_
170634 Возвращает *this
```

<a id="sym-1976549"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170637 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTileShadingCreateInfoQCOM && VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setFlags(TileShadingRenderPassFlagsQCOM flags_)
```

Границы Ctags · строки 170637–170641

```
170639 Записывает в flags значение flags_
170640 Возвращает std::move( *this )
```

<a id="sym-1976550"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setTileApronSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170643 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTileShadingCreateInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setTileApronSize(Extent2D const & tileApronSize_)
```

Границы Ctags · строки 170643–170647

```
170645 Записывает в tileApronSize значение tileApronSize_
170646 Возвращает *this
```

<a id="sym-1976551"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setTileApronSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170649 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTileShadingCreateInfoQCOM && VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::setTileApronSize(Extent2D const & tileApronSize_)
```

Границы Ctags · строки 170649–170653

```
170651 Записывает в tileApronSize значение tileApronSize_
170652 Возвращает std::move( *this )
```

<a id="sym-1976552"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170656 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM const&() const
```

Границы Ctags · строки 170656–170659

```
170658 Возвращает *reinterpret_cast<const VkRenderPassTileShadingCreateInfoQCOM *>( this )
```

<a id="sym-1976553"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170661 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM&()
```

Границы Ctags · строки 170661–170664

```
170663 Возвращает *reinterpret_cast<VkRenderPassTileShadingCreateInfoQCOM *>( this )
```

<a id="sym-1976554"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170666 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM const*() const
```

Границы Ctags · строки 170666–170669

```
170668 Возвращает reinterpret_cast<const VkRenderPassTileShadingCreateInfoQCOM *>( this )
```

<a id="sym-1976555"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170671 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator VkRenderPassTileShadingCreateInfoQCOM*()
```

Границы Ctags · строки 170671–170674

```
170673 Возвращает reinterpret_cast<VkRenderPassTileShadingCreateInfoQCOM *>( this )
```

<a id="sym-1976556"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170677 · function

```
std::tuple<StructureType const &,const void * const &,TileShadingRenderPassFlagsQCOM const &,Extent2D const &> VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, tileApronSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170677–170680

```
170679 Возвращает std::tie( sType, pNext, flags, tileApronSize )
```

<a id="sym-1976557"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170684 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator <=>(RenderPassTileShadingCreateInfoQCOM const &) const
```

Явное объявление · строки 170684–170684

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976558"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170686 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator ==(RenderPassTileShadingCreateInfoQCOM const & rhs) const
```

AST · строки 170686–170693

```
170688 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
170689   Возвращает this->reflect() == rhs.reflect()
170690   Ветка препроцессора — # else
170691     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( tileApronSize == rhs.tileApronSize )
```

<a id="sym-1976559"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170695 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM::operator !=(RenderPassTileShadingCreateInfoQCOM const & rhs) const
```

AST · строки 170695–170698

```
170697 Возвращает !operator==( rhs )
```

<a id="sym-1976560"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::RenderPassTransformBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170732 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::RenderPassTransformBeginInfoQCOM(SurfaceTransformFlagBitsKHR transform_=SurfaceTransformFlagBitsKHR::eIdentity,const void * pNext_=nullptr)
```

Границы Ctags · строки 170732–170737

```
170736 Пустое тело функции.
```

<a id="sym-1976561"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::RenderPassTransformBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170739 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::RenderPassTransformBeginInfoQCOM(RenderPassTransformBeginInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976562"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::RenderPassTransformBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170741 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::RenderPassTransformBeginInfoQCOM(VkRenderPassTransformBeginInfoQCOM const & rhs)
```

AST · строки 170741–170744

```
170742 Инициализирует — : RenderPassTransformBeginInfoQCOM( *reinterpret_cast<RenderPassTransformBeginInfoQCOM const *>( &rhs ) )
170743 Пустое тело функции.
```

<a id="sym-1976563"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170746 · prototype

```
RenderPassTransformBeginInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator =(RenderPassTransformBeginInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976564"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170749 · function

```
RenderPassTransformBeginInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator =(VkRenderPassTransformBeginInfoQCOM const & rhs)
```

Границы Ctags · строки 170749–170753

```
170751 Записывает в *this значение *reinterpret_cast<RenderPassTransformBeginInfoQCOM const *>( &rhs )
170752 Возвращает *this
```

<a id="sym-1976565"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170756 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTransformBeginInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 170756–170760

```
170758 Записывает в pNext значение pNext_
170759 Возвращает *this
```

<a id="sym-1976566"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170762 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTransformBeginInfoQCOM && VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 170762–170766

```
170764 Записывает в pNext значение pNext_
170765 Возвращает std::move( *this )
```

<a id="sym-1976567"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170768 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTransformBeginInfoQCOM & VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setTransform(SurfaceTransformFlagBitsKHR transform_)
```

Границы Ctags · строки 170768–170772

```
170770 Записывает в transform значение transform_
170771 Возвращает *this
```

<a id="sym-1976568"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170774 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassTransformBeginInfoQCOM && VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::setTransform(SurfaceTransformFlagBitsKHR transform_)
```

Границы Ctags · строки 170774–170778

```
170776 Записывает в transform значение transform_
170777 Возвращает std::move( *this )
```

<a id="sym-1976569"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170781 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM const&() const
```

Границы Ctags · строки 170781–170784

```
170783 Возвращает *reinterpret_cast<const VkRenderPassTransformBeginInfoQCOM *>( this )
```

<a id="sym-1976570"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170786 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM&()
```

Границы Ctags · строки 170786–170789

```
170788 Возвращает *reinterpret_cast<VkRenderPassTransformBeginInfoQCOM *>( this )
```

<a id="sym-1976571"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170791 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM const*() const
```

Границы Ctags · строки 170791–170794

```
170793 Возвращает reinterpret_cast<const VkRenderPassTransformBeginInfoQCOM *>( this )
```

<a id="sym-1976572"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170796 · function

```
VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator VkRenderPassTransformBeginInfoQCOM*()
```

Границы Ctags · строки 170796–170799

```
170798 Возвращает reinterpret_cast<VkRenderPassTransformBeginInfoQCOM *>( this )
```

<a id="sym-1976573"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170802 · function

```
std::tuple<StructureType const &,const void * const &,SurfaceTransformFlagBitsKHR const &> VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, transform . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170802–170805

```
170804 Возвращает std::tie( sType, pNext, transform )
```

<a id="sym-1976574"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170809 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator <=>(RenderPassTransformBeginInfoQCOM const &) const
```

Явное объявление · строки 170809–170809

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976575"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170811 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator ==(RenderPassTransformBeginInfoQCOM const & rhs) const
```

AST · строки 170811–170818

```
170813 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
170814   Возвращает this->reflect() == rhs.reflect()
170815   Ветка препроцессора — # else
170816     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( transform == rhs.transform )
```

<a id="sym-1976576"></a>

## VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170820 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM::operator !=(RenderPassTransformBeginInfoQCOM const & rhs) const
```

AST · строки 170820–170823

```
170822 Возвращает !operator==( rhs )
```

<a id="sym-1976577"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170855 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo(uint32_t viewMask_={},uint32_t colorAttachmentCount_={},const Format * pColorAttachmentFormats_={},Format depthAttachmentFormat_=Format::eUndefined,Format stencilAttachmentFormat_=Format::eUndefined,const void * pNext_=nullptr)
```

Границы Ctags · строки 170855–170868

```
170867 Пустое тело функции.
```

<a id="sym-1976578"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170870 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo(RenderingAreaInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976579"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170872 · function

```
VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo(VkRenderingAreaInfo const & rhs)
```

AST · строки 170872–170872

```
170872 Инициализирует — : RenderingAreaInfo( *reinterpret_cast<RenderingAreaInfo const *>( &rhs ) )
170872 Пустое тело функции.
```

<a id="sym-1976580"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170875 · function

```
VULKAN_HPP_NAMESPACE::RenderingAreaInfo::RenderingAreaInfo(uint32_t viewMask_,ArrayProxyNoTemporaries<const Format> const & colorAttachmentFormats_,Format depthAttachmentFormat_=Format::eUndefined,Format stencilAttachmentFormat_=Format::eUndefined,const void * pNext_=nullptr)
```

AST · строки 170875–170887

```
170880 Инициализирует — : pNext( pNext_ ) , viewMask( viewMask_ ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachmentFormats_.size() ) ) , pColorAttachmentFormats( colorAttachmentFormats_.data() ) , depthAttachmentFormat( depthAttachmentFormat_ ) , stencilAttachmentFormat( stencilAttachmentFormat_ )
170886 Пустое тело функции.
```

<a id="sym-1976581"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170890 · prototype

```
RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator =(RenderingAreaInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976582"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170893 · function

```
RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator =(VkRenderingAreaInfo const & rhs)
```

Границы Ctags · строки 170893–170897

```
170895 Записывает в *this значение *reinterpret_cast<RenderingAreaInfo const *>( &rhs )
170896 Возвращает *this
```

<a id="sym-1976583"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170900 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 170900–170904

```
170902 Записывает в pNext значение pNext_
170903 Возвращает *this
```

<a id="sym-1976584"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170906 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo && VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 170906–170910

```
170908 Записывает в pNext значение pNext_
170909 Возвращает std::move( *this )
```

<a id="sym-1976585"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setViewMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170912 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setViewMask(uint32_t viewMask_)
```

Границы Ctags · строки 170912–170916

```
170914 Записывает в viewMask значение viewMask_
170915 Возвращает *this
```

<a id="sym-1976586"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setViewMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170918 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo && VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setViewMask(uint32_t viewMask_)
```

Границы Ctags · строки 170918–170922

```
170920 Записывает в viewMask значение viewMask_
170921 Возвращает std::move( *this )
```

<a id="sym-1976587"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170924 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 170924–170928

```
170926 Записывает в colorAttachmentCount значение colorAttachmentCount_
170927 Возвращает *this
```

<a id="sym-1976588"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170930 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo && VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 170930–170934

```
170932 Записывает в colorAttachmentCount значение colorAttachmentCount_
170933 Возвращает std::move( *this )
```

<a id="sym-1976589"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPColorAttachmentFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170936 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPColorAttachmentFormats(const Format * pColorAttachmentFormats_)
```

Границы Ctags · строки 170936–170940

```
170938 Записывает в pColorAttachmentFormats значение pColorAttachmentFormats_
170939 Возвращает *this
```

<a id="sym-1976590"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPColorAttachmentFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170942 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo && VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setPColorAttachmentFormats(const Format * pColorAttachmentFormats_)
```

Границы Ctags · строки 170942–170946

```
170944 Записывает в pColorAttachmentFormats значение pColorAttachmentFormats_
170945 Возвращает std::move( *this )
```

<a id="sym-1976591"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setColorAttachmentFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170949 · function

```
RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setColorAttachmentFormats(ArrayProxyNoTemporaries<const Format> const & colorAttachmentFormats_)
```

Границы Ctags · строки 170949–170954

```
170951 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachmentFormats_.size() )
170952 Записывает в pColorAttachmentFormats значение colorAttachmentFormats_.data()
170953 Возвращает *this
```

<a id="sym-1976592"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setDepthAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170957 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setDepthAttachmentFormat(Format depthAttachmentFormat_)
```

Границы Ctags · строки 170957–170961

```
170959 Записывает в depthAttachmentFormat значение depthAttachmentFormat_
170960 Возвращает *this
```

<a id="sym-1976593"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setDepthAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170963 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo && VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setDepthAttachmentFormat(Format depthAttachmentFormat_)
```

Границы Ctags · строки 170963–170967

```
170965 Записывает в depthAttachmentFormat значение depthAttachmentFormat_
170966 Возвращает std::move( *this )
```

<a id="sym-1976594"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setStencilAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170969 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo & VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setStencilAttachmentFormat(Format stencilAttachmentFormat_)
```

Границы Ctags · строки 170969–170973

```
170971 Записывает в stencilAttachmentFormat значение stencilAttachmentFormat_
170972 Возвращает *this
```

<a id="sym-1976595"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setStencilAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170975 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAreaInfo && VULKAN_HPP_NAMESPACE::RenderingAreaInfo::setStencilAttachmentFormat(Format stencilAttachmentFormat_)
```

Границы Ctags · строки 170975–170979

```
170977 Записывает в stencilAttachmentFormat значение stencilAttachmentFormat_
170978 Возвращает std::move( *this )
```

<a id="sym-1976596"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170982 · function

```
VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo const&() const
```

Границы Ctags · строки 170982–170985

```
170984 Возвращает *reinterpret_cast<const VkRenderingAreaInfo *>( this )
```

<a id="sym-1976597"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170987 · function

```
VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo&()
```

Границы Ctags · строки 170987–170990

```
170989 Возвращает *reinterpret_cast<VkRenderingAreaInfo *>( this )
```

<a id="sym-1976598"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170992 · function

```
VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo const*() const
```

Границы Ctags · строки 170992–170995

```
170994 Возвращает reinterpret_cast<const VkRenderingAreaInfo *>( this )
```

<a id="sym-1976599"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 170997 · function

```
VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator VkRenderingAreaInfo*()
```

Границы Ctags · строки 170997–171000

```
170999 Возвращает reinterpret_cast<VkRenderingAreaInfo *>( this )
```

<a id="sym-1976600"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171004 · function

```
VULKAN_HPP_NAMESPACE::RenderingAreaInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, viewMask, colorAttachmentCount, pColorAttachmentFormats, depthAttachmentFormat, stencilAttachmentFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171004–171007

```
171006 Возвращает std::tie( sType, pNext, viewMask, colorAttachmentCount, pColorAttachmentFormats, depthAttachmentFormat, stencilAttachmentFormat )
```

<a id="sym-1976601"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171011 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator <=>(RenderingAreaInfo const &) const
```

Явное объявление · строки 171011–171011

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976602"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171013 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator ==(RenderingAreaInfo const & rhs) const
```

AST · строки 171013–171022

```
171015 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
171016   Возвращает this->reflect() == rhs.reflect()
171017   Ветка препроцессора — # else
171018     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( viewMask == rhs.viewMask ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachmentFormats == rhs.pColorAttachmentFormats ) && ( depthAttachmentFormat == rhs.depthAttachmentFormat ) && ( stencilAttachmentFormat == rhs.stencilAttachmentFormat )
```

<a id="sym-1976603"></a>

## VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171024 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingAreaInfo::operator !=(RenderingAreaInfo const & rhs) const
```

AST · строки 171024–171027

```
171026 Возвращает !operator==( rhs )
```

<a id="sym-1976604"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::RenderingAttachmentFlagsInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171066 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::RenderingAttachmentFlagsInfoKHR(RenderingAttachmentFlagsKHR flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 171066–171070

```
171069 Пустое тело функции.
```

<a id="sym-1976605"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::RenderingAttachmentFlagsInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171072 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::RenderingAttachmentFlagsInfoKHR(RenderingAttachmentFlagsInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976606"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::RenderingAttachmentFlagsInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171074 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::RenderingAttachmentFlagsInfoKHR(VkRenderingAttachmentFlagsInfoKHR const & rhs)
```

AST · строки 171074–171077

```
171075 Инициализирует — : RenderingAttachmentFlagsInfoKHR( *reinterpret_cast<RenderingAttachmentFlagsInfoKHR const *>( &rhs ) )
171076 Пустое тело функции.
```

<a id="sym-1976607"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171079 · prototype

```
RenderingAttachmentFlagsInfoKHR & VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator =(RenderingAttachmentFlagsInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976608"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171082 · function

```
RenderingAttachmentFlagsInfoKHR & VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator =(VkRenderingAttachmentFlagsInfoKHR const & rhs)
```

Границы Ctags · строки 171082–171086

```
171084 Записывает в *this значение *reinterpret_cast<RenderingAttachmentFlagsInfoKHR const *>( &rhs )
171085 Возвращает *this
```

<a id="sym-1976609"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171089 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentFlagsInfoKHR & VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 171089–171093

```
171091 Записывает в pNext значение pNext_
171092 Возвращает *this
```

<a id="sym-1976610"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171095 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentFlagsInfoKHR && VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 171095–171099

```
171097 Записывает в pNext значение pNext_
171098 Возвращает std::move( *this )
```

<a id="sym-1976611"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171101 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentFlagsInfoKHR & VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setFlags(RenderingAttachmentFlagsKHR flags_)
```

Границы Ctags · строки 171101–171105

```
171103 Записывает в flags значение flags_
171104 Возвращает *this
```

<a id="sym-1976612"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171107 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentFlagsInfoKHR && VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::setFlags(RenderingAttachmentFlagsKHR flags_)
```

Границы Ctags · строки 171107–171111

```
171109 Записывает в flags значение flags_
171110 Возвращает std::move( *this )
```

<a id="sym-1976613"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171114 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR const&() const
```

Границы Ctags · строки 171114–171117

```
171116 Возвращает *reinterpret_cast<const VkRenderingAttachmentFlagsInfoKHR *>( this )
```

<a id="sym-1976614"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171119 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR&()
```

Границы Ctags · строки 171119–171122

```
171121 Возвращает *reinterpret_cast<VkRenderingAttachmentFlagsInfoKHR *>( this )
```

<a id="sym-1976615"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171124 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR const*() const
```

Границы Ctags · строки 171124–171127

```
171126 Возвращает reinterpret_cast<const VkRenderingAttachmentFlagsInfoKHR *>( this )
```

<a id="sym-1976616"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171129 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator VkRenderingAttachmentFlagsInfoKHR*()
```

Границы Ctags · строки 171129–171132

```
171131 Возвращает reinterpret_cast<VkRenderingAttachmentFlagsInfoKHR *>( this )
```

<a id="sym-1976617"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171135 · function

```
std::tuple<StructureType const &,const void * const &,RenderingAttachmentFlagsKHR const &> VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171135–171138

```
171137 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1976618"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171142 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator <=>(RenderingAttachmentFlagsInfoKHR const &) const
```

Явное объявление · строки 171142–171142

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976619"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171144 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator ==(RenderingAttachmentFlagsInfoKHR const & rhs) const
```

AST · строки 171144–171151

```
171146 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
171147   Возвращает this->reflect() == rhs.reflect()
171148   Ветка препроцессора — # else
171149     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1976620"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171153 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR::operator !=(RenderingAttachmentFlagsInfoKHR const & rhs) const
```

AST · строки 171153–171156

```
171155 Возвращает !operator==( rhs )
```

<a id="sym-1976621"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::RenderingAttachmentInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171188 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::RenderingAttachmentInfo(ImageView imageView_={},ImageLayout imageLayout_=ImageLayout::eUndefined,ResolveModeFlagBits resolveMode_=ResolveModeFlagBits::eNone,ImageView resolveImageView_={},ImageLayout resolveImageLayout_=ImageLayout::eUndefined,AttachmentLoadOp loadOp_=AttachmentLoadOp::eLoad,AttachmentStoreOp storeOp_=AttachmentStoreOp::eStore,ClearValue clearValue_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 171188–171207

```
171206 Пустое тело функции.
```

<a id="sym-1976622"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::RenderingAttachmentInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171209 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::RenderingAttachmentInfo(RenderingAttachmentInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976623"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::RenderingAttachmentInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171211 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::RenderingAttachmentInfo(VkRenderingAttachmentInfo const & rhs)
```

AST · строки 171211–171214

```
171212 Инициализирует — : RenderingAttachmentInfo( *reinterpret_cast<RenderingAttachmentInfo const *>( &rhs ) )
171213 Пустое тело функции.
```

<a id="sym-1976624"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171216 · prototype

```
RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator =(RenderingAttachmentInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976625"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171219 · function

```
RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator =(VkRenderingAttachmentInfo const & rhs)
```

Границы Ctags · строки 171219–171223

```
171221 Записывает в *this значение *reinterpret_cast<RenderingAttachmentInfo const *>( &rhs )
171222 Возвращает *this
```

<a id="sym-1976626"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171226 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 171226–171230

```
171228 Записывает в pNext значение pNext_
171229 Возвращает *this
```

<a id="sym-1976627"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171232 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 171232–171236

```
171234 Записывает в pNext значение pNext_
171235 Возвращает std::move( *this )
```

<a id="sym-1976628"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171238 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageView(ImageView imageView_)
```

Границы Ctags · строки 171238–171242

```
171240 Записывает в imageView значение imageView_
171241 Возвращает *this
```

<a id="sym-1976629"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171244 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageView(ImageView imageView_)
```

Границы Ctags · строки 171244–171248

```
171246 Записывает в imageView значение imageView_
171247 Возвращает std::move( *this )
```

<a id="sym-1976630"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171250 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageLayout(ImageLayout imageLayout_)
```

Границы Ctags · строки 171250–171254

```
171252 Записывает в imageLayout значение imageLayout_
171253 Возвращает *this
```

<a id="sym-1976631"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171256 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setImageLayout(ImageLayout imageLayout_)
```

Границы Ctags · строки 171256–171260

```
171258 Записывает в imageLayout значение imageLayout_
171259 Возвращает std::move( *this )
```

<a id="sym-1976632"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171262 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveMode(ResolveModeFlagBits resolveMode_)
```

Границы Ctags · строки 171262–171266

```
171264 Записывает в resolveMode значение resolveMode_
171265 Возвращает *this
```

<a id="sym-1976633"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171268 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveMode(ResolveModeFlagBits resolveMode_)
```

Границы Ctags · строки 171268–171272

```
171270 Записывает в resolveMode значение resolveMode_
171271 Возвращает std::move( *this )
```

<a id="sym-1976634"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171274 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageView(ImageView resolveImageView_)
```

Границы Ctags · строки 171274–171278

```
171276 Записывает в resolveImageView значение resolveImageView_
171277 Возвращает *this
```

<a id="sym-1976635"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171280 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageView(ImageView resolveImageView_)
```

Границы Ctags · строки 171280–171284

```
171282 Записывает в resolveImageView значение resolveImageView_
171283 Возвращает std::move( *this )
```

<a id="sym-1976636"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171286 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageLayout(ImageLayout resolveImageLayout_)
```

Границы Ctags · строки 171286–171290

```
171288 Записывает в resolveImageLayout значение resolveImageLayout_
171289 Возвращает *this
```

<a id="sym-1976637"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171292 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setResolveImageLayout(ImageLayout resolveImageLayout_)
```

Границы Ctags · строки 171292–171296

```
171294 Записывает в resolveImageLayout значение resolveImageLayout_
171295 Возвращает std::move( *this )
```

<a id="sym-1976638"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171298 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setLoadOp(AttachmentLoadOp loadOp_)
```

Границы Ctags · строки 171298–171302

```
171300 Записывает в loadOp значение loadOp_
171301 Возвращает *this
```

<a id="sym-1976639"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171304 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setLoadOp(AttachmentLoadOp loadOp_)
```

Границы Ctags · строки 171304–171308

```
171306 Записывает в loadOp значение loadOp_
171307 Возвращает std::move( *this )
```

<a id="sym-1976640"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171310 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setStoreOp(AttachmentStoreOp storeOp_)
```

Границы Ctags · строки 171310–171314

```
171312 Записывает в storeOp значение storeOp_
171313 Возвращает *this
```

<a id="sym-1976641"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171316 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setStoreOp(AttachmentStoreOp storeOp_)
```

Границы Ctags · строки 171316–171320

```
171318 Записывает в storeOp значение storeOp_
171319 Возвращает std::move( *this )
```

<a id="sym-1976642"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setClearValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171322 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setClearValue(ClearValue const & clearValue_)
```

Границы Ctags · строки 171322–171326

```
171324 Записывает в clearValue значение clearValue_
171325 Возвращает *this
```

<a id="sym-1976643"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setClearValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171328 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::setClearValue(ClearValue const & clearValue_)
```

Границы Ctags · строки 171328–171332

```
171330 Записывает в clearValue значение clearValue_
171331 Возвращает std::move( *this )
```

<a id="sym-1976644"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171335 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo const&() const
```

Границы Ctags · строки 171335–171338

```
171337 Возвращает *reinterpret_cast<const VkRenderingAttachmentInfo *>( this )
```

<a id="sym-1976645"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171340 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo&()
```

Границы Ctags · строки 171340–171343

```
171342 Возвращает *reinterpret_cast<VkRenderingAttachmentInfo *>( this )
```

<a id="sym-1976646"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171345 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo const*() const
```

Границы Ctags · строки 171345–171348

```
171347 Возвращает reinterpret_cast<const VkRenderingAttachmentInfo *>( this )
```

<a id="sym-1976647"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171350 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::operator VkRenderingAttachmentInfo*()
```

Границы Ctags · строки 171350–171353

```
171352 Возвращает reinterpret_cast<VkRenderingAttachmentInfo *>( this )
```

<a id="sym-1976648"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171366 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, imageView, imageLayout, resolveMode, resolveImageView, resolveImageLayout, loadOp, storeOp, clearValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171366–171369

```
171368 Возвращает std::tie( sType, pNext, imageView, imageLayout, resolveMode, resolveImageView, resolveImageLayout, loadOp, storeOp, clearValue )
```

<a id="sym-1976649"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171411 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo(uint32_t colorAttachmentCount_={},const uint32_t * pColorAttachmentLocations_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 171411–171418

```
171417 Пустое тело функции.
```

<a id="sym-1976650"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171420 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo(RenderingAttachmentLocationInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976651"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171422 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo(VkRenderingAttachmentLocationInfo const & rhs)
```

AST · строки 171422–171425

```
171423 Инициализирует — : RenderingAttachmentLocationInfo( *reinterpret_cast<RenderingAttachmentLocationInfo const *>( &rhs ) )
171424 Пустое тело функции.
```

<a id="sym-1976652"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171428 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::RenderingAttachmentLocationInfo(ArrayProxyNoTemporaries<const uint32_t> const & colorAttachmentLocations_,const void * pNext_=nullptr)
```

AST · строки 171428–171433

```
171429 Инициализирует — : pNext( pNext_ ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachmentLocations_.size() ) ) , pColorAttachmentLocations( colorAttachmentLocations_.data() )
171432 Пустое тело функции.
```

<a id="sym-1976653"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171436 · prototype

```
RenderingAttachmentLocationInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator =(RenderingAttachmentLocationInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976654"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171439 · function

```
RenderingAttachmentLocationInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator =(VkRenderingAttachmentLocationInfo const & rhs)
```

Границы Ctags · строки 171439–171443

```
171441 Записывает в *this значение *reinterpret_cast<RenderingAttachmentLocationInfo const *>( &rhs )
171442 Возвращает *this
```

<a id="sym-1976655"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171446 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentLocationInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 171446–171450

```
171448 Записывает в pNext значение pNext_
171449 Возвращает *this
```

<a id="sym-1976656"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171452 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentLocationInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 171452–171456

```
171454 Записывает в pNext значение pNext_
171455 Возвращает std::move( *this )
```

<a id="sym-1976657"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171458 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentLocationInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 171458–171462

```
171460 Записывает в colorAttachmentCount значение colorAttachmentCount_
171461 Возвращает *this
```

<a id="sym-1976658"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171464 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentLocationInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 171464–171468

```
171466 Записывает в colorAttachmentCount значение colorAttachmentCount_
171467 Возвращает std::move( *this )
```

<a id="sym-1976659"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPColorAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171470 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentLocationInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPColorAttachmentLocations(const uint32_t * pColorAttachmentLocations_)
```

Границы Ctags · строки 171470–171474

```
171472 Записывает в pColorAttachmentLocations значение pColorAttachmentLocations_
171473 Возвращает *this
```

<a id="sym-1976660"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPColorAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171476 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingAttachmentLocationInfo && VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setPColorAttachmentLocations(const uint32_t * pColorAttachmentLocations_)
```

Границы Ctags · строки 171476–171481

```
171479 Записывает в pColorAttachmentLocations значение pColorAttachmentLocations_
171480 Возвращает std::move( *this )
```

<a id="sym-1976661"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setColorAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171485 · function

```
RenderingAttachmentLocationInfo & VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::setColorAttachmentLocations(ArrayProxyNoTemporaries<const uint32_t> const & colorAttachmentLocations_)
```

AST · строки 171485–171490

```
171487 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachmentLocations_.size() )
171488 Записывает в pColorAttachmentLocations значение colorAttachmentLocations_.data()
171489 Возвращает *this
```

<a id="sym-1976662"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171494 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo const&() const
```

Границы Ctags · строки 171494–171497

```
171496 Возвращает *reinterpret_cast<const VkRenderingAttachmentLocationInfo *>( this )
```

<a id="sym-1976663"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171499 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo&()
```

Границы Ctags · строки 171499–171502

```
171501 Возвращает *reinterpret_cast<VkRenderingAttachmentLocationInfo *>( this )
```

<a id="sym-1976664"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171504 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo const*() const
```

Границы Ctags · строки 171504–171507

```
171506 Возвращает reinterpret_cast<const VkRenderingAttachmentLocationInfo *>( this )
```

<a id="sym-1976665"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171509 · function

```
VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator VkRenderingAttachmentLocationInfo*()
```

Границы Ctags · строки 171509–171512

```
171511 Возвращает reinterpret_cast<VkRenderingAttachmentLocationInfo *>( this )
```

<a id="sym-1976666"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171515 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const uint32_t * const &> VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, colorAttachmentCount, pColorAttachmentLocations . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171515–171518

```
171517 Возвращает std::tie( sType, pNext, colorAttachmentCount, pColorAttachmentLocations )
```

<a id="sym-1976667"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171522 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator <=>(RenderingAttachmentLocationInfo const &) const
```

Явное объявление · строки 171522–171522

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976668"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171524 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator ==(RenderingAttachmentLocationInfo const & rhs) const
```

AST · строки 171524–171532

```
171526 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
171527   Возвращает this->reflect() == rhs.reflect()
171528   Ветка препроцессора — # else
171529     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachmentLocations == rhs.pColorAttachmentLocations )
```

<a id="sym-1976669"></a>

## VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171534 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo::operator !=(RenderingAttachmentLocationInfo const & rhs) const
```

AST · строки 171534–171537

```
171536 Возвращает !operator==( rhs )
```

<a id="sym-1976670"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::RenderingEndInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171572 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::RenderingEndInfoKHR(const void * pNext_=nullptr)
```

Границы Ctags · строки 171572–171572

```
171572 Пустое тело функции.
```

<a id="sym-1976671"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::RenderingEndInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171574 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::RenderingEndInfoKHR(RenderingEndInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976672"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::RenderingEndInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171576 · function

```
VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::RenderingEndInfoKHR(VkRenderingEndInfoKHR const & rhs)
```

AST · строки 171576–171578

```
171576 Инициализирует — : RenderingEndInfoKHR( *reinterpret_cast<RenderingEndInfoKHR const *>( &rhs ) )
171577 Пустое тело функции.
```

<a id="sym-1976673"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171580 · prototype

```
RenderingEndInfoKHR & VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator =(RenderingEndInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976674"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171583 · function

```
RenderingEndInfoKHR & VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator =(VkRenderingEndInfoKHR const & rhs)
```

Границы Ctags · строки 171583–171587

```
171585 Записывает в *this значение *reinterpret_cast<RenderingEndInfoKHR const *>( &rhs )
171586 Возвращает *this
```

<a id="sym-1976675"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171590 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingEndInfoKHR & VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 171590–171594

```
171592 Записывает в pNext значение pNext_
171593 Возвращает *this
```

<a id="sym-1976676"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171596 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingEndInfoKHR && VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 171596–171600

```
171598 Записывает в pNext значение pNext_
171599 Возвращает std::move( *this )
```

<a id="sym-1976677"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171603 · function

```
VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR const&() const
```

Границы Ctags · строки 171603–171606

```
171605 Возвращает *reinterpret_cast<const VkRenderingEndInfoKHR *>( this )
```

<a id="sym-1976678"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171608 · function

```
VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR&()
```

Границы Ctags · строки 171608–171611

```
171610 Возвращает *reinterpret_cast<VkRenderingEndInfoKHR *>( this )
```

<a id="sym-1976679"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171613 · function

```
VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR const*() const
```

Границы Ctags · строки 171613–171616

```
171615 Возвращает reinterpret_cast<const VkRenderingEndInfoKHR *>( this )
```

<a id="sym-1976680"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171618 · function

```
VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator VkRenderingEndInfoKHR*()
```

Границы Ctags · строки 171618–171621

```
171620 Возвращает reinterpret_cast<VkRenderingEndInfoKHR *>( this )
```

<a id="sym-1976681"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171624 · function

```
std::tuple<StructureType const &,const void * const &> VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171624–171627

```
171626 Возвращает std::tie( sType, pNext )
```

<a id="sym-1976682"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171631 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator <=>(RenderingEndInfoKHR const &) const
```

Явное объявление · строки 171631–171631

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976683"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171633 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator ==(RenderingEndInfoKHR const & rhs) const
```

AST · строки 171633–171640

```
171635 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
171636   Возвращает this->reflect() == rhs.reflect()
171637   Ветка препроцессора — # else
171638     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1976684"></a>

## VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171642 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR::operator !=(RenderingEndInfoKHR const & rhs) const
```

AST · строки 171642–171645

```
171644 Возвращает !operator==( rhs )
```

<a id="sym-1976685"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::RenderingFragmentDensityMapAttachmentInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171679 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::RenderingFragmentDensityMapAttachmentInfoEXT(ImageView imageView_={},ImageLayout imageLayout_=ImageLayout::eUndefined,const void * pNext_=nullptr)
```

Границы Ctags · строки 171679–171686

```
171685 Пустое тело функции.
```

<a id="sym-1976686"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::RenderingFragmentDensityMapAttachmentInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171688 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::RenderingFragmentDensityMapAttachmentInfoEXT(RenderingFragmentDensityMapAttachmentInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976687"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::RenderingFragmentDensityMapAttachmentInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171690 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::RenderingFragmentDensityMapAttachmentInfoEXT(VkRenderingFragmentDensityMapAttachmentInfoEXT const & rhs)
```

AST · строки 171690–171693

```
171691 Инициализирует — : RenderingFragmentDensityMapAttachmentInfoEXT( *reinterpret_cast<RenderingFragmentDensityMapAttachmentInfoEXT const *>( &rhs ) )
171692 Пустое тело функции.
```

<a id="sym-1976688"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171695 · prototype

```
RenderingFragmentDensityMapAttachmentInfoEXT & VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator =(RenderingFragmentDensityMapAttachmentInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976689"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171698 · function

```
RenderingFragmentDensityMapAttachmentInfoEXT & VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator =(VkRenderingFragmentDensityMapAttachmentInfoEXT const & rhs)
```

Границы Ctags · строки 171698–171702

```
171700 Записывает в *this значение *reinterpret_cast<RenderingFragmentDensityMapAttachmentInfoEXT const *>( &rhs )
171701 Возвращает *this
```

<a id="sym-1976690"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171705 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentDensityMapAttachmentInfoEXT & VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 171705–171709

```
171707 Записывает в pNext значение pNext_
171708 Возвращает *this
```

<a id="sym-1976691"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171711 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentDensityMapAttachmentInfoEXT && VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 171711–171715

```
171713 Записывает в pNext значение pNext_
171714 Возвращает std::move( *this )
```

<a id="sym-1976692"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171717 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentDensityMapAttachmentInfoEXT & VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageView(ImageView imageView_)
```

Границы Ctags · строки 171717–171721

```
171719 Записывает в imageView значение imageView_
171720 Возвращает *this
```

<a id="sym-1976693"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171723 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentDensityMapAttachmentInfoEXT && VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageView(ImageView imageView_)
```

Границы Ctags · строки 171723–171727

```
171725 Записывает в imageView значение imageView_
171726 Возвращает std::move( *this )
```

<a id="sym-1976694"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171729 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentDensityMapAttachmentInfoEXT & VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageLayout(ImageLayout imageLayout_)
```

Границы Ctags · строки 171729–171733

```
171731 Записывает в imageLayout значение imageLayout_
171732 Возвращает *this
```

<a id="sym-1976695"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171735 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentDensityMapAttachmentInfoEXT && VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::setImageLayout(ImageLayout imageLayout_)
```

Границы Ctags · строки 171735–171739

```
171737 Записывает в imageLayout значение imageLayout_
171738 Возвращает std::move( *this )
```

<a id="sym-1976696"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171742 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT const&() const
```

Границы Ctags · строки 171742–171745

```
171744 Возвращает *reinterpret_cast<const VkRenderingFragmentDensityMapAttachmentInfoEXT *>( this )
```

<a id="sym-1976697"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171747 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT&()
```

Границы Ctags · строки 171747–171750

```
171749 Возвращает *reinterpret_cast<VkRenderingFragmentDensityMapAttachmentInfoEXT *>( this )
```

<a id="sym-1976698"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171752 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT const*() const
```

Границы Ctags · строки 171752–171755

```
171754 Возвращает reinterpret_cast<const VkRenderingFragmentDensityMapAttachmentInfoEXT *>( this )
```

<a id="sym-1976699"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171757 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator VkRenderingFragmentDensityMapAttachmentInfoEXT*()
```

Границы Ctags · строки 171757–171760

```
171759 Возвращает reinterpret_cast<VkRenderingFragmentDensityMapAttachmentInfoEXT *>( this )
```

<a id="sym-1976700"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171763 · function

```
std::tuple<StructureType const &,const void * const &,ImageView const &,ImageLayout const &> VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, imageView, imageLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171763–171766

```
171765 Возвращает std::tie( sType, pNext, imageView, imageLayout )
```

<a id="sym-1976701"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171770 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator <=>(RenderingFragmentDensityMapAttachmentInfoEXT const &) const
```

Явное объявление · строки 171770–171770

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976702"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171772 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator ==(RenderingFragmentDensityMapAttachmentInfoEXT const & rhs) const
```

AST · строки 171772–171779

```
171774 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
171775   Возвращает this->reflect() == rhs.reflect()
171776   Ветка препроцессора — # else
171777     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( imageView == rhs.imageView ) && ( imageLayout == rhs.imageLayout )
```

<a id="sym-1976703"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171781 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT::operator !=(RenderingFragmentDensityMapAttachmentInfoEXT const & rhs) const
```

AST · строки 171781–171784

```
171783 Возвращает !operator==( rhs )
```

<a id="sym-1976704"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::RenderingFragmentShadingRateAttachmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171818 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::RenderingFragmentShadingRateAttachmentInfoKHR(ImageView imageView_={},ImageLayout imageLayout_=ImageLayout::eUndefined,Extent2D shadingRateAttachmentTexelSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 171818–171827

```
171826 Пустое тело функции.
```

<a id="sym-1976705"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::RenderingFragmentShadingRateAttachmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171830 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::RenderingFragmentShadingRateAttachmentInfoKHR(RenderingFragmentShadingRateAttachmentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976706"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::RenderingFragmentShadingRateAttachmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171832 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::RenderingFragmentShadingRateAttachmentInfoKHR(VkRenderingFragmentShadingRateAttachmentInfoKHR const & rhs)
```

AST · строки 171832–171835

```
171833 Инициализирует — : RenderingFragmentShadingRateAttachmentInfoKHR( *reinterpret_cast<RenderingFragmentShadingRateAttachmentInfoKHR const *>( &rhs ) )
171834 Пустое тело функции.
```

<a id="sym-1976707"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171837 · prototype

```
RenderingFragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator =(RenderingFragmentShadingRateAttachmentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976708"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171840 · function

```
RenderingFragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator =(VkRenderingFragmentShadingRateAttachmentInfoKHR const & rhs)
```

Границы Ctags · строки 171840–171844

```
171842 Записывает в *this значение *reinterpret_cast<RenderingFragmentShadingRateAttachmentInfoKHR const *>( &rhs )
171843 Возвращает *this
```

<a id="sym-1976709"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171847 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 171847–171851

```
171849 Записывает в pNext значение pNext_
171850 Возвращает *this
```

<a id="sym-1976710"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171853 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR && VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 171853–171857

```
171855 Записывает в pNext значение pNext_
171856 Возвращает std::move( *this )
```

<a id="sym-1976711"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171859 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageView(ImageView imageView_)
```

Границы Ctags · строки 171859–171863

```
171861 Записывает в imageView значение imageView_
171862 Возвращает *this
```

<a id="sym-1976712"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171865 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR && VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageView(ImageView imageView_)
```

Границы Ctags · строки 171865–171869

```
171867 Записывает в imageView значение imageView_
171868 Возвращает std::move( *this )
```

<a id="sym-1976713"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171871 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageLayout(ImageLayout imageLayout_)
```

Границы Ctags · строки 171871–171875

```
171873 Записывает в imageLayout значение imageLayout_
171874 Возвращает *this
```

<a id="sym-1976714"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171877 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR && VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setImageLayout(ImageLayout imageLayout_)
```

Границы Ctags · строки 171877–171881

```
171879 Записывает в imageLayout значение imageLayout_
171880 Возвращает std::move( *this )
```

<a id="sym-1976715"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171884 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize(Extent2D const & shadingRateAttachmentTexelSize_)
```

AST · строки 171884–171889

```
171887 Записывает в shadingRateAttachmentTexelSize значение shadingRateAttachmentTexelSize_
171888 Возвращает *this
```

<a id="sym-1976716"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171892 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingFragmentShadingRateAttachmentInfoKHR && VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize(Extent2D const & shadingRateAttachmentTexelSize_)
```

AST · строки 171892–171897

```
171895 Записывает в shadingRateAttachmentTexelSize значение shadingRateAttachmentTexelSize_
171896 Возвращает std::move( *this )
```

<a id="sym-1976717"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171900 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR const&() const
```

Границы Ctags · строки 171900–171903

```
171902 Возвращает *reinterpret_cast<const VkRenderingFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1976718"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171905 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR&()
```

Границы Ctags · строки 171905–171908

```
171907 Возвращает *reinterpret_cast<VkRenderingFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1976719"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171910 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR const*() const
```

Границы Ctags · строки 171910–171913

```
171912 Возвращает reinterpret_cast<const VkRenderingFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1976720"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171915 · function

```
VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator VkRenderingFragmentShadingRateAttachmentInfoKHR*()
```

Границы Ctags · строки 171915–171918

```
171917 Возвращает reinterpret_cast<VkRenderingFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1976721"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171921 · function

```
std::tuple<StructureType const &,const void * const &,ImageView const &,ImageLayout const &,Extent2D const &> VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, imageView, imageLayout, shadingRateAttachmentTexelSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171921–171924

```
171923 Возвращает std::tie( sType, pNext, imageView, imageLayout, shadingRateAttachmentTexelSize )
```

<a id="sym-1976722"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171928 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator <=>(RenderingFragmentShadingRateAttachmentInfoKHR const &) const
```

Явное объявление · строки 171928–171928

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976723"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171930 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator ==(RenderingFragmentShadingRateAttachmentInfoKHR const & rhs) const
```

AST · строки 171930–171938

```
171932 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
171933   Возвращает this->reflect() == rhs.reflect()
171934   Ветка препроцессора — # else
171935     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( imageView == rhs.imageView ) && ( imageLayout == rhs.imageLayout ) && ( shadingRateAttachmentTexelSize == rhs.shadingRateAttachmentTexelSize )
```

<a id="sym-1976724"></a>

## VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171940 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR::operator !=(RenderingFragmentShadingRateAttachmentInfoKHR const & rhs) const
```

AST · строки 171940–171943

```
171942 Возвращает !operator==( rhs )
```

<a id="sym-1976725"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171977 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo(RenderingFlags flags_={},Rect2D renderArea_={},uint32_t layerCount_={},uint32_t viewMask_={},uint32_t colorAttachmentCount_={},const RenderingAttachmentInfo * pColorAttachments_={},const RenderingAttachmentInfo * pDepthAttachment_={},const RenderingAttachmentInfo * pStencilAttachment_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 171977–171996

```
171995 Пустое тело функции.
```

<a id="sym-1976726"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 171998 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo(RenderingInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976727"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172000 · function

```
VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo(VkRenderingInfo const & rhs)
```

AST · строки 172000–172000

```
172000 Инициализирует — : RenderingInfo( *reinterpret_cast<RenderingInfo const *>( &rhs ) )
172000 Пустое тело функции.
```

<a id="sym-1976728"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172003 · function

```
VULKAN_HPP_NAMESPACE::RenderingInfo::RenderingInfo(RenderingFlags flags_,Rect2D renderArea_,uint32_t layerCount_,uint32_t viewMask_,ArrayProxyNoTemporaries<const RenderingAttachmentInfo> const & colorAttachments_,const RenderingAttachmentInfo * pDepthAttachment_={},const RenderingAttachmentInfo * pStencilAttachment_={},const void * pNext_=nullptr)
```

AST · строки 172003–172021

```
172011 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , renderArea( renderArea_ ) , layerCount( layerCount_ ) , viewMask( viewMask_ ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachments_.size() ) ) , pColorAttachments( colorAttachments_.data() ) , pDepthAttachment( pDepthAttachment_ ) , pStencilAttachment( pStencilAttachment_ )
172020 Пустое тело функции.
```

<a id="sym-1976729"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172024 · prototype

```
RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::operator =(RenderingInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976730"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172027 · function

```
RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::operator =(VkRenderingInfo const & rhs)
```

Границы Ctags · строки 172027–172031

```
172029 Записывает в *this значение *reinterpret_cast<RenderingInfo const *>( &rhs )
172030 Возвращает *this
```

<a id="sym-1976731"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172034 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 172034–172038

```
172036 Записывает в pNext значение pNext_
172037 Возвращает *this
```

<a id="sym-1976732"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172040 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 172040–172044

```
172042 Записывает в pNext значение pNext_
172043 Возвращает std::move( *this )
```

<a id="sym-1976733"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172046 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setFlags(RenderingFlags flags_)
```

Границы Ctags · строки 172046–172050

```
172048 Записывает в flags значение flags_
172049 Возвращает *this
```

<a id="sym-1976734"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172052 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setFlags(RenderingFlags flags_)
```

Границы Ctags · строки 172052–172056

```
172054 Записывает в flags значение flags_
172055 Возвращает std::move( *this )
```

<a id="sym-1976735"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setRenderArea

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172058 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setRenderArea(Rect2D const & renderArea_)
```

Границы Ctags · строки 172058–172062

```
172060 Записывает в renderArea значение renderArea_
172061 Возвращает *this
```

<a id="sym-1976736"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setRenderArea

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172064 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setRenderArea(Rect2D const & renderArea_)
```

Границы Ctags · строки 172064–172068

```
172066 Записывает в renderArea значение renderArea_
172067 Возвращает std::move( *this )
```

<a id="sym-1976737"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172070 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 172070–172074

```
172072 Записывает в layerCount значение layerCount_
172073 Возвращает *this
```

<a id="sym-1976738"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172076 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 172076–172080

```
172078 Записывает в layerCount значение layerCount_
172079 Возвращает std::move( *this )
```

<a id="sym-1976739"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setViewMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172082 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setViewMask(uint32_t viewMask_)
```

Границы Ctags · строки 172082–172086

```
172084 Записывает в viewMask значение viewMask_
172085 Возвращает *this
```

<a id="sym-1976740"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setViewMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172088 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setViewMask(uint32_t viewMask_)
```

Границы Ctags · строки 172088–172092

```
172090 Записывает в viewMask значение viewMask_
172091 Возвращает std::move( *this )
```

<a id="sym-1976741"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172094 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 172094–172098

```
172096 Записывает в colorAttachmentCount значение colorAttachmentCount_
172097 Возвращает *this
```

<a id="sym-1976742"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172100 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 172100–172104

```
172102 Записывает в colorAttachmentCount значение colorAttachmentCount_
172103 Возвращает std::move( *this )
```

<a id="sym-1976743"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172106 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setPColorAttachments(const RenderingAttachmentInfo * pColorAttachments_)
```

Границы Ctags · строки 172106–172110

```
172108 Записывает в pColorAttachments значение pColorAttachments_
172109 Возвращает *this
```

<a id="sym-1976744"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172112 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setPColorAttachments(const RenderingAttachmentInfo * pColorAttachments_)
```

Границы Ctags · строки 172112–172116

```
172114 Записывает в pColorAttachments значение pColorAttachments_
172115 Возвращает std::move( *this )
```

<a id="sym-1976745"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172119 · function

```
RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setColorAttachments(ArrayProxyNoTemporaries<const RenderingAttachmentInfo> const & colorAttachments_)
```

Границы Ctags · строки 172119–172124

```
172121 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachments_.size() )
172122 Записывает в pColorAttachments значение colorAttachments_.data()
172123 Возвращает *this
```

<a id="sym-1976746"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPDepthAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172127 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setPDepthAttachment(const RenderingAttachmentInfo * pDepthAttachment_)
```

Границы Ctags · строки 172127–172131

```
172129 Записывает в pDepthAttachment значение pDepthAttachment_
172130 Возвращает *this
```

<a id="sym-1976747"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPDepthAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172133 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setPDepthAttachment(const RenderingAttachmentInfo * pDepthAttachment_)
```

Границы Ctags · строки 172133–172137

```
172135 Записывает в pDepthAttachment значение pDepthAttachment_
172136 Возвращает std::move( *this )
```

<a id="sym-1976748"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPStencilAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172139 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo & VULKAN_HPP_NAMESPACE::RenderingInfo::setPStencilAttachment(const RenderingAttachmentInfo * pStencilAttachment_)
```

Границы Ctags · строки 172139–172143

```
172141 Записывает в pStencilAttachment значение pStencilAttachment_
172142 Возвращает *this
```

<a id="sym-1976749"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::setPStencilAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172145 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInfo && VULKAN_HPP_NAMESPACE::RenderingInfo::setPStencilAttachment(const RenderingAttachmentInfo * pStencilAttachment_)
```

Границы Ctags · строки 172145–172149

```
172147 Записывает в pStencilAttachment значение pStencilAttachment_
172148 Возвращает std::move( *this )
```

<a id="sym-1976750"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172152 · function

```
VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo const&() const
```

Границы Ctags · строки 172152–172155

```
172154 Возвращает *reinterpret_cast<const VkRenderingInfo *>( this )
```

<a id="sym-1976751"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172157 · function

```
VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo&()
```

Границы Ctags · строки 172157–172160

```
172159 Возвращает *reinterpret_cast<VkRenderingInfo *>( this )
```

<a id="sym-1976752"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172162 · function

```
VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo const*() const
```

Границы Ctags · строки 172162–172165

```
172164 Возвращает reinterpret_cast<const VkRenderingInfo *>( this )
```

<a id="sym-1976753"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172167 · function

```
VULKAN_HPP_NAMESPACE::RenderingInfo::operator VkRenderingInfo*()
```

Границы Ctags · строки 172167–172170

```
172169 Возвращает reinterpret_cast<VkRenderingInfo *>( this )
```

<a id="sym-1976754"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172183 · function

```
VULKAN_HPP_NAMESPACE::RenderingInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, renderArea, layerCount, viewMask, colorAttachmentCount, pColorAttachments, pDepthAttachment, pStencilAttachment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172183–172186

```
172185 Возвращает std::tie( sType, pNext, flags, renderArea, layerCount, viewMask, colorAttachmentCount, pColorAttachments, pDepthAttachment, pStencilAttachment )
```

<a id="sym-1976755"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172190 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingInfo::operator <=>(RenderingInfo const &) const
```

Явное объявление · строки 172190–172190

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976756"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172192 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingInfo::operator ==(RenderingInfo const & rhs) const
```

AST · строки 172192–172201

```
172194 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
172195   Возвращает this->reflect() == rhs.reflect()
172196   Ветка препроцессора — # else
172197     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( renderArea == rhs.renderArea ) && ( layerCount == rhs.layerCount ) && ( viewMask == rhs.viewMask ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachments == rhs.pColorAttachments ) && ( pDepthAttachment == rhs.pDepthAttachment ) && ( pStencilAttachment == rhs.pStencilAttachment )
```

<a id="sym-1976757"></a>

## VULKAN_HPP_NAMESPACE::RenderingInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172203 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingInfo::operator !=(RenderingInfo const & rhs) const
```

AST · строки 172203–172206

```
172205 Возвращает !operator==( rhs )
```

<a id="sym-1976758"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172248 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo(uint32_t colorAttachmentCount_={},const uint32_t * pColorAttachmentInputIndices_={},const uint32_t * pDepthInputAttachmentIndex_={},const uint32_t * pStencilInputAttachmentIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 172248–172259

```
172258 Пустое тело функции.
```

<a id="sym-1976759"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172261 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo(RenderingInputAttachmentIndexInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976760"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172263 · function

```
VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo(VkRenderingInputAttachmentIndexInfo const & rhs)
```

AST · строки 172263–172266

```
172264 Инициализирует — : RenderingInputAttachmentIndexInfo( *reinterpret_cast<RenderingInputAttachmentIndexInfo const *>( &rhs ) )
172265 Пустое тело функции.
```

<a id="sym-1976761"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172269 · function

```
VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::RenderingInputAttachmentIndexInfo(ArrayProxyNoTemporaries<const uint32_t> const & colorAttachmentInputIndices_,const uint32_t * pDepthInputAttachmentIndex_={},const uint32_t * pStencilInputAttachmentIndex_={},const void * pNext_=nullptr)
```

AST · строки 172269–172279

```
172273 Инициализирует — : pNext( pNext_ ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachmentInputIndices_.size() ) ) , pColorAttachmentInputIndices( colorAttachmentInputIndices_.data() ) , pDepthInputAttachmentIndex( pDepthInputAttachmentIndex_ ) , pStencilInputAttachmentIndex( pStencilInputAttachmentIndex_ )
172278 Пустое тело функции.
```

<a id="sym-1976762"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172282 · prototype

```
RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator =(RenderingInputAttachmentIndexInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976763"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172285 · function

```
RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator =(VkRenderingInputAttachmentIndexInfo const & rhs)
```

Границы Ctags · строки 172285–172289

```
172287 Записывает в *this значение *reinterpret_cast<RenderingInputAttachmentIndexInfo const *>( &rhs )
172288 Возвращает *this
```

<a id="sym-1976764"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172292 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 172292–172296

```
172294 Записывает в pNext значение pNext_
172295 Возвращает *this
```

<a id="sym-1976765"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172298 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo && VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 172298–172302

```
172300 Записывает в pNext значение pNext_
172301 Возвращает std::move( *this )
```

<a id="sym-1976766"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172304 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 172304–172308

```
172306 Записывает в colorAttachmentCount значение colorAttachmentCount_
172307 Возвращает *this
```

<a id="sym-1976767"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172310 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo && VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 172310–172314

```
172312 Записывает в colorAttachmentCount значение colorAttachmentCount_
172313 Возвращает std::move( *this )
```

<a id="sym-1976768"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPColorAttachmentInputIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172316 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPColorAttachmentInputIndices(const uint32_t * pColorAttachmentInputIndices_)
```

Границы Ctags · строки 172316–172321

```
172319 Записывает в pColorAttachmentInputIndices значение pColorAttachmentInputIndices_
172320 Возвращает *this
```

<a id="sym-1976769"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPColorAttachmentInputIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172323 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo && VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPColorAttachmentInputIndices(const uint32_t * pColorAttachmentInputIndices_)
```

Границы Ctags · строки 172323–172328

```
172326 Записывает в pColorAttachmentInputIndices значение pColorAttachmentInputIndices_
172327 Возвращает std::move( *this )
```

<a id="sym-1976770"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setColorAttachmentInputIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172332 · function

```
RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setColorAttachmentInputIndices(ArrayProxyNoTemporaries<const uint32_t> const & colorAttachmentInputIndices_)
```

AST · строки 172332–172337

```
172334 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachmentInputIndices_.size() )
172335 Записывает в pColorAttachmentInputIndices значение colorAttachmentInputIndices_.data()
172336 Возвращает *this
```

<a id="sym-1976771"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPDepthInputAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172340 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPDepthInputAttachmentIndex(const uint32_t * pDepthInputAttachmentIndex_)
```

Границы Ctags · строки 172340–172345

```
172343 Записывает в pDepthInputAttachmentIndex значение pDepthInputAttachmentIndex_
172344 Возвращает *this
```

<a id="sym-1976772"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPDepthInputAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172347 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo && VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPDepthInputAttachmentIndex(const uint32_t * pDepthInputAttachmentIndex_)
```

Границы Ctags · строки 172347–172352

```
172350 Записывает в pDepthInputAttachmentIndex значение pDepthInputAttachmentIndex_
172351 Возвращает std::move( *this )
```

<a id="sym-1976773"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPStencilInputAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172354 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo & VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPStencilInputAttachmentIndex(const uint32_t * pStencilInputAttachmentIndex_)
```

Границы Ctags · строки 172354–172359

```
172357 Записывает в pStencilInputAttachmentIndex значение pStencilInputAttachmentIndex_
172358 Возвращает *this
```

<a id="sym-1976774"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPStencilInputAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172361 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderingInputAttachmentIndexInfo && VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::setPStencilInputAttachmentIndex(const uint32_t * pStencilInputAttachmentIndex_)
```

Границы Ctags · строки 172361–172366

```
172364 Записывает в pStencilInputAttachmentIndex значение pStencilInputAttachmentIndex_
172365 Возвращает std::move( *this )
```

<a id="sym-1976775"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172369 · function

```
VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo const&() const
```

Границы Ctags · строки 172369–172372

```
172371 Возвращает *reinterpret_cast<const VkRenderingInputAttachmentIndexInfo *>( this )
```

<a id="sym-1976776"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172374 · function

```
VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo&()
```

Границы Ctags · строки 172374–172377

```
172376 Возвращает *reinterpret_cast<VkRenderingInputAttachmentIndexInfo *>( this )
```

<a id="sym-1976777"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172379 · function

```
VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo const*() const
```

Границы Ctags · строки 172379–172382

```
172381 Возвращает reinterpret_cast<const VkRenderingInputAttachmentIndexInfo *>( this )
```

<a id="sym-1976778"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172384 · function

```
VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator VkRenderingInputAttachmentIndexInfo*()
```

Границы Ctags · строки 172384–172387

```
172386 Возвращает reinterpret_cast<VkRenderingInputAttachmentIndexInfo *>( this )
```

<a id="sym-1976779"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172391 · function

```
VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, colorAttachmentCount, pColorAttachmentInputIndices, pDepthInputAttachmentIndex, pStencilInputAttachmentIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172391–172394

```
172393 Возвращает std::tie( sType, pNext, colorAttachmentCount, pColorAttachmentInputIndices, pDepthInputAttachmentIndex, pStencilInputAttachmentIndex )
```

<a id="sym-1976780"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172398 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator <=>(RenderingInputAttachmentIndexInfo const &) const
```

Явное объявление · строки 172398–172398

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976781"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172400 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator ==(RenderingInputAttachmentIndexInfo const & rhs) const
```

AST · строки 172400–172409

```
172402 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
172403   Возвращает this->reflect() == rhs.reflect()
172404   Ветка препроцессора — # else
172405     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachmentInputIndices == rhs.pColorAttachmentInputIndices ) && ( pDepthInputAttachmentIndex == rhs.pDepthInputAttachmentIndex ) && ( pStencilInputAttachmentIndex == rhs.pStencilInputAttachmentIndex )
```

<a id="sym-1976782"></a>

## VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172411 · function

```
bool VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo::operator !=(RenderingInputAttachmentIndexInfo const & rhs) const
```

AST · строки 172411–172414

```
172413 Возвращает !operator==( rhs )
```

<a id="sym-1976783"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172451 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2(Image srcImage_={},ImageLayout srcImageLayout_=ImageLayout::eUndefined,Image dstImage_={},ImageLayout dstImageLayout_=ImageLayout::eUndefined,uint32_t regionCount_={},const ImageResolve2 * pRegions_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 172451–172466

```
172465 Пустое тело функции.
```

<a id="sym-1976784"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172468 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2(ResolveImageInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976785"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172470 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2(VkResolveImageInfo2 const & rhs)
```

AST · строки 172470–172470

```
172470 Инициализирует — : ResolveImageInfo2( *reinterpret_cast<ResolveImageInfo2 const *>( &rhs ) )
172470 Пустое тело функции.
```

<a id="sym-1976786"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172473 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageInfo2::ResolveImageInfo2(Image srcImage_,ImageLayout srcImageLayout_,Image dstImage_,ImageLayout dstImageLayout_,ArrayProxyNoTemporaries<const ImageResolve2> const & regions_,const void * pNext_=nullptr)
```

AST · строки 172473–172487

```
172479 Инициализирует — : pNext( pNext_ ) , srcImage( srcImage_ ) , srcImageLayout( srcImageLayout_ ) , dstImage( dstImage_ ) , dstImageLayout( dstImageLayout_ ) , regionCount( static_cast<uint32_t>( regions_.size() ) ) , pRegions( regions_.data() )
172486 Пустое тело функции.
```

<a id="sym-1976787"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172490 · prototype

```
ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator =(ResolveImageInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976788"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172493 · function

```
ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator =(VkResolveImageInfo2 const & rhs)
```

Границы Ctags · строки 172493–172497

```
172495 Записывает в *this значение *reinterpret_cast<ResolveImageInfo2 const *>( &rhs )
172496 Возвращает *this
```

<a id="sym-1976789"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172500 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 172500–172504

```
172502 Записывает в pNext значение pNext_
172503 Возвращает *this
```

<a id="sym-1976790"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172506 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 && VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 172506–172510

```
172508 Записывает в pNext значение pNext_
172509 Возвращает std::move( *this )
```

<a id="sym-1976791"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172512 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImage(Image srcImage_)
```

Границы Ctags · строки 172512–172516

```
172514 Записывает в srcImage значение srcImage_
172515 Возвращает *this
```

<a id="sym-1976792"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172518 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 && VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImage(Image srcImage_)
```

Границы Ctags · строки 172518–172522

```
172520 Записывает в srcImage значение srcImage_
172521 Возвращает std::move( *this )
```

<a id="sym-1976793"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172524 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImageLayout(ImageLayout srcImageLayout_)
```

Границы Ctags · строки 172524–172528

```
172526 Записывает в srcImageLayout значение srcImageLayout_
172527 Возвращает *this
```

<a id="sym-1976794"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172530 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 && VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setSrcImageLayout(ImageLayout srcImageLayout_)
```

Границы Ctags · строки 172530–172534

```
172532 Записывает в srcImageLayout значение srcImageLayout_
172533 Возвращает std::move( *this )
```

<a id="sym-1976795"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172536 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImage(Image dstImage_)
```

Границы Ctags · строки 172536–172540

```
172538 Записывает в dstImage значение dstImage_
172539 Возвращает *this
```

<a id="sym-1976796"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172542 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 && VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImage(Image dstImage_)
```

Границы Ctags · строки 172542–172546

```
172544 Записывает в dstImage значение dstImage_
172545 Возвращает std::move( *this )
```

<a id="sym-1976797"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172548 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImageLayout(ImageLayout dstImageLayout_)
```

Границы Ctags · строки 172548–172552

```
172550 Записывает в dstImageLayout значение dstImageLayout_
172551 Возвращает *this
```

<a id="sym-1976798"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172554 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 && VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setDstImageLayout(ImageLayout dstImageLayout_)
```

Границы Ctags · строки 172554–172558

```
172556 Записывает в dstImageLayout значение dstImageLayout_
172557 Возвращает std::move( *this )
```

<a id="sym-1976799"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172560 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 172560–172564

```
172562 Записывает в regionCount значение regionCount_
172563 Возвращает *this
```

<a id="sym-1976800"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172566 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 && VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 172566–172570

```
172568 Записывает в regionCount значение regionCount_
172569 Возвращает std::move( *this )
```

<a id="sym-1976801"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172572 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPRegions(const ImageResolve2 * pRegions_)
```

Границы Ctags · строки 172572–172576

```
172574 Записывает в pRegions значение pRegions_
172575 Возвращает *this
```

<a id="sym-1976802"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172578 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageInfo2 && VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setPRegions(const ImageResolve2 * pRegions_)
```

Границы Ctags · строки 172578–172582

```
172580 Записывает в pRegions значение pRegions_
172581 Возвращает std::move( *this )
```

<a id="sym-1976803"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172585 · function

```
ResolveImageInfo2 & VULKAN_HPP_NAMESPACE::ResolveImageInfo2::setRegions(ArrayProxyNoTemporaries<const ImageResolve2> const & regions_)
```

Границы Ctags · строки 172585–172590

```
172587 Записывает в regionCount значение static_cast<uint32_t>( regions_.size() )
172588 Записывает в pRegions значение regions_.data()
172589 Возвращает *this
```

<a id="sym-1976804"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172594 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2 const&() const
```

Границы Ctags · строки 172594–172597

```
172596 Возвращает *reinterpret_cast<const VkResolveImageInfo2 *>( this )
```

<a id="sym-1976805"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172599 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2&()
```

Границы Ctags · строки 172599–172602

```
172601 Возвращает *reinterpret_cast<VkResolveImageInfo2 *>( this )
```

<a id="sym-1976806"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172604 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2 const*() const
```

Границы Ctags · строки 172604–172607

```
172606 Возвращает reinterpret_cast<const VkResolveImageInfo2 *>( this )
```

<a id="sym-1976807"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172609 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator VkResolveImageInfo2*()
```

Границы Ctags · строки 172609–172612

```
172611 Возвращает reinterpret_cast<VkResolveImageInfo2 *>( this )
```

<a id="sym-1976808"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172623 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageInfo2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcImage, srcImageLayout, dstImage, dstImageLayout, regionCount, pRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172623–172626

```
172625 Возвращает std::tie( sType, pNext, srcImage, srcImageLayout, dstImage, dstImageLayout, regionCount, pRegions )
```

<a id="sym-1976809"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172630 · prototype

```
auto VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator <=>(ResolveImageInfo2 const &) const
```

Явное объявление · строки 172630–172630

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976810"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172632 · function

```
bool VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator ==(ResolveImageInfo2 const & rhs) const
```

AST · строки 172632–172640

```
172634 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
172635   Возвращает this->reflect() == rhs.reflect()
172636   Ветка препроцессора — # else
172637     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcImage == rhs.srcImage ) && ( srcImageLayout == rhs.srcImageLayout ) && ( dstImage == rhs.dstImage ) && ( dstImageLayout == rhs.dstImageLayout ) && ( regionCount == rhs.regionCount ) && ( pRegions == rhs.pRegions )
```

<a id="sym-1976811"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172642 · function

```
bool VULKAN_HPP_NAMESPACE::ResolveImageInfo2::operator !=(ResolveImageInfo2 const & rhs) const
```

AST · строки 172642–172645

```
172644 Возвращает !operator==( rhs )
```

<a id="sym-1976812"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::ResolveImageModeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172684 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::ResolveImageModeInfoKHR(ResolveImageFlagsKHR flags_={},ResolveModeFlagBits resolveMode_=ResolveModeFlagBits::eNone,ResolveModeFlagBits stencilResolveMode_=ResolveModeFlagBits::eNone,const void * pNext_=nullptr)
```

Границы Ctags · строки 172684–172693

```
172692 Пустое тело функции.
```

<a id="sym-1976813"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::ResolveImageModeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172695 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::ResolveImageModeInfoKHR(ResolveImageModeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976814"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::ResolveImageModeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172697 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::ResolveImageModeInfoKHR(VkResolveImageModeInfoKHR const & rhs)
```

AST · строки 172697–172700

```
172698 Инициализирует — : ResolveImageModeInfoKHR( *reinterpret_cast<ResolveImageModeInfoKHR const *>( &rhs ) )
172699 Пустое тело функции.
```

<a id="sym-1976815"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172702 · prototype

```
ResolveImageModeInfoKHR & VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator =(ResolveImageModeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976816"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172705 · function

```
ResolveImageModeInfoKHR & VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator =(VkResolveImageModeInfoKHR const & rhs)
```

Границы Ctags · строки 172705–172709

```
172707 Записывает в *this значение *reinterpret_cast<ResolveImageModeInfoKHR const *>( &rhs )
172708 Возвращает *this
```

<a id="sym-1976817"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172712 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR & VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 172712–172716

```
172714 Записывает в pNext значение pNext_
172715 Возвращает *this
```

<a id="sym-1976818"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172718 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR && VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 172718–172722

```
172720 Записывает в pNext значение pNext_
172721 Возвращает std::move( *this )
```

<a id="sym-1976819"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172724 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR & VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setFlags(ResolveImageFlagsKHR flags_)
```

Границы Ctags · строки 172724–172728

```
172726 Записывает в flags значение flags_
172727 Возвращает *this
```

<a id="sym-1976820"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172730 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR && VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setFlags(ResolveImageFlagsKHR flags_)
```

Границы Ctags · строки 172730–172734

```
172732 Записывает в flags значение flags_
172733 Возвращает std::move( *this )
```

<a id="sym-1976821"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172736 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR & VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setResolveMode(ResolveModeFlagBits resolveMode_)
```

Границы Ctags · строки 172736–172740

```
172738 Записывает в resolveMode значение resolveMode_
172739 Возвращает *this
```

<a id="sym-1976822"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172742 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR && VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setResolveMode(ResolveModeFlagBits resolveMode_)
```

Границы Ctags · строки 172742–172746

```
172744 Записывает в resolveMode значение resolveMode_
172745 Возвращает std::move( *this )
```

<a id="sym-1976823"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setStencilResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172748 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR & VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setStencilResolveMode(ResolveModeFlagBits stencilResolveMode_)
```

Границы Ctags · строки 172748–172752

```
172750 Записывает в stencilResolveMode значение stencilResolveMode_
172751 Возвращает *this
```

<a id="sym-1976824"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setStencilResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172754 · function

```
VULKAN_HPP_CONSTEXPR_14 ResolveImageModeInfoKHR && VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::setStencilResolveMode(ResolveModeFlagBits stencilResolveMode_)
```

Границы Ctags · строки 172754–172758

```
172756 Записывает в stencilResolveMode значение stencilResolveMode_
172757 Возвращает std::move( *this )
```

<a id="sym-1976825"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172761 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR const&() const
```

Границы Ctags · строки 172761–172764

```
172763 Возвращает *reinterpret_cast<const VkResolveImageModeInfoKHR *>( this )
```

<a id="sym-1976826"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172766 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR&()
```

Границы Ctags · строки 172766–172769

```
172768 Возвращает *reinterpret_cast<VkResolveImageModeInfoKHR *>( this )
```

<a id="sym-1976827"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172771 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR const*() const
```

Границы Ctags · строки 172771–172774

```
172773 Возвращает reinterpret_cast<const VkResolveImageModeInfoKHR *>( this )
```

<a id="sym-1976828"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172776 · function

```
VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator VkResolveImageModeInfoKHR*()
```

Границы Ctags · строки 172776–172779

```
172778 Возвращает reinterpret_cast<VkResolveImageModeInfoKHR *>( this )
```

<a id="sym-1976829"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172783 · function

```
std::tuple<StructureType const &,const void * const &,ResolveImageFlagsKHR const &,ResolveModeFlagBits const &,ResolveModeFlagBits const &> VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, resolveMode, stencilResolveMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172783–172786

```
172785 Возвращает std::tie( sType, pNext, flags, resolveMode, stencilResolveMode )
```

<a id="sym-1976830"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172790 · prototype

```
auto VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator <=>(ResolveImageModeInfoKHR const &) const
```

Явное объявление · строки 172790–172790

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976831"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172792 · function

```
bool VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator ==(ResolveImageModeInfoKHR const & rhs) const
```

AST · строки 172792–172800

```
172794 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
172795   Возвращает this->reflect() == rhs.reflect()
172796   Ветка препроцессора — # else
172797     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( resolveMode == rhs.resolveMode ) && ( stencilResolveMode == rhs.stencilResolveMode )
```

<a id="sym-1976832"></a>

## VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172802 · function

```
bool VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR::operator !=(ResolveImageModeInfoKHR const & rhs) const
```

AST · строки 172802–172805

```
172804 Возвращает !operator==( rhs )
```

<a id="sym-1976833"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::TexelBufferDescriptorInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172839 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::TexelBufferDescriptorInfoEXT(Format format_=Format::eUndefined,DeviceAddressRangeEXT addressRange_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 172839–172846

```
172845 Пустое тело функции.
```

<a id="sym-1976834"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::TexelBufferDescriptorInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172848 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::TexelBufferDescriptorInfoEXT(TexelBufferDescriptorInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976835"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::TexelBufferDescriptorInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172850 · function

```
VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::TexelBufferDescriptorInfoEXT(VkTexelBufferDescriptorInfoEXT const & rhs)
```

AST · строки 172850–172853

```
172851 Инициализирует — : TexelBufferDescriptorInfoEXT( *reinterpret_cast<TexelBufferDescriptorInfoEXT const *>( &rhs ) )
172852 Пустое тело функции.
```

<a id="sym-1976836"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172855 · prototype

```
TexelBufferDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator =(TexelBufferDescriptorInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976837"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172858 · function

```
TexelBufferDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator =(VkTexelBufferDescriptorInfoEXT const & rhs)
```

Границы Ctags · строки 172858–172862

```
172860 Записывает в *this значение *reinterpret_cast<TexelBufferDescriptorInfoEXT const *>( &rhs )
172861 Возвращает *this
```

<a id="sym-1976838"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172865 · function

```
VULKAN_HPP_CONSTEXPR_14 TexelBufferDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 172865–172869

```
172867 Записывает в pNext значение pNext_
172868 Возвращает *this
```

<a id="sym-1976839"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172871 · function

```
VULKAN_HPP_CONSTEXPR_14 TexelBufferDescriptorInfoEXT && VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 172871–172875

```
172873 Записывает в pNext значение pNext_
172874 Возвращает std::move( *this )
```

<a id="sym-1976840"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172877 · function

```
VULKAN_HPP_CONSTEXPR_14 TexelBufferDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setFormat(Format format_)
```

Границы Ctags · строки 172877–172881

```
172879 Записывает в format значение format_
172880 Возвращает *this
```

<a id="sym-1976841"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172883 · function

```
VULKAN_HPP_CONSTEXPR_14 TexelBufferDescriptorInfoEXT && VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setFormat(Format format_)
```

Границы Ctags · строки 172883–172887

```
172885 Записывает в format значение format_
172886 Возвращает std::move( *this )
```

<a id="sym-1976842"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setAddressRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172889 · function

```
VULKAN_HPP_CONSTEXPR_14 TexelBufferDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setAddressRange(DeviceAddressRangeEXT const & addressRange_)
```

Границы Ctags · строки 172889–172893

```
172891 Записывает в addressRange значение addressRange_
172892 Возвращает *this
```

<a id="sym-1976843"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setAddressRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172895 · function

```
VULKAN_HPP_CONSTEXPR_14 TexelBufferDescriptorInfoEXT && VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::setAddressRange(DeviceAddressRangeEXT const & addressRange_)
```

Границы Ctags · строки 172895–172899

```
172897 Записывает в addressRange значение addressRange_
172898 Возвращает std::move( *this )
```

<a id="sym-1976844"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172902 · function

```
VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT const&() const
```

Границы Ctags · строки 172902–172905

```
172904 Возвращает *reinterpret_cast<const VkTexelBufferDescriptorInfoEXT *>( this )
```

<a id="sym-1976845"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172907 · function

```
VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT&()
```

Границы Ctags · строки 172907–172910

```
172909 Возвращает *reinterpret_cast<VkTexelBufferDescriptorInfoEXT *>( this )
```

<a id="sym-1976846"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172912 · function

```
VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT const*() const
```

Границы Ctags · строки 172912–172915

```
172914 Возвращает reinterpret_cast<const VkTexelBufferDescriptorInfoEXT *>( this )
```

<a id="sym-1976847"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172917 · function

```
VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator VkTexelBufferDescriptorInfoEXT*()
```

Границы Ctags · строки 172917–172920

```
172919 Возвращает reinterpret_cast<VkTexelBufferDescriptorInfoEXT *>( this )
```

<a id="sym-1976848"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172923 · function

```
std::tuple<StructureType const &,const void * const &,Format const &,DeviceAddressRangeEXT const &> VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format, addressRange . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172923–172926

```
172925 Возвращает std::tie( sType, pNext, format, addressRange )
```

<a id="sym-1976849"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172930 · prototype

```
auto VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator <=>(TexelBufferDescriptorInfoEXT const &) const
```

Явное объявление · строки 172930–172930

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976850"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172932 · function

```
bool VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator ==(TexelBufferDescriptorInfoEXT const & rhs) const
```

AST · строки 172932–172939

```
172934 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
172935   Возвращает this->reflect() == rhs.reflect()
172936   Ветка препроцессора — # else
172937     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format ) && ( addressRange == rhs.addressRange )
```

<a id="sym-1976851"></a>

## VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172941 · function

```
bool VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT::operator !=(TexelBufferDescriptorInfoEXT const & rhs) const
```

AST · строки 172941–172944

```
172943 Возвращает !operator==( rhs )
```

<a id="sym-1976852"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::TensorViewCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172977 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::TensorViewCreateInfoARM(TensorViewCreateFlagsARM flags_={},TensorARM tensor_={},Format format_=Format::eUndefined,const void * pNext_=nullptr)
```

Границы Ctags · строки 172977–172986

```
172985 Пустое тело функции.
```

<a id="sym-1976853"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::TensorViewCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172988 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::TensorViewCreateInfoARM(TensorViewCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976854"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::TensorViewCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172990 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::TensorViewCreateInfoARM(VkTensorViewCreateInfoARM const & rhs)
```

AST · строки 172990–172993

```
172991 Инициализирует — : TensorViewCreateInfoARM( *reinterpret_cast<TensorViewCreateInfoARM const *>( &rhs ) )
172992 Пустое тело функции.
```

<a id="sym-1976855"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172995 · prototype

```
TensorViewCreateInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator =(TensorViewCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976856"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 172998 · function

```
TensorViewCreateInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator =(VkTensorViewCreateInfoARM const & rhs)
```

Границы Ctags · строки 172998–173002

```
173000 Записывает в *this значение *reinterpret_cast<TensorViewCreateInfoARM const *>( &rhs )
173001 Возвращает *this
```

<a id="sym-1976857"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173005 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 173005–173009

```
173007 Записывает в pNext значение pNext_
173008 Возвращает *this
```

<a id="sym-1976858"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173011 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM && VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 173011–173015

```
173013 Записывает в pNext значение pNext_
173014 Возвращает std::move( *this )
```

<a id="sym-1976859"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173017 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFlags(TensorViewCreateFlagsARM flags_)
```

Границы Ctags · строки 173017–173021

```
173019 Записывает в flags значение flags_
173020 Возвращает *this
```

<a id="sym-1976860"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173023 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM && VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFlags(TensorViewCreateFlagsARM flags_)
```

Границы Ctags · строки 173023–173027

```
173025 Записывает в flags значение flags_
173026 Возвращает std::move( *this )
```

<a id="sym-1976861"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173029 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 173029–173033

```
173031 Записывает в tensor значение tensor_
173032 Возвращает *this
```

<a id="sym-1976862"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173035 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM && VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 173035–173039

```
173037 Записывает в tensor значение tensor_
173038 Возвращает std::move( *this )
```

<a id="sym-1976863"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173041 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFormat(Format format_)
```

Границы Ctags · строки 173041–173045

```
173043 Записывает в format значение format_
173044 Возвращает *this
```

<a id="sym-1976864"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173047 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCreateInfoARM && VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::setFormat(Format format_)
```

Границы Ctags · строки 173047–173051

```
173049 Записывает в format значение format_
173050 Возвращает std::move( *this )
```

<a id="sym-1976865"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173054 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM const&() const
```

Границы Ctags · строки 173054–173057

```
173056 Возвращает *reinterpret_cast<const VkTensorViewCreateInfoARM *>( this )
```

<a id="sym-1976866"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173059 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM&()
```

Границы Ctags · строки 173059–173062

```
173061 Возвращает *reinterpret_cast<VkTensorViewCreateInfoARM *>( this )
```

<a id="sym-1976867"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173064 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM const*() const
```

Границы Ctags · строки 173064–173067

```
173066 Возвращает reinterpret_cast<const VkTensorViewCreateInfoARM *>( this )
```

<a id="sym-1976868"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173069 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator VkTensorViewCreateInfoARM*()
```

Границы Ctags · строки 173069–173072

```
173071 Возвращает reinterpret_cast<VkTensorViewCreateInfoARM *>( this )
```

<a id="sym-1976869"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173076 · function

```
std::tuple<StructureType const &,const void * const &,TensorViewCreateFlagsARM const &,TensorARM const &,Format const &> VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, tensor, format . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173076–173079

```
173078 Возвращает std::tie( sType, pNext, flags, tensor, format )
```

<a id="sym-1976870"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173083 · prototype

```
auto VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator <=>(TensorViewCreateInfoARM const &) const
```

Явное объявление · строки 173083–173083

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976871"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173085 · function

```
bool VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator ==(TensorViewCreateInfoARM const & rhs) const
```

AST · строки 173085–173092

```
173087 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
173088   Возвращает this->reflect() == rhs.reflect()
173089   Ветка препроцессора — # else
173090     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( tensor == rhs.tensor ) && ( format == rhs.format )
```

<a id="sym-1976872"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173094 · function

```
bool VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM::operator !=(TensorViewCreateInfoARM const & rhs) const
```

AST · строки 173094–173097

```
173096 Возвращает !operator==( rhs )
```

<a id="sym-1976873"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173127 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT(const ImageDescriptorInfoEXT * pImage_={} )
```

Границы Ctags · строки 173127–173127

```
173127 Пустое тело функции.
```

<a id="sym-1976874"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173129 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT(const TexelBufferDescriptorInfoEXT * pTexelBuffer_)
```

Границы Ctags · строки 173129–173129

```
173129 Пустое тело функции.
```

<a id="sym-1976875"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173131 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT(const DeviceAddressRangeEXT * pAddressRange_)
```

Границы Ctags · строки 173131–173131

```
173131 Пустое тело функции.
```

<a id="sym-1976876"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173133 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::ResourceDescriptorDataEXT(const TensorViewCreateInfoARM * pTensorARM_)
```

Границы Ctags · строки 173133–173133

```
173133 Пустое тело функции.
```

<a id="sym-1976877"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173137 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPImage(const ImageDescriptorInfoEXT * pImage_)
```

Границы Ctags · строки 173137–173141

```
173139 Записывает в pImage значение pImage_
173140 Возвращает *this
```

<a id="sym-1976878"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173143 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT && VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPImage(const ImageDescriptorInfoEXT * pImage_)
```

Границы Ctags · строки 173143–173147

```
173145 Записывает в pImage значение pImage_
173146 Возвращает std::move( *this )
```

<a id="sym-1976879"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTexelBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173149 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTexelBuffer(const TexelBufferDescriptorInfoEXT * pTexelBuffer_)
```

Границы Ctags · строки 173149–173153

```
173151 Записывает в pTexelBuffer значение pTexelBuffer_
173152 Возвращает *this
```

<a id="sym-1976880"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTexelBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173155 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT && VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTexelBuffer(const TexelBufferDescriptorInfoEXT * pTexelBuffer_)
```

Границы Ctags · строки 173155–173159

```
173157 Записывает в pTexelBuffer значение pTexelBuffer_
173158 Возвращает std::move( *this )
```

<a id="sym-1976881"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPAddressRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173161 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPAddressRange(const DeviceAddressRangeEXT * pAddressRange_)
```

Границы Ctags · строки 173161–173165

```
173163 Записывает в pAddressRange значение pAddressRange_
173164 Возвращает *this
```

<a id="sym-1976882"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPAddressRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173167 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT && VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPAddressRange(const DeviceAddressRangeEXT * pAddressRange_)
```

Границы Ctags · строки 173167–173171

```
173169 Записывает в pAddressRange значение pAddressRange_
173170 Возвращает std::move( *this )
```

<a id="sym-1976883"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173173 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTensorARM(const TensorViewCreateInfoARM * pTensorARM_)
```

Границы Ctags · строки 173173–173177

```
173175 Записывает в pTensorARM значение pTensorARM_
173176 Возвращает *this
```

<a id="sym-1976884"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173179 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorDataEXT && VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::setPTensorARM(const TensorViewCreateInfoARM * pTensorARM_)
```

Границы Ctags · строки 173179–173183

```
173181 Записывает в pTensorARM значение pTensorARM_
173182 Возвращает std::move( *this )
```

<a id="sym-1976885"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::operator VkResourceDescriptorDataEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173186 · function

```
VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::operator VkResourceDescriptorDataEXT const&() const
```

Границы Ctags · строки 173186–173189

```
173188 Возвращает *reinterpret_cast<const VkResourceDescriptorDataEXT *>( this )
```

<a id="sym-1976886"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::operator VkResourceDescriptorDataEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173191 · function

```
VULKAN_HPP_NAMESPACE::ResourceDescriptorDataEXT::operator VkResourceDescriptorDataEXT&()
```

Границы Ctags · строки 173191–173194

```
173193 Возвращает *reinterpret_cast<VkResourceDescriptorDataEXT *>( this )
```

<a id="sym-1976887"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::ResourceDescriptorInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173226 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::ResourceDescriptorInfoEXT(DescriptorType type_=DescriptorType::eSampler,ResourceDescriptorDataEXT data_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 173226–173233

```
173232 Пустое тело функции.
```

<a id="sym-1976888"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::ResourceDescriptorInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173235 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::ResourceDescriptorInfoEXT(ResourceDescriptorInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976889"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::ResourceDescriptorInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173237 · function

```
VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::ResourceDescriptorInfoEXT(VkResourceDescriptorInfoEXT const & rhs)
```

AST · строки 173237–173240

```
173238 Инициализирует — : ResourceDescriptorInfoEXT( *reinterpret_cast<ResourceDescriptorInfoEXT const *>( &rhs ) )
173239 Пустое тело функции.
```

<a id="sym-1976890"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173242 · prototype

```
ResourceDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator =(ResourceDescriptorInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976891"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173245 · function

```
ResourceDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator =(VkResourceDescriptorInfoEXT const & rhs)
```

Границы Ctags · строки 173245–173249

```
173247 Записывает в *this значение *reinterpret_cast<ResourceDescriptorInfoEXT const *>( &rhs )
173248 Возвращает *this
```

<a id="sym-1976892"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173252 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173252–173256

```
173254 Записывает в pNext значение pNext_
173255 Возвращает *this
```

<a id="sym-1976893"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173258 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorInfoEXT && VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173258–173262

```
173260 Записывает в pNext значение pNext_
173261 Возвращает std::move( *this )
```

<a id="sym-1976894"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173264 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setType(DescriptorType type_)
```

Границы Ctags · строки 173264–173268

```
173266 Записывает в type значение type_
173267 Возвращает *this
```

<a id="sym-1976895"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173270 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorInfoEXT && VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setType(DescriptorType type_)
```

Границы Ctags · строки 173270–173274

```
173272 Записывает в type значение type_
173273 Возвращает std::move( *this )
```

<a id="sym-1976896"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173276 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorInfoEXT & VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setData(ResourceDescriptorDataEXT const & data_)
```

Границы Ctags · строки 173276–173280

```
173278 Записывает в data значение data_
173279 Возвращает *this
```

<a id="sym-1976897"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173282 · function

```
VULKAN_HPP_CONSTEXPR_14 ResourceDescriptorInfoEXT && VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::setData(ResourceDescriptorDataEXT const & data_)
```

Границы Ctags · строки 173282–173286

```
173284 Записывает в data значение data_
173285 Возвращает std::move( *this )
```

<a id="sym-1976898"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173289 · function

```
VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT const&() const
```

Границы Ctags · строки 173289–173292

```
173291 Возвращает *reinterpret_cast<const VkResourceDescriptorInfoEXT *>( this )
```

<a id="sym-1976899"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173294 · function

```
VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT&()
```

Границы Ctags · строки 173294–173297

```
173296 Возвращает *reinterpret_cast<VkResourceDescriptorInfoEXT *>( this )
```

<a id="sym-1976900"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173299 · function

```
VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT const*() const
```

Границы Ctags · строки 173299–173302

```
173301 Возвращает reinterpret_cast<const VkResourceDescriptorInfoEXT *>( this )
```

<a id="sym-1976901"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173304 · function

```
VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::operator VkResourceDescriptorInfoEXT*()
```

Границы Ctags · строки 173304–173307

```
173306 Возвращает reinterpret_cast<VkResourceDescriptorInfoEXT *>( this )
```

<a id="sym-1976902"></a>

## VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173310 · function

```
std::tuple<StructureType const &,const void * const &,DescriptorType const &,ResourceDescriptorDataEXT const &> VULKAN_HPP_NAMESPACE::ResourceDescriptorInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, data . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173310–173313

```
173312 Возвращает std::tie( sType, pNext, type, data )
```

<a id="sym-1976903"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::SamplerBlockMatchWindowCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173347 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::SamplerBlockMatchWindowCreateInfoQCOM(Extent2D windowExtent_={},BlockMatchWindowCompareModeQCOM windowCompareMode_=BlockMatchWindowCompareModeQCOM::eMin,const void * pNext_=nullptr)
```

Границы Ctags · строки 173347–173354

```
173353 Пустое тело функции.
```

<a id="sym-1976904"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::SamplerBlockMatchWindowCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173356 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::SamplerBlockMatchWindowCreateInfoQCOM(SamplerBlockMatchWindowCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976905"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::SamplerBlockMatchWindowCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173358 · function

```
VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::SamplerBlockMatchWindowCreateInfoQCOM(VkSamplerBlockMatchWindowCreateInfoQCOM const & rhs)
```

AST · строки 173358–173361

```
173359 Инициализирует — : SamplerBlockMatchWindowCreateInfoQCOM( *reinterpret_cast<SamplerBlockMatchWindowCreateInfoQCOM const *>( &rhs ) )
173360 Пустое тело функции.
```

<a id="sym-1976906"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173363 · prototype

```
SamplerBlockMatchWindowCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator =(SamplerBlockMatchWindowCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976907"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173366 · function

```
SamplerBlockMatchWindowCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator =(VkSamplerBlockMatchWindowCreateInfoQCOM const & rhs)
```

Границы Ctags · строки 173366–173370

```
173368 Записывает в *this значение *reinterpret_cast<SamplerBlockMatchWindowCreateInfoQCOM const *>( &rhs )
173369 Возвращает *this
```

<a id="sym-1976908"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173373 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBlockMatchWindowCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 173373–173377

```
173375 Записывает в pNext значение pNext_
173376 Возвращает *this
```

<a id="sym-1976909"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173379 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBlockMatchWindowCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 173379–173383

```
173381 Записывает в pNext значение pNext_
173382 Возвращает std::move( *this )
```

<a id="sym-1976910"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173385 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBlockMatchWindowCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowExtent(Extent2D const & windowExtent_)
```

Границы Ctags · строки 173385–173389

```
173387 Записывает в windowExtent значение windowExtent_
173388 Возвращает *this
```

<a id="sym-1976911"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173391 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBlockMatchWindowCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowExtent(Extent2D const & windowExtent_)
```

Границы Ctags · строки 173391–173395

```
173393 Записывает в windowExtent значение windowExtent_
173394 Возвращает std::move( *this )
```

<a id="sym-1976912"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowCompareMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173397 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBlockMatchWindowCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowCompareMode(BlockMatchWindowCompareModeQCOM windowCompareMode_)
```

Границы Ctags · строки 173397–173402

```
173400 Записывает в windowCompareMode значение windowCompareMode_
173401 Возвращает *this
```

<a id="sym-1976913"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowCompareMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173404 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBlockMatchWindowCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::setWindowCompareMode(BlockMatchWindowCompareModeQCOM windowCompareMode_)
```

Границы Ctags · строки 173404–173409

```
173407 Записывает в windowCompareMode значение windowCompareMode_
173408 Возвращает std::move( *this )
```

<a id="sym-1976914"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173412 · function

```
VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM const&() const
```

Границы Ctags · строки 173412–173415

```
173414 Возвращает *reinterpret_cast<const VkSamplerBlockMatchWindowCreateInfoQCOM *>( this )
```

<a id="sym-1976915"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173417 · function

```
VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM&()
```

Границы Ctags · строки 173417–173420

```
173419 Возвращает *reinterpret_cast<VkSamplerBlockMatchWindowCreateInfoQCOM *>( this )
```

<a id="sym-1976916"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173422 · function

```
VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM const*() const
```

Границы Ctags · строки 173422–173425

```
173424 Возвращает reinterpret_cast<const VkSamplerBlockMatchWindowCreateInfoQCOM *>( this )
```

<a id="sym-1976917"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173427 · function

```
VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator VkSamplerBlockMatchWindowCreateInfoQCOM*()
```

Границы Ctags · строки 173427–173430

```
173429 Возвращает reinterpret_cast<VkSamplerBlockMatchWindowCreateInfoQCOM *>( this )
```

<a id="sym-1976918"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173433 · function

```
std::tuple<StructureType const &,const void * const &,Extent2D const &,BlockMatchWindowCompareModeQCOM const &> VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, windowExtent, windowCompareMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173433–173436

```
173435 Возвращает std::tie( sType, pNext, windowExtent, windowCompareMode )
```

<a id="sym-1976919"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173440 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator <=>(SamplerBlockMatchWindowCreateInfoQCOM const &) const
```

Явное объявление · строки 173440–173440

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976920"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173442 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator ==(SamplerBlockMatchWindowCreateInfoQCOM const & rhs) const
```

AST · строки 173442–173449

```
173444 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
173445   Возвращает this->reflect() == rhs.reflect()
173446   Ветка препроцессора — # else
173447     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( windowExtent == rhs.windowExtent ) && ( windowCompareMode == rhs.windowCompareMode )
```

<a id="sym-1976921"></a>

## VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173451 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM::operator !=(SamplerBlockMatchWindowCreateInfoQCOM const & rhs) const
```

AST · строки 173451–173454

```
173453 Возвращает !operator==( rhs )
```

<a id="sym-1976922"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::SamplerBorderColorComponentMappingCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173489 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::SamplerBorderColorComponentMappingCreateInfoEXT(ComponentMapping components_={},Bool32 srgb_={},const void * pNext_=nullptr)
```

AST · строки 173489–173494

```
173490 Инициализирует — : pNext{ pNext_ } , components{ components_ } , srgb{ srgb_ }
173493 Пустое тело функции.
```

<a id="sym-1976923"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::SamplerBorderColorComponentMappingCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173497 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::SamplerBorderColorComponentMappingCreateInfoEXT(SamplerBorderColorComponentMappingCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976924"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::SamplerBorderColorComponentMappingCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173499 · function

```
VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::SamplerBorderColorComponentMappingCreateInfoEXT(VkSamplerBorderColorComponentMappingCreateInfoEXT const & rhs)
```

AST · строки 173499–173502

```
173500 Инициализирует — : SamplerBorderColorComponentMappingCreateInfoEXT( *reinterpret_cast<SamplerBorderColorComponentMappingCreateInfoEXT const *>( &rhs ) )
173501 Пустое тело функции.
```

<a id="sym-1976925"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173504 · prototype

```
SamplerBorderColorComponentMappingCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator =(SamplerBorderColorComponentMappingCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976926"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173507 · function

```
SamplerBorderColorComponentMappingCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator =(VkSamplerBorderColorComponentMappingCreateInfoEXT const & rhs)
```

Границы Ctags · строки 173507–173511

```
173509 Записывает в *this значение *reinterpret_cast<SamplerBorderColorComponentMappingCreateInfoEXT const *>( &rhs )
173510 Возвращает *this
```

<a id="sym-1976927"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173514 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBorderColorComponentMappingCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173514–173518

```
173516 Записывает в pNext значение pNext_
173517 Возвращает *this
```

<a id="sym-1976928"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173520 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBorderColorComponentMappingCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173520–173524

```
173522 Записывает в pNext значение pNext_
173523 Возвращает std::move( *this )
```

<a id="sym-1976929"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setComponents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173526 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBorderColorComponentMappingCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setComponents(ComponentMapping const & components_)
```

Границы Ctags · строки 173526–173530

```
173528 Записывает в components значение components_
173529 Возвращает *this
```

<a id="sym-1976930"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setComponents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173532 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBorderColorComponentMappingCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setComponents(ComponentMapping const & components_)
```

Границы Ctags · строки 173532–173536

```
173534 Записывает в components значение components_
173535 Возвращает std::move( *this )
```

<a id="sym-1976931"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setSrgb

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173538 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBorderColorComponentMappingCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setSrgb(Bool32 srgb_)
```

Границы Ctags · строки 173538–173542

```
173540 Записывает в srgb значение srgb_
173541 Возвращает *this
```

<a id="sym-1976932"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setSrgb

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173544 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerBorderColorComponentMappingCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::setSrgb(Bool32 srgb_)
```

Границы Ctags · строки 173544–173548

```
173546 Записывает в srgb значение srgb_
173547 Возвращает std::move( *this )
```

<a id="sym-1976933"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173551 · function

```
VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT const&() const
```

Границы Ctags · строки 173551–173554

```
173553 Возвращает *reinterpret_cast<const VkSamplerBorderColorComponentMappingCreateInfoEXT *>( this )
```

<a id="sym-1976934"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173556 · function

```
VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT&()
```

Границы Ctags · строки 173556–173559

```
173558 Возвращает *reinterpret_cast<VkSamplerBorderColorComponentMappingCreateInfoEXT *>( this )
```

<a id="sym-1976935"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173561 · function

```
VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT const*() const
```

Границы Ctags · строки 173561–173564

```
173563 Возвращает reinterpret_cast<const VkSamplerBorderColorComponentMappingCreateInfoEXT *>( this )
```

<a id="sym-1976936"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173566 · function

```
VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator VkSamplerBorderColorComponentMappingCreateInfoEXT*()
```

Границы Ctags · строки 173566–173569

```
173568 Возвращает reinterpret_cast<VkSamplerBorderColorComponentMappingCreateInfoEXT *>( this )
```

<a id="sym-1976937"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173572 · function

```
std::tuple<StructureType const &,const void * const &,ComponentMapping const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, components, srgb . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173572–173575

```
173574 Возвращает std::tie( sType, pNext, components, srgb )
```

<a id="sym-1976938"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173579 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator <=>(SamplerBorderColorComponentMappingCreateInfoEXT const &) const
```

Явное объявление · строки 173579–173579

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976939"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173581 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator ==(SamplerBorderColorComponentMappingCreateInfoEXT const & rhs) const
```

AST · строки 173581–173588

```
173583 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
173584   Возвращает this->reflect() == rhs.reflect()
173585   Ветка препроцессора — # else
173586     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( components == rhs.components ) && ( srgb == rhs.srgb )
```

<a id="sym-1976940"></a>

## VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173590 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT::operator !=(SamplerBorderColorComponentMappingCreateInfoEXT const & rhs) const
```

AST · строки 173590–173593

```
173592 Возвращает !operator==( rhs )
```

<a id="sym-1976941"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::SamplerCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173627 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::SamplerCaptureDescriptorDataInfoEXT(Sampler sampler_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 173627–173631

```
173630 Пустое тело функции.
```

<a id="sym-1976942"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::SamplerCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173633 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::SamplerCaptureDescriptorDataInfoEXT(SamplerCaptureDescriptorDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976943"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::SamplerCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173635 · function

```
VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::SamplerCaptureDescriptorDataInfoEXT(VkSamplerCaptureDescriptorDataInfoEXT const & rhs)
```

AST · строки 173635–173638

```
173636 Инициализирует — : SamplerCaptureDescriptorDataInfoEXT( *reinterpret_cast<SamplerCaptureDescriptorDataInfoEXT const *>( &rhs ) )
173637 Пустое тело функции.
```

<a id="sym-1976944"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173640 · prototype

```
SamplerCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator =(SamplerCaptureDescriptorDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976945"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173643 · function

```
SamplerCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator =(VkSamplerCaptureDescriptorDataInfoEXT const & rhs)
```

Границы Ctags · строки 173643–173647

```
173645 Записывает в *this значение *reinterpret_cast<SamplerCaptureDescriptorDataInfoEXT const *>( &rhs )
173646 Возвращает *this
```

<a id="sym-1976946"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173650 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173650–173654

```
173652 Записывает в pNext значение pNext_
173653 Возвращает *this
```

<a id="sym-1976947"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173656 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCaptureDescriptorDataInfoEXT && VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173656–173660

```
173658 Записывает в pNext значение pNext_
173659 Возвращает std::move( *this )
```

<a id="sym-1976948"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setSampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173662 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setSampler(Sampler sampler_)
```

Границы Ctags · строки 173662–173666

```
173664 Записывает в sampler значение sampler_
173665 Возвращает *this
```

<a id="sym-1976949"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setSampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173668 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCaptureDescriptorDataInfoEXT && VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::setSampler(Sampler sampler_)
```

Границы Ctags · строки 173668–173672

```
173670 Записывает в sampler значение sampler_
173671 Возвращает std::move( *this )
```

<a id="sym-1976950"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173675 · function

```
VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT const&() const
```

Границы Ctags · строки 173675–173678

```
173677 Возвращает *reinterpret_cast<const VkSamplerCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1976951"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173680 · function

```
VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT&()
```

Границы Ctags · строки 173680–173683

```
173682 Возвращает *reinterpret_cast<VkSamplerCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1976952"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173685 · function

```
VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT const*() const
```

Границы Ctags · строки 173685–173688

```
173687 Возвращает reinterpret_cast<const VkSamplerCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1976953"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173690 · function

```
VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator VkSamplerCaptureDescriptorDataInfoEXT*()
```

Границы Ctags · строки 173690–173693

```
173692 Возвращает reinterpret_cast<VkSamplerCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1976954"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173696 · function

```
std::tuple<StructureType const &,const void * const &,Sampler const &> VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, sampler . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173696–173699

```
173698 Возвращает std::tie( sType, pNext, sampler )
```

<a id="sym-1976955"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173703 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator <=>(SamplerCaptureDescriptorDataInfoEXT const &) const
```

Явное объявление · строки 173703–173703

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976956"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173705 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator ==(SamplerCaptureDescriptorDataInfoEXT const & rhs) const
```

AST · строки 173705–173712

```
173707 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
173708   Возвращает this->reflect() == rhs.reflect()
173709   Ветка препроцессора — # else
173710     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( sampler == rhs.sampler )
```

<a id="sym-1976957"></a>

## VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173714 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT::operator !=(SamplerCaptureDescriptorDataInfoEXT const & rhs) const
```

AST · строки 173714–173717

```
173716 Возвращает !operator==( rhs )
```

<a id="sym-1976958"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::SamplerCubicWeightsCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173750 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::SamplerCubicWeightsCreateInfoQCOM(CubicFilterWeightsQCOM cubicWeights_=CubicFilterWeightsQCOM::eCatmullRom,const void * pNext_=nullptr)
```

Границы Ctags · строки 173750–173755

```
173754 Пустое тело функции.
```

<a id="sym-1976959"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::SamplerCubicWeightsCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173757 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::SamplerCubicWeightsCreateInfoQCOM(SamplerCubicWeightsCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976960"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::SamplerCubicWeightsCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173759 · function

```
VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::SamplerCubicWeightsCreateInfoQCOM(VkSamplerCubicWeightsCreateInfoQCOM const & rhs)
```

AST · строки 173759–173762

```
173760 Инициализирует — : SamplerCubicWeightsCreateInfoQCOM( *reinterpret_cast<SamplerCubicWeightsCreateInfoQCOM const *>( &rhs ) )
173761 Пустое тело функции.
```

<a id="sym-1976961"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173764 · prototype

```
SamplerCubicWeightsCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator =(SamplerCubicWeightsCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976962"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173767 · function

```
SamplerCubicWeightsCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator =(VkSamplerCubicWeightsCreateInfoQCOM const & rhs)
```

Границы Ctags · строки 173767–173771

```
173769 Записывает в *this значение *reinterpret_cast<SamplerCubicWeightsCreateInfoQCOM const *>( &rhs )
173770 Возвращает *this
```

<a id="sym-1976963"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173774 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCubicWeightsCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 173774–173778

```
173776 Записывает в pNext значение pNext_
173777 Возвращает *this
```

<a id="sym-1976964"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173780 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCubicWeightsCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 173780–173784

```
173782 Записывает в pNext значение pNext_
173783 Возвращает std::move( *this )
```

<a id="sym-1976965"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setCubicWeights

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173786 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCubicWeightsCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setCubicWeights(CubicFilterWeightsQCOM cubicWeights_)
```

Границы Ctags · строки 173786–173790

```
173788 Записывает в cubicWeights значение cubicWeights_
173789 Возвращает *this
```

<a id="sym-1976966"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setCubicWeights

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173792 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCubicWeightsCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::setCubicWeights(CubicFilterWeightsQCOM cubicWeights_)
```

Границы Ctags · строки 173792–173796

```
173794 Записывает в cubicWeights значение cubicWeights_
173795 Возвращает std::move( *this )
```

<a id="sym-1976967"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173799 · function

```
VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM const&() const
```

Границы Ctags · строки 173799–173802

```
173801 Возвращает *reinterpret_cast<const VkSamplerCubicWeightsCreateInfoQCOM *>( this )
```

<a id="sym-1976968"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173804 · function

```
VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM&()
```

Границы Ctags · строки 173804–173807

```
173806 Возвращает *reinterpret_cast<VkSamplerCubicWeightsCreateInfoQCOM *>( this )
```

<a id="sym-1976969"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173809 · function

```
VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM const*() const
```

Границы Ctags · строки 173809–173812

```
173811 Возвращает reinterpret_cast<const VkSamplerCubicWeightsCreateInfoQCOM *>( this )
```

<a id="sym-1976970"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173814 · function

```
VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator VkSamplerCubicWeightsCreateInfoQCOM*()
```

Границы Ctags · строки 173814–173817

```
173816 Возвращает reinterpret_cast<VkSamplerCubicWeightsCreateInfoQCOM *>( this )
```

<a id="sym-1976971"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173820 · function

```
std::tuple<StructureType const &,const void * const &,CubicFilterWeightsQCOM const &> VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cubicWeights . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173820–173823

```
173822 Возвращает std::tie( sType, pNext, cubicWeights )
```

<a id="sym-1976972"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173827 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator <=>(SamplerCubicWeightsCreateInfoQCOM const &) const
```

Явное объявление · строки 173827–173827

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1976973"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173829 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator ==(SamplerCubicWeightsCreateInfoQCOM const & rhs) const
```

AST · строки 173829–173836

```
173831 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
173832   Возвращает this->reflect() == rhs.reflect()
173833   Ветка препроцессора — # else
173834     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cubicWeights == rhs.cubicWeights )
```

<a id="sym-1976974"></a>

## VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173838 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM::operator !=(SamplerCubicWeightsCreateInfoQCOM const & rhs) const
```

AST · строки 173838–173841

```
173840 Возвращает !operator==( rhs )
```

<a id="sym-1976975"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::SamplerCustomBorderColorCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173874 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::SamplerCustomBorderColorCreateInfoEXT(ClearColorValue customBorderColor_={},Format format_=Format::eUndefined,const void * pNext_=nullptr)
```

Границы Ctags · строки 173874–173881

```
173880 Пустое тело функции.
```

<a id="sym-1976976"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::SamplerCustomBorderColorCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173883 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::SamplerCustomBorderColorCreateInfoEXT(SamplerCustomBorderColorCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976977"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::SamplerCustomBorderColorCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173885 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::SamplerCustomBorderColorCreateInfoEXT(VkSamplerCustomBorderColorCreateInfoEXT const & rhs)
```

AST · строки 173885–173888

```
173886 Инициализирует — : SamplerCustomBorderColorCreateInfoEXT( *reinterpret_cast<SamplerCustomBorderColorCreateInfoEXT const *>( &rhs ) )
173887 Пустое тело функции.
```

<a id="sym-1976978"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173890 · prototype

```
SamplerCustomBorderColorCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator =(SamplerCustomBorderColorCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976979"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173893 · function

```
SamplerCustomBorderColorCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator =(VkSamplerCustomBorderColorCreateInfoEXT const & rhs)
```

Границы Ctags · строки 173893–173897

```
173895 Записывает в *this значение *reinterpret_cast<SamplerCustomBorderColorCreateInfoEXT const *>( &rhs )
173896 Возвращает *this
```

<a id="sym-1976980"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173900 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173900–173904

```
173902 Записывает в pNext значение pNext_
173903 Возвращает *this
```

<a id="sym-1976981"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173906 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 173906–173910

```
173908 Записывает в pNext значение pNext_
173909 Возвращает std::move( *this )
```

<a id="sym-1976982"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setCustomBorderColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173912 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setCustomBorderColor(ClearColorValue const & customBorderColor_)
```

Границы Ctags · строки 173912–173916

```
173914 Записывает в customBorderColor значение customBorderColor_
173915 Возвращает *this
```

<a id="sym-1976983"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setCustomBorderColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173918 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setCustomBorderColor(ClearColorValue const & customBorderColor_)
```

Границы Ctags · строки 173918–173922

```
173920 Записывает в customBorderColor значение customBorderColor_
173921 Возвращает std::move( *this )
```

<a id="sym-1976984"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173924 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setFormat(Format format_)
```

Границы Ctags · строки 173924–173928

```
173926 Записывает в format значение format_
173927 Возвращает *this
```

<a id="sym-1976985"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173930 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::setFormat(Format format_)
```

Границы Ctags · строки 173930–173934

```
173932 Записывает в format значение format_
173933 Возвращает std::move( *this )
```

<a id="sym-1976986"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173937 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT const&() const
```

Границы Ctags · строки 173937–173940

```
173939 Возвращает *reinterpret_cast<const VkSamplerCustomBorderColorCreateInfoEXT *>( this )
```

<a id="sym-1976987"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173942 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT&()
```

Границы Ctags · строки 173942–173945

```
173944 Возвращает *reinterpret_cast<VkSamplerCustomBorderColorCreateInfoEXT *>( this )
```

<a id="sym-1976988"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173947 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT const*() const
```

Границы Ctags · строки 173947–173950

```
173949 Возвращает reinterpret_cast<const VkSamplerCustomBorderColorCreateInfoEXT *>( this )
```

<a id="sym-1976989"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173952 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::operator VkSamplerCustomBorderColorCreateInfoEXT*()
```

Границы Ctags · строки 173952–173955

```
173954 Возвращает reinterpret_cast<VkSamplerCustomBorderColorCreateInfoEXT *>( this )
```

<a id="sym-1976990"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173958 · function

```
std::tuple<StructureType const &,const void * const &,ClearColorValue const &,Format const &> VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, customBorderColor, format . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173958–173961

```
173960 Возвращает std::tie( sType, pNext, customBorderColor, format )
```

<a id="sym-1976991"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::SamplerCustomBorderColorIndexCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 173995 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::SamplerCustomBorderColorIndexCreateInfoEXT(uint32_t index_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 173995–173999

```
173998 Пустое тело функции.
```

<a id="sym-1976992"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::SamplerCustomBorderColorIndexCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174001 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::SamplerCustomBorderColorIndexCreateInfoEXT(SamplerCustomBorderColorIndexCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976993"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::SamplerCustomBorderColorIndexCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174003 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::SamplerCustomBorderColorIndexCreateInfoEXT(VkSamplerCustomBorderColorIndexCreateInfoEXT const & rhs)
```

AST · строки 174003–174006

```
174004 Инициализирует — : SamplerCustomBorderColorIndexCreateInfoEXT( *reinterpret_cast<SamplerCustomBorderColorIndexCreateInfoEXT const *>( &rhs ) )
174005 Пустое тело функции.
```

<a id="sym-1976994"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174008 · prototype

```
SamplerCustomBorderColorIndexCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator =(SamplerCustomBorderColorIndexCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1976995"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174011 · function

```
SamplerCustomBorderColorIndexCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator =(VkSamplerCustomBorderColorIndexCreateInfoEXT const & rhs)
```

Границы Ctags · строки 174011–174015

```
174013 Записывает в *this значение *reinterpret_cast<SamplerCustomBorderColorIndexCreateInfoEXT const *>( &rhs )
174014 Возвращает *this
```

<a id="sym-1976996"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174018 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorIndexCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 174018–174022

```
174020 Записывает в pNext значение pNext_
174021 Возвращает *this
```

<a id="sym-1976997"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174024 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorIndexCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 174024–174028

```
174026 Записывает в pNext значение pNext_
174027 Возвращает std::move( *this )
```

<a id="sym-1976998"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174030 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorIndexCreateInfoEXT & VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setIndex(uint32_t index_)
```

Границы Ctags · строки 174030–174034

```
174032 Записывает в index значение index_
174033 Возвращает *this
```

<a id="sym-1976999"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174036 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerCustomBorderColorIndexCreateInfoEXT && VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::setIndex(uint32_t index_)
```

Границы Ctags · строки 174036–174040

```
174038 Записывает в index значение index_
174039 Возвращает std::move( *this )
```

<a id="sym-1977000"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174043 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT const&() const
```

Границы Ctags · строки 174043–174046

```
174045 Возвращает *reinterpret_cast<const VkSamplerCustomBorderColorIndexCreateInfoEXT *>( this )
```

