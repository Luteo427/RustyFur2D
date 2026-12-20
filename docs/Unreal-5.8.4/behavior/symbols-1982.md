# Записи 1981001–1982000

[По модулям](README.md) · [Предыдущий том](symbols-1981.md) · [Следующий том](symbols-1983.md)

<a id="sym-1981001"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205551 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator ==(WriteDescriptorSetPartitionedAccelerationStructureNV const & rhs) const
```

AST · строки 205551–205559

```
205553 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
205554   Возвращает this->reflect() == rhs.reflect()
205555   Ветка препроцессора — # else
205556     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructureCount == rhs.accelerationStructureCount ) && ( pAccelerationStructures == rhs.pAccelerationStructures )
```

<a id="sym-1981002"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205561 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator !=(WriteDescriptorSetPartitionedAccelerationStructureNV const & rhs) const
```

AST · строки 205561–205564

```
205563 Возвращает !operator==( rhs )
```

<a id="sym-1981003"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205598 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM(uint32_t tensorViewCount_={},const TensorViewARM * pTensorViews_={},const void * pNext_=nullptr)
```

AST · строки 205598–205603

```
205599 Инициализирует — : pNext{ pNext_ } , tensorViewCount{ tensorViewCount_ } , pTensorViews{ pTensorViews_ }
205602 Пустое тело функции.
```

<a id="sym-1981004"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205605 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM(WriteDescriptorSetTensorARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981005"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205607 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM(VkWriteDescriptorSetTensorARM const & rhs)
```

AST · строки 205607–205610

```
205608 Инициализирует — : WriteDescriptorSetTensorARM( *reinterpret_cast<WriteDescriptorSetTensorARM const *>( &rhs ) )
205609 Пустое тело функции.
```

<a id="sym-1981006"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205613 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::WriteDescriptorSetTensorARM(ArrayProxyNoTemporaries<const TensorViewARM> const & tensorViews_,const void * pNext_=nullptr)
```

AST · строки 205613–205616

```
205614 Инициализирует — : pNext( pNext_ ), tensorViewCount( static_cast<uint32_t>( tensorViews_.size() ) ), pTensorViews( tensorViews_.data() )
205615 Пустое тело функции.
```

<a id="sym-1981007"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205619 · prototype

```
WriteDescriptorSetTensorARM & VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator =(WriteDescriptorSetTensorARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981008"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205622 · function

```
WriteDescriptorSetTensorARM & VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator =(VkWriteDescriptorSetTensorARM const & rhs)
```

Границы Ctags · строки 205622–205626

```
205624 Записывает в *this значение *reinterpret_cast<WriteDescriptorSetTensorARM const *>( &rhs )
205625 Возвращает *this
```

<a id="sym-1981009"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205629 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetTensorARM & VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 205629–205633

```
205631 Записывает в pNext значение pNext_
205632 Возвращает *this
```

<a id="sym-1981010"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205635 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetTensorARM && VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 205635–205639

```
205637 Записывает в pNext значение pNext_
205638 Возвращает std::move( *this )
```

<a id="sym-1981011"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setTensorViewCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205641 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetTensorARM & VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setTensorViewCount(uint32_t tensorViewCount_)
```

Границы Ctags · строки 205641–205645

```
205643 Записывает в tensorViewCount значение tensorViewCount_
205644 Возвращает *this
```

<a id="sym-1981012"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setTensorViewCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205647 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetTensorARM && VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setTensorViewCount(uint32_t tensorViewCount_)
```

Границы Ctags · строки 205647–205651

```
205649 Записывает в tensorViewCount значение tensorViewCount_
205650 Возвращает std::move( *this )
```

<a id="sym-1981013"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPTensorViews

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205653 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetTensorARM & VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPTensorViews(const TensorViewARM * pTensorViews_)
```

Границы Ctags · строки 205653–205657

```
205655 Записывает в pTensorViews значение pTensorViews_
205656 Возвращает *this
```

<a id="sym-1981014"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPTensorViews

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205659 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetTensorARM && VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setPTensorViews(const TensorViewARM * pTensorViews_)
```

Границы Ctags · строки 205659–205663

```
205661 Записывает в pTensorViews значение pTensorViews_
205662 Возвращает std::move( *this )
```

<a id="sym-1981015"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setTensorViews

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205666 · function

```
WriteDescriptorSetTensorARM & VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::setTensorViews(ArrayProxyNoTemporaries<const TensorViewARM> const & tensorViews_)
```

Границы Ctags · строки 205666–205671

```
205668 Записывает в tensorViewCount значение static_cast<uint32_t>( tensorViews_.size() )
205669 Записывает в pTensorViews значение tensorViews_.data()
205670 Возвращает *this
```

<a id="sym-1981016"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205675 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM const&() const
```

Границы Ctags · строки 205675–205678

```
205677 Возвращает *reinterpret_cast<const VkWriteDescriptorSetTensorARM *>( this )
```

<a id="sym-1981017"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205680 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM&()
```

Границы Ctags · строки 205680–205683

```
205682 Возвращает *reinterpret_cast<VkWriteDescriptorSetTensorARM *>( this )
```

<a id="sym-1981018"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205685 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM const*() const
```

Границы Ctags · строки 205685–205688

```
205687 Возвращает reinterpret_cast<const VkWriteDescriptorSetTensorARM *>( this )
```

<a id="sym-1981019"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205690 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator VkWriteDescriptorSetTensorARM*()
```

Границы Ctags · строки 205690–205693

```
205692 Возвращает reinterpret_cast<VkWriteDescriptorSetTensorARM *>( this )
```

<a id="sym-1981020"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205696 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const TensorViewARM * const &> VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensorViewCount, pTensorViews . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205696–205699

```
205698 Возвращает std::tie( sType, pNext, tensorViewCount, pTensorViews )
```

<a id="sym-1981021"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205703 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator <=>(WriteDescriptorSetTensorARM const &) const
```

Явное объявление · строки 205703–205703

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1981022"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205705 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator ==(WriteDescriptorSetTensorARM const & rhs) const
```

AST · строки 205705–205712

```
205707 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
205708   Возвращает this->reflect() == rhs.reflect()
205709   Ветка препроцессора — # else
205710     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensorViewCount == rhs.tensorViewCount ) && ( pTensorViews == rhs.pTensorViews )
```

<a id="sym-1981023"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205714 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM::operator !=(WriteDescriptorSetTensorARM const & rhs) const
```

AST · строки 205714–205717

```
205716 Возвращает !operator==( rhs )
```

<a id="sym-1981024"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::WriteIndirectExecutionSetPipelineEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205752 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::WriteIndirectExecutionSetPipelineEXT(uint32_t index_={},Pipeline pipeline_={},const void * pNext_=nullptr)
```

AST · строки 205752–205757

```
205753 Инициализирует — : pNext{ pNext_ } , index{ index_ } , pipeline{ pipeline_ }
205756 Пустое тело функции.
```

<a id="sym-1981025"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::WriteIndirectExecutionSetPipelineEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205759 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::WriteIndirectExecutionSetPipelineEXT(WriteIndirectExecutionSetPipelineEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981026"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::WriteIndirectExecutionSetPipelineEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205761 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::WriteIndirectExecutionSetPipelineEXT(VkWriteIndirectExecutionSetPipelineEXT const & rhs)
```

AST · строки 205761–205764

```
205762 Инициализирует — : WriteIndirectExecutionSetPipelineEXT( *reinterpret_cast<WriteIndirectExecutionSetPipelineEXT const *>( &rhs ) )
205763 Пустое тело функции.
```

<a id="sym-1981027"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205766 · prototype

```
WriteIndirectExecutionSetPipelineEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator =(WriteIndirectExecutionSetPipelineEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981028"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205769 · function

```
WriteIndirectExecutionSetPipelineEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator =(VkWriteIndirectExecutionSetPipelineEXT const & rhs)
```

Границы Ctags · строки 205769–205773

```
205771 Записывает в *this значение *reinterpret_cast<WriteIndirectExecutionSetPipelineEXT const *>( &rhs )
205772 Возвращает *this
```

<a id="sym-1981029"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205776 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetPipelineEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 205776–205780

```
205778 Записывает в pNext значение pNext_
205779 Возвращает *this
```

<a id="sym-1981030"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205782 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetPipelineEXT && VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 205782–205786

```
205784 Записывает в pNext значение pNext_
205785 Возвращает std::move( *this )
```

<a id="sym-1981031"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205788 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetPipelineEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setIndex(uint32_t index_)
```

Границы Ctags · строки 205788–205792

```
205790 Записывает в index значение index_
205791 Возвращает *this
```

<a id="sym-1981032"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205794 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetPipelineEXT && VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setIndex(uint32_t index_)
```

Границы Ctags · строки 205794–205798

```
205796 Записывает в index значение index_
205797 Возвращает std::move( *this )
```

<a id="sym-1981033"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205800 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetPipelineEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 205800–205804

```
205802 Записывает в pipeline значение pipeline_
205803 Возвращает *this
```

<a id="sym-1981034"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205806 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetPipelineEXT && VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 205806–205810

```
205808 Записывает в pipeline значение pipeline_
205809 Возвращает std::move( *this )
```

<a id="sym-1981035"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205813 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT const&() const
```

Границы Ctags · строки 205813–205816

```
205815 Возвращает *reinterpret_cast<const VkWriteIndirectExecutionSetPipelineEXT *>( this )
```

<a id="sym-1981036"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205818 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT&()
```

Границы Ctags · строки 205818–205821

```
205820 Возвращает *reinterpret_cast<VkWriteIndirectExecutionSetPipelineEXT *>( this )
```

<a id="sym-1981037"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205823 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT const*() const
```

Границы Ctags · строки 205823–205826

```
205825 Возвращает reinterpret_cast<const VkWriteIndirectExecutionSetPipelineEXT *>( this )
```

<a id="sym-1981038"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205828 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator VkWriteIndirectExecutionSetPipelineEXT*()
```

Границы Ctags · строки 205828–205831

```
205830 Возвращает reinterpret_cast<VkWriteIndirectExecutionSetPipelineEXT *>( this )
```

<a id="sym-1981039"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205834 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,Pipeline const &> VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, index, pipeline . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205834–205837

```
205836 Возвращает std::tie( sType, pNext, index, pipeline )
```

<a id="sym-1981040"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205841 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator <=>(WriteIndirectExecutionSetPipelineEXT const &) const
```

Явное объявление · строки 205841–205841

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1981041"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205843 · function

```
bool VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator ==(WriteIndirectExecutionSetPipelineEXT const & rhs) const
```

AST · строки 205843–205850

```
205845 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
205846   Возвращает this->reflect() == rhs.reflect()
205847   Ветка препроцессора — # else
205848     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( index == rhs.index ) && ( pipeline == rhs.pipeline )
```

<a id="sym-1981042"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205852 · function

```
bool VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT::operator !=(WriteIndirectExecutionSetPipelineEXT const & rhs) const
```

AST · строки 205852–205855

```
205854 Возвращает !operator==( rhs )
```

<a id="sym-1981043"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::WriteIndirectExecutionSetShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205889 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::WriteIndirectExecutionSetShaderEXT(uint32_t index_={},ShaderEXT shader_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 205889–205894

```
205893 Пустое тело функции.
```

<a id="sym-1981044"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::WriteIndirectExecutionSetShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205896 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::WriteIndirectExecutionSetShaderEXT(WriteIndirectExecutionSetShaderEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981045"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::WriteIndirectExecutionSetShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205898 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::WriteIndirectExecutionSetShaderEXT(VkWriteIndirectExecutionSetShaderEXT const & rhs)
```

AST · строки 205898–205901

```
205899 Инициализирует — : WriteIndirectExecutionSetShaderEXT( *reinterpret_cast<WriteIndirectExecutionSetShaderEXT const *>( &rhs ) )
205900 Пустое тело функции.
```

<a id="sym-1981046"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205903 · prototype

```
WriteIndirectExecutionSetShaderEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator =(WriteIndirectExecutionSetShaderEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981047"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205906 · function

```
WriteIndirectExecutionSetShaderEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator =(VkWriteIndirectExecutionSetShaderEXT const & rhs)
```

Границы Ctags · строки 205906–205910

```
205908 Записывает в *this значение *reinterpret_cast<WriteIndirectExecutionSetShaderEXT const *>( &rhs )
205909 Возвращает *this
```

<a id="sym-1981048"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205913 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetShaderEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 205913–205917

```
205915 Записывает в pNext значение pNext_
205916 Возвращает *this
```

<a id="sym-1981049"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205919 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetShaderEXT && VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 205919–205923

```
205921 Записывает в pNext значение pNext_
205922 Возвращает std::move( *this )
```

<a id="sym-1981050"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205925 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetShaderEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setIndex(uint32_t index_)
```

Границы Ctags · строки 205925–205929

```
205927 Записывает в index значение index_
205928 Возвращает *this
```

<a id="sym-1981051"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205931 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetShaderEXT && VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setIndex(uint32_t index_)
```

Границы Ctags · строки 205931–205935

```
205933 Записывает в index значение index_
205934 Возвращает std::move( *this )
```

<a id="sym-1981052"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205937 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetShaderEXT & VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setShader(ShaderEXT shader_)
```

Границы Ctags · строки 205937–205941

```
205939 Записывает в shader значение shader_
205940 Возвращает *this
```

<a id="sym-1981053"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205943 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteIndirectExecutionSetShaderEXT && VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::setShader(ShaderEXT shader_)
```

Границы Ctags · строки 205943–205947

```
205945 Записывает в shader значение shader_
205946 Возвращает std::move( *this )
```

<a id="sym-1981054"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205950 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT const&() const
```

Границы Ctags · строки 205950–205953

```
205952 Возвращает *reinterpret_cast<const VkWriteIndirectExecutionSetShaderEXT *>( this )
```

<a id="sym-1981055"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205955 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT&()
```

Границы Ctags · строки 205955–205958

```
205957 Возвращает *reinterpret_cast<VkWriteIndirectExecutionSetShaderEXT *>( this )
```

<a id="sym-1981056"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205960 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT const*() const
```

Границы Ctags · строки 205960–205963

```
205962 Возвращает reinterpret_cast<const VkWriteIndirectExecutionSetShaderEXT *>( this )
```

<a id="sym-1981057"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205965 · function

```
VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator VkWriteIndirectExecutionSetShaderEXT*()
```

Границы Ctags · строки 205965–205968

```
205967 Возвращает reinterpret_cast<VkWriteIndirectExecutionSetShaderEXT *>( this )
```

<a id="sym-1981058"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205971 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,ShaderEXT const &> VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, index, shader . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205971–205974

```
205973 Возвращает std::tie( sType, pNext, index, shader )
```

<a id="sym-1981059"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205978 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator <=>(WriteIndirectExecutionSetShaderEXT const &) const
```

Явное объявление · строки 205978–205978

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1981060"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205980 · function

```
bool VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator ==(WriteIndirectExecutionSetShaderEXT const & rhs) const
```

AST · строки 205980–205987

```
205982 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
205983   Возвращает this->reflect() == rhs.reflect()
205984   Ветка препроцессора — # else
205985     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( index == rhs.index ) && ( shader == rhs.shader )
```

<a id="sym-1981061"></a>

## VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205989 · function

```
bool VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT::operator !=(WriteIndirectExecutionSetShaderEXT const & rhs) const
```

AST · строки 205989–205992

```
205991 Возвращает !operator==( rhs )
```

<a id="sym-1981062"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::XcbSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206026 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::XcbSurfaceCreateInfoKHR(XcbSurfaceCreateFlagsKHR flags_={},xcb_connection_t * connection_={},xcb_window_t window_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 206026–206035

```
206034 Пустое тело функции.
```

<a id="sym-1981063"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::XcbSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206037 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::XcbSurfaceCreateInfoKHR(XcbSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981064"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::XcbSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206039 · function

```
VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::XcbSurfaceCreateInfoKHR(VkXcbSurfaceCreateInfoKHR const & rhs)
```

AST · строки 206039–206042

```
206040 Инициализирует — : XcbSurfaceCreateInfoKHR( *reinterpret_cast<XcbSurfaceCreateInfoKHR const *>( &rhs ) )
206041 Пустое тело функции.
```

<a id="sym-1981065"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206044 · prototype

```
XcbSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator =(XcbSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981066"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206047 · function

```
XcbSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator =(VkXcbSurfaceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 206047–206051

```
206049 Записывает в *this значение *reinterpret_cast<XcbSurfaceCreateInfoKHR const *>( &rhs )
206050 Возвращает *this
```

<a id="sym-1981067"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206054 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 206054–206058

```
206056 Записывает в pNext значение pNext_
206057 Возвращает *this
```

<a id="sym-1981068"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206060 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 206060–206064

```
206062 Записывает в pNext значение pNext_
206063 Возвращает std::move( *this )
```

<a id="sym-1981069"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206066 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setFlags(XcbSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 206066–206070

```
206068 Записывает в flags значение flags_
206069 Возвращает *this
```

<a id="sym-1981070"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206072 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setFlags(XcbSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 206072–206076

```
206074 Записывает в flags значение flags_
206075 Возвращает std::move( *this )
```

<a id="sym-1981071"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setConnection

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206078 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setConnection(xcb_connection_t * connection_)
```

Границы Ctags · строки 206078–206082

```
206080 Записывает в connection значение connection_
206081 Возвращает *this
```

<a id="sym-1981072"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setConnection

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206084 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setConnection(xcb_connection_t * connection_)
```

Границы Ctags · строки 206084–206088

```
206086 Записывает в connection значение connection_
206087 Возвращает std::move( *this )
```

<a id="sym-1981073"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206090 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setWindow(xcb_window_t window_)
```

Границы Ctags · строки 206090–206094

```
206092 Записывает в window значение window_
206093 Возвращает *this
```

<a id="sym-1981074"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206096 · function

```
VULKAN_HPP_CONSTEXPR_14 XcbSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::setWindow(xcb_window_t window_)
```

Границы Ctags · строки 206096–206100

```
206098 Записывает в window значение window_
206099 Возвращает std::move( *this )
```

<a id="sym-1981075"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206103 · function

```
VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR const&() const
```

Границы Ctags · строки 206103–206106

```
206105 Возвращает *reinterpret_cast<const VkXcbSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981076"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206108 · function

```
VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR&()
```

Границы Ctags · строки 206108–206111

```
206110 Возвращает *reinterpret_cast<VkXcbSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981077"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206113 · function

```
VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR const*() const
```

Границы Ctags · строки 206113–206116

```
206115 Возвращает reinterpret_cast<const VkXcbSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981078"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206118 · function

```
VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator VkXcbSurfaceCreateInfoKHR*()
```

Границы Ctags · строки 206118–206121

```
206120 Возвращает reinterpret_cast<VkXcbSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981079"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206125 · function

```
std::tuple<StructureType const &,const void * const &,XcbSurfaceCreateFlagsKHR const &,xcb_connection_t * const &,xcb_window_t const &> VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, connection, window . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206125–206128

```
206127 Возвращает std::tie( sType, pNext, flags, connection, window )
```

<a id="sym-1981080"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206132 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator <=>(XcbSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 206132–206146

```
206134 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
206135   Возвращает cmp
206136 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
206137   Возвращает cmp
206138 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
206139   Возвращает cmp
206140 Если ( auto cmp = connection <=> rhs.connection; cmp != 0 )
206141   Возвращает cmp
206142 Если ( auto cmp = memcmp( &window, &rhs.window, sizeof( xcb_window_t ) ); cmp != 0 )
206143   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
206145 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1981081"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206149 · function

```
bool VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator ==(XcbSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 206149–206153

```
206151 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( connection == rhs.connection ) && ( memcmp( &window, &rhs.window, sizeof( xcb_window_t ) ) == 0 )
```

<a id="sym-1981082"></a>

## VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206155 · function

```
bool VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR::operator !=(XcbSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 206155–206158

```
206157 Возвращает !operator==( rhs )
```

<a id="sym-1981083"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::XlibSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206193 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::XlibSurfaceCreateInfoKHR(XlibSurfaceCreateFlagsKHR flags_={},Display * dpy_={},Window window_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 206193–206202

```
206201 Пустое тело функции.
```

<a id="sym-1981084"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::XlibSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206204 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::XlibSurfaceCreateInfoKHR(XlibSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981085"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::XlibSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206206 · function

```
VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::XlibSurfaceCreateInfoKHR(VkXlibSurfaceCreateInfoKHR const & rhs)
```

AST · строки 206206–206209

```
206207 Инициализирует — : XlibSurfaceCreateInfoKHR( *reinterpret_cast<XlibSurfaceCreateInfoKHR const *>( &rhs ) )
206208 Пустое тело функции.
```

<a id="sym-1981086"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206211 · prototype

```
XlibSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator =(XlibSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981087"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206214 · function

```
XlibSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator =(VkXlibSurfaceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 206214–206218

```
206216 Записывает в *this значение *reinterpret_cast<XlibSurfaceCreateInfoKHR const *>( &rhs )
206217 Возвращает *this
```

<a id="sym-1981088"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206221 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 206221–206225

```
206223 Записывает в pNext значение pNext_
206224 Возвращает *this
```

<a id="sym-1981089"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206227 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 206227–206231

```
206229 Записывает в pNext значение pNext_
206230 Возвращает std::move( *this )
```

<a id="sym-1981090"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206233 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setFlags(XlibSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 206233–206237

```
206235 Записывает в flags значение flags_
206236 Возвращает *this
```

<a id="sym-1981091"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206239 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setFlags(XlibSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 206239–206243

```
206241 Записывает в flags значение flags_
206242 Возвращает std::move( *this )
```

<a id="sym-1981092"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setDpy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206245 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setDpy(Display * dpy_)
```

Границы Ctags · строки 206245–206249

```
206247 Записывает в dpy значение dpy_
206248 Возвращает *this
```

<a id="sym-1981093"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setDpy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206251 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setDpy(Display * dpy_)
```

Границы Ctags · строки 206251–206255

```
206253 Записывает в dpy значение dpy_
206254 Возвращает std::move( *this )
```

<a id="sym-1981094"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206257 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setWindow(Window window_)
```

Границы Ctags · строки 206257–206261

```
206259 Записывает в window значение window_
206260 Возвращает *this
```

<a id="sym-1981095"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206263 · function

```
VULKAN_HPP_CONSTEXPR_14 XlibSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::setWindow(Window window_)
```

Границы Ctags · строки 206263–206267

```
206265 Записывает в window значение window_
206266 Возвращает std::move( *this )
```

<a id="sym-1981096"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206270 · function

```
VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR const&() const
```

Границы Ctags · строки 206270–206273

```
206272 Возвращает *reinterpret_cast<const VkXlibSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981097"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206275 · function

```
VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR&()
```

Границы Ctags · строки 206275–206278

```
206277 Возвращает *reinterpret_cast<VkXlibSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981098"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206280 · function

```
VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR const*() const
```

Границы Ctags · строки 206280–206283

```
206282 Возвращает reinterpret_cast<const VkXlibSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981099"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206285 · function

```
VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator VkXlibSurfaceCreateInfoKHR*()
```

Границы Ctags · строки 206285–206288

```
206287 Возвращает reinterpret_cast<VkXlibSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1981100"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206292 · function

```
std::tuple<StructureType const &,const void * const &,XlibSurfaceCreateFlagsKHR const &,Display * const &,Window const &> VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, dpy, window . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206292–206295

```
206294 Возвращает std::tie( sType, pNext, flags, dpy, window )
```

<a id="sym-1981101"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206299 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator <=>(XlibSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 206299–206313

```
206301 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
206302   Возвращает cmp
206303 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
206304   Возвращает cmp
206305 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
206306   Возвращает cmp
206307 Если ( auto cmp = dpy <=> rhs.dpy; cmp != 0 )
206308   Возвращает cmp
206309 Если ( auto cmp = memcmp( &window, &rhs.window, sizeof( Window ) ); cmp != 0 )
206310   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
206312 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1981102"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206316 · function

```
bool VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator ==(XlibSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 206316–206320

```
206318 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( dpy == rhs.dpy ) && ( memcmp( &window, &rhs.window, sizeof( Window ) ) == 0 )
```

<a id="sym-1981103"></a>

## VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 206322 · function

```
bool VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR::operator !=(XlibSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 206322–206325

```
206324 Возвращает !operator==( rhs )
```

<a id="sym-1981104"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 41 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(FormatFeatureFlags value)
```

Границы Ctags · строки 41–112

```
43 Объявляет — std::string result = "{";
44 Если ( value & FormatFeatureFlagBits::eSampledImage )
45   Обновляет result операцией += с " SampledImage |"
46 Если ( value & FormatFeatureFlagBits::eStorageImage )
47   Обновляет result операцией += с " StorageImage |"
48 Если ( value & FormatFeatureFlagBits::eStorageImageAtomic )
49   Обновляет result операцией += с " StorageImageAtomic |"
50 Если ( value & FormatFeatureFlagBits::eUniformTexelBuffer )
51   Обновляет result операцией += с " UniformTexelBuffer |"
52 Если ( value & FormatFeatureFlagBits::eStorageTexelBuffer )
53   Обновляет result операцией += с " StorageTexelBuffer |"
54 Если ( value & FormatFeatureFlagBits::eStorageTexelBufferAtomic )
55   Обновляет result операцией += с " StorageTexelBufferAtomic |"
56 Если ( value & FormatFeatureFlagBits::eVertexBuffer )
57   Обновляет result операцией += с " VertexBuffer |"
58 Если ( value & FormatFeatureFlagBits::eColorAttachment )
59   Обновляет result операцией += с " ColorAttachment |"
60 Если ( value & FormatFeatureFlagBits::eColorAttachmentBlend )
61   Обновляет result операцией += с " ColorAttachmentBlend |"
62 Если ( value & FormatFeatureFlagBits::eDepthStencilAttachment )
63   Обновляет result операцией += с " DepthStencilAttachment |"
64 Если ( value & FormatFeatureFlagBits::eBlitSrc )
65   Обновляет result операцией += с " BlitSrc |"
66 Если ( value & FormatFeatureFlagBits::eBlitDst )
67   Обновляет result операцией += с " BlitDst |"
68 Если ( value & FormatFeatureFlagBits::eSampledImageFilterLinear )
69   Обновляет result операцией += с " SampledImageFilterLinear |"
70 Если ( value & FormatFeatureFlagBits::eTransferSrc )
71   Обновляет result операцией += с " TransferSrc |"
72 Если ( value & FormatFeatureFlagBits::eTransferDst )
73   Обновляет result операцией += с " TransferDst |"
74 Если ( value & FormatFeatureFlagBits::eMidpointChromaSamples )
75   Обновляет result операцией += с " MidpointChromaSamples |"
76 Если ( value & FormatFeatureFlagBits::eSampledImageYcbcrConversionLinearFilter )
77   Обновляет result операцией += с " SampledImageYcbcrConversionLinearFilter |"
78 Если ( value & FormatFeatureFlagBits::eSampledImageYcbcrConversionSeparateReconstructionFilter )
79   Обновляет result операцией += с " SampledImageYcbcrConversionSeparateReconstructionFilter |"
80 Если ( value & FormatFeatureFlagBits::eSampledImageYcbcrConversionChromaReconstructionExplicit )
81   Обновляет result операцией += с " SampledImageYcbcrConversionChromaReconstructionExplicit |"
82 Если ( value & FormatFeatureFlagBits::eSampledImageYcbcrConversionChromaReconstructionExplicitForceable )
83   Обновляет result операцией += с " SampledImageYcbcrConversionChromaReconstructionExplicitForceable |"
84 Если ( value & FormatFeatureFlagBits::eDisjoint )
85   Обновляет result операцией += с " Disjoint |"
86 Если ( value & FormatFeatureFlagBits::eCositedChromaSamples )
87   Обновляет result операцией += с " CositedChromaSamples |"
88 Если ( value & FormatFeatureFlagBits::eSampledImageFilterMinmax )
89   Обновляет result операцией += с " SampledImageFilterMinmax |"
90 Если ( value & FormatFeatureFlagBits::eVideoDecodeOutputKHR )
91   Обновляет result операцией += с " VideoDecodeOutputKHR |"
92 Если ( value & FormatFeatureFlagBits::eVideoDecodeDpbKHR )
93   Обновляет result операцией += с " VideoDecodeDpbKHR |"
94 Если ( value & FormatFeatureFlagBits::eAccelerationStructureVertexBufferKHR )
95   Обновляет result операцией += с " AccelerationStructureVertexBufferKHR |"
96 Если ( value & FormatFeatureFlagBits::eSampledImageFilterCubicEXT )
97   Обновляет result операцией += с " SampledImageFilterCubicEXT |"
98 Если ( value & FormatFeatureFlagBits::eFragmentDensityMapEXT )
99   Обновляет result операцией += с " FragmentDensityMapEXT |"
100 Если ( value & FormatFeatureFlagBits::eFragmentShadingRateAttachmentKHR )
101   Обновляет result операцией += с " FragmentShadingRateAttachmentKHR |"
102 Если ( value & FormatFeatureFlagBits::eVideoEncodeInputKHR )
103   Обновляет result операцией += с " VideoEncodeInputKHR |"
104 Если ( value & FormatFeatureFlagBits::eVideoEncodeDpbKHR )
105   Обновляет result операцией += с " VideoEncodeDpbKHR |"
107 Если ( result.size() > 1 )
108   Записывает в result.back() значение '}'
109 Иначе
110   Записывает в result значение "{}"
111 Возвращает result
```

<a id="sym-1981105"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 114 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ImageCreateFlags value)
```

Границы Ctags · строки 114–163

```
116 Объявляет — std::string result = "{";
117 Если ( value & ImageCreateFlagBits::eSparseBinding )
118   Обновляет result операцией += с " SparseBinding |"
119 Если ( value & ImageCreateFlagBits::eSparseResidency )
120   Обновляет result операцией += с " SparseResidency |"
121 Если ( value & ImageCreateFlagBits::eSparseAliased )
122   Обновляет result операцией += с " SparseAliased |"
123 Если ( value & ImageCreateFlagBits::eMutableFormat )
124   Обновляет result операцией += с " MutableFormat |"
125 Если ( value & ImageCreateFlagBits::eCubeCompatible )
126   Обновляет result операцией += с " CubeCompatible |"
127 Если ( value & ImageCreateFlagBits::eAlias )
128   Обновляет result операцией += с " Alias |"
129 Если ( value & ImageCreateFlagBits::eSplitInstanceBindRegions )
130   Обновляет result операцией += с " SplitInstanceBindRegions |"
131 Если ( value & ImageCreateFlagBits::e2DArrayCompatible )
132   Обновляет result операцией += с " 2DArrayCompatible |"
133 Если ( value & ImageCreateFlagBits::eBlockTexelViewCompatible )
134   Обновляет result операцией += с " BlockTexelViewCompatible |"
135 Если ( value & ImageCreateFlagBits::eExtendedUsage )
136   Обновляет result операцией += с " ExtendedUsage |"
137 Если ( value & ImageCreateFlagBits::eProtected )
138   Обновляет result операцией += с " Protected |"
139 Если ( value & ImageCreateFlagBits::eDisjoint )
140   Обновляет result операцией += с " Disjoint |"
141 Если ( value & ImageCreateFlagBits::eCornerSampledNV )
142   Обновляет result операцией += с " CornerSampledNV |"
143 Если ( value & ImageCreateFlagBits::eDescriptorHeapCaptureReplayEXT )
144   Обновляет result операцией += с " DescriptorHeapCaptureReplayEXT |"
145 Если ( value & ImageCreateFlagBits::eSampleLocationsCompatibleDepthEXT )
146   Обновляет result операцией += с " SampleLocationsCompatibleDepthEXT |"
147 Если ( value & ImageCreateFlagBits::eSubsampledEXT )
148   Обновляет result операцией += с " SubsampledEXT |"
149 Если ( value & ImageCreateFlagBits::eMultisampledRenderToSingleSampledEXT )
150   Обновляет result операцией += с " MultisampledRenderToSingleSampledEXT |"
151 Если ( value & ImageCreateFlagBits::e2DViewCompatibleEXT )
152   Обновляет result операцией += с " 2DViewCompatibleEXT |"
153 Если ( value & ImageCreateFlagBits::eVideoProfileIndependentKHR )
154   Обновляет result операцией += с " VideoProfileIndependentKHR |"
155 Если ( value & ImageCreateFlagBits::eFragmentDensityMapOffsetEXT )
156   Обновляет result операцией += с " FragmentDensityMapOffsetEXT |"
158 Если ( result.size() > 1 )
159   Записывает в result.back() значение '}'
160 Иначе
161   Записывает в result значение "{}"
162 Возвращает result
```

<a id="sym-1981106"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 165 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ImageUsageFlags value)
```

Границы Ctags · строки 165–224

```
167 Объявляет — std::string result = "{";
168 Если ( value & ImageUsageFlagBits::eTransferSrc )
169   Обновляет result операцией += с " TransferSrc |"
170 Если ( value & ImageUsageFlagBits::eTransferDst )
171   Обновляет result операцией += с " TransferDst |"
172 Если ( value & ImageUsageFlagBits::eSampled )
173   Обновляет result операцией += с " Sampled |"
174 Если ( value & ImageUsageFlagBits::eStorage )
175   Обновляет result операцией += с " Storage |"
176 Если ( value & ImageUsageFlagBits::eColorAttachment )
177   Обновляет result операцией += с " ColorAttachment |"
178 Если ( value & ImageUsageFlagBits::eDepthStencilAttachment )
179   Обновляет result операцией += с " DepthStencilAttachment |"
180 Если ( value & ImageUsageFlagBits::eTransientAttachment )
181   Обновляет result операцией += с " TransientAttachment |"
182 Если ( value & ImageUsageFlagBits::eInputAttachment )
183   Обновляет result операцией += с " InputAttachment |"
184 Если ( value & ImageUsageFlagBits::eHostTransfer )
185   Обновляет result операцией += с " HostTransfer |"
186 Если ( value & ImageUsageFlagBits::eVideoDecodeDstKHR )
187   Обновляет result операцией += с " VideoDecodeDstKHR |"
188 Если ( value & ImageUsageFlagBits::eVideoDecodeSrcKHR )
189   Обновляет result операцией += с " VideoDecodeSrcKHR |"
190 Если ( value & ImageUsageFlagBits::eVideoDecodeDpbKHR )
191   Обновляет result операцией += с " VideoDecodeDpbKHR |"
192 Если ( value & ImageUsageFlagBits::eFragmentDensityMapEXT )
193   Обновляет result операцией += с " FragmentDensityMapEXT |"
194 Если ( value & ImageUsageFlagBits::eFragmentShadingRateAttachmentKHR )
195   Обновляет result операцией += с " FragmentShadingRateAttachmentKHR |"
196 Если ( value & ImageUsageFlagBits::eVideoEncodeDstKHR )
197   Обновляет result операцией += с " VideoEncodeDstKHR |"
198 Если ( value & ImageUsageFlagBits::eVideoEncodeSrcKHR )
199   Обновляет result операцией += с " VideoEncodeSrcKHR |"
200 Если ( value & ImageUsageFlagBits::eVideoEncodeDpbKHR )
201   Обновляет result операцией += с " VideoEncodeDpbKHR |"
202 Если ( value & ImageUsageFlagBits::eAttachmentFeedbackLoopEXT )
203   Обновляет result операцией += с " AttachmentFeedbackLoopEXT |"
204 Если ( value & ImageUsageFlagBits::eInvocationMaskHUAWEI )
205   Обновляет result операцией += с " InvocationMaskHUAWEI |"
206 Если ( value & ImageUsageFlagBits::eSampleWeightQCOM )
207   Обновляет result операцией += с " SampleWeightQCOM |"
208 Если ( value & ImageUsageFlagBits::eSampleBlockMatchQCOM )
209   Обновляет result операцией += с " SampleBlockMatchQCOM |"
210 Если ( value & ImageUsageFlagBits::eTensorAliasingARM )
211   Обновляет result операцией += с " TensorAliasingARM |"
212 Если ( value & ImageUsageFlagBits::eTileMemoryQCOM )
213   Обновляет result операцией += с " TileMemoryQCOM |"
214 Если ( value & ImageUsageFlagBits::eVideoEncodeQuantizationDeltaMapKHR )
215   Обновляет result операцией += с " VideoEncodeQuantizationDeltaMapKHR |"
216 Если ( value & ImageUsageFlagBits::eVideoEncodeEmphasisMapKHR )
217   Обновляет result операцией += с " VideoEncodeEmphasisMapKHR |"
219 Если ( result.size() > 1 )
220   Записывает в result.back() значение '}'
221 Иначе
222   Записывает в result значение "{}"
223 Возвращает result
```

<a id="sym-1981107"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 226 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(InstanceCreateFlags value)
```

Границы Ctags · строки 226–237

```
228 Объявляет — std::string result = "{";
229 Если ( value & InstanceCreateFlagBits::eEnumeratePortabilityKHR )
230   Обновляет result операцией += с " EnumeratePortabilityKHR |"
232 Если ( result.size() > 1 )
233   Записывает в result.back() значение '}'
234 Иначе
235   Записывает в result значение "{}"
236 Возвращает result
```

<a id="sym-1981108"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 239 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(MemoryHeapFlags value)
```

Границы Ctags · строки 239–254

```
241 Объявляет — std::string result = "{";
242 Если ( value & MemoryHeapFlagBits::eDeviceLocal )
243   Обновляет result операцией += с " DeviceLocal |"
244 Если ( value & MemoryHeapFlagBits::eMultiInstance )
245   Обновляет result операцией += с " MultiInstance |"
246 Если ( value & MemoryHeapFlagBits::eTileMemoryQCOM )
247   Обновляет result операцией += с " TileMemoryQCOM |"
249 Если ( result.size() > 1 )
250   Записывает в result.back() значение '}'
251 Иначе
252   Записывает в result значение "{}"
253 Возвращает result
```

<a id="sym-1981109"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 256 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(MemoryPropertyFlags value)
```

Границы Ctags · строки 256–283

```
258 Объявляет — std::string result = "{";
259 Если ( value & MemoryPropertyFlagBits::eDeviceLocal )
260   Обновляет result операцией += с " DeviceLocal |"
261 Если ( value & MemoryPropertyFlagBits::eHostVisible )
262   Обновляет result операцией += с " HostVisible |"
263 Если ( value & MemoryPropertyFlagBits::eHostCoherent )
264   Обновляет result операцией += с " HostCoherent |"
265 Если ( value & MemoryPropertyFlagBits::eHostCached )
266   Обновляет result операцией += с " HostCached |"
267 Если ( value & MemoryPropertyFlagBits::eLazilyAllocated )
268   Обновляет result операцией += с " LazilyAllocated |"
269 Если ( value & MemoryPropertyFlagBits::eProtected )
270   Обновляет result операцией += с " Protected |"
271 Если ( value & MemoryPropertyFlagBits::eDeviceCoherentAMD )
272   Обновляет result операцией += с " DeviceCoherentAMD |"
273 Если ( value & MemoryPropertyFlagBits::eDeviceUncachedAMD )
274   Обновляет result операцией += с " DeviceUncachedAMD |"
275 Если ( value & MemoryPropertyFlagBits::eRdmaCapableNV )
276   Обновляет result операцией += с " RdmaCapableNV |"
278 Если ( result.size() > 1 )
279   Записывает в result.back() значение '}'
280 Иначе
281   Записывает в result значение "{}"
282 Возвращает result
```

<a id="sym-1981110"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 285 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(QueueFlags value)
```

Границы Ctags · строки 285–312

```
287 Объявляет — std::string result = "{";
288 Если ( value & QueueFlagBits::eGraphics )
289   Обновляет result операцией += с " Graphics |"
290 Если ( value & QueueFlagBits::eCompute )
291   Обновляет result операцией += с " Compute |"
292 Если ( value & QueueFlagBits::eTransfer )
293   Обновляет result операцией += с " Transfer |"
294 Если ( value & QueueFlagBits::eSparseBinding )
295   Обновляет result операцией += с " SparseBinding |"
296 Если ( value & QueueFlagBits::eProtected )
297   Обновляет result операцией += с " Protected |"
298 Если ( value & QueueFlagBits::eVideoDecodeKHR )
299   Обновляет result операцией += с " VideoDecodeKHR |"
300 Если ( value & QueueFlagBits::eVideoEncodeKHR )
301   Обновляет result операцией += с " VideoEncodeKHR |"
302 Если ( value & QueueFlagBits::eOpticalFlowNV )
303   Обновляет result операцией += с " OpticalFlowNV |"
304 Если ( value & QueueFlagBits::eDataGraphARM )
305   Обновляет result операцией += с " DataGraphARM |"
307 Если ( result.size() > 1 )
308   Записывает в result.back() значение '}'
309 Иначе
310   Записывает в result значение "{}"
311 Возвращает result
```

<a id="sym-1981111"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 314 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SampleCountFlags value)
```

Границы Ctags · строки 314–337

```
316 Объявляет — std::string result = "{";
317 Если ( value & SampleCountFlagBits::e1 )
318   Обновляет result операцией += с " 1 |"
319 Если ( value & SampleCountFlagBits::e2 )
320   Обновляет result операцией += с " 2 |"
321 Если ( value & SampleCountFlagBits::e4 )
322   Обновляет result операцией += с " 4 |"
323 Если ( value & SampleCountFlagBits::e8 )
324   Обновляет result операцией += с " 8 |"
325 Если ( value & SampleCountFlagBits::e16 )
326   Обновляет result операцией += с " 16 |"
327 Если ( value & SampleCountFlagBits::e32 )
328   Обновляет result операцией += с " 32 |"
329 Если ( value & SampleCountFlagBits::e64 )
330   Обновляет result операцией += с " 64 |"
332 Если ( result.size() > 1 )
333   Записывает в result.back() значение '}'
334 Иначе
335   Записывает в result значение "{}"
336 Возвращает result
```

<a id="sym-1981112"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 339 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceCreateFlags)
```

Границы Ctags · строки 339–342

```
341 Возвращает "{}"
```

<a id="sym-1981113"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 344 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DeviceQueueCreateFlags value)
```

Границы Ctags · строки 344–357

```
346 Объявляет — std::string result = "{";
347 Если ( value & DeviceQueueCreateFlagBits::eProtected )
348   Обновляет result операцией += с " Protected |"
349 Если ( value & DeviceQueueCreateFlagBits::eInternallySynchronizedKHR )
350   Обновляет result операцией += с " InternallySynchronizedKHR |"
352 Если ( result.size() > 1 )
353   Записывает в result.back() значение '}'
354 Иначе
355   Записывает в result значение "{}"
356 Возвращает result
```

<a id="sym-1981114"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 359 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineStageFlags value)
```

Границы Ctags · строки 359–420

```
361 Объявляет — std::string result = "{";
362 Если ( value & PipelineStageFlagBits::eTopOfPipe )
363   Обновляет result операцией += с " TopOfPipe |"
364 Если ( value & PipelineStageFlagBits::eDrawIndirect )
365   Обновляет result операцией += с " DrawIndirect |"
366 Если ( value & PipelineStageFlagBits::eVertexInput )
367   Обновляет result операцией += с " VertexInput |"
368 Если ( value & PipelineStageFlagBits::eVertexShader )
369   Обновляет result операцией += с " VertexShader |"
370 Если ( value & PipelineStageFlagBits::eTessellationControlShader )
371   Обновляет result операцией += с " TessellationControlShader |"
372 Если ( value & PipelineStageFlagBits::eTessellationEvaluationShader )
373   Обновляет result операцией += с " TessellationEvaluationShader |"
374 Если ( value & PipelineStageFlagBits::eGeometryShader )
375   Обновляет result операцией += с " GeometryShader |"
376 Если ( value & PipelineStageFlagBits::eFragmentShader )
377   Обновляет result операцией += с " FragmentShader |"
378 Если ( value & PipelineStageFlagBits::eEarlyFragmentTests )
379   Обновляет result операцией += с " EarlyFragmentTests |"
380 Если ( value & PipelineStageFlagBits::eLateFragmentTests )
381   Обновляет result операцией += с " LateFragmentTests |"
382 Если ( value & PipelineStageFlagBits::eColorAttachmentOutput )
383   Обновляет result операцией += с " ColorAttachmentOutput |"
384 Если ( value & PipelineStageFlagBits::eComputeShader )
385   Обновляет result операцией += с " ComputeShader |"
386 Если ( value & PipelineStageFlagBits::eTransfer )
387   Обновляет result операцией += с " Transfer |"
388 Если ( value & PipelineStageFlagBits::eBottomOfPipe )
389   Обновляет result операцией += с " BottomOfPipe |"
390 Если ( value & PipelineStageFlagBits::eHost )
391   Обновляет result операцией += с " Host |"
392 Если ( value & PipelineStageFlagBits::eAllGraphics )
393   Обновляет result операцией += с " AllGraphics |"
394 Если ( value & PipelineStageFlagBits::eAllCommands )
395   Обновляет result операцией += с " AllCommands |"
396 Если ( value & PipelineStageFlagBits::eTransformFeedbackEXT )
397   Обновляет result операцией += с " TransformFeedbackEXT |"
398 Если ( value & PipelineStageFlagBits::eConditionalRenderingEXT )
399   Обновляет result операцией += с " ConditionalRenderingEXT |"
400 Если ( value & PipelineStageFlagBits::eAccelerationStructureBuildKHR )
401   Обновляет result операцией += с " AccelerationStructureBuildKHR |"
402 Если ( value & PipelineStageFlagBits::eRayTracingShaderKHR )
403   Обновляет result операцией += с " RayTracingShaderKHR |"
404 Если ( value & PipelineStageFlagBits::eFragmentDensityProcessEXT )
405   Обновляет result операцией += с " FragmentDensityProcessEXT |"
406 Если ( value & PipelineStageFlagBits::eFragmentShadingRateAttachmentKHR )
407   Обновляет result операцией += с " FragmentShadingRateAttachmentKHR |"
408 Если ( value & PipelineStageFlagBits::eTaskShaderEXT )
409   Обновляет result операцией += с " TaskShaderEXT |"
410 Если ( value & PipelineStageFlagBits::eMeshShaderEXT )
411   Обновляет result операцией += с " MeshShaderEXT |"
412 Если ( value & PipelineStageFlagBits::eCommandPreprocessEXT )
413   Обновляет result операцией += с " CommandPreprocessEXT |"
415 Если ( result.size() > 1 )
416   Записывает в result.back() значение '}'
417 Иначе
418   Записывает в result значение "None"
419 Возвращает result
```

<a id="sym-1981115"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 422 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(MemoryMapFlags value)
```

Границы Ctags · строки 422–433

```
424 Объявляет — std::string result = "{";
425 Если ( value & MemoryMapFlagBits::ePlacedEXT )
426   Обновляет result операцией += с " PlacedEXT |"
428 Если ( result.size() > 1 )
429   Записывает в result.back() значение '}'
430 Иначе
431   Записывает в result значение "{}"
432 Возвращает result
```

<a id="sym-1981116"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 435 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ImageAspectFlags value)
```

Границы Ctags · строки 435–466

```
437 Объявляет — std::string result = "{";
438 Если ( value & ImageAspectFlagBits::eColor )
439   Обновляет result операцией += с " Color |"
440 Если ( value & ImageAspectFlagBits::eDepth )
441   Обновляет result операцией += с " Depth |"
442 Если ( value & ImageAspectFlagBits::eStencil )
443   Обновляет result операцией += с " Stencil |"
444 Если ( value & ImageAspectFlagBits::eMetadata )
445   Обновляет result операцией += с " Metadata |"
446 Если ( value & ImageAspectFlagBits::ePlane0 )
447   Обновляет result операцией += с " Plane0 |"
448 Если ( value & ImageAspectFlagBits::ePlane1 )
449   Обновляет result операцией += с " Plane1 |"
450 Если ( value & ImageAspectFlagBits::ePlane2 )
451   Обновляет result операцией += с " Plane2 |"
452 Если ( value & ImageAspectFlagBits::eMemoryPlane0EXT )
453   Обновляет result операцией += с " MemoryPlane0EXT |"
454 Если ( value & ImageAspectFlagBits::eMemoryPlane1EXT )
455   Обновляет result операцией += с " MemoryPlane1EXT |"
456 Если ( value & ImageAspectFlagBits::eMemoryPlane2EXT )
457   Обновляет result операцией += с " MemoryPlane2EXT |"
458 Если ( value & ImageAspectFlagBits::eMemoryPlane3EXT )
459   Обновляет result операцией += с " MemoryPlane3EXT |"
461 Если ( result.size() > 1 )
462   Записывает в result.back() значение '}'
463 Иначе
464   Записывает в result значение "None"
465 Возвращает result
```

<a id="sym-1981117"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 468 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SparseImageFormatFlags value)
```

Границы Ctags · строки 468–483

```
470 Объявляет — std::string result = "{";
471 Если ( value & SparseImageFormatFlagBits::eSingleMiptail )
472   Обновляет result операцией += с " SingleMiptail |"
473 Если ( value & SparseImageFormatFlagBits::eAlignedMipSize )
474   Обновляет result операцией += с " AlignedMipSize |"
475 Если ( value & SparseImageFormatFlagBits::eNonstandardBlockSize )
476   Обновляет result операцией += с " NonstandardBlockSize |"
478 Если ( result.size() > 1 )
479   Записывает в result.back() значение '}'
480 Иначе
481   Записывает в result значение "{}"
482 Возвращает result
```

<a id="sym-1981118"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 485 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SparseMemoryBindFlags value)
```

Границы Ctags · строки 485–496

```
487 Объявляет — std::string result = "{";
488 Если ( value & SparseMemoryBindFlagBits::eMetadata )
489   Обновляет result операцией += с " Metadata |"
491 Если ( result.size() > 1 )
492   Записывает в result.back() значение '}'
493 Иначе
494   Записывает в result значение "{}"
495 Возвращает result
```

<a id="sym-1981119"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 498 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(FenceCreateFlags value)
```

Границы Ctags · строки 498–509

```
500 Объявляет — std::string result = "{";
501 Если ( value & FenceCreateFlagBits::eSignaled )
502   Обновляет result операцией += с " Signaled |"
504 Если ( result.size() > 1 )
505   Записывает в result.back() значение '}'
506 Иначе
507   Записывает в result значение "{}"
508 Возвращает result
```

<a id="sym-1981120"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 511 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SemaphoreCreateFlags)
```

Границы Ctags · строки 511–514

```
513 Возвращает "{}"
```

<a id="sym-1981121"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 516 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(QueryPoolCreateFlags value)
```

Границы Ctags · строки 516–527

```
518 Объявляет — std::string result = "{";
519 Если ( value & QueryPoolCreateFlagBits::eResetKHR )
520   Обновляет result операцией += с " ResetKHR |"
522 Если ( result.size() > 1 )
523   Записывает в result.back() значение '}'
524 Иначе
525   Записывает в result значение "{}"
526 Возвращает result
```

<a id="sym-1981122"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 529 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(QueryResultFlags value)
```

Границы Ctags · строки 529–548

```
531 Объявляет — std::string result = "{";
532 Если ( value & QueryResultFlagBits::e64 )
533   Обновляет result операцией += с " 64 |"
534 Если ( value & QueryResultFlagBits::eWait )
535   Обновляет result операцией += с " Wait |"
536 Если ( value & QueryResultFlagBits::eWithAvailability )
537   Обновляет result операцией += с " WithAvailability |"
538 Если ( value & QueryResultFlagBits::ePartial )
539   Обновляет result операцией += с " Partial |"
540 Если ( value & QueryResultFlagBits::eWithStatusKHR )
541   Обновляет result операцией += с " WithStatusKHR |"
543 Если ( result.size() > 1 )
544   Записывает в result.back() значение '}'
545 Иначе
546   Записывает в result значение "{}"
547 Возвращает result
```

<a id="sym-1981123"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 550 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(BufferCreateFlags value)
```

Границы Ctags · строки 550–573

```
552 Объявляет — std::string result = "{";
553 Если ( value & BufferCreateFlagBits::eSparseBinding )
554   Обновляет result операцией += с " SparseBinding |"
555 Если ( value & BufferCreateFlagBits::eSparseResidency )
556   Обновляет result операцией += с " SparseResidency |"
557 Если ( value & BufferCreateFlagBits::eSparseAliased )
558   Обновляет result операцией += с " SparseAliased |"
559 Если ( value & BufferCreateFlagBits::eProtected )
560   Обновляет result операцией += с " Protected |"
561 Если ( value & BufferCreateFlagBits::eDeviceAddressCaptureReplay )
562   Обновляет result операцией += с " DeviceAddressCaptureReplay |"
563 Если ( value & BufferCreateFlagBits::eDescriptorBufferCaptureReplayEXT )
564   Обновляет result операцией += с " DescriptorBufferCaptureReplayEXT |"
565 Если ( value & BufferCreateFlagBits::eVideoProfileIndependentKHR )
566   Обновляет result операцией += с " VideoProfileIndependentKHR |"
568 Если ( result.size() > 1 )
569   Записывает в result.back() значение '}'
570 Иначе
571   Записывает в result значение "{}"
572 Возвращает result
```

<a id="sym-1981124"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 575 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(BufferUsageFlags value)
```

Границы Ctags · строки 575–642

```
577 Объявляет — std::string result = "{";
578 Если ( value & BufferUsageFlagBits::eTransferSrc )
579   Обновляет result операцией += с " TransferSrc |"
580 Если ( value & BufferUsageFlagBits::eTransferDst )
581   Обновляет result операцией += с " TransferDst |"
582 Если ( value & BufferUsageFlagBits::eUniformTexelBuffer )
583   Обновляет result операцией += с " UniformTexelBuffer |"
584 Если ( value & BufferUsageFlagBits::eStorageTexelBuffer )
585   Обновляет result операцией += с " StorageTexelBuffer |"
586 Если ( value & BufferUsageFlagBits::eUniformBuffer )
587   Обновляет result операцией += с " UniformBuffer |"
588 Если ( value & BufferUsageFlagBits::eStorageBuffer )
589   Обновляет result операцией += с " StorageBuffer |"
590 Если ( value & BufferUsageFlagBits::eIndexBuffer )
591   Обновляет result операцией += с " IndexBuffer |"
592 Если ( value & BufferUsageFlagBits::eVertexBuffer )
593   Обновляет result операцией += с " VertexBuffer |"
594 Если ( value & BufferUsageFlagBits::eIndirectBuffer )
595   Обновляет result операцией += с " IndirectBuffer |"
596 Если ( value & BufferUsageFlagBits::eShaderDeviceAddress )
597   Обновляет result операцией += с " ShaderDeviceAddress |"
598 Если ( value & BufferUsageFlagBits::eVideoDecodeSrcKHR )
599   Обновляет result операцией += с " VideoDecodeSrcKHR |"
600 Если ( value & BufferUsageFlagBits::eVideoDecodeDstKHR )
601   Обновляет result операцией += с " VideoDecodeDstKHR |"
602 Если ( value & BufferUsageFlagBits::eTransformFeedbackBufferEXT )
603   Обновляет result операцией += с " TransformFeedbackBufferEXT |"
604 Если ( value & BufferUsageFlagBits::eTransformFeedbackCounterBufferEXT )
605   Обновляет result операцией += с " TransformFeedbackCounterBufferEXT |"
606 Если ( value & BufferUsageFlagBits::eConditionalRenderingEXT )
607   Обновляет result операцией += с " ConditionalRenderingEXT |"
608 Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
609   Если ( value & BufferUsageFlagBits::eExecutionGraphScratchAMDX )
610     Обновляет result операцией += с " ExecutionGraphScratchAMDX |"
612 Если ( value & BufferUsageFlagBits::eDescriptorHeapEXT )
613   Обновляет result операцией += с " DescriptorHeapEXT |"
614 Если ( value & BufferUsageFlagBits::eAccelerationStructureBuildInputReadOnlyKHR )
615   Обновляет result операцией += с " AccelerationStructureBuildInputReadOnlyKHR |"
616 Если ( value & BufferUsageFlagBits::eAccelerationStructureStorageKHR )
617   Обновляет result операцией += с " AccelerationStructureStorageKHR |"
618 Если ( value & BufferUsageFlagBits::eShaderBindingTableKHR )
619   Обновляет result операцией += с " ShaderBindingTableKHR |"
620 Если ( value & BufferUsageFlagBits::eVideoEncodeDstKHR )
621   Обновляет result операцией += с " VideoEncodeDstKHR |"
622 Если ( value & BufferUsageFlagBits::eVideoEncodeSrcKHR )
623   Обновляет result операцией += с " VideoEncodeSrcKHR |"
624 Если ( value & BufferUsageFlagBits::eSamplerDescriptorBufferEXT )
625   Обновляет result операцией += с " SamplerDescriptorBufferEXT |"
626 Если ( value & BufferUsageFlagBits::eResourceDescriptorBufferEXT )
627   Обновляет result операцией += с " ResourceDescriptorBufferEXT |"
628 Если ( value & BufferUsageFlagBits::ePushDescriptorsDescriptorBufferEXT )
629   Обновляет result операцией += с " PushDescriptorsDescriptorBufferEXT |"
630 Если ( value & BufferUsageFlagBits::eMicromapBuildInputReadOnlyEXT )
631   Обновляет result операцией += с " MicromapBuildInputReadOnlyEXT |"
632 Если ( value & BufferUsageFlagBits::eMicromapStorageEXT )
633   Обновляет result операцией += с " MicromapStorageEXT |"
634 Если ( value & BufferUsageFlagBits::eTileMemoryQCOM )
635   Обновляет result операцией += с " TileMemoryQCOM |"
637 Если ( result.size() > 1 )
638   Записывает в result.back() значение '}'
639 Иначе
640   Записывает в result значение "{}"
641 Возвращает result
```

<a id="sym-1981125"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 644 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ImageViewCreateFlags value)
```

Границы Ctags · строки 644–659

```
646 Объявляет — std::string result = "{";
647 Если ( value & ImageViewCreateFlagBits::eFragmentDensityMapDynamicEXT )
648   Обновляет result операцией += с " FragmentDensityMapDynamicEXT |"
649 Если ( value & ImageViewCreateFlagBits::eDescriptorBufferCaptureReplayEXT )
650   Обновляет result операцией += с " DescriptorBufferCaptureReplayEXT |"
651 Если ( value & ImageViewCreateFlagBits::eFragmentDensityMapDeferredEXT )
652   Обновляет result операцией += с " FragmentDensityMapDeferredEXT |"
654 Если ( result.size() > 1 )
655   Записывает в result.back() значение '}'
656 Иначе
657   Записывает в result значение "{}"
658 Возвращает result
```

<a id="sym-1981126"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 661 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(AccessFlags value)
```

Границы Ctags · строки 661–726

```
663 Объявляет — std::string result = "{";
664 Если ( value & AccessFlagBits::eIndirectCommandRead )
665   Обновляет result операцией += с " IndirectCommandRead |"
666 Если ( value & AccessFlagBits::eIndexRead )
667   Обновляет result операцией += с " IndexRead |"
668 Если ( value & AccessFlagBits::eVertexAttributeRead )
669   Обновляет result операцией += с " VertexAttributeRead |"
670 Если ( value & AccessFlagBits::eUniformRead )
671   Обновляет result операцией += с " UniformRead |"
672 Если ( value & AccessFlagBits::eInputAttachmentRead )
673   Обновляет result операцией += с " InputAttachmentRead |"
674 Если ( value & AccessFlagBits::eShaderRead )
675   Обновляет result операцией += с " ShaderRead |"
676 Если ( value & AccessFlagBits::eShaderWrite )
677   Обновляет result операцией += с " ShaderWrite |"
678 Если ( value & AccessFlagBits::eColorAttachmentRead )
679   Обновляет result операцией += с " ColorAttachmentRead |"
680 Если ( value & AccessFlagBits::eColorAttachmentWrite )
681   Обновляет result операцией += с " ColorAttachmentWrite |"
682 Если ( value & AccessFlagBits::eDepthStencilAttachmentRead )
683   Обновляет result операцией += с " DepthStencilAttachmentRead |"
684 Если ( value & AccessFlagBits::eDepthStencilAttachmentWrite )
685   Обновляет result операцией += с " DepthStencilAttachmentWrite |"
686 Если ( value & AccessFlagBits::eTransferRead )
687   Обновляет result операцией += с " TransferRead |"
688 Если ( value & AccessFlagBits::eTransferWrite )
689   Обновляет result операцией += с " TransferWrite |"
690 Если ( value & AccessFlagBits::eHostRead )
691   Обновляет result операцией += с " HostRead |"
692 Если ( value & AccessFlagBits::eHostWrite )
693   Обновляет result операцией += с " HostWrite |"
694 Если ( value & AccessFlagBits::eMemoryRead )
695   Обновляет result операцией += с " MemoryRead |"
696 Если ( value & AccessFlagBits::eMemoryWrite )
697   Обновляет result операцией += с " MemoryWrite |"
698 Если ( value & AccessFlagBits::eTransformFeedbackWriteEXT )
699   Обновляет result операцией += с " TransformFeedbackWriteEXT |"
700 Если ( value & AccessFlagBits::eTransformFeedbackCounterReadEXT )
701   Обновляет result операцией += с " TransformFeedbackCounterReadEXT |"
702 Если ( value & AccessFlagBits::eTransformFeedbackCounterWriteEXT )
703   Обновляет result операцией += с " TransformFeedbackCounterWriteEXT |"
704 Если ( value & AccessFlagBits::eConditionalRenderingReadEXT )
705   Обновляет result операцией += с " ConditionalRenderingReadEXT |"
706 Если ( value & AccessFlagBits::eColorAttachmentReadNoncoherentEXT )
707   Обновляет result операцией += с " ColorAttachmentReadNoncoherentEXT |"
708 Если ( value & AccessFlagBits::eAccelerationStructureReadKHR )
709   Обновляет result операцией += с " AccelerationStructureReadKHR |"
710 Если ( value & AccessFlagBits::eAccelerationStructureWriteKHR )
711   Обновляет result операцией += с " AccelerationStructureWriteKHR |"
712 Если ( value & AccessFlagBits::eFragmentDensityMapReadEXT )
713   Обновляет result операцией += с " FragmentDensityMapReadEXT |"
714 Если ( value & AccessFlagBits::eFragmentShadingRateAttachmentReadKHR )
715   Обновляет result операцией += с " FragmentShadingRateAttachmentReadKHR |"
716 Если ( value & AccessFlagBits::eCommandPreprocessReadEXT )
717   Обновляет result операцией += с " CommandPreprocessReadEXT |"
718 Если ( value & AccessFlagBits::eCommandPreprocessWriteEXT )
719   Обновляет result операцией += с " CommandPreprocessWriteEXT |"
721 Если ( result.size() > 1 )
722   Записывает в result.back() значение '}'
723 Иначе
724   Записывает в result значение "None"
725 Возвращает result
```

<a id="sym-1981127"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 728 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DependencyFlags value)
```

Границы Ctags · строки 728–749

```
730 Объявляет — std::string result = "{";
731 Если ( value & DependencyFlagBits::eByRegion )
732   Обновляет result операцией += с " ByRegion |"
733 Если ( value & DependencyFlagBits::eDeviceGroup )
734   Обновляет result операцией += с " DeviceGroup |"
735 Если ( value & DependencyFlagBits::eViewLocal )
736   Обновляет result операцией += с " ViewLocal |"
737 Если ( value & DependencyFlagBits::eFeedbackLoopEXT )
738   Обновляет result операцией += с " FeedbackLoopEXT |"
739 Если ( value & DependencyFlagBits::eQueueFamilyOwnershipTransferUseAllStagesKHR )
740   Обновляет result операцией += с " QueueFamilyOwnershipTransferUseAllStagesKHR |"
741 Если ( value & DependencyFlagBits::eAsymmetricEventKHR )
742   Обновляет result операцией += с " AsymmetricEventKHR |"
744 Если ( result.size() > 1 )
745   Записывает в result.back() значение '}'
746 Иначе
747   Записывает в result значение "{}"
748 Возвращает result
```

<a id="sym-1981128"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 751 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(CommandPoolCreateFlags value)
```

Границы Ctags · строки 751–766

```
753 Объявляет — std::string result = "{";
754 Если ( value & CommandPoolCreateFlagBits::eTransient )
755   Обновляет result операцией += с " Transient |"
756 Если ( value & CommandPoolCreateFlagBits::eResetCommandBuffer )
757   Обновляет result операцией += с " ResetCommandBuffer |"
758 Если ( value & CommandPoolCreateFlagBits::eProtected )
759   Обновляет result операцией += с " Protected |"
761 Если ( result.size() > 1 )
762   Записывает в result.back() значение '}'
763 Иначе
764   Записывает в result значение "{}"
765 Возвращает result
```

<a id="sym-1981129"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 768 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(CommandPoolResetFlags value)
```

Границы Ctags · строки 768–779

```
770 Объявляет — std::string result = "{";
771 Если ( value & CommandPoolResetFlagBits::eReleaseResources )
772   Обновляет result операцией += с " ReleaseResources |"
774 Если ( result.size() > 1 )
775   Записывает в result.back() значение '}'
776 Иначе
777   Записывает в result значение "{}"
778 Возвращает result
```

<a id="sym-1981130"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 781 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(CommandBufferResetFlags value)
```

Границы Ctags · строки 781–792

```
783 Объявляет — std::string result = "{";
784 Если ( value & CommandBufferResetFlagBits::eReleaseResources )
785   Обновляет result операцией += с " ReleaseResources |"
787 Если ( result.size() > 1 )
788   Записывает в result.back() значение '}'
789 Иначе
790   Записывает в result значение "{}"
791 Возвращает result
```

<a id="sym-1981131"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 794 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(CommandBufferUsageFlags value)
```

Границы Ctags · строки 794–809

```
796 Объявляет — std::string result = "{";
797 Если ( value & CommandBufferUsageFlagBits::eOneTimeSubmit )
798   Обновляет result операцией += с " OneTimeSubmit |"
799 Если ( value & CommandBufferUsageFlagBits::eRenderPassContinue )
800   Обновляет result операцией += с " RenderPassContinue |"
801 Если ( value & CommandBufferUsageFlagBits::eSimultaneousUse )
802   Обновляет result операцией += с " SimultaneousUse |"
804 Если ( result.size() > 1 )
805   Записывает в result.back() значение '}'
806 Иначе
807   Записывает в result значение "{}"
808 Возвращает result
```

<a id="sym-1981132"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 811 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(QueryControlFlags value)
```

Границы Ctags · строки 811–822

```
813 Объявляет — std::string result = "{";
814 Если ( value & QueryControlFlagBits::ePrecise )
815   Обновляет result операцией += с " Precise |"
817 Если ( result.size() > 1 )
818   Записывает в result.back() значение '}'
819 Иначе
820   Записывает в result значение "{}"
821 Возвращает result
```

<a id="sym-1981133"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 824 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(EventCreateFlags value)
```

Границы Ctags · строки 824–835

```
826 Объявляет — std::string result = "{";
827 Если ( value & EventCreateFlagBits::eDeviceOnly )
828   Обновляет result операцией += с " DeviceOnly |"
830 Если ( result.size() > 1 )
831   Записывает в result.back() значение '}'
832 Иначе
833   Записывает в result значение "{}"
834 Возвращает result
```

<a id="sym-1981134"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 837 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BufferViewCreateFlags)
```

Границы Ctags · строки 837–840

```
839 Возвращает "{}"
```

<a id="sym-1981135"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 842 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderModuleCreateFlags)
```

Границы Ctags · строки 842–845

```
844 Возвращает "{}"
```

<a id="sym-1981136"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 847 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCacheCreateFlags value)
```

Границы Ctags · строки 847–860

```
849 Объявляет — std::string result = "{";
850 Если ( value & PipelineCacheCreateFlagBits::eExternallySynchronized )
851   Обновляет result операцией += с " ExternallySynchronized |"
852 Если ( value & PipelineCacheCreateFlagBits::eInternallySynchronizedMergeKHR )
853   Обновляет result операцией += с " InternallySynchronizedMergeKHR |"
855 Если ( result.size() > 1 )
856   Записывает в result.back() значение '}'
857 Иначе
858   Записывает в result значение "{}"
859 Возвращает result
```

<a id="sym-1981137"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 862 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCreateFlags value)
```

Границы Ctags · строки 862–935

```
864 Объявляет — std::string result = "{";
865 Если ( value & PipelineCreateFlagBits::eDisableOptimization )
866   Обновляет result операцией += с " DisableOptimization |"
867 Если ( value & PipelineCreateFlagBits::eAllowDerivatives )
868   Обновляет result операцией += с " AllowDerivatives |"
869 Если ( value & PipelineCreateFlagBits::eDerivative )
870   Обновляет result операцией += с " Derivative |"
871 Если ( value & PipelineCreateFlagBits::eDispatchBase )
872   Обновляет result операцией += с " DispatchBase |"
873 Если ( value & PipelineCreateFlagBits::eViewIndexFromDeviceIndex )
874   Обновляет result операцией += с " ViewIndexFromDeviceIndex |"
875 Если ( value & PipelineCreateFlagBits::eFailOnPipelineCompileRequired )
876   Обновляет result операцией += с " FailOnPipelineCompileRequired |"
877 Если ( value & PipelineCreateFlagBits::eEarlyReturnOnFailure )
878   Обновляет result операцией += с " EarlyReturnOnFailure |"
879 Если ( value & PipelineCreateFlagBits::eNoProtectedAccess )
880   Обновляет result операцией += с " NoProtectedAccess |"
881 Если ( value & PipelineCreateFlagBits::eProtectedAccessOnly )
882   Обновляет result операцией += с " ProtectedAccessOnly |"
883 Если ( value & PipelineCreateFlagBits::eRayTracingNoNullAnyHitShadersKHR )
884   Обновляет result операцией += с " RayTracingNoNullAnyHitShadersKHR |"
885 Если ( value & PipelineCreateFlagBits::eRayTracingNoNullClosestHitShadersKHR )
886   Обновляет result операцией += с " RayTracingNoNullClosestHitShadersKHR |"
887 Если ( value & PipelineCreateFlagBits::eRayTracingNoNullMissShadersKHR )
888   Обновляет result операцией += с " RayTracingNoNullMissShadersKHR |"
889 Если ( value & PipelineCreateFlagBits::eRayTracingNoNullIntersectionShadersKHR )
890   Обновляет result операцией += с " RayTracingNoNullIntersectionShadersKHR |"
891 Если ( value & PipelineCreateFlagBits::eRayTracingSkipTrianglesKHR )
892   Обновляет result операцией += с " RayTracingSkipTrianglesKHR |"
893 Если ( value & PipelineCreateFlagBits::eRayTracingSkipAabbsKHR )
894   Обновляет result операцией += с " RayTracingSkipAabbsKHR |"
895 Если ( value & PipelineCreateFlagBits::eRayTracingShaderGroupHandleCaptureReplayKHR )
896   Обновляет result операцией += с " RayTracingShaderGroupHandleCaptureReplayKHR |"
897 Если ( value & PipelineCreateFlagBits::eDeferCompileNV )
898   Обновляет result операцией += с " DeferCompileNV |"
899 Если ( value & PipelineCreateFlagBits::eRenderingFragmentDensityMapAttachmentEXT )
900   Обновляет result операцией += с " RenderingFragmentDensityMapAttachmentEXT |"
901 Если ( value & PipelineCreateFlagBits::eRenderingFragmentShadingRateAttachmentKHR )
902   Обновляет result операцией += с " RenderingFragmentShadingRateAttachmentKHR |"
903 Если ( value & PipelineCreateFlagBits::eCaptureStatisticsKHR )
904   Обновляет result операцией += с " CaptureStatisticsKHR |"
905 Если ( value & PipelineCreateFlagBits::eCaptureInternalRepresentationsKHR )
906   Обновляет result операцией += с " CaptureInternalRepresentationsKHR |"
907 Если ( value & PipelineCreateFlagBits::eIndirectBindableNV )
908   Обновляет result операцией += с " IndirectBindableNV |"
909 Если ( value & PipelineCreateFlagBits::eLibraryKHR )
910   Обновляет result операцией += с " LibraryKHR |"
911 Если ( value & PipelineCreateFlagBits::eDescriptorBufferEXT )
912   Обновляет result операцией += с " DescriptorBufferEXT |"
913 Если ( value & PipelineCreateFlagBits::eRetainLinkTimeOptimizationInfoEXT )
914   Обновляет result операцией += с " RetainLinkTimeOptimizationInfoEXT |"
915 Если ( value & PipelineCreateFlagBits::eLinkTimeOptimizationEXT )
916   Обновляет result операцией += с " LinkTimeOptimizationEXT |"
917 Если ( value & PipelineCreateFlagBits::eRayTracingAllowMotionNV )
918   Обновляет result операцией += с " RayTracingAllowMotionNV |"
919 Если ( value & PipelineCreateFlagBits::eColorAttachmentFeedbackLoopEXT )
920   Обновляет result операцией += с " ColorAttachmentFeedbackLoopEXT |"
921 Если ( value & PipelineCreateFlagBits::eDepthStencilAttachmentFeedbackLoopEXT )
922   Обновляет result операцией += с " DepthStencilAttachmentFeedbackLoopEXT |"
923 Если ( value & PipelineCreateFlagBits::eRayTracingOpacityMicromapEXT )
924   Обновляет result операцией += с " RayTracingOpacityMicromapEXT |"
925 Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
926   Если ( value & PipelineCreateFlagBits::eRayTracingDisplacementMicromapNV )
927     Обновляет result операцией += с " RayTracingDisplacementMicromapNV |"
930 Если ( result.size() > 1 )
931   Записывает в result.back() значение '}'
932 Иначе
933   Записывает в result значение "{}"
934 Возвращает result
```

<a id="sym-1981138"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 937 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineLayoutCreateFlags value)
```

Границы Ctags · строки 937–948

```
939 Объявляет — std::string result = "{";
940 Если ( value & PipelineLayoutCreateFlagBits::eIndependentSetsEXT )
941   Обновляет result операцией += с " IndependentSetsEXT |"
943 Если ( result.size() > 1 )
944   Записывает в result.back() значение '}'
945 Иначе
946   Записывает в result значение "{}"
947 Возвращает result
```

<a id="sym-1981139"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 950 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineShaderStageCreateFlags value)
```

Границы Ctags · строки 950–963

```
952 Объявляет — std::string result = "{";
953 Если ( value & PipelineShaderStageCreateFlagBits::eAllowVaryingSubgroupSize )
954   Обновляет result операцией += с " AllowVaryingSubgroupSize |"
955 Если ( value & PipelineShaderStageCreateFlagBits::eRequireFullSubgroups )
956   Обновляет result операцией += с " RequireFullSubgroups |"
958 Если ( result.size() > 1 )
959   Записывает в result.back() значение '}'
960 Иначе
961   Записывает в result значение "{}"
962 Возвращает result
```

<a id="sym-1981140"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 965 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ShaderStageFlags value)
```

Границы Ctags · строки 965–1006

```
967 Объявляет — std::string result = "{";
968 Если ( value & ShaderStageFlagBits::eVertex )
969   Обновляет result операцией += с " Vertex |"
970 Если ( value & ShaderStageFlagBits::eTessellationControl )
971   Обновляет result операцией += с " TessellationControl |"
972 Если ( value & ShaderStageFlagBits::eTessellationEvaluation )
973   Обновляет result операцией += с " TessellationEvaluation |"
974 Если ( value & ShaderStageFlagBits::eGeometry )
975   Обновляет result операцией += с " Geometry |"
976 Если ( value & ShaderStageFlagBits::eFragment )
977   Обновляет result операцией += с " Fragment |"
978 Если ( value & ShaderStageFlagBits::eCompute )
979   Обновляет result операцией += с " Compute |"
980 Если ( value & ShaderStageFlagBits::eRaygenKHR )
981   Обновляет result операцией += с " RaygenKHR |"
982 Если ( value & ShaderStageFlagBits::eAnyHitKHR )
983   Обновляет result операцией += с " AnyHitKHR |"
984 Если ( value & ShaderStageFlagBits::eClosestHitKHR )
985   Обновляет result операцией += с " ClosestHitKHR |"
986 Если ( value & ShaderStageFlagBits::eMissKHR )
987   Обновляет result операцией += с " MissKHR |"
988 Если ( value & ShaderStageFlagBits::eIntersectionKHR )
989   Обновляет result операцией += с " IntersectionKHR |"
990 Если ( value & ShaderStageFlagBits::eCallableKHR )
991   Обновляет result операцией += с " CallableKHR |"
992 Если ( value & ShaderStageFlagBits::eTaskEXT )
993   Обновляет result операцией += с " TaskEXT |"
994 Если ( value & ShaderStageFlagBits::eMeshEXT )
995   Обновляет result операцией += с " MeshEXT |"
996 Если ( value & ShaderStageFlagBits::eSubpassShadingHUAWEI )
997   Обновляет result операцией += с " SubpassShadingHUAWEI |"
998 Если ( value & ShaderStageFlagBits::eClusterCullingHUAWEI )
999   Обновляет result операцией += с " ClusterCullingHUAWEI |"
1001 Если ( result.size() > 1 )
1002   Записывает в result.back() значение '}'
1003 Иначе
1004   Записывает в result значение "{}"
1005 Возвращает result
```

<a id="sym-1981141"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1008 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SamplerCreateFlags value)
```

Границы Ctags · строки 1008–1027

```
1010 Объявляет — std::string result = "{";
1011 Если ( value & SamplerCreateFlagBits::eSubsampledEXT )
1012   Обновляет result операцией += с " SubsampledEXT |"
1013 Если ( value & SamplerCreateFlagBits::eSubsampledCoarseReconstructionEXT )
1014   Обновляет result операцией += с " SubsampledCoarseReconstructionEXT |"
1015 Если ( value & SamplerCreateFlagBits::eDescriptorBufferCaptureReplayEXT )
1016   Обновляет result операцией += с " DescriptorBufferCaptureReplayEXT |"
1017 Если ( value & SamplerCreateFlagBits::eNonSeamlessCubeMapEXT )
1018   Обновляет result операцией += с " NonSeamlessCubeMapEXT |"
1019 Если ( value & SamplerCreateFlagBits::eImageProcessingQCOM )
1020   Обновляет result операцией += с " ImageProcessingQCOM |"
1022 Если ( result.size() > 1 )
1023   Записывает в result.back() значение '}'
1024 Иначе
1025   Записывает в result значение "{}"
1026 Возвращает result
```

<a id="sym-1981142"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1029 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorPoolCreateFlags value)
```

Границы Ctags · строки 1029–1048

```
1031 Объявляет — std::string result = "{";
1032 Если ( value & DescriptorPoolCreateFlagBits::eFreeDescriptorSet )
1033   Обновляет result операцией += с " FreeDescriptorSet |"
1034 Если ( value & DescriptorPoolCreateFlagBits::eUpdateAfterBind )
1035   Обновляет result операцией += с " UpdateAfterBind |"
1036 Если ( value & DescriptorPoolCreateFlagBits::eHostOnlyEXT )
1037   Обновляет result операцией += с " HostOnlyEXT |"
1038 Если ( value & DescriptorPoolCreateFlagBits::eAllowOverallocationSetsNV )
1039   Обновляет result операцией += с " AllowOverallocationSetsNV |"
1040 Если ( value & DescriptorPoolCreateFlagBits::eAllowOverallocationPoolsNV )
1041   Обновляет result операцией += с " AllowOverallocationPoolsNV |"
1043 Если ( result.size() > 1 )
1044   Записывает в result.back() значение '}'
1045 Иначе
1046   Записывает в result значение "{}"
1047 Возвращает result
```

<a id="sym-1981143"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1050 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorPoolResetFlags)
```

Границы Ctags · строки 1050–1053

```
1052 Возвращает "{}"
```

<a id="sym-1981144"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1055 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorSetLayoutCreateFlags value)
```

Границы Ctags · строки 1055–1078

```
1057 Объявляет — std::string result = "{";
1058 Если ( value & DescriptorSetLayoutCreateFlagBits::eUpdateAfterBindPool )
1059   Обновляет result операцией += с " UpdateAfterBindPool |"
1060 Если ( value & DescriptorSetLayoutCreateFlagBits::ePushDescriptor )
1061   Обновляет result операцией += с " PushDescriptor |"
1062 Если ( value & DescriptorSetLayoutCreateFlagBits::eDescriptorBufferEXT )
1063   Обновляет result операцией += с " DescriptorBufferEXT |"
1064 Если ( value & DescriptorSetLayoutCreateFlagBits::eEmbeddedImmutableSamplersEXT )
1065   Обновляет result операцией += с " EmbeddedImmutableSamplersEXT |"
1066 Если ( value & DescriptorSetLayoutCreateFlagBits::eIndirectBindableNV )
1067   Обновляет result операцией += с " IndirectBindableNV |"
1068 Если ( value & DescriptorSetLayoutCreateFlagBits::eHostOnlyPoolEXT )
1069   Обновляет result операцией += с " HostOnlyPoolEXT |"
1070 Если ( value & DescriptorSetLayoutCreateFlagBits::ePerStageNV )
1071   Обновляет result операцией += с " PerStageNV |"
1073 Если ( result.size() > 1 )
1074   Записывает в result.back() значение '}'
1075 Иначе
1076   Записывает в result значение "{}"
1077 Возвращает result
```

<a id="sym-1981145"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1080 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(QueryPipelineStatisticFlags value)
```

Границы Ctags · строки 1080–1117

```
1082 Объявляет — std::string result = "{";
1083 Если ( value & QueryPipelineStatisticFlagBits::eInputAssemblyVertices )
1084   Обновляет result операцией += с " InputAssemblyVertices |"
1085 Если ( value & QueryPipelineStatisticFlagBits::eInputAssemblyPrimitives )
1086   Обновляет result операцией += с " InputAssemblyPrimitives |"
1087 Если ( value & QueryPipelineStatisticFlagBits::eVertexShaderInvocations )
1088   Обновляет result операцией += с " VertexShaderInvocations |"
1089 Если ( value & QueryPipelineStatisticFlagBits::eGeometryShaderInvocations )
1090   Обновляет result операцией += с " GeometryShaderInvocations |"
1091 Если ( value & QueryPipelineStatisticFlagBits::eGeometryShaderPrimitives )
1092   Обновляет result операцией += с " GeometryShaderPrimitives |"
1093 Если ( value & QueryPipelineStatisticFlagBits::eClippingInvocations )
1094   Обновляет result операцией += с " ClippingInvocations |"
1095 Если ( value & QueryPipelineStatisticFlagBits::eClippingPrimitives )
1096   Обновляет result операцией += с " ClippingPrimitives |"
1097 Если ( value & QueryPipelineStatisticFlagBits::eFragmentShaderInvocations )
1098   Обновляет result операцией += с " FragmentShaderInvocations |"
1099 Если ( value & QueryPipelineStatisticFlagBits::eTessellationControlShaderPatches )
1100   Обновляет result операцией += с " TessellationControlShaderPatches |"
1101 Если ( value & QueryPipelineStatisticFlagBits::eTessellationEvaluationShaderInvocations )
1102   Обновляет result операцией += с " TessellationEvaluationShaderInvocations |"
1103 Если ( value & QueryPipelineStatisticFlagBits::eComputeShaderInvocations )
1104   Обновляет result операцией += с " ComputeShaderInvocations |"
1105 Если ( value & QueryPipelineStatisticFlagBits::eTaskShaderInvocationsEXT )
1106   Обновляет result операцией += с " TaskShaderInvocationsEXT |"
1107 Если ( value & QueryPipelineStatisticFlagBits::eMeshShaderInvocationsEXT )
1108   Обновляет result операцией += с " MeshShaderInvocationsEXT |"
1109 Если ( value & QueryPipelineStatisticFlagBits::eClusterCullingShaderInvocationsHUAWEI )
1110   Обновляет result операцией += с " ClusterCullingShaderInvocationsHUAWEI |"
1112 Если ( result.size() > 1 )
1113   Записывает в result.back() значение '}'
1114 Иначе
1115   Записывает в result значение "{}"
1116 Возвращает result
```

<a id="sym-1981146"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1119 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ColorComponentFlags value)
```

Границы Ctags · строки 1119–1136

```
1121 Объявляет — std::string result = "{";
1122 Если ( value & ColorComponentFlagBits::eR )
1123   Обновляет result операцией += с " R |"
1124 Если ( value & ColorComponentFlagBits::eG )
1125   Обновляет result операцией += с " G |"
1126 Если ( value & ColorComponentFlagBits::eB )
1127   Обновляет result операцией += с " B |"
1128 Если ( value & ColorComponentFlagBits::eA )
1129   Обновляет result операцией += с " A |"
1131 Если ( result.size() > 1 )
1132   Записывает в result.back() значение '}'
1133 Иначе
1134   Записывает в result значение "{}"
1135 Возвращает result
```

<a id="sym-1981147"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1138 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(CullModeFlags value)
```

Границы Ctags · строки 1138–1151

```
1140 Объявляет — std::string result = "{";
1141 Если ( value & CullModeFlagBits::eFront )
1142   Обновляет result операцией += с " Front |"
1143 Если ( value & CullModeFlagBits::eBack )
1144   Обновляет result операцией += с " Back |"
1146 Если ( result.size() > 1 )
1147   Записывает в result.back() значение '}'
1148 Иначе
1149   Записывает в result значение "None"
1150 Возвращает result
```

<a id="sym-1981148"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1153 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineColorBlendStateCreateFlags value)
```

Границы Ctags · строки 1153–1164

```
1155 Объявляет — std::string result = "{";
1156 Если ( value & PipelineColorBlendStateCreateFlagBits::eRasterizationOrderAttachmentAccessEXT )
1157   Обновляет result операцией += с " RasterizationOrderAttachmentAccessEXT |"
1159 Если ( result.size() > 1 )
1160   Записывает в result.back() значение '}'
1161 Иначе
1162   Записывает в result значение "{}"
1163 Возвращает result
```

<a id="sym-1981149"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1166 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineDepthStencilStateCreateFlags value)
```

Границы Ctags · строки 1166–1179

```
1168 Объявляет — std::string result = "{";
1169 Если ( value & PipelineDepthStencilStateCreateFlagBits::eRasterizationOrderAttachmentDepthAccessEXT )
1170   Обновляет result операцией += с " RasterizationOrderAttachmentDepthAccessEXT |"
1171 Если ( value & PipelineDepthStencilStateCreateFlagBits::eRasterizationOrderAttachmentStencilAccessEXT )
1172   Обновляет result операцией += с " RasterizationOrderAttachmentStencilAccessEXT |"
1174 Если ( result.size() > 1 )
1175   Записывает в result.back() значение '}'
1176 Иначе
1177   Записывает в result значение "{}"
1178 Возвращает result
```

<a id="sym-1981150"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1181 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineDynamicStateCreateFlags)
```

Границы Ctags · строки 1181–1184

```
1183 Возвращает "{}"
```

<a id="sym-1981151"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1186 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineInputAssemblyStateCreateFlags)
```

Границы Ctags · строки 1186–1189

```
1188 Возвращает "{}"
```

<a id="sym-1981152"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1191 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineMultisampleStateCreateFlags)
```

Границы Ctags · строки 1191–1194

```
1193 Возвращает "{}"
```

<a id="sym-1981153"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1196 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationStateCreateFlags)
```

Границы Ctags · строки 1196–1199

```
1198 Возвращает "{}"
```

<a id="sym-1981154"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1201 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineTessellationStateCreateFlags)
```

Границы Ctags · строки 1201–1204

```
1203 Возвращает "{}"
```

<a id="sym-1981155"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1206 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineVertexInputStateCreateFlags)
```

Границы Ctags · строки 1206–1209

```
1208 Возвращает "{}"
```

<a id="sym-1981156"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1211 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineViewportStateCreateFlags)
```

Границы Ctags · строки 1211–1214

```
1213 Возвращает "{}"
```

<a id="sym-1981157"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1216 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(AttachmentDescriptionFlags value)
```

Границы Ctags · строки 1216–1231

```
1218 Объявляет — std::string result = "{";
1219 Если ( value & AttachmentDescriptionFlagBits::eMayAlias )
1220   Обновляет result операцией += с " MayAlias |"
1221 Если ( value & AttachmentDescriptionFlagBits::eResolveSkipTransferFunctionKHR )
1222   Обновляет result операцией += с " ResolveSkipTransferFunctionKHR |"
1223 Если ( value & AttachmentDescriptionFlagBits::eResolveEnableTransferFunctionKHR )
1224   Обновляет result операцией += с " ResolveEnableTransferFunctionKHR |"
1226 Если ( result.size() > 1 )
1227   Записывает в result.back() значение '}'
1228 Иначе
1229   Записывает в result значение "{}"
1230 Возвращает result
```

<a id="sym-1981158"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1233 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(FramebufferCreateFlags value)
```

Границы Ctags · строки 1233–1244

```
1235 Объявляет — std::string result = "{";
1236 Если ( value & FramebufferCreateFlagBits::eImageless )
1237   Обновляет result операцией += с " Imageless |"
1239 Если ( result.size() > 1 )
1240   Записывает в result.back() значение '}'
1241 Иначе
1242   Записывает в result значение "{}"
1243 Возвращает result
```

<a id="sym-1981159"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1246 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(RenderPassCreateFlags value)
```

Границы Ctags · строки 1246–1259

```
1248 Объявляет — std::string result = "{";
1249 Если ( value & RenderPassCreateFlagBits::eTransformQCOM )
1250   Обновляет result операцией += с " TransformQCOM |"
1251 Если ( value & RenderPassCreateFlagBits::ePerLayerFragmentDensityVALVE )
1252   Обновляет result операцией += с " PerLayerFragmentDensityVALVE |"
1254 Если ( result.size() > 1 )
1255   Записывает в result.back() значение '}'
1256 Иначе
1257   Записывает в result значение "{}"
1258 Возвращает result
```

<a id="sym-1981160"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1261 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SubpassDescriptionFlags value)
```

Границы Ctags · строки 1261–1288

```
1263 Объявляет — std::string result = "{";
1264 Если ( value & SubpassDescriptionFlagBits::ePerViewAttributesNVX )
1265   Обновляет result операцией += с " PerViewAttributesNVX |"
1266 Если ( value & SubpassDescriptionFlagBits::ePerViewPositionXOnlyNVX )
1267   Обновляет result операцией += с " PerViewPositionXOnlyNVX |"
1268 Если ( value & SubpassDescriptionFlagBits::eTileShadingApronQCOM )
1269   Обновляет result операцией += с " TileShadingApronQCOM |"
1270 Если ( value & SubpassDescriptionFlagBits::eRasterizationOrderAttachmentColorAccessEXT )
1271   Обновляет result операцией += с " RasterizationOrderAttachmentColorAccessEXT |"
1272 Если ( value & SubpassDescriptionFlagBits::eRasterizationOrderAttachmentDepthAccessEXT )
1273   Обновляет result операцией += с " RasterizationOrderAttachmentDepthAccessEXT |"
1274 Если ( value & SubpassDescriptionFlagBits::eRasterizationOrderAttachmentStencilAccessEXT )
1275   Обновляет result операцией += с " RasterizationOrderAttachmentStencilAccessEXT |"
1276 Если ( value & SubpassDescriptionFlagBits::eEnableLegacyDitheringEXT )
1277   Обновляет result операцией += с " EnableLegacyDitheringEXT |"
1278 Если ( value & SubpassDescriptionFlagBits::eFragmentRegionEXT )
1279   Обновляет result операцией += с " FragmentRegionEXT |"
1280 Если ( value & SubpassDescriptionFlagBits::eCustomResolveEXT )
1281   Обновляет result операцией += с " CustomResolveEXT |"
1283 Если ( result.size() > 1 )
1284   Записывает в result.back() значение '}'
1285 Иначе
1286   Записывает в result значение "{}"
1287 Возвращает result
```

<a id="sym-1981161"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1290 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(StencilFaceFlags value)
```

Границы Ctags · строки 1290–1303

```
1292 Объявляет — std::string result = "{";
1293 Если ( value & StencilFaceFlagBits::eFront )
1294   Обновляет result операцией += с " Front |"
1295 Если ( value & StencilFaceFlagBits::eBack )
1296   Обновляет result операцией += с " Back |"
1298 Если ( result.size() > 1 )
1299   Записывает в result.back() значение '}'
1300 Иначе
1301   Записывает в result значение "{}"
1302 Возвращает result
```

<a id="sym-1981162"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1307 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PeerMemoryFeatureFlags value)
```

Границы Ctags · строки 1307–1324

```
1309 Объявляет — std::string result = "{";
1310 Если ( value & PeerMemoryFeatureFlagBits::eCopySrc )
1311   Обновляет result операцией += с " CopySrc |"
1312 Если ( value & PeerMemoryFeatureFlagBits::eCopyDst )
1313   Обновляет result операцией += с " CopyDst |"
1314 Если ( value & PeerMemoryFeatureFlagBits::eGenericSrc )
1315   Обновляет result операцией += с " GenericSrc |"
1316 Если ( value & PeerMemoryFeatureFlagBits::eGenericDst )
1317   Обновляет result операцией += с " GenericDst |"
1319 Если ( result.size() > 1 )
1320   Записывает в result.back() значение '}'
1321 Иначе
1322   Записывает в result значение "{}"
1323 Возвращает result
```

<a id="sym-1981163"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1326 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(MemoryAllocateFlags value)
```

Границы Ctags · строки 1326–1343

```
1328 Объявляет — std::string result = "{";
1329 Если ( value & MemoryAllocateFlagBits::eDeviceMask )
1330   Обновляет result операцией += с " DeviceMask |"
1331 Если ( value & MemoryAllocateFlagBits::eDeviceAddress )
1332   Обновляет result операцией += с " DeviceAddress |"
1333 Если ( value & MemoryAllocateFlagBits::eDeviceAddressCaptureReplay )
1334   Обновляет result операцией += с " DeviceAddressCaptureReplay |"
1335 Если ( value & MemoryAllocateFlagBits::eZeroInitializeEXT )
1336   Обновляет result операцией += с " ZeroInitializeEXT |"
1338 Если ( result.size() > 1 )
1339   Записывает в result.back() значение '}'
1340 Иначе
1341   Записывает в result значение "{}"
1342 Возвращает result
```

<a id="sym-1981164"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1345 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CommandPoolTrimFlags)
```

Границы Ctags · строки 1345–1348

```
1347 Возвращает "{}"
```

<a id="sym-1981165"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1350 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryHandleTypeFlags value)
```

Границы Ctags · строки 1350–1405

```
1352 Объявляет — std::string result = "{";
1353 Если ( value & ExternalMemoryHandleTypeFlagBits::eOpaqueFd )
1354   Обновляет result операцией += с " OpaqueFd |"
1355 Если ( value & ExternalMemoryHandleTypeFlagBits::eOpaqueWin32 )
1356   Обновляет result операцией += с " OpaqueWin32 |"
1357 Если ( value & ExternalMemoryHandleTypeFlagBits::eOpaqueWin32Kmt )
1358   Обновляет result операцией += с " OpaqueWin32Kmt |"
1359 Если ( value & ExternalMemoryHandleTypeFlagBits::eD3D11Texture )
1360   Обновляет result операцией += с " D3D11Texture |"
1361 Если ( value & ExternalMemoryHandleTypeFlagBits::eD3D11TextureKmt )
1362   Обновляет result операцией += с " D3D11TextureKmt |"
1363 Если ( value & ExternalMemoryHandleTypeFlagBits::eD3D12Heap )
1364   Обновляет result операцией += с " D3D12Heap |"
1365 Если ( value & ExternalMemoryHandleTypeFlagBits::eD3D12Resource )
1366   Обновляет result операцией += с " D3D12Resource |"
1367 Если ( value & ExternalMemoryHandleTypeFlagBits::eDmaBufEXT )
1368   Обновляет result операцией += с " DmaBufEXT |"
1369 Ветка препроцессора — #if defined( VK_USE_PLATFORM_ANDROID_KHR )
1370   Если ( value & ExternalMemoryHandleTypeFlagBits::eAndroidHardwareBufferANDROID )
1371     Обновляет result операцией += с " AndroidHardwareBufferANDROID |"
1373 Если ( value & ExternalMemoryHandleTypeFlagBits::eHostAllocationEXT )
1374   Обновляет result операцией += с " HostAllocationEXT |"
1375 Если ( value & ExternalMemoryHandleTypeFlagBits::eHostMappedForeignMemoryEXT )
1376   Обновляет result операцией += с " HostMappedForeignMemoryEXT |"
1377 Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
1378   Если ( value & ExternalMemoryHandleTypeFlagBits::eZirconVmoFUCHSIA )
1379     Обновляет result операцией += с " ZirconVmoFUCHSIA |"
1381 Если ( value & ExternalMemoryHandleTypeFlagBits::eRdmaAddressNV )
1382   Обновляет result операцией += с " RdmaAddressNV |"
1383 Ветка препроцессора — #if defined( VK_USE_PLATFORM_OHOS )
1384   Если ( value & ExternalMemoryHandleTypeFlagBits::eOhNativeBufferOHOS )
1385     Обновляет result операцией += с " OhNativeBufferOHOS |"
1387 Ветка препроцессора — #if defined( VK_USE_PLATFORM_SCREEN_QNX )
1388   Если ( value & ExternalMemoryHandleTypeFlagBits::eScreenBufferQNX )
1389     Обновляет result операцией += с " ScreenBufferQNX |"
1391 Ветка препроцессора — #if defined( VK_USE_PLATFORM_METAL_EXT )
1392   Если ( value & ExternalMemoryHandleTypeFlagBits::eMtlbufferEXT )
1393     Обновляет result операцией += с " MtlbufferEXT |"
1394   Если ( value & ExternalMemoryHandleTypeFlagBits::eMtltextureEXT )
1395     Обновляет result операцией += с " MtltextureEXT |"
1396   Если ( value & ExternalMemoryHandleTypeFlagBits::eMtlheapEXT )
1397     Обновляет result операцией += с " MtlheapEXT |"
1400 Если ( result.size() > 1 )
1401   Записывает в result.back() значение '}'
1402 Иначе
1403   Записывает в result значение "{}"
1404 Возвращает result
```

<a id="sym-1981166"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1407 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryFeatureFlags value)
```

Границы Ctags · строки 1407–1422

```
1409 Объявляет — std::string result = "{";
1410 Если ( value & ExternalMemoryFeatureFlagBits::eDedicatedOnly )
1411   Обновляет result операцией += с " DedicatedOnly |"
1412 Если ( value & ExternalMemoryFeatureFlagBits::eExportable )
1413   Обновляет result операцией += с " Exportable |"
1414 Если ( value & ExternalMemoryFeatureFlagBits::eImportable )
1415   Обновляет result операцией += с " Importable |"
1417 Если ( result.size() > 1 )
1418   Записывает в result.back() значение '}'
1419 Иначе
1420   Записывает в result значение "{}"
1421 Возвращает result
```

<a id="sym-1981167"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1424 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalFenceHandleTypeFlags value)
```

Границы Ctags · строки 1424–1441

```
1426 Объявляет — std::string result = "{";
1427 Если ( value & ExternalFenceHandleTypeFlagBits::eOpaqueFd )
1428   Обновляет result операцией += с " OpaqueFd |"
1429 Если ( value & ExternalFenceHandleTypeFlagBits::eOpaqueWin32 )
1430   Обновляет result операцией += с " OpaqueWin32 |"
1431 Если ( value & ExternalFenceHandleTypeFlagBits::eOpaqueWin32Kmt )
1432   Обновляет result операцией += с " OpaqueWin32Kmt |"
1433 Если ( value & ExternalFenceHandleTypeFlagBits::eSyncFd )
1434   Обновляет result операцией += с " SyncFd |"
1436 Если ( result.size() > 1 )
1437   Записывает в result.back() значение '}'
1438 Иначе
1439   Записывает в result значение "{}"
1440 Возвращает result
```

<a id="sym-1981168"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1443 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalFenceFeatureFlags value)
```

Границы Ctags · строки 1443–1456

```
1445 Объявляет — std::string result = "{";
1446 Если ( value & ExternalFenceFeatureFlagBits::eExportable )
1447   Обновляет result операцией += с " Exportable |"
1448 Если ( value & ExternalFenceFeatureFlagBits::eImportable )
1449   Обновляет result операцией += с " Importable |"
1451 Если ( result.size() > 1 )
1452   Записывает в result.back() значение '}'
1453 Иначе
1454   Записывает в result значение "{}"
1455 Возвращает result
```

<a id="sym-1981169"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1458 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(FenceImportFlags value)
```

Границы Ctags · строки 1458–1469

```
1460 Объявляет — std::string result = "{";
1461 Если ( value & FenceImportFlagBits::eTemporary )
1462   Обновляет result операцией += с " Temporary |"
1464 Если ( result.size() > 1 )
1465   Записывает в result.back() значение '}'
1466 Иначе
1467   Записывает в result значение "{}"
1468 Возвращает result
```

<a id="sym-1981170"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1471 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SemaphoreImportFlags value)
```

Границы Ctags · строки 1471–1482

```
1473 Объявляет — std::string result = "{";
1474 Если ( value & SemaphoreImportFlagBits::eTemporary )
1475   Обновляет result операцией += с " Temporary |"
1477 Если ( result.size() > 1 )
1478   Записывает в result.back() значение '}'
1479 Иначе
1480   Записывает в result значение "{}"
1481 Возвращает result
```

<a id="sym-1981171"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1484 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalSemaphoreHandleTypeFlags value)
```

Границы Ctags · строки 1484–1507

```
1486 Объявляет — std::string result = "{";
1487 Если ( value & ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd )
1488   Обновляет result операцией += с " OpaqueFd |"
1489 Если ( value & ExternalSemaphoreHandleTypeFlagBits::eOpaqueWin32 )
1490   Обновляет result операцией += с " OpaqueWin32 |"
1491 Если ( value & ExternalSemaphoreHandleTypeFlagBits::eOpaqueWin32Kmt )
1492   Обновляет result операцией += с " OpaqueWin32Kmt |"
1493 Если ( value & ExternalSemaphoreHandleTypeFlagBits::eD3D12Fence )
1494   Обновляет result операцией += с " D3D12Fence |"
1495 Если ( value & ExternalSemaphoreHandleTypeFlagBits::eSyncFd )
1496   Обновляет result операцией += с " SyncFd |"
1497 Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
1498   Если ( value & ExternalSemaphoreHandleTypeFlagBits::eZirconEventFUCHSIA )
1499     Обновляет result операцией += с " ZirconEventFUCHSIA |"
1502 Если ( result.size() > 1 )
1503   Записывает в result.back() значение '}'
1504 Иначе
1505   Записывает в result значение "{}"
1506 Возвращает result
```

<a id="sym-1981172"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1509 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalSemaphoreFeatureFlags value)
```

Границы Ctags · строки 1509–1522

```
1511 Объявляет — std::string result = "{";
1512 Если ( value & ExternalSemaphoreFeatureFlagBits::eExportable )
1513   Обновляет result операцией += с " Exportable |"
1514 Если ( value & ExternalSemaphoreFeatureFlagBits::eImportable )
1515   Обновляет result операцией += с " Importable |"
1517 Если ( result.size() > 1 )
1518   Записывает в result.back() значение '}'
1519 Иначе
1520   Записывает в result значение "{}"
1521 Возвращает result
```

<a id="sym-1981173"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1524 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SubgroupFeatureFlags value)
```

Границы Ctags · строки 1524–1555

```
1526 Объявляет — std::string result = "{";
1527 Если ( value & SubgroupFeatureFlagBits::eBasic )
1528   Обновляет result операцией += с " Basic |"
1529 Если ( value & SubgroupFeatureFlagBits::eVote )
1530   Обновляет result операцией += с " Vote |"
1531 Если ( value & SubgroupFeatureFlagBits::eArithmetic )
1532   Обновляет result операцией += с " Arithmetic |"
1533 Если ( value & SubgroupFeatureFlagBits::eBallot )
1534   Обновляет result операцией += с " Ballot |"
1535 Если ( value & SubgroupFeatureFlagBits::eShuffle )
1536   Обновляет result операцией += с " Shuffle |"
1537 Если ( value & SubgroupFeatureFlagBits::eShuffleRelative )
1538   Обновляет result операцией += с " ShuffleRelative |"
1539 Если ( value & SubgroupFeatureFlagBits::eClustered )
1540   Обновляет result операцией += с " Clustered |"
1541 Если ( value & SubgroupFeatureFlagBits::eQuad )
1542   Обновляет result операцией += с " Quad |"
1543 Если ( value & SubgroupFeatureFlagBits::eRotate )
1544   Обновляет result операцией += с " Rotate |"
1545 Если ( value & SubgroupFeatureFlagBits::eRotateClustered )
1546   Обновляет result операцией += с " RotateClustered |"
1547 Если ( value & SubgroupFeatureFlagBits::ePartitionedEXT )
1548   Обновляет result операцией += с " PartitionedEXT |"
1550 Если ( result.size() > 1 )
1551   Записывает в result.back() значение '}'
1552 Иначе
1553   Записывает в result значение "{}"
1554 Возвращает result
```

<a id="sym-1981174"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1557 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorUpdateTemplateCreateFlags)
```

Границы Ctags · строки 1557–1560

```
1559 Возвращает "{}"
```

<a id="sym-1981175"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1564 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SemaphoreWaitFlags value)
```

Границы Ctags · строки 1564–1575

```
1566 Объявляет — std::string result = "{";
1567 Если ( value & SemaphoreWaitFlagBits::eAny )
1568   Обновляет result операцией += с " Any |"
1570 Если ( result.size() > 1 )
1571   Записывает в result.back() значение '}'
1572 Иначе
1573   Записывает в result значение "{}"
1574 Возвращает result
```

<a id="sym-1981176"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1577 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorBindingFlags value)
```

Границы Ctags · строки 1577–1594

```
1579 Объявляет — std::string result = "{";
1580 Если ( value & DescriptorBindingFlagBits::eUpdateAfterBind )
1581   Обновляет result операцией += с " UpdateAfterBind |"
1582 Если ( value & DescriptorBindingFlagBits::eUpdateUnusedWhilePending )
1583   Обновляет result операцией += с " UpdateUnusedWhilePending |"
1584 Если ( value & DescriptorBindingFlagBits::ePartiallyBound )
1585   Обновляет result операцией += с " PartiallyBound |"
1586 Если ( value & DescriptorBindingFlagBits::eVariableDescriptorCount )
1587   Обновляет result операцией += с " VariableDescriptorCount |"
1589 Если ( result.size() > 1 )
1590   Записывает в result.back() значение '}'
1591 Иначе
1592   Записывает в result значение "{}"
1593 Возвращает result
```

<a id="sym-1981177"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1596 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ResolveModeFlags value)
```

Границы Ctags · строки 1596–1619

```
1598 Объявляет — std::string result = "{";
1599 Если ( value & ResolveModeFlagBits::eSampleZero )
1600   Обновляет result операцией += с " SampleZero |"
1601 Если ( value & ResolveModeFlagBits::eAverage )
1602   Обновляет result операцией += с " Average |"
1603 Если ( value & ResolveModeFlagBits::eMin )
1604   Обновляет result операцией += с " Min |"
1605 Если ( value & ResolveModeFlagBits::eMax )
1606   Обновляет result операцией += с " Max |"
1607 Ветка препроцессора — #if defined( VK_USE_PLATFORM_ANDROID_KHR )
1608   Если ( value & ResolveModeFlagBits::eExternalFormatDownsampleANDROID )
1609     Обновляет result операцией += с " ExternalFormatDownsampleANDROID |"
1611 Если ( value & ResolveModeFlagBits::eCustomEXT )
1612   Обновляет result операцией += с " CustomEXT |"
1614 Если ( result.size() > 1 )
1615   Записывает в result.back() значение '}'
1616 Иначе
1617   Записывает в result значение "None"
1618 Возвращает result
```

<a id="sym-1981178"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1623 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ToolPurposeFlags value)
```

Границы Ctags · строки 1623–1646

```
1625 Объявляет — std::string result = "{";
1626 Если ( value & ToolPurposeFlagBits::eValidation )
1627   Обновляет result операцией += с " Validation |"
1628 Если ( value & ToolPurposeFlagBits::eProfiling )
1629   Обновляет result операцией += с " Profiling |"
1630 Если ( value & ToolPurposeFlagBits::eTracing )
1631   Обновляет result операцией += с " Tracing |"
1632 Если ( value & ToolPurposeFlagBits::eAdditionalFeatures )
1633   Обновляет result операцией += с " AdditionalFeatures |"
1634 Если ( value & ToolPurposeFlagBits::eModifyingFeatures )
1635   Обновляет result операцией += с " ModifyingFeatures |"
1636 Если ( value & ToolPurposeFlagBits::eDebugReportingEXT )
1637   Обновляет result операцией += с " DebugReportingEXT |"
1638 Если ( value & ToolPurposeFlagBits::eDebugMarkersEXT )
1639   Обновляет result операцией += с " DebugMarkersEXT |"
1641 Если ( result.size() > 1 )
1642   Записывает в result.back() значение '}'
1643 Иначе
1644   Записывает в result значение "{}"
1645 Возвращает result
```

<a id="sym-1981179"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1648 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PrivateDataSlotCreateFlags)
```

Границы Ctags · строки 1648–1651

```
1650 Возвращает "{}"
```

<a id="sym-1981180"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1653 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineStageFlags2 value)
```

Границы Ctags · строки 1653–1752

```
1655 Объявляет — std::string result = "{";
1656 Если ( value & PipelineStageFlagBits2::eTopOfPipe )
1657   Обновляет result операцией += с " TopOfPipe |"
1658 Если ( value & PipelineStageFlagBits2::eDrawIndirect )
1659   Обновляет result операцией += с " DrawIndirect |"
1660 Если ( value & PipelineStageFlagBits2::eVertexInput )
1661   Обновляет result операцией += с " VertexInput |"
1662 Если ( value & PipelineStageFlagBits2::eVertexShader )
1663   Обновляет result операцией += с " VertexShader |"
1664 Если ( value & PipelineStageFlagBits2::eTessellationControlShader )
1665   Обновляет result операцией += с " TessellationControlShader |"
1666 Если ( value & PipelineStageFlagBits2::eTessellationEvaluationShader )
1667   Обновляет result операцией += с " TessellationEvaluationShader |"
1668 Если ( value & PipelineStageFlagBits2::eGeometryShader )
1669   Обновляет result операцией += с " GeometryShader |"
1670 Если ( value & PipelineStageFlagBits2::eFragmentShader )
1671   Обновляет result операцией += с " FragmentShader |"
1672 Если ( value & PipelineStageFlagBits2::eEarlyFragmentTests )
1673   Обновляет result операцией += с " EarlyFragmentTests |"
1674 Если ( value & PipelineStageFlagBits2::eLateFragmentTests )
1675   Обновляет result операцией += с " LateFragmentTests |"
1676 Если ( value & PipelineStageFlagBits2::eColorAttachmentOutput )
1677   Обновляет result операцией += с " ColorAttachmentOutput |"
1678 Если ( value & PipelineStageFlagBits2::eComputeShader )
1679   Обновляет result операцией += с " ComputeShader |"
1680 Если ( value & PipelineStageFlagBits2::eAllTransfer )
1681   Обновляет result операцией += с " AllTransfer |"
1682 Если ( value & PipelineStageFlagBits2::eBottomOfPipe )
1683   Обновляет result операцией += с " BottomOfPipe |"
1684 Если ( value & PipelineStageFlagBits2::eHost )
1685   Обновляет result операцией += с " Host |"
1686 Если ( value & PipelineStageFlagBits2::eAllGraphics )
1687   Обновляет result операцией += с " AllGraphics |"
1688 Если ( value & PipelineStageFlagBits2::eAllCommands )
1689   Обновляет result операцией += с " AllCommands |"
1690 Если ( value & PipelineStageFlagBits2::eCopy )
1691   Обновляет result операцией += с " Copy |"
1692 Если ( value & PipelineStageFlagBits2::eResolve )
1693   Обновляет result операцией += с " Resolve |"
1694 Если ( value & PipelineStageFlagBits2::eBlit )
1695   Обновляет result операцией += с " Blit |"
1696 Если ( value & PipelineStageFlagBits2::eClear )
1697   Обновляет result операцией += с " Clear |"
1698 Если ( value & PipelineStageFlagBits2::eIndexInput )
1699   Обновляет result операцией += с " IndexInput |"
1700 Если ( value & PipelineStageFlagBits2::eVertexAttributeInput )
1701   Обновляет result операцией += с " VertexAttributeInput |"
1702 Если ( value & PipelineStageFlagBits2::ePreRasterizationShaders )
1703   Обновляет result операцией += с " PreRasterizationShaders |"
1704 Если ( value & PipelineStageFlagBits2::eVideoDecodeKHR )
1705   Обновляет result операцией += с " VideoDecodeKHR |"
1706 Если ( value & PipelineStageFlagBits2::eVideoEncodeKHR )
1707   Обновляет result операцией += с " VideoEncodeKHR |"
1708 Если ( value & PipelineStageFlagBits2::eTransformFeedbackEXT )
1709   Обновляет result операцией += с " TransformFeedbackEXT |"
1710 Если ( value & PipelineStageFlagBits2::eConditionalRenderingEXT )
1711   Обновляет result операцией += с " ConditionalRenderingEXT |"
1712 Если ( value & PipelineStageFlagBits2::eCommandPreprocessEXT )
1713   Обновляет result операцией += с " CommandPreprocessEXT |"
1714 Если ( value & PipelineStageFlagBits2::eFragmentShadingRateAttachmentKHR )
1715   Обновляет result операцией += с " FragmentShadingRateAttachmentKHR |"
1716 Если ( value & PipelineStageFlagBits2::eAccelerationStructureBuildKHR )
1717   Обновляет result операцией += с " AccelerationStructureBuildKHR |"
1718 Если ( value & PipelineStageFlagBits2::eRayTracingShaderKHR )
1719   Обновляет result операцией += с " RayTracingShaderKHR |"
1720 Если ( value & PipelineStageFlagBits2::eFragmentDensityProcessEXT )
1721   Обновляет result операцией += с " FragmentDensityProcessEXT |"
1722 Если ( value & PipelineStageFlagBits2::eTaskShaderEXT )
1723   Обновляет result операцией += с " TaskShaderEXT |"
1724 Если ( value & PipelineStageFlagBits2::eMeshShaderEXT )
1725   Обновляет result операцией += с " MeshShaderEXT |"
1726 Если ( value & PipelineStageFlagBits2::eSubpassShaderHUAWEI )
1727   Обновляет result операцией += с " SubpassShaderHUAWEI |"
1728 Если ( value & PipelineStageFlagBits2::eInvocationMaskHUAWEI )
1729   Обновляет result операцией += с " InvocationMaskHUAWEI |"
1730 Если ( value & PipelineStageFlagBits2::eAccelerationStructureCopyKHR )
1731   Обновляет result операцией += с " AccelerationStructureCopyKHR |"
1732 Если ( value & PipelineStageFlagBits2::eMicromapBuildEXT )
1733   Обновляет result операцией += с " MicromapBuildEXT |"
1734 Если ( value & PipelineStageFlagBits2::eClusterCullingShaderHUAWEI )
1735   Обновляет result операцией += с " ClusterCullingShaderHUAWEI |"
1736 Если ( value & PipelineStageFlagBits2::eOpticalFlowNV )
1737   Обновляет result операцией += с " OpticalFlowNV |"
1738 Если ( value & PipelineStageFlagBits2::eConvertCooperativeVectorMatrixNV )
1739   Обновляет result операцией += с " ConvertCooperativeVectorMatrixNV |"
1740 Если ( value & PipelineStageFlagBits2::eDataGraphARM )
1741   Обновляет result операцией += с " DataGraphARM |"
1742 Если ( value & PipelineStageFlagBits2::eCopyIndirectKHR )
1743   Обновляет result операцией += с " CopyIndirectKHR |"
1744 Если ( value & PipelineStageFlagBits2::eMemoryDecompressionEXT )
1745   Обновляет result операцией += с " MemoryDecompressionEXT |"
1747 Если ( result.size() > 1 )
1748   Записывает в result.back() значение '}'
1749 Иначе
1750   Записывает в result значение "None"
1751 Возвращает result
```

<a id="sym-1981181"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1754 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(AccessFlags2 value)
```

Границы Ctags · строки 1754–1863

```
1756 Объявляет — std::string result = "{";
1757 Если ( value & AccessFlagBits2::eIndirectCommandRead )
1758   Обновляет result операцией += с " IndirectCommandRead |"
1759 Если ( value & AccessFlagBits2::eIndexRead )
1760   Обновляет result операцией += с " IndexRead |"
1761 Если ( value & AccessFlagBits2::eVertexAttributeRead )
1762   Обновляет result операцией += с " VertexAttributeRead |"
1763 Если ( value & AccessFlagBits2::eUniformRead )
1764   Обновляет result операцией += с " UniformRead |"
1765 Если ( value & AccessFlagBits2::eInputAttachmentRead )
1766   Обновляет result операцией += с " InputAttachmentRead |"
1767 Если ( value & AccessFlagBits2::eShaderRead )
1768   Обновляет result операцией += с " ShaderRead |"
1769 Если ( value & AccessFlagBits2::eShaderWrite )
1770   Обновляет result операцией += с " ShaderWrite |"
1771 Если ( value & AccessFlagBits2::eColorAttachmentRead )
1772   Обновляет result операцией += с " ColorAttachmentRead |"
1773 Если ( value & AccessFlagBits2::eColorAttachmentWrite )
1774   Обновляет result операцией += с " ColorAttachmentWrite |"
1775 Если ( value & AccessFlagBits2::eDepthStencilAttachmentRead )
1776   Обновляет result операцией += с " DepthStencilAttachmentRead |"
1777 Если ( value & AccessFlagBits2::eDepthStencilAttachmentWrite )
1778   Обновляет result операцией += с " DepthStencilAttachmentWrite |"
1779 Если ( value & AccessFlagBits2::eTransferRead )
1780   Обновляет result операцией += с " TransferRead |"
1781 Если ( value & AccessFlagBits2::eTransferWrite )
1782   Обновляет result операцией += с " TransferWrite |"
1783 Если ( value & AccessFlagBits2::eHostRead )
1784   Обновляет result операцией += с " HostRead |"
1785 Если ( value & AccessFlagBits2::eHostWrite )
1786   Обновляет result операцией += с " HostWrite |"
1787 Если ( value & AccessFlagBits2::eMemoryRead )
1788   Обновляет result операцией += с " MemoryRead |"
1789 Если ( value & AccessFlagBits2::eMemoryWrite )
1790   Обновляет result операцией += с " MemoryWrite |"
1791 Если ( value & AccessFlagBits2::eShaderSampledRead )
1792   Обновляет result операцией += с " ShaderSampledRead |"
1793 Если ( value & AccessFlagBits2::eShaderStorageRead )
1794   Обновляет result операцией += с " ShaderStorageRead |"
1795 Если ( value & AccessFlagBits2::eShaderStorageWrite )
1796   Обновляет result операцией += с " ShaderStorageWrite |"
1797 Если ( value & AccessFlagBits2::eVideoDecodeReadKHR )
1798   Обновляет result операцией += с " VideoDecodeReadKHR |"
1799 Если ( value & AccessFlagBits2::eVideoDecodeWriteKHR )
1800   Обновляет result операцией += с " VideoDecodeWriteKHR |"
1801 Если ( value & AccessFlagBits2::eSamplerHeapReadEXT )
1802   Обновляет result операцией += с " SamplerHeapReadEXT |"
1803 Если ( value & AccessFlagBits2::eResourceHeapReadEXT )
1804   Обновляет result операцией += с " ResourceHeapReadEXT |"
1805 Если ( value & AccessFlagBits2::eVideoEncodeReadKHR )
1806   Обновляет result операцией += с " VideoEncodeReadKHR |"
1807 Если ( value & AccessFlagBits2::eVideoEncodeWriteKHR )
1808   Обновляет result операцией += с " VideoEncodeWriteKHR |"
1809 Если ( value & AccessFlagBits2::eShaderTileAttachmentReadQCOM )
1810   Обновляет result операцией += с " ShaderTileAttachmentReadQCOM |"
1811 Если ( value & AccessFlagBits2::eShaderTileAttachmentWriteQCOM )
1812   Обновляет result операцией += с " ShaderTileAttachmentWriteQCOM |"
1813 Если ( value & AccessFlagBits2::eTransformFeedbackWriteEXT )
1814   Обновляет result операцией += с " TransformFeedbackWriteEXT |"
1815 Если ( value & AccessFlagBits2::eTransformFeedbackCounterReadEXT )
1816   Обновляет result операцией += с " TransformFeedbackCounterReadEXT |"
1817 Если ( value & AccessFlagBits2::eTransformFeedbackCounterWriteEXT )
1818   Обновляет result операцией += с " TransformFeedbackCounterWriteEXT |"
1819 Если ( value & AccessFlagBits2::eConditionalRenderingReadEXT )
1820   Обновляет result операцией += с " ConditionalRenderingReadEXT |"
1821 Если ( value & AccessFlagBits2::eCommandPreprocessReadEXT )
1822   Обновляет result операцией += с " CommandPreprocessReadEXT |"
1823 Если ( value & AccessFlagBits2::eCommandPreprocessWriteEXT )
1824   Обновляет result операцией += с " CommandPreprocessWriteEXT |"
1825 Если ( value & AccessFlagBits2::eFragmentShadingRateAttachmentReadKHR )
1826   Обновляет result операцией += с " FragmentShadingRateAttachmentReadKHR |"
1827 Если ( value & AccessFlagBits2::eAccelerationStructureReadKHR )
1828   Обновляет result операцией += с " AccelerationStructureReadKHR |"
1829 Если ( value & AccessFlagBits2::eAccelerationStructureWriteKHR )
1830   Обновляет result операцией += с " AccelerationStructureWriteKHR |"
1831 Если ( value & AccessFlagBits2::eFragmentDensityMapReadEXT )
1832   Обновляет result операцией += с " FragmentDensityMapReadEXT |"
1833 Если ( value & AccessFlagBits2::eColorAttachmentReadNoncoherentEXT )
1834   Обновляет result операцией += с " ColorAttachmentReadNoncoherentEXT |"
1835 Если ( value & AccessFlagBits2::eDescriptorBufferReadEXT )
1836   Обновляет result операцией += с " DescriptorBufferReadEXT |"
1837 Если ( value & AccessFlagBits2::eInvocationMaskReadHUAWEI )
1838   Обновляет result операцией += с " InvocationMaskReadHUAWEI |"
1839 Если ( value & AccessFlagBits2::eShaderBindingTableReadKHR )
1840   Обновляет result операцией += с " ShaderBindingTableReadKHR |"
1841 Если ( value & AccessFlagBits2::eMicromapReadEXT )
1842   Обновляет result операцией += с " MicromapReadEXT |"
1843 Если ( value & AccessFlagBits2::eMicromapWriteEXT )
1844   Обновляет result операцией += с " MicromapWriteEXT |"
1845 Если ( value & AccessFlagBits2::eOpticalFlowReadNV )
1846   Обновляет result операцией += с " OpticalFlowReadNV |"
1847 Если ( value & AccessFlagBits2::eOpticalFlowWriteNV )
1848   Обновляет result операцией += с " OpticalFlowWriteNV |"
1849 Если ( value & AccessFlagBits2::eDataGraphReadARM )
1850   Обновляет result операцией += с " DataGraphReadARM |"
1851 Если ( value & AccessFlagBits2::eDataGraphWriteARM )
1852   Обновляет result операцией += с " DataGraphWriteARM |"
1853 Если ( value & AccessFlagBits2::eMemoryDecompressionReadEXT )
1854   Обновляет result операцией += с " MemoryDecompressionReadEXT |"
1855 Если ( value & AccessFlagBits2::eMemoryDecompressionWriteEXT )
1856   Обновляет result операцией += с " MemoryDecompressionWriteEXT |"
1858 Если ( result.size() > 1 )
1859   Записывает в result.back() значение '}'
1860 Иначе
1861   Записывает в result значение "None"
1862 Возвращает result
```

<a id="sym-1981182"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1865 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SubmitFlags value)
```

Границы Ctags · строки 1865–1876

```
1867 Объявляет — std::string result = "{";
1868 Если ( value & SubmitFlagBits::eProtected )
1869   Обновляет result операцией += с " Protected |"
1871 Если ( result.size() > 1 )
1872   Записывает в result.back() значение '}'
1873 Иначе
1874   Записывает в result значение "{}"
1875 Возвращает result
```

<a id="sym-1981183"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1878 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(FormatFeatureFlags2 value)
```

Границы Ctags · строки 1878–1995

```
1880 Объявляет — std::string result = "{";
1881 Если ( value & FormatFeatureFlagBits2::eSampledImage )
1882   Обновляет result операцией += с " SampledImage |"
1883 Если ( value & FormatFeatureFlagBits2::eStorageImage )
1884   Обновляет result операцией += с " StorageImage |"
1885 Если ( value & FormatFeatureFlagBits2::eStorageImageAtomic )
1886   Обновляет result операцией += с " StorageImageAtomic |"
1887 Если ( value & FormatFeatureFlagBits2::eUniformTexelBuffer )
1888   Обновляет result операцией += с " UniformTexelBuffer |"
1889 Если ( value & FormatFeatureFlagBits2::eStorageTexelBuffer )
1890   Обновляет result операцией += с " StorageTexelBuffer |"
1891 Если ( value & FormatFeatureFlagBits2::eStorageTexelBufferAtomic )
1892   Обновляет result операцией += с " StorageTexelBufferAtomic |"
1893 Если ( value & FormatFeatureFlagBits2::eVertexBuffer )
1894   Обновляет result операцией += с " VertexBuffer |"
1895 Если ( value & FormatFeatureFlagBits2::eColorAttachment )
1896   Обновляет result операцией += с " ColorAttachment |"
1897 Если ( value & FormatFeatureFlagBits2::eColorAttachmentBlend )
1898   Обновляет result операцией += с " ColorAttachmentBlend |"
1899 Если ( value & FormatFeatureFlagBits2::eDepthStencilAttachment )
1900   Обновляет result операцией += с " DepthStencilAttachment |"
1901 Если ( value & FormatFeatureFlagBits2::eBlitSrc )
1902   Обновляет result операцией += с " BlitSrc |"
1903 Если ( value & FormatFeatureFlagBits2::eBlitDst )
1904   Обновляет result операцией += с " BlitDst |"
1905 Если ( value & FormatFeatureFlagBits2::eSampledImageFilterLinear )
1906   Обновляет result операцией += с " SampledImageFilterLinear |"
1907 Если ( value & FormatFeatureFlagBits2::eTransferSrc )
1908   Обновляет result операцией += с " TransferSrc |"
1909 Если ( value & FormatFeatureFlagBits2::eTransferDst )
1910   Обновляет result операцией += с " TransferDst |"
1911 Если ( value & FormatFeatureFlagBits2::eSampledImageFilterMinmax )
1912   Обновляет result операцией += с " SampledImageFilterMinmax |"
1913 Если ( value & FormatFeatureFlagBits2::eMidpointChromaSamples )
1914   Обновляет result операцией += с " MidpointChromaSamples |"
1915 Если ( value & FormatFeatureFlagBits2::eSampledImageYcbcrConversionLinearFilter )
1916   Обновляет result операцией += с " SampledImageYcbcrConversionLinearFilter |"
1917 Если ( value & FormatFeatureFlagBits2::eSampledImageYcbcrConversionSeparateReconstructionFilter )
1918   Обновляет result операцией += с " SampledImageYcbcrConversionSeparateReconstructionFilter |"
1919 Если ( value & FormatFeatureFlagBits2::eSampledImageYcbcrConversionChromaReconstructionExplicit )
1920   Обновляет result операцией += с " SampledImageYcbcrConversionChromaReconstructionExplicit |"
1921 Если ( value & FormatFeatureFlagBits2::eSampledImageYcbcrConversionChromaReconstructionExplicitForceable )
1922   Обновляет result операцией += с " SampledImageYcbcrConversionChromaReconstructionExplicitForceable |"
1923 Если ( value & FormatFeatureFlagBits2::eDisjoint )
1924   Обновляет result операцией += с " Disjoint |"
1925 Если ( value & FormatFeatureFlagBits2::eCositedChromaSamples )
1926   Обновляет result операцией += с " CositedChromaSamples |"
1927 Если ( value & FormatFeatureFlagBits2::eStorageReadWithoutFormat )
1928   Обновляет result операцией += с " StorageReadWithoutFormat |"
1929 Если ( value & FormatFeatureFlagBits2::eStorageWriteWithoutFormat )
1930   Обновляет result операцией += с " StorageWriteWithoutFormat |"
1931 Если ( value & FormatFeatureFlagBits2::eSampledImageDepthComparison )
1932   Обновляет result операцией += с " SampledImageDepthComparison |"
1933 Если ( value & FormatFeatureFlagBits2::eSampledImageFilterCubic )
1934   Обновляет result операцией += с " SampledImageFilterCubic |"
1935 Если ( value & FormatFeatureFlagBits2::eHostImageTransfer )
1936   Обновляет result операцией += с " HostImageTransfer |"
1937 Если ( value & FormatFeatureFlagBits2::eVideoDecodeOutputKHR )
1938   Обновляет result операцией += с " VideoDecodeOutputKHR |"
1939 Если ( value & FormatFeatureFlagBits2::eVideoDecodeDpbKHR )
1940   Обновляет result операцией += с " VideoDecodeDpbKHR |"
1941 Если ( value & FormatFeatureFlagBits2::eAccelerationStructureVertexBufferKHR )
1942   Обновляет result операцией += с " AccelerationStructureVertexBufferKHR |"
1943 Если ( value & FormatFeatureFlagBits2::eFragmentDensityMapEXT )
1944   Обновляет result операцией += с " FragmentDensityMapEXT |"
1945 Если ( value & FormatFeatureFlagBits2::eFragmentShadingRateAttachmentKHR )
1946   Обновляет result операцией += с " FragmentShadingRateAttachmentKHR |"
1947 Если ( value & FormatFeatureFlagBits2::eVideoEncodeInputKHR )
1948   Обновляет result операцией += с " VideoEncodeInputKHR |"
1949 Если ( value & FormatFeatureFlagBits2::eVideoEncodeDpbKHR )
1950   Обновляет result операцией += с " VideoEncodeDpbKHR |"
1951 Если ( value & FormatFeatureFlagBits2::eAccelerationStructureRadiusBufferNV )
1952   Обновляет result операцией += с " AccelerationStructureRadiusBufferNV |"
1953 Если ( value & FormatFeatureFlagBits2::eLinearColorAttachmentNV )
1954   Обновляет result операцией += с " LinearColorAttachmentNV |"
1955 Если ( value & FormatFeatureFlagBits2::eWeightImageQCOM )
1956   Обновляет result операцией += с " WeightImageQCOM |"
1957 Если ( value & FormatFeatureFlagBits2::eWeightSampledImageQCOM )
1958   Обновляет result операцией += с " WeightSampledImageQCOM |"
1959 Если ( value & FormatFeatureFlagBits2::eBlockMatchingQCOM )
1960   Обновляет result операцией += с " BlockMatchingQCOM |"
1961 Если ( value & FormatFeatureFlagBits2::eBoxFilterSampledQCOM )
1962   Обновляет result операцией += с " BoxFilterSampledQCOM |"
1963 Если ( value & FormatFeatureFlagBits2::eTensorShaderARM )
1964   Обновляет result операцией += с " TensorShaderARM |"
1965 Если ( value & FormatFeatureFlagBits2::eTensorImageAliasingARM )
1966   Обновляет result операцией += с " TensorImageAliasingARM |"
1967 Если ( value & FormatFeatureFlagBits2::eOpticalFlowImageNV )
1968   Обновляет result операцией += с " OpticalFlowImageNV |"
1969 Если ( value & FormatFeatureFlagBits2::eOpticalFlowVectorNV )
1970   Обновляет result операцией += с " OpticalFlowVectorNV |"
1971 Если ( value & FormatFeatureFlagBits2::eOpticalFlowCostNV )
1972   Обновляет result операцией += с " OpticalFlowCostNV |"
1973 Если ( value & FormatFeatureFlagBits2::eTensorDataGraphARM )
1974   Обновляет result операцией += с " TensorDataGraphARM |"
1975 Если ( value & FormatFeatureFlagBits2::eCopyImageIndirectDstKHR )
1976   Обновляет result операцией += с " CopyImageIndirectDstKHR |"
1977 Если ( value & FormatFeatureFlagBits2::eVideoEncodeQuantizationDeltaMapKHR )
1978   Обновляет result операцией += с " VideoEncodeQuantizationDeltaMapKHR |"
1979 Если ( value & FormatFeatureFlagBits2::eVideoEncodeEmphasisMapKHR )
1980   Обновляет result операцией += с " VideoEncodeEmphasisMapKHR |"
1981 Если ( value & FormatFeatureFlagBits2::eDepthCopyOnComputeQueueKHR )
1982   Обновляет result операцией += с " DepthCopyOnComputeQueueKHR |"
1983 Если ( value & FormatFeatureFlagBits2::eDepthCopyOnTransferQueueKHR )
1984   Обновляет result операцией += с " DepthCopyOnTransferQueueKHR |"
1985 Если ( value & FormatFeatureFlagBits2::eStencilCopyOnComputeQueueKHR )
1986   Обновляет result операцией += с " StencilCopyOnComputeQueueKHR |"
1987 Если ( value & FormatFeatureFlagBits2::eStencilCopyOnTransferQueueKHR )
1988   Обновляет result операцией += с " StencilCopyOnTransferQueueKHR |"
1990 Если ( result.size() > 1 )
1991   Записывает в result.back() значение '}'
1992 Иначе
1993   Записывает в result значение "{}"
1994 Возвращает result
```

<a id="sym-1981184"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 1997 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCreationFeedbackFlags value)
```

Границы Ctags · строки 1997–2012

```
1999 Объявляет — std::string result = "{";
2000 Если ( value & PipelineCreationFeedbackFlagBits::eValid )
2001   Обновляет result операцией += с " Valid |"
2002 Если ( value & PipelineCreationFeedbackFlagBits::eApplicationPipelineCacheHit )
2003   Обновляет result операцией += с " ApplicationPipelineCacheHit |"
2004 Если ( value & PipelineCreationFeedbackFlagBits::eBasePipelineAcceleration )
2005   Обновляет result операцией += с " BasePipelineAcceleration |"
2007 Если ( result.size() > 1 )
2008   Записывает в result.back() значение '}'
2009 Иначе
2010   Записывает в result значение "{}"
2011 Возвращает result
```

<a id="sym-1981185"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2014 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(RenderingFlags value)
```

Границы Ctags · строки 2014–2041

```
2016 Объявляет — std::string result = "{";
2017 Если ( value & RenderingFlagBits::eContentsSecondaryCommandBuffers )
2018   Обновляет result операцией += с " ContentsSecondaryCommandBuffers |"
2019 Если ( value & RenderingFlagBits::eSuspending )
2020   Обновляет result операцией += с " Suspending |"
2021 Если ( value & RenderingFlagBits::eResuming )
2022   Обновляет result операцией += с " Resuming |"
2023 Если ( value & RenderingFlagBits::eEnableLegacyDitheringEXT )
2024   Обновляет result операцией += с " EnableLegacyDitheringEXT |"
2025 Если ( value & RenderingFlagBits::eContentsInlineKHR )
2026   Обновляет result операцией += с " ContentsInlineKHR |"
2027 Если ( value & RenderingFlagBits::ePerLayerFragmentDensityVALVE )
2028   Обновляет result операцией += с " PerLayerFragmentDensityVALVE |"
2029 Если ( value & RenderingFlagBits::eFragmentRegionEXT )
2030   Обновляет result операцией += с " FragmentRegionEXT |"
2031 Если ( value & RenderingFlagBits::eCustomResolveEXT )
2032   Обновляет result операцией += с " CustomResolveEXT |"
2033 Если ( value & RenderingFlagBits::eLocalReadConcurrentAccessControlKHR )
2034   Обновляет result операцией += с " LocalReadConcurrentAccessControlKHR |"
2036 Если ( result.size() > 1 )
2037   Записывает в result.back() значение '}'
2038 Иначе
2039   Записывает в result значение "{}"
2040 Возвращает result
```

<a id="sym-1981186"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2045 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(MemoryUnmapFlags value)
```

Границы Ctags · строки 2045–2056

```
2047 Объявляет — std::string result = "{";
2048 Если ( value & MemoryUnmapFlagBits::eReserveEXT )
2049   Обновляет result операцией += с " ReserveEXT |"
2051 Если ( result.size() > 1 )
2052   Записывает в result.back() значение '}'
2053 Иначе
2054   Записывает в result значение "{}"
2055 Возвращает result
```

<a id="sym-1981187"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2058 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(BufferUsageFlags2 value)
```

Границы Ctags · строки 2058–2135

```
2060 Объявляет — std::string result = "{";
2061 Если ( value & BufferUsageFlagBits2::eTransferSrc )
2062   Обновляет result операцией += с " TransferSrc |"
2063 Если ( value & BufferUsageFlagBits2::eTransferDst )
2064   Обновляет result операцией += с " TransferDst |"
2065 Если ( value & BufferUsageFlagBits2::eUniformTexelBuffer )
2066   Обновляет result операцией += с " UniformTexelBuffer |"
2067 Если ( value & BufferUsageFlagBits2::eStorageTexelBuffer )
2068   Обновляет result операцией += с " StorageTexelBuffer |"
2069 Если ( value & BufferUsageFlagBits2::eUniformBuffer )
2070   Обновляет result операцией += с " UniformBuffer |"
2071 Если ( value & BufferUsageFlagBits2::eStorageBuffer )
2072   Обновляет result операцией += с " StorageBuffer |"
2073 Если ( value & BufferUsageFlagBits2::eIndexBuffer )
2074   Обновляет result операцией += с " IndexBuffer |"
2075 Если ( value & BufferUsageFlagBits2::eVertexBuffer )
2076   Обновляет result операцией += с " VertexBuffer |"
2077 Если ( value & BufferUsageFlagBits2::eIndirectBuffer )
2078   Обновляет result операцией += с " IndirectBuffer |"
2079 Если ( value & BufferUsageFlagBits2::eShaderDeviceAddress )
2080   Обновляет result операцией += с " ShaderDeviceAddress |"
2081 Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
2082   Если ( value & BufferUsageFlagBits2::eExecutionGraphScratchAMDX )
2083     Обновляет result операцией += с " ExecutionGraphScratchAMDX |"
2085 Если ( value & BufferUsageFlagBits2::eDescriptorHeapEXT )
2086   Обновляет result операцией += с " DescriptorHeapEXT |"
2087 Если ( value & BufferUsageFlagBits2::eConditionalRenderingEXT )
2088   Обновляет result операцией += с " ConditionalRenderingEXT |"
2089 Если ( value & BufferUsageFlagBits2::eShaderBindingTableKHR )
2090   Обновляет result операцией += с " ShaderBindingTableKHR |"
2091 Если ( value & BufferUsageFlagBits2::eTransformFeedbackBufferEXT )
2092   Обновляет result операцией += с " TransformFeedbackBufferEXT |"
2093 Если ( value & BufferUsageFlagBits2::eTransformFeedbackCounterBufferEXT )
2094   Обновляет result операцией += с " TransformFeedbackCounterBufferEXT |"
2095 Если ( value & BufferUsageFlagBits2::eVideoDecodeSrcKHR )
2096   Обновляет result операцией += с " VideoDecodeSrcKHR |"
2097 Если ( value & BufferUsageFlagBits2::eVideoDecodeDstKHR )
2098   Обновляет result операцией += с " VideoDecodeDstKHR |"
2099 Если ( value & BufferUsageFlagBits2::eVideoEncodeDstKHR )
2100   Обновляет result операцией += с " VideoEncodeDstKHR |"
2101 Если ( value & BufferUsageFlagBits2::eVideoEncodeSrcKHR )
2102   Обновляет result операцией += с " VideoEncodeSrcKHR |"
2103 Если ( value & BufferUsageFlagBits2::eAccelerationStructureBuildInputReadOnlyKHR )
2104   Обновляет result операцией += с " AccelerationStructureBuildInputReadOnlyKHR |"
2105 Если ( value & BufferUsageFlagBits2::eAccelerationStructureStorageKHR )
2106   Обновляет result операцией += с " AccelerationStructureStorageKHR |"
2107 Если ( value & BufferUsageFlagBits2::eSamplerDescriptorBufferEXT )
2108   Обновляет result операцией += с " SamplerDescriptorBufferEXT |"
2109 Если ( value & BufferUsageFlagBits2::eResourceDescriptorBufferEXT )
2110   Обновляет result операцией += с " ResourceDescriptorBufferEXT |"
2111 Если ( value & BufferUsageFlagBits2::ePushDescriptorsDescriptorBufferEXT )
2112   Обновляет result операцией += с " PushDescriptorsDescriptorBufferEXT |"
2113 Если ( value & BufferUsageFlagBits2::eMicromapBuildInputReadOnlyEXT )
2114   Обновляет result операцией += с " MicromapBuildInputReadOnlyEXT |"
2115 Если ( value & BufferUsageFlagBits2::eMicromapStorageEXT )
2116   Обновляет result операцией += с " MicromapStorageEXT |"
2117 Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
2118   Если ( value & BufferUsageFlagBits2::eCompressedDataDgf1AMDX )
2119     Обновляет result операцией += с " CompressedDataDgf1AMDX |"
2121 Если ( value & BufferUsageFlagBits2::eDataGraphForeignDescriptorARM )
2122   Обновляет result операцией += с " DataGraphForeignDescriptorARM |"
2123 Если ( value & BufferUsageFlagBits2::eTileMemoryQCOM )
2124   Обновляет result операцией += с " TileMemoryQCOM |"
2125 Если ( value & BufferUsageFlagBits2::eMemoryDecompressionEXT )
2126   Обновляет result операцией += с " MemoryDecompressionEXT |"
2127 Если ( value & BufferUsageFlagBits2::ePreprocessBufferEXT )
2128   Обновляет result операцией += с " PreprocessBufferEXT |"
2130 Если ( result.size() > 1 )
2131   Записывает в result.back() значение '}'
2132 Иначе
2133   Записывает в result значение "{}"
2134 Возвращает result
```

<a id="sym-1981188"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2137 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(HostImageCopyFlags value)
```

Границы Ctags · строки 2137–2148

```
2139 Объявляет — std::string result = "{";
2140 Если ( value & HostImageCopyFlagBits::eMemcpy )
2141   Обновляет result операцией += с " Memcpy |"
2143 Если ( result.size() > 1 )
2144   Записывает в result.back() значение '}'
2145 Иначе
2146   Записывает в result значение "{}"
2147 Возвращает result
```

<a id="sym-1981189"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2150 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCreateFlags2 value)
```

Границы Ctags · строки 2150–2241

```
2152 Объявляет — std::string result = "{";
2153 Если ( value & PipelineCreateFlagBits2::eDisableOptimization )
2154   Обновляет result операцией += с " DisableOptimization |"
2155 Если ( value & PipelineCreateFlagBits2::eAllowDerivatives )
2156   Обновляет result операцией += с " AllowDerivatives |"
2157 Если ( value & PipelineCreateFlagBits2::eDerivative )
2158   Обновляет result операцией += с " Derivative |"
2159 Если ( value & PipelineCreateFlagBits2::eViewIndexFromDeviceIndex )
2160   Обновляет result операцией += с " ViewIndexFromDeviceIndex |"
2161 Если ( value & PipelineCreateFlagBits2::eDispatchBase )
2162   Обновляет result операцией += с " DispatchBase |"
2163 Если ( value & PipelineCreateFlagBits2::eFailOnPipelineCompileRequired )
2164   Обновляет result операцией += с " FailOnPipelineCompileRequired |"
2165 Если ( value & PipelineCreateFlagBits2::eEarlyReturnOnFailure )
2166   Обновляет result операцией += с " EarlyReturnOnFailure |"
2167 Если ( value & PipelineCreateFlagBits2::eNoProtectedAccess )
2168   Обновляет result операцией += с " NoProtectedAccess |"
2169 Если ( value & PipelineCreateFlagBits2::eProtectedAccessOnly )
2170   Обновляет result операцией += с " ProtectedAccessOnly |"
2171 Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
2172   Если ( value & PipelineCreateFlagBits2::eExecutionGraphAMDX )
2173     Обновляет result операцией += с " ExecutionGraphAMDX |"
2175 Если ( value & PipelineCreateFlagBits2::eDescriptorHeapEXT )
2176   Обновляет result операцией += с " DescriptorHeapEXT |"
2177 Если ( value & PipelineCreateFlagBits2::eRayTracingAllowSpheresAndLinearSweptSpheresNV )
2178   Обновляет result операцией += с " RayTracingAllowSpheresAndLinearSweptSpheresNV |"
2179 Если ( value & PipelineCreateFlagBits2::eEnableLegacyDitheringEXT )
2180   Обновляет result операцией += с " EnableLegacyDitheringEXT |"
2181 Если ( value & PipelineCreateFlagBits2::eDeferCompileNV )
2182   Обновляет result операцией += с " DeferCompileNV |"
2183 Если ( value & PipelineCreateFlagBits2::eCaptureStatisticsKHR )
2184   Обновляет result операцией += с " CaptureStatisticsKHR |"
2185 Если ( value & PipelineCreateFlagBits2::eCaptureInternalRepresentationsKHR )
2186   Обновляет result операцией += с " CaptureInternalRepresentationsKHR |"
2187 Если ( value & PipelineCreateFlagBits2::eLinkTimeOptimizationEXT )
2188   Обновляет result операцией += с " LinkTimeOptimizationEXT |"
2189 Если ( value & PipelineCreateFlagBits2::eRetainLinkTimeOptimizationInfoEXT )
2190   Обновляет result операцией += с " RetainLinkTimeOptimizationInfoEXT |"
2191 Если ( value & PipelineCreateFlagBits2::eLibraryKHR )
2192   Обновляет result операцией += с " LibraryKHR |"
2193 Если ( value & PipelineCreateFlagBits2::eRayTracingSkipTrianglesKHR )
2194   Обновляет result операцией += с " RayTracingSkipTrianglesKHR |"
2195 Если ( value & PipelineCreateFlagBits2::eRayTracingSkipAabbsKHR )
2196   Обновляет result операцией += с " RayTracingSkipAabbsKHR |"
2197 Если ( value & PipelineCreateFlagBits2::eRayTracingNoNullAnyHitShadersKHR )
2198   Обновляет result операцией += с " RayTracingNoNullAnyHitShadersKHR |"
2199 Если ( value & PipelineCreateFlagBits2::eRayTracingNoNullClosestHitShadersKHR )
2200   Обновляет result операцией += с " RayTracingNoNullClosestHitShadersKHR |"
2201 Если ( value & PipelineCreateFlagBits2::eRayTracingNoNullMissShadersKHR )
2202   Обновляет result операцией += с " RayTracingNoNullMissShadersKHR |"
2203 Если ( value & PipelineCreateFlagBits2::eRayTracingNoNullIntersectionShadersKHR )
2204   Обновляет result операцией += с " RayTracingNoNullIntersectionShadersKHR |"
2205 Если ( value & PipelineCreateFlagBits2::eRayTracingShaderGroupHandleCaptureReplayKHR )
2206   Обновляет result операцией += с " RayTracingShaderGroupHandleCaptureReplayKHR |"
2207 Если ( value & PipelineCreateFlagBits2::eIndirectBindableNV )
2208   Обновляет result операцией += с " IndirectBindableNV |"
2209 Если ( value & PipelineCreateFlagBits2::eRayTracingAllowMotionNV )
2210   Обновляет result операцией += с " RayTracingAllowMotionNV |"
2211 Если ( value & PipelineCreateFlagBits2::eRenderingFragmentShadingRateAttachmentKHR )
2212   Обновляет result операцией += с " RenderingFragmentShadingRateAttachmentKHR |"
2213 Если ( value & PipelineCreateFlagBits2::eRenderingFragmentDensityMapAttachmentEXT )
2214   Обновляет result операцией += с " RenderingFragmentDensityMapAttachmentEXT |"
2215 Если ( value & PipelineCreateFlagBits2::eRayTracingOpacityMicromapEXT )
2216   Обновляет result операцией += с " RayTracingOpacityMicromapEXT |"
2217 Если ( value & PipelineCreateFlagBits2::eColorAttachmentFeedbackLoopEXT )
2218   Обновляет result операцией += с " ColorAttachmentFeedbackLoopEXT |"
2219 Если ( value & PipelineCreateFlagBits2::eDepthStencilAttachmentFeedbackLoopEXT )
2220   Обновляет result операцией += с " DepthStencilAttachmentFeedbackLoopEXT |"
2221 Если ( value & PipelineCreateFlagBits2::eRayTracingDisplacementMicromapNV )
2222   Обновляет result операцией += с " RayTracingDisplacementMicromapNV |"
2223 Если ( value & PipelineCreateFlagBits2::eDescriptorBufferEXT )
2224   Обновляет result операцией += с " DescriptorBufferEXT |"
2225 Если ( value & PipelineCreateFlagBits2::eDisallowOpacityMicromapARM )
2226   Обновляет result операцией += с " DisallowOpacityMicromapARM |"
2227 Если ( value & PipelineCreateFlagBits2::eCaptureDataKHR )
2228   Обновляет result операцией += с " CaptureDataKHR |"
2229 Если ( value & PipelineCreateFlagBits2::eIndirectBindableEXT )
2230   Обновляет result операцией += с " IndirectBindableEXT |"
2231 Если ( value & PipelineCreateFlagBits2::ePerLayerFragmentDensityVALVE )
2232   Обновляет result операцией += с " PerLayerFragmentDensityVALVE |"
2233 Если ( value & PipelineCreateFlagBits2::e64BitIndexingEXT )
2234   Обновляет result операцией += с " 64BitIndexingEXT |"
2236 Если ( result.size() > 1 )
2237   Записывает в result.back() значение '}'
2238 Иначе
2239   Записывает в result значение "{}"
2240 Возвращает result
```

<a id="sym-1981190"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2245 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(CompositeAlphaFlagsKHR value)
```

Границы Ctags · строки 2245–2262

```
2247 Объявляет — std::string result = "{";
2248 Если ( value & CompositeAlphaFlagBitsKHR::eOpaque )
2249   Обновляет result операцией += с " Opaque |"
2250 Если ( value & CompositeAlphaFlagBitsKHR::ePreMultiplied )
2251   Обновляет result операцией += с " PreMultiplied |"
2252 Если ( value & CompositeAlphaFlagBitsKHR::ePostMultiplied )
2253   Обновляет result операцией += с " PostMultiplied |"
2254 Если ( value & CompositeAlphaFlagBitsKHR::eInherit )
2255   Обновляет result операцией += с " Inherit |"
2257 Если ( result.size() > 1 )
2258   Записывает в result.back() значение '}'
2259 Иначе
2260   Записывает в result значение "{}"
2261 Возвращает result
```

<a id="sym-1981191"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2266 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SwapchainCreateFlagsKHR value)
```

Границы Ctags · строки 2266–2289

```
2268 Объявляет — std::string result = "{";
2269 Если ( value & SwapchainCreateFlagBitsKHR::eSplitInstanceBindRegions )
2270   Обновляет result операцией += с " SplitInstanceBindRegions |"
2271 Если ( value & SwapchainCreateFlagBitsKHR::eProtected )
2272   Обновляет result операцией += с " Protected |"
2273 Если ( value & SwapchainCreateFlagBitsKHR::eMutableFormat )
2274   Обновляет result операцией += с " MutableFormat |"
2275 Если ( value & SwapchainCreateFlagBitsKHR::ePresentTimingEXT )
2276   Обновляет result операцией += с " PresentTimingEXT |"
2277 Если ( value & SwapchainCreateFlagBitsKHR::ePresentId2 )
2278   Обновляет result операцией += с " PresentId2 |"
2279 Если ( value & SwapchainCreateFlagBitsKHR::ePresentWait2 )
2280   Обновляет result операцией += с " PresentWait2 |"
2281 Если ( value & SwapchainCreateFlagBitsKHR::eDeferredMemoryAllocation )
2282   Обновляет result операцией += с " DeferredMemoryAllocation |"
2284 Если ( result.size() > 1 )
2285   Записывает в result.back() значение '}'
2286 Иначе
2287   Записывает в result значение "{}"
2288 Возвращает result
```

<a id="sym-1981192"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2291 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DeviceGroupPresentModeFlagsKHR value)
```

Границы Ctags · строки 2291–2308

```
2293 Объявляет — std::string result = "{";
2294 Если ( value & DeviceGroupPresentModeFlagBitsKHR::eLocal )
2295   Обновляет result операцией += с " Local |"
2296 Если ( value & DeviceGroupPresentModeFlagBitsKHR::eRemote )
2297   Обновляет result операцией += с " Remote |"
2298 Если ( value & DeviceGroupPresentModeFlagBitsKHR::eSum )
2299   Обновляет result операцией += с " Sum |"
2300 Если ( value & DeviceGroupPresentModeFlagBitsKHR::eLocalMultiDevice )
2301   Обновляет result операцией += с " LocalMultiDevice |"
2303 Если ( result.size() > 1 )
2304   Записывает в result.back() значение '}'
2305 Иначе
2306   Записывает в result значение "{}"
2307 Возвращает result
```

<a id="sym-1981193"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2312 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplayModeCreateFlagsKHR)
```

Границы Ctags · строки 2312–2315

```
2314 Возвращает "{}"
```

<a id="sym-1981194"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2317 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DisplayPlaneAlphaFlagsKHR value)
```

Границы Ctags · строки 2317–2334

```
2319 Объявляет — std::string result = "{";
2320 Если ( value & DisplayPlaneAlphaFlagBitsKHR::eOpaque )
2321   Обновляет result операцией += с " Opaque |"
2322 Если ( value & DisplayPlaneAlphaFlagBitsKHR::eGlobal )
2323   Обновляет result операцией += с " Global |"
2324 Если ( value & DisplayPlaneAlphaFlagBitsKHR::ePerPixel )
2325   Обновляет result операцией += с " PerPixel |"
2326 Если ( value & DisplayPlaneAlphaFlagBitsKHR::ePerPixelPremultiplied )
2327   Обновляет result операцией += с " PerPixelPremultiplied |"
2329 Если ( result.size() > 1 )
2330   Записывает в result.back() значение '}'
2331 Иначе
2332   Записывает в result значение "{}"
2333 Возвращает result
```

<a id="sym-1981195"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2336 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplaySurfaceCreateFlagsKHR)
```

Границы Ctags · строки 2336–2339

```
2338 Возвращает "{}"
```

<a id="sym-1981196"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2341 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SurfaceTransformFlagsKHR value)
```

Границы Ctags · строки 2341–2368

```
2343 Объявляет — std::string result = "{";
2344 Если ( value & SurfaceTransformFlagBitsKHR::eIdentity )
2345   Обновляет result операцией += с " Identity |"
2346 Если ( value & SurfaceTransformFlagBitsKHR::eRotate90 )
2347   Обновляет result операцией += с " Rotate90 |"
2348 Если ( value & SurfaceTransformFlagBitsKHR::eRotate180 )
2349   Обновляет result операцией += с " Rotate180 |"
2350 Если ( value & SurfaceTransformFlagBitsKHR::eRotate270 )
2351   Обновляет result операцией += с " Rotate270 |"
2352 Если ( value & SurfaceTransformFlagBitsKHR::eHorizontalMirror )
2353   Обновляет result операцией += с " HorizontalMirror |"
2354 Если ( value & SurfaceTransformFlagBitsKHR::eHorizontalMirrorRotate90 )
2355   Обновляет result операцией += с " HorizontalMirrorRotate90 |"
2356 Если ( value & SurfaceTransformFlagBitsKHR::eHorizontalMirrorRotate180 )
2357   Обновляет result операцией += с " HorizontalMirrorRotate180 |"
2358 Если ( value & SurfaceTransformFlagBitsKHR::eHorizontalMirrorRotate270 )
2359   Обновляет result операцией += с " HorizontalMirrorRotate270 |"
2360 Если ( value & SurfaceTransformFlagBitsKHR::eInherit )
2361   Обновляет result операцией += с " Inherit |"
2363 Если ( result.size() > 1 )
2364   Записывает в result.back() значение '}'
2365 Иначе
2366   Записывает в result значение "{}"
2367 Возвращает result
```

<a id="sym-1981197"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2373 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(XlibSurfaceCreateFlagsKHR)
```

Границы Ctags · строки 2373–2376

```
2375 Возвращает "{}"
```

<a id="sym-1981198"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2382 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(XcbSurfaceCreateFlagsKHR)
```

Границы Ctags · строки 2382–2385

```
2384 Возвращает "{}"
```

<a id="sym-1981199"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2391 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(WaylandSurfaceCreateFlagsKHR)
```

Границы Ctags · строки 2391–2394

```
2393 Возвращает "{}"
```

<a id="sym-1981200"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2400 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AndroidSurfaceCreateFlagsKHR)
```

Границы Ctags · строки 2400–2403

```
2402 Возвращает "{}"
```

<a id="sym-1981201"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2409 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(Win32SurfaceCreateFlagsKHR)
```

Границы Ctags · строки 2409–2412

```
2411 Возвращает "{}"
```

<a id="sym-1981202"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2417 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DebugReportFlagsEXT value)
```

Границы Ctags · строки 2417–2436

```
2419 Объявляет — std::string result = "{";
2420 Если ( value & DebugReportFlagBitsEXT::eInformation )
2421   Обновляет result операцией += с " Information |"
2422 Если ( value & DebugReportFlagBitsEXT::eWarning )
2423   Обновляет result операцией += с " Warning |"
2424 Если ( value & DebugReportFlagBitsEXT::ePerformanceWarning )
2425   Обновляет result операцией += с " PerformanceWarning |"
2426 Если ( value & DebugReportFlagBitsEXT::eError )
2427   Обновляет result операцией += с " Error |"
2428 Если ( value & DebugReportFlagBitsEXT::eDebug )
2429   Обновляет result операцией += с " Debug |"
2431 Если ( result.size() > 1 )
2432   Записывает в result.back() значение '}'
2433 Иначе
2434   Записывает в result значение "{}"
2435 Возвращает result
```

<a id="sym-1981203"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2440 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoCodecOperationFlagsKHR value)
```

Границы Ctags · строки 2440–2463

```
2442 Объявляет — std::string result = "{";
2443 Если ( value & VideoCodecOperationFlagBitsKHR::eEncodeH264 )
2444   Обновляет result операцией += с " EncodeH264 |"
2445 Если ( value & VideoCodecOperationFlagBitsKHR::eEncodeH265 )
2446   Обновляет result операцией += с " EncodeH265 |"
2447 Если ( value & VideoCodecOperationFlagBitsKHR::eDecodeH264 )
2448   Обновляет result операцией += с " DecodeH264 |"
2449 Если ( value & VideoCodecOperationFlagBitsKHR::eDecodeH265 )
2450   Обновляет result операцией += с " DecodeH265 |"
2451 Если ( value & VideoCodecOperationFlagBitsKHR::eDecodeAv1 )
2452   Обновляет result операцией += с " DecodeAv1 |"
2453 Если ( value & VideoCodecOperationFlagBitsKHR::eEncodeAv1 )
2454   Обновляет result операцией += с " EncodeAv1 |"
2455 Если ( value & VideoCodecOperationFlagBitsKHR::eDecodeVp9 )
2456   Обновляет result операцией += с " DecodeVp9 |"
2458 Если ( result.size() > 1 )
2459   Записывает в result.back() значение '}'
2460 Иначе
2461   Записывает в result значение "None"
2462 Возвращает result
```

<a id="sym-1981204"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2465 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoChromaSubsamplingFlagsKHR value)
```

Границы Ctags · строки 2465–2482

```
2467 Объявляет — std::string result = "{";
2468 Если ( value & VideoChromaSubsamplingFlagBitsKHR::eMonochrome )
2469   Обновляет result операцией += с " Monochrome |"
2470 Если ( value & VideoChromaSubsamplingFlagBitsKHR::e420 )
2471   Обновляет result операцией += с " 420 |"
2472 Если ( value & VideoChromaSubsamplingFlagBitsKHR::e422 )
2473   Обновляет result операцией += с " 422 |"
2474 Если ( value & VideoChromaSubsamplingFlagBitsKHR::e444 )
2475   Обновляет result операцией += с " 444 |"
2477 Если ( result.size() > 1 )
2478   Записывает в result.back() значение '}'
2479 Иначе
2480   Записывает в result значение "Invalid"
2481 Возвращает result
```

<a id="sym-1981205"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2484 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoComponentBitDepthFlagsKHR value)
```

Границы Ctags · строки 2484–2499

```
2486 Объявляет — std::string result = "{";
2487 Если ( value & VideoComponentBitDepthFlagBitsKHR::e8 )
2488   Обновляет result операцией += с " 8 |"
2489 Если ( value & VideoComponentBitDepthFlagBitsKHR::e10 )
2490   Обновляет result операцией += с " 10 |"
2491 Если ( value & VideoComponentBitDepthFlagBitsKHR::e12 )
2492   Обновляет result операцией += с " 12 |"
2494 Если ( result.size() > 1 )
2495   Записывает в result.back() значение '}'
2496 Иначе
2497   Записывает в result значение "Invalid"
2498 Возвращает result
```

<a id="sym-1981206"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2501 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoCapabilityFlagsKHR value)
```

Границы Ctags · строки 2501–2514

```
2503 Объявляет — std::string result = "{";
2504 Если ( value & VideoCapabilityFlagBitsKHR::eProtectedContent )
2505   Обновляет result операцией += с " ProtectedContent |"
2506 Если ( value & VideoCapabilityFlagBitsKHR::eSeparateReferenceImages )
2507   Обновляет result операцией += с " SeparateReferenceImages |"
2509 Если ( result.size() > 1 )
2510   Записывает в result.back() значение '}'
2511 Иначе
2512   Записывает в result значение "{}"
2513 Возвращает result
```

<a id="sym-1981207"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2516 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoSessionCreateFlagsKHR value)
```

Границы Ctags · строки 2516–2537

```
2518 Объявляет — std::string result = "{";
2519 Если ( value & VideoSessionCreateFlagBitsKHR::eProtectedContent )
2520   Обновляет result операцией += с " ProtectedContent |"
2521 Если ( value & VideoSessionCreateFlagBitsKHR::eAllowEncodeParameterOptimizations )
2522   Обновляет result операцией += с " AllowEncodeParameterOptimizations |"
2523 Если ( value & VideoSessionCreateFlagBitsKHR::eInlineQueries )
2524   Обновляет result операцией += с " InlineQueries |"
2525 Если ( value & VideoSessionCreateFlagBitsKHR::eAllowEncodeQuantizationDeltaMap )
2526   Обновляет result операцией += с " AllowEncodeQuantizationDeltaMap |"
2527 Если ( value & VideoSessionCreateFlagBitsKHR::eAllowEncodeEmphasisMap )
2528   Обновляет result операцией += с " AllowEncodeEmphasisMap |"
2529 Если ( value & VideoSessionCreateFlagBitsKHR::eInlineSessionParameters )
2530   Обновляет result операцией += с " InlineSessionParameters |"
2532 Если ( result.size() > 1 )
2533   Записывает в result.back() значение '}'
2534 Иначе
2535   Записывает в result значение "{}"
2536 Возвращает result
```

<a id="sym-1981208"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2539 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoSessionParametersCreateFlagsKHR value)
```

Границы Ctags · строки 2539–2550

```
2541 Объявляет — std::string result = "{";
2542 Если ( value & VideoSessionParametersCreateFlagBitsKHR::eQuantizationMapCompatible )
2543   Обновляет result операцией += с " QuantizationMapCompatible |"
2545 Если ( result.size() > 1 )
2546   Записывает в result.back() значение '}'
2547 Иначе
2548   Записывает в result значение "{}"
2549 Возвращает result
```

<a id="sym-1981209"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2552 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoBeginCodingFlagsKHR)
```

Границы Ctags · строки 2552–2555

```
2554 Возвращает "{}"
```

<a id="sym-1981210"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2557 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEndCodingFlagsKHR)
```

Границы Ctags · строки 2557–2560

```
2559 Возвращает "{}"
```

<a id="sym-1981211"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2562 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoCodingControlFlagsKHR value)
```

Границы Ctags · строки 2562–2577

```
2564 Объявляет — std::string result = "{";
2565 Если ( value & VideoCodingControlFlagBitsKHR::eReset )
2566   Обновляет result операцией += с " Reset |"
2567 Если ( value & VideoCodingControlFlagBitsKHR::eEncodeRateControl )
2568   Обновляет result операцией += с " EncodeRateControl |"
2569 Если ( value & VideoCodingControlFlagBitsKHR::eEncodeQualityLevel )
2570   Обновляет result операцией += с " EncodeQualityLevel |"
2572 Если ( result.size() > 1 )
2573   Записывает в result.back() значение '}'
2574 Иначе
2575   Записывает в result значение "{}"
2576 Возвращает result
```

<a id="sym-1981212"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2581 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeCapabilityFlagsKHR value)
```

Границы Ctags · строки 2581–2594

```
2583 Объявляет — std::string result = "{";
2584 Если ( value & VideoDecodeCapabilityFlagBitsKHR::eDpbAndOutputCoincide )
2585   Обновляет result операцией += с " DpbAndOutputCoincide |"
2586 Если ( value & VideoDecodeCapabilityFlagBitsKHR::eDpbAndOutputDistinct )
2587   Обновляет result операцией += с " DpbAndOutputDistinct |"
2589 Если ( result.size() > 1 )
2590   Записывает в result.back() значение '}'
2591 Иначе
2592   Записывает в result значение "{}"
2593 Возвращает result
```

<a id="sym-1981213"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2596 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeUsageFlagsKHR value)
```

Границы Ctags · строки 2596–2611

```
2598 Объявляет — std::string result = "{";
2599 Если ( value & VideoDecodeUsageFlagBitsKHR::eTranscoding )
2600   Обновляет result операцией += с " Transcoding |"
2601 Если ( value & VideoDecodeUsageFlagBitsKHR::eOffline )
2602   Обновляет result операцией += с " Offline |"
2603 Если ( value & VideoDecodeUsageFlagBitsKHR::eStreaming )
2604   Обновляет result операцией += с " Streaming |"
2606 Если ( result.size() > 1 )
2607   Записывает в result.back() значение '}'
2608 Иначе
2609   Записывает в result значение "Default"
2610 Возвращает result
```

<a id="sym-1981214"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2613 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeFlagsKHR)
```

Границы Ctags · строки 2613–2616

```
2615 Возвращает "{}"
```

<a id="sym-1981215"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2620 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationStateStreamCreateFlagsEXT)
```

Границы Ctags · строки 2620–2623

```
2622 Возвращает "{}"
```

<a id="sym-1981216"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2627 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH264CapabilityFlagsKHR value)
```

Границы Ctags · строки 2627–2658

```
2629 Объявляет — std::string result = "{";
2630 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eHrdCompliance )
2631   Обновляет result операцией += с " HrdCompliance |"
2632 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::ePredictionWeightTableGenerated )
2633   Обновляет result операцией += с " PredictionWeightTableGenerated |"
2634 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eRowUnalignedSlice )
2635   Обновляет result операцией += с " RowUnalignedSlice |"
2636 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eDifferentSliceType )
2637   Обновляет result операцией += с " DifferentSliceType |"
2638 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eBFrameInL0List )
2639   Обновляет result операцией += с " BFrameInL0List |"
2640 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eBFrameInL1List )
2641   Обновляет result операцией += с " BFrameInL1List |"
2642 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::ePerPictureTypeMinMaxQp )
2643   Обновляет result операцией += с " PerPictureTypeMinMaxQp |"
2644 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::ePerSliceConstantQp )
2645   Обновляет result операцией += с " PerSliceConstantQp |"
2646 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eGeneratePrefixNalu )
2647   Обновляет result операцией += с " GeneratePrefixNalu |"
2648 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eBPictureIntraRefresh )
2649   Обновляет result операцией += с " BPictureIntraRefresh |"
2650 Если ( value & VideoEncodeH264CapabilityFlagBitsKHR::eMbQpDiffWraparound )
2651   Обновляет result операцией += с " MbQpDiffWraparound |"
2653 Если ( result.size() > 1 )
2654   Записывает в result.back() значение '}'
2655 Иначе
2656   Записывает в result значение "{}"
2657 Возвращает result
```

<a id="sym-1981217"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2660 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH264StdFlagsKHR value)
```

Границы Ctags · строки 2660–2709

```
2662 Объявляет — std::string result = "{";
2663 Если ( value & VideoEncodeH264StdFlagBitsKHR::eSeparateColorPlaneFlagSet )
2664   Обновляет result операцией += с " SeparateColorPlaneFlagSet |"
2665 Если ( value & VideoEncodeH264StdFlagBitsKHR::eQpprimeYZeroTransformBypassFlagSet )
2666   Обновляет result операцией += с " QpprimeYZeroTransformBypassFlagSet |"
2667 Если ( value & VideoEncodeH264StdFlagBitsKHR::eScalingMatrixPresentFlagSet )
2668   Обновляет result операцией += с " ScalingMatrixPresentFlagSet |"
2669 Если ( value & VideoEncodeH264StdFlagBitsKHR::eChromaQpIndexOffset )
2670   Обновляет result операцией += с " ChromaQpIndexOffset |"
2671 Если ( value & VideoEncodeH264StdFlagBitsKHR::eSecondChromaQpIndexOffset )
2672   Обновляет result операцией += с " SecondChromaQpIndexOffset |"
2673 Если ( value & VideoEncodeH264StdFlagBitsKHR::ePicInitQpMinus26 )
2674   Обновляет result операцией += с " PicInitQpMinus26 |"
2675 Если ( value & VideoEncodeH264StdFlagBitsKHR::eWeightedPredFlagSet )
2676   Обновляет result операцией += с " WeightedPredFlagSet |"
2677 Если ( value & VideoEncodeH264StdFlagBitsKHR::eWeightedBipredIdcExplicit )
2678   Обновляет result операцией += с " WeightedBipredIdcExplicit |"
2679 Если ( value & VideoEncodeH264StdFlagBitsKHR::eWeightedBipredIdcImplicit )
2680   Обновляет result операцией += с " WeightedBipredIdcImplicit |"
2681 Если ( value & VideoEncodeH264StdFlagBitsKHR::eTransform8X8ModeFlagSet )
2682   Обновляет result операцией += с " Transform8X8ModeFlagSet |"
2683 Если ( value & VideoEncodeH264StdFlagBitsKHR::eDirectSpatialMvPredFlagUnset )
2684   Обновляет result операцией += с " DirectSpatialMvPredFlagUnset |"
2685 Если ( value & VideoEncodeH264StdFlagBitsKHR::eEntropyCodingModeFlagUnset )
2686   Обновляет result операцией += с " EntropyCodingModeFlagUnset |"
2687 Если ( value & VideoEncodeH264StdFlagBitsKHR::eEntropyCodingModeFlagSet )
2688   Обновляет result операцией += с " EntropyCodingModeFlagSet |"
2689 Если ( value & VideoEncodeH264StdFlagBitsKHR::eDirect8X8InferenceFlagUnset )
2690   Обновляет result операцией += с " Direct8X8InferenceFlagUnset |"
2691 Если ( value & VideoEncodeH264StdFlagBitsKHR::eConstrainedIntraPredFlagSet )
2692   Обновляет result операцией += с " ConstrainedIntraPredFlagSet |"
2693 Если ( value & VideoEncodeH264StdFlagBitsKHR::eDeblockingFilterDisabled )
2694   Обновляет result операцией += с " DeblockingFilterDisabled |"
2695 Если ( value & VideoEncodeH264StdFlagBitsKHR::eDeblockingFilterEnabled )
2696   Обновляет result операцией += с " DeblockingFilterEnabled |"
2697 Если ( value & VideoEncodeH264StdFlagBitsKHR::eDeblockingFilterPartial )
2698   Обновляет result операцией += с " DeblockingFilterPartial |"
2699 Если ( value & VideoEncodeH264StdFlagBitsKHR::eSliceQpDelta )
2700   Обновляет result операцией += с " SliceQpDelta |"
2701 Если ( value & VideoEncodeH264StdFlagBitsKHR::eDifferentSliceQpDelta )
2702   Обновляет result операцией += с " DifferentSliceQpDelta |"
2704 Если ( result.size() > 1 )
2705   Записывает в result.back() значение '}'
2706 Иначе
2707   Записывает в result значение "{}"
2708 Возвращает result
```

<a id="sym-1981218"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2711 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH264RateControlFlagsKHR value)
```

Границы Ctags · строки 2711–2730

```
2713 Объявляет — std::string result = "{";
2714 Если ( value & VideoEncodeH264RateControlFlagBitsKHR::eAttemptHrdCompliance )
2715   Обновляет result операцией += с " AttemptHrdCompliance |"
2716 Если ( value & VideoEncodeH264RateControlFlagBitsKHR::eRegularGop )
2717   Обновляет result операцией += с " RegularGop |"
2718 Если ( value & VideoEncodeH264RateControlFlagBitsKHR::eReferencePatternFlat )
2719   Обновляет result операцией += с " ReferencePatternFlat |"
2720 Если ( value & VideoEncodeH264RateControlFlagBitsKHR::eReferencePatternDyadic )
2721   Обновляет result операцией += с " ReferencePatternDyadic |"
2722 Если ( value & VideoEncodeH264RateControlFlagBitsKHR::eTemporalLayerPatternDyadic )
2723   Обновляет result операцией += с " TemporalLayerPatternDyadic |"
2725 Если ( result.size() > 1 )
2726   Записывает в result.back() значение '}'
2727 Иначе
2728   Записывает в result значение "{}"
2729 Возвращает result
```

<a id="sym-1981219"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2734 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265CapabilityFlagsKHR value)
```

Границы Ctags · строки 2734–2767

```
2736 Объявляет — std::string result = "{";
2737 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eHrdCompliance )
2738   Обновляет result операцией += с " HrdCompliance |"
2739 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::ePredictionWeightTableGenerated )
2740   Обновляет result операцией += с " PredictionWeightTableGenerated |"
2741 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eRowUnalignedSliceSegment )
2742   Обновляет result операцией += с " RowUnalignedSliceSegment |"
2743 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eDifferentSliceSegmentType )
2744   Обновляет result операцией += с " DifferentSliceSegmentType |"
2745 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eBFrameInL0List )
2746   Обновляет result операцией += с " BFrameInL0List |"
2747 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eBFrameInL1List )
2748   Обновляет result операцией += с " BFrameInL1List |"
2749 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::ePerPictureTypeMinMaxQp )
2750   Обновляет result операцией += с " PerPictureTypeMinMaxQp |"
2751 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::ePerSliceSegmentConstantQp )
2752   Обновляет result операцией += с " PerSliceSegmentConstantQp |"
2753 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eMultipleTilesPerSliceSegment )
2754   Обновляет result операцией += с " MultipleTilesPerSliceSegment |"
2755 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eMultipleSliceSegmentsPerTile )
2756   Обновляет result операцией += с " MultipleSliceSegmentsPerTile |"
2757 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eBPictureIntraRefresh )
2758   Обновляет result операцией += с " BPictureIntraRefresh |"
2759 Если ( value & VideoEncodeH265CapabilityFlagBitsKHR::eCuQpDiffWraparound )
2760   Обновляет result операцией += с " CuQpDiffWraparound |"
2762 Если ( result.size() > 1 )
2763   Записывает в result.back() значение '}'
2764 Иначе
2765   Записывает в result значение "{}"
2766 Возвращает result
```

<a id="sym-1981220"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2769 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265StdFlagsKHR value)
```

Границы Ctags · строки 2769–2820

```
2771 Объявляет — std::string result = "{";
2772 Если ( value & VideoEncodeH265StdFlagBitsKHR::eSeparateColorPlaneFlagSet )
2773   Обновляет result операцией += с " SeparateColorPlaneFlagSet |"
2774 Если ( value & VideoEncodeH265StdFlagBitsKHR::eSampleAdaptiveOffsetEnabledFlagSet )
2775   Обновляет result операцией += с " SampleAdaptiveOffsetEnabledFlagSet |"
2776 Если ( value & VideoEncodeH265StdFlagBitsKHR::eScalingListDataPresentFlagSet )
2777   Обновляет result операцией += с " ScalingListDataPresentFlagSet |"
2778 Если ( value & VideoEncodeH265StdFlagBitsKHR::ePcmEnabledFlagSet )
2779   Обновляет result операцией += с " PcmEnabledFlagSet |"
2780 Если ( value & VideoEncodeH265StdFlagBitsKHR::eSpsTemporalMvpEnabledFlagSet )
2781   Обновляет result операцией += с " SpsTemporalMvpEnabledFlagSet |"
2782 Если ( value & VideoEncodeH265StdFlagBitsKHR::eInitQpMinus26 )
2783   Обновляет result операцией += с " InitQpMinus26 |"
2784 Если ( value & VideoEncodeH265StdFlagBitsKHR::eWeightedPredFlagSet )
2785   Обновляет result операцией += с " WeightedPredFlagSet |"
2786 Если ( value & VideoEncodeH265StdFlagBitsKHR::eWeightedBipredFlagSet )
2787   Обновляет result операцией += с " WeightedBipredFlagSet |"
2788 Если ( value & VideoEncodeH265StdFlagBitsKHR::eLog2ParallelMergeLevelMinus2 )
2789   Обновляет result операцией += с " Log2ParallelMergeLevelMinus2 |"
2790 Если ( value & VideoEncodeH265StdFlagBitsKHR::eSignDataHidingEnabledFlagSet )
2791   Обновляет result операцией += с " SignDataHidingEnabledFlagSet |"
2792 Если ( value & VideoEncodeH265StdFlagBitsKHR::eTransformSkipEnabledFlagSet )
2793   Обновляет result операцией += с " TransformSkipEnabledFlagSet |"
2794 Если ( value & VideoEncodeH265StdFlagBitsKHR::eTransformSkipEnabledFlagUnset )
2795   Обновляет result операцией += с " TransformSkipEnabledFlagUnset |"
2796 Если ( value & VideoEncodeH265StdFlagBitsKHR::ePpsSliceChromaQpOffsetsPresentFlagSet )
2797   Обновляет result операцией += с " PpsSliceChromaQpOffsetsPresentFlagSet |"
2798 Если ( value & VideoEncodeH265StdFlagBitsKHR::eTransquantBypassEnabledFlagSet )
2799   Обновляет result операцией += с " TransquantBypassEnabledFlagSet |"
2800 Если ( value & VideoEncodeH265StdFlagBitsKHR::eConstrainedIntraPredFlagSet )
2801   Обновляет result операцией += с " ConstrainedIntraPredFlagSet |"
2802 Если ( value & VideoEncodeH265StdFlagBitsKHR::eEntropyCodingSyncEnabledFlagSet )
2803   Обновляет result операцией += с " EntropyCodingSyncEnabledFlagSet |"
2804 Если ( value & VideoEncodeH265StdFlagBitsKHR::eDeblockingFilterOverrideEnabledFlagSet )
2805   Обновляет result операцией += с " DeblockingFilterOverrideEnabledFlagSet |"
2806 Если ( value & VideoEncodeH265StdFlagBitsKHR::eDependentSliceSegmentsEnabledFlagSet )
2807   Обновляет result операцией += с " DependentSliceSegmentsEnabledFlagSet |"
2808 Если ( value & VideoEncodeH265StdFlagBitsKHR::eDependentSliceSegmentFlagSet )
2809   Обновляет result операцией += с " DependentSliceSegmentFlagSet |"
2810 Если ( value & VideoEncodeH265StdFlagBitsKHR::eSliceQpDelta )
2811   Обновляет result операцией += с " SliceQpDelta |"
2812 Если ( value & VideoEncodeH265StdFlagBitsKHR::eDifferentSliceQpDelta )
2813   Обновляет result операцией += с " DifferentSliceQpDelta |"
2815 Если ( result.size() > 1 )
2816   Записывает в result.back() значение '}'
2817 Иначе
2818   Записывает в result значение "{}"
2819 Возвращает result
```

<a id="sym-1981221"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2822 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265CtbSizeFlagsKHR value)
```

Границы Ctags · строки 2822–2837

```
2824 Объявляет — std::string result = "{";
2825 Если ( value & VideoEncodeH265CtbSizeFlagBitsKHR::e16 )
2826   Обновляет result операцией += с " 16 |"
2827 Если ( value & VideoEncodeH265CtbSizeFlagBitsKHR::e32 )
2828   Обновляет result операцией += с " 32 |"
2829 Если ( value & VideoEncodeH265CtbSizeFlagBitsKHR::e64 )
2830   Обновляет result операцией += с " 64 |"
2832 Если ( result.size() > 1 )
2833   Записывает в result.back() значение '}'
2834 Иначе
2835   Записывает в result значение "{}"
2836 Возвращает result
```

<a id="sym-1981222"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2839 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265TransformBlockSizeFlagsKHR value)
```

Границы Ctags · строки 2839–2856

```
2841 Объявляет — std::string result = "{";
2842 Если ( value & VideoEncodeH265TransformBlockSizeFlagBitsKHR::e4 )
2843   Обновляет result операцией += с " 4 |"
2844 Если ( value & VideoEncodeH265TransformBlockSizeFlagBitsKHR::e8 )
2845   Обновляет result операцией += с " 8 |"
2846 Если ( value & VideoEncodeH265TransformBlockSizeFlagBitsKHR::e16 )
2847   Обновляет result операцией += с " 16 |"
2848 Если ( value & VideoEncodeH265TransformBlockSizeFlagBitsKHR::e32 )
2849   Обновляет result операцией += с " 32 |"
2851 Если ( result.size() > 1 )
2852   Записывает в result.back() значение '}'
2853 Иначе
2854   Записывает в result значение "{}"
2855 Возвращает result
```

<a id="sym-1981223"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2858 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265RateControlFlagsKHR value)
```

Границы Ctags · строки 2858–2877

```
2860 Объявляет — std::string result = "{";
2861 Если ( value & VideoEncodeH265RateControlFlagBitsKHR::eAttemptHrdCompliance )
2862   Обновляет result операцией += с " AttemptHrdCompliance |"
2863 Если ( value & VideoEncodeH265RateControlFlagBitsKHR::eRegularGop )
2864   Обновляет result операцией += с " RegularGop |"
2865 Если ( value & VideoEncodeH265RateControlFlagBitsKHR::eReferencePatternFlat )
2866   Обновляет result операцией += с " ReferencePatternFlat |"
2867 Если ( value & VideoEncodeH265RateControlFlagBitsKHR::eReferencePatternDyadic )
2868   Обновляет result операцией += с " ReferencePatternDyadic |"
2869 Если ( value & VideoEncodeH265RateControlFlagBitsKHR::eTemporalSubLayerPatternDyadic )
2870   Обновляет result операцией += с " TemporalSubLayerPatternDyadic |"
2872 Если ( result.size() > 1 )
2873   Записывает в result.back() значение '}'
2874 Иначе
2875   Записывает в result значение "{}"
2876 Возвращает result
```

<a id="sym-1981224"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2881 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeH264PictureLayoutFlagsKHR value)
```

Границы Ctags · строки 2881–2894

```
2883 Объявляет — std::string result = "{";
2884 Если ( value & VideoDecodeH264PictureLayoutFlagBitsKHR::eInterlacedInterleavedLines )
2885   Обновляет result операцией += с " InterlacedInterleavedLines |"
2886 Если ( value & VideoDecodeH264PictureLayoutFlagBitsKHR::eInterlacedSeparatePlanes )
2887   Обновляет result операцией += с " InterlacedSeparatePlanes |"
2889 Если ( result.size() > 1 )
2890   Записывает в result.back() значение '}'
2891 Иначе
2892   Записывает в result значение "Progressive"
2893 Возвращает result
```

<a id="sym-1981225"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2899 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(StreamDescriptorSurfaceCreateFlagsGGP)
```

Границы Ctags · строки 2899–2902

```
2901 Возвращает "{}"
```

<a id="sym-1981226"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2907 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryHandleTypeFlagsNV value)
```

Границы Ctags · строки 2907–2924

```
2909 Объявляет — std::string result = "{";
2910 Если ( value & ExternalMemoryHandleTypeFlagBitsNV::eOpaqueWin32 )
2911   Обновляет result операцией += с " OpaqueWin32 |"
2912 Если ( value & ExternalMemoryHandleTypeFlagBitsNV::eOpaqueWin32Kmt )
2913   Обновляет result операцией += с " OpaqueWin32Kmt |"
2914 Если ( value & ExternalMemoryHandleTypeFlagBitsNV::eD3D11Image )
2915   Обновляет result операцией += с " D3D11Image |"
2916 Если ( value & ExternalMemoryHandleTypeFlagBitsNV::eD3D11ImageKmt )
2917   Обновляет result операцией += с " D3D11ImageKmt |"
2919 Если ( result.size() > 1 )
2920   Записывает в result.back() значение '}'
2921 Иначе
2922   Записывает в result значение "{}"
2923 Возвращает result
```

<a id="sym-1981227"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2926 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryFeatureFlagsNV value)
```

Границы Ctags · строки 2926–2941

```
2928 Объявляет — std::string result = "{";
2929 Если ( value & ExternalMemoryFeatureFlagBitsNV::eDedicatedOnly )
2930   Обновляет result операцией += с " DedicatedOnly |"
2931 Если ( value & ExternalMemoryFeatureFlagBitsNV::eExportable )
2932   Обновляет result операцией += с " Exportable |"
2933 Если ( value & ExternalMemoryFeatureFlagBitsNV::eImportable )
2934   Обновляет result операцией += с " Importable |"
2936 Если ( result.size() > 1 )
2937   Записывает в result.back() значение '}'
2938 Иначе
2939   Записывает в result значение "{}"
2940 Возвращает result
```

<a id="sym-1981228"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2946 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ViSurfaceCreateFlagsNN)
```

Границы Ctags · строки 2946–2949

```
2948 Возвращает "{}"
```

<a id="sym-1981229"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2954 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ConditionalRenderingFlagsEXT value)
```

Границы Ctags · строки 2954–2965

```
2956 Объявляет — std::string result = "{";
2957 Если ( value & ConditionalRenderingFlagBitsEXT::eInverted )
2958   Обновляет result операцией += с " Inverted |"
2960 Если ( result.size() > 1 )
2961   Записывает в result.back() значение '}'
2962 Иначе
2963   Записывает в result значение "{}"
2964 Возвращает result
```

<a id="sym-1981230"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2969 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SurfaceCounterFlagsEXT value)
```

Границы Ctags · строки 2969–2980

```
2971 Объявляет — std::string result = "{";
2972 Если ( value & SurfaceCounterFlagBitsEXT::eVblank )
2973   Обновляет result операцией += с " Vblank |"
2975 Если ( result.size() > 1 )
2976   Записывает в result.back() значение '}'
2977 Иначе
2978   Записывает в result значение "{}"
2979 Возвращает result
```

<a id="sym-1981231"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2984 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineViewportSwizzleStateCreateFlagsNV)
```

Границы Ctags · строки 2984–2987

```
2986 Возвращает "{}"
```

<a id="sym-1981232"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2991 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineDiscardRectangleStateCreateFlagsEXT)
```

Границы Ctags · строки 2991–2994

```
2993 Возвращает "{}"
```

<a id="sym-1981233"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 2998 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationConservativeStateCreateFlagsEXT)
```

Границы Ctags · строки 2998–3001

```
3000 Возвращает "{}"
```

<a id="sym-1981234"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3005 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationDepthClipStateCreateFlagsEXT)
```

Границы Ctags · строки 3005–3008

```
3007 Возвращает "{}"
```

<a id="sym-1981235"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3012 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceCounterDescriptionFlagsKHR value)
```

Границы Ctags · строки 3012–3025

```
3014 Объявляет — std::string result = "{";
3015 Если ( value & PerformanceCounterDescriptionFlagBitsKHR::ePerformanceImpacting )
3016   Обновляет result операцией += с " PerformanceImpacting |"
3017 Если ( value & PerformanceCounterDescriptionFlagBitsKHR::eConcurrentlyImpacted )
3018   Обновляет result операцией += с " ConcurrentlyImpacted |"
3020 Если ( result.size() > 1 )
3021   Записывает в result.back() значение '}'
3022 Иначе
3023   Записывает в result значение "{}"
3024 Возвращает result
```

<a id="sym-1981236"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3027 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AcquireProfilingLockFlagsKHR)
```

Границы Ctags · строки 3027–3030

```
3029 Возвращает "{}"
```

<a id="sym-1981237"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3035 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IOSSurfaceCreateFlagsMVK)
```

Границы Ctags · строки 3035–3038

```
3037 Возвращает "{}"
```

<a id="sym-1981238"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3044 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MacOSSurfaceCreateFlagsMVK)
```

Границы Ctags · строки 3044–3047

```
3046 Возвращает "{}"
```

<a id="sym-1981239"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3052 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessageSeverityFlagsEXT value)
```

Границы Ctags · строки 3052–3069

```
3054 Объявляет — std::string result = "{";
3055 Если ( value & DebugUtilsMessageSeverityFlagBitsEXT::eVerbose )
3056   Обновляет result операцией += с " Verbose |"
3057 Если ( value & DebugUtilsMessageSeverityFlagBitsEXT::eInfo )
3058   Обновляет result операцией += с " Info |"
3059 Если ( value & DebugUtilsMessageSeverityFlagBitsEXT::eWarning )
3060   Обновляет result операцией += с " Warning |"
3061 Если ( value & DebugUtilsMessageSeverityFlagBitsEXT::eError )
3062   Обновляет result операцией += с " Error |"
3064 Если ( result.size() > 1 )
3065   Записывает в result.back() значение '}'
3066 Иначе
3067   Записывает в result значение "{}"
3068 Возвращает result
```

<a id="sym-1981240"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3071 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessageTypeFlagsEXT value)
```

Границы Ctags · строки 3071–3088

```
3073 Объявляет — std::string result = "{";
3074 Если ( value & DebugUtilsMessageTypeFlagBitsEXT::eGeneral )
3075   Обновляет result операцией += с " General |"
3076 Если ( value & DebugUtilsMessageTypeFlagBitsEXT::eValidation )
3077   Обновляет result операцией += с " Validation |"
3078 Если ( value & DebugUtilsMessageTypeFlagBitsEXT::ePerformance )
3079   Обновляет result операцией += с " Performance |"
3080 Если ( value & DebugUtilsMessageTypeFlagBitsEXT::eDeviceAddressBinding )
3081   Обновляет result операцией += с " DeviceAddressBinding |"
3083 Если ( result.size() > 1 )
3084   Записывает в result.back() значение '}'
3085 Иначе
3086   Записывает в result значение "{}"
3087 Возвращает result
```

<a id="sym-1981241"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3090 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessengerCallbackDataFlagsEXT)
```

Границы Ctags · строки 3090–3093

```
3092 Возвращает "{}"
```

<a id="sym-1981242"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3095 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessengerCreateFlagsEXT)
```

Границы Ctags · строки 3095–3098

```
3097 Возвращает "{}"
```

<a id="sym-1981243"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3102 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(SpirvResourceTypeFlagsEXT value)
```

Границы Ctags · строки 3102–3131

```
3104 Объявляет — std::string result = "{";
3105 Если ( value & SpirvResourceTypeFlagBitsEXT::eSampler )
3106   Обновляет result операцией += с " Sampler |"
3107 Если ( value & SpirvResourceTypeFlagBitsEXT::eSampledImage )
3108   Обновляет result операцией += с " SampledImage |"
3109 Если ( value & SpirvResourceTypeFlagBitsEXT::eReadOnlyImage )
3110   Обновляет result операцией += с " ReadOnlyImage |"
3111 Если ( value & SpirvResourceTypeFlagBitsEXT::eReadWriteImage )
3112   Обновляет result операцией += с " ReadWriteImage |"
3113 Если ( value & SpirvResourceTypeFlagBitsEXT::eCombinedSampledImage )
3114   Обновляет result операцией += с " CombinedSampledImage |"
3115 Если ( value & SpirvResourceTypeFlagBitsEXT::eUniformBuffer )
3116   Обновляет result операцией += с " UniformBuffer |"
3117 Если ( value & SpirvResourceTypeFlagBitsEXT::eReadOnlyStorageBuffer )
3118   Обновляет result операцией += с " ReadOnlyStorageBuffer |"
3119 Если ( value & SpirvResourceTypeFlagBitsEXT::eReadWriteStorageBuffer )
3120   Обновляет result операцией += с " ReadWriteStorageBuffer |"
3121 Если ( value & SpirvResourceTypeFlagBitsEXT::eAccelerationStructure )
3122   Обновляет result операцией += с " AccelerationStructure |"
3123 Если ( value & SpirvResourceTypeFlagBitsEXT::eTensorARM )
3124   Обновляет result операцией += с " TensorARM |"
3126 Если ( result.size() > 1 )
3127   Записывает в result.back() значение '}'
3128 Иначе
3129   Записывает в result значение "{}"
3130 Возвращает result
```

<a id="sym-1981244"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3133 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(TensorViewCreateFlagsARM value)
```

Границы Ctags · строки 3133–3144

```
3135 Объявляет — std::string result = "{";
3136 Если ( value & TensorViewCreateFlagBitsARM::eDescriptorBufferCaptureReplay )
3137   Обновляет result операцией += с " DescriptorBufferCaptureReplay |"
3139 Если ( result.size() > 1 )
3140   Записывает в result.back() значение '}'
3141 Иначе
3142   Записывает в result значение "{}"
3143 Возвращает result
```

<a id="sym-1981245"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3148 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCoverageToColorStateCreateFlagsNV)
```

Границы Ctags · строки 3148–3151

```
3150 Возвращает "{}"
```

<a id="sym-1981246"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3155 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(GeometryFlagsKHR value)
```

Границы Ctags · строки 3155–3168

```
3157 Объявляет — std::string result = "{";
3158 Если ( value & GeometryFlagBitsKHR::eOpaque )
3159   Обновляет result операцией += с " Opaque |"
3160 Если ( value & GeometryFlagBitsKHR::eNoDuplicateAnyHitInvocation )
3161   Обновляет result операцией += с " NoDuplicateAnyHitInvocation |"
3163 Если ( result.size() > 1 )
3164   Записывает в result.back() значение '}'
3165 Иначе
3166   Записывает в result значение "{}"
3167 Возвращает result
```

<a id="sym-1981247"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3170 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(GeometryInstanceFlagsKHR value)
```

Границы Ctags · строки 3170–3191

```
3172 Объявляет — std::string result = "{";
3173 Если ( value & GeometryInstanceFlagBitsKHR::eTriangleFacingCullDisable )
3174   Обновляет result операцией += с " TriangleFacingCullDisable |"
3175 Если ( value & GeometryInstanceFlagBitsKHR::eTriangleFlipFacing )
3176   Обновляет result операцией += с " TriangleFlipFacing |"
3177 Если ( value & GeometryInstanceFlagBitsKHR::eForceOpaque )
3178   Обновляет result операцией += с " ForceOpaque |"
3179 Если ( value & GeometryInstanceFlagBitsKHR::eForceNoOpaque )
3180   Обновляет result операцией += с " ForceNoOpaque |"
3181 Если ( value & GeometryInstanceFlagBitsKHR::eForceOpacityMicromap2StateEXT )
3182   Обновляет result операцией += с " ForceOpacityMicromap2StateEXT |"
3183 Если ( value & GeometryInstanceFlagBitsKHR::eDisableOpacityMicromapsEXT )
3184   Обновляет result операцией += с " DisableOpacityMicromapsEXT |"
3186 Если ( result.size() > 1 )
3187   Записывает в result.back() значение '}'
3188 Иначе
3189   Записывает в result значение "{}"
3190 Возвращает result
```

<a id="sym-1981248"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3193 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(BuildAccelerationStructureFlagsKHR value)
```

Границы Ctags · строки 3193–3228

```
3195 Объявляет — std::string result = "{";
3196 Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowUpdate )
3197   Обновляет result операцией += с " AllowUpdate |"
3198 Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowCompaction )
3199   Обновляет result операцией += с " AllowCompaction |"
3200 Если ( value & BuildAccelerationStructureFlagBitsKHR::ePreferFastTrace )
3201   Обновляет result операцией += с " PreferFastTrace |"
3202 Если ( value & BuildAccelerationStructureFlagBitsKHR::ePreferFastBuild )
3203   Обновляет result операцией += с " PreferFastBuild |"
3204 Если ( value & BuildAccelerationStructureFlagBitsKHR::eLowMemory )
3205   Обновляет result операцией += с " LowMemory |"
3206 Если ( value & BuildAccelerationStructureFlagBitsKHR::eMotionNV )
3207   Обновляет result операцией += с " MotionNV |"
3208 Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowOpacityMicromapUpdateEXT )
3209   Обновляет result операцией += с " AllowOpacityMicromapUpdateEXT |"
3210 Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowDisableOpacityMicromapsEXT )
3211   Обновляет result операцией += с " AllowDisableOpacityMicromapsEXT |"
3212 Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowOpacityMicromapDataUpdateEXT )
3213   Обновляет result операцией += с " AllowOpacityMicromapDataUpdateEXT |"
3214 Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
3215   Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowDisplacementMicromapUpdateNV )
3216     Обновляет result операцией += с " AllowDisplacementMicromapUpdateNV |"
3218 Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowDataAccess )
3219   Обновляет result операцией += с " AllowDataAccess |"
3220 Если ( value & BuildAccelerationStructureFlagBitsKHR::eAllowClusterOpacityMicromapsNV )
3221   Обновляет result операцией += с " AllowClusterOpacityMicromapsNV |"
3223 Если ( result.size() > 1 )
3224   Записывает в result.back() значение '}'
3225 Иначе
3226   Записывает в result значение "{}"
3227 Возвращает result
```

<a id="sym-1981249"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3230 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureCreateFlagsKHR value)
```

Границы Ctags · строки 3230–3245

```
3232 Объявляет — std::string result = "{";
3233 Если ( value & AccelerationStructureCreateFlagBitsKHR::eDeviceAddressCaptureReplay )
3234   Обновляет result операцией += с " DeviceAddressCaptureReplay |"
3235 Если ( value & AccelerationStructureCreateFlagBitsKHR::eDescriptorBufferCaptureReplayEXT )
3236   Обновляет result операцией += с " DescriptorBufferCaptureReplayEXT |"
3237 Если ( value & AccelerationStructureCreateFlagBitsKHR::eMotionNV )
3238   Обновляет result операцией += с " MotionNV |"
3240 Если ( result.size() > 1 )
3241   Записывает в result.back() значение '}'
3242 Иначе
3243   Записывает в result значение "{}"
3244 Возвращает result
```

<a id="sym-1981250"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3249 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCoverageModulationStateCreateFlagsNV)
```

Границы Ctags · строки 3249–3252

```
3251 Возвращает "{}"
```

<a id="sym-1981251"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3256 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ValidationCacheCreateFlagsEXT)
```

Границы Ctags · строки 3256–3259

```
3258 Возвращает "{}"
```

<a id="sym-1981252"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3263 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCompilerControlFlagsAMD)
```

Границы Ctags · строки 3263–3266

```
3265 Возвращает "{}"
```

<a id="sym-1981253"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3270 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PresentStageFlagsEXT value)
```

Границы Ctags · строки 3270–3287

```
3272 Объявляет — std::string result = "{";
3273 Если ( value & PresentStageFlagBitsEXT::eQueueOperationsEnd )
3274   Обновляет result операцией += с " QueueOperationsEnd |"
3275 Если ( value & PresentStageFlagBitsEXT::eRequestDequeued )
3276   Обновляет result операцией += с " RequestDequeued |"
3277 Если ( value & PresentStageFlagBitsEXT::eImageFirstPixelOut )
3278   Обновляет result операцией += с " ImageFirstPixelOut |"
3279 Если ( value & PresentStageFlagBitsEXT::eImageFirstPixelVisible )
3280   Обновляет result операцией += с " ImageFirstPixelVisible |"
3282 Если ( result.size() > 1 )
3283   Записывает в result.back() значение '}'
3284 Иначе
3285   Записывает в result значение "{}"
3286 Возвращает result
```

<a id="sym-1981254"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3289 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PresentTimingInfoFlagsEXT value)
```

Границы Ctags · строки 3289–3302

```
3291 Объявляет — std::string result = "{";
3292 Если ( value & PresentTimingInfoFlagBitsEXT::ePresentAtRelativeTime )
3293   Обновляет result операцией += с " PresentAtRelativeTime |"
3294 Если ( value & PresentTimingInfoFlagBitsEXT::ePresentAtNearestRefreshCycle )
3295   Обновляет result операцией += с " PresentAtNearestRefreshCycle |"
3297 Если ( result.size() > 1 )
3298   Записывает в result.back() значение '}'
3299 Иначе
3300   Записывает в result значение "{}"
3301 Возвращает result
```

<a id="sym-1981255"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3304 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PastPresentationTimingFlagsEXT value)
```

Границы Ctags · строки 3304–3317

```
3306 Объявляет — std::string result = "{";
3307 Если ( value & PastPresentationTimingFlagBitsEXT::eAllowPartialResults )
3308   Обновляет result операцией += с " AllowPartialResults |"
3309 Если ( value & PastPresentationTimingFlagBitsEXT::eAllowOutOfOrderResults )
3310   Обновляет result операцией += с " AllowOutOfOrderResults |"
3312 Если ( result.size() > 1 )
3313   Записывает в result.back() значение '}'
3314 Иначе
3315   Записывает в result значение "{}"
3316 Возвращает result
```

<a id="sym-1981256"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3322 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImagePipeSurfaceCreateFlagsFUCHSIA)
```

Границы Ctags · строки 3322–3325

```
3324 Возвращает "{}"
```

<a id="sym-1981257"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3331 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MetalSurfaceCreateFlagsEXT)
```

Границы Ctags · строки 3331–3334

```
3333 Возвращает "{}"
```

<a id="sym-1981258"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3339 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderCorePropertiesFlagsAMD)
```

Границы Ctags · строки 3339–3342

```
3341 Возвращает "{}"
```

<a id="sym-1981259"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3346 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCoverageReductionStateCreateFlagsNV)
```

Границы Ctags · строки 3346–3349

```
3348 Возвращает "{}"
```

<a id="sym-1981260"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3353 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(HeadlessSurfaceCreateFlagsEXT)
```

Границы Ctags · строки 3353–3356

```
3355 Возвращает "{}"
```

<a id="sym-1981261"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3360 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(IndirectStateFlagsNV value)
```

Границы Ctags · строки 3360–3371

```
3362 Объявляет — std::string result = "{";
3363 Если ( value & IndirectStateFlagBitsNV::eFlagFrontface )
3364   Обновляет result операцией += с " FlagFrontface |"
3366 Если ( result.size() > 1 )
3367   Записывает в result.back() значение '}'
3368 Иначе
3369   Записывает в result значение "{}"
3370 Возвращает result
```

<a id="sym-1981262"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3373 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsLayoutUsageFlagsNV value)
```

Границы Ctags · строки 3373–3388

```
3375 Объявляет — std::string result = "{";
3376 Если ( value & IndirectCommandsLayoutUsageFlagBitsNV::eExplicitPreprocess )
3377   Обновляет result операцией += с " ExplicitPreprocess |"
3378 Если ( value & IndirectCommandsLayoutUsageFlagBitsNV::eIndexedSequences )
3379   Обновляет result операцией += с " IndexedSequences |"
3380 Если ( value & IndirectCommandsLayoutUsageFlagBitsNV::eUnorderedSequences )
3381   Обновляет result операцией += с " UnorderedSequences |"
3383 Если ( result.size() > 1 )
3384   Записывает в result.back() значение '}'
3385 Иначе
3386   Записывает в result значение "{}"
3387 Возвращает result
```

<a id="sym-1981263"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3392 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceMemoryReportFlagsEXT)
```

Границы Ctags · строки 3392–3395

```
3394 Возвращает "{}"
```

<a id="sym-1981264"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3399 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeFlagsKHR value)
```

Границы Ctags · строки 3399–3414

```
3401 Объявляет — std::string result = "{";
3402 Если ( value & VideoEncodeFlagBitsKHR::eIntraRefresh )
3403   Обновляет result операцией += с " IntraRefresh |"
3404 Если ( value & VideoEncodeFlagBitsKHR::eWithQuantizationDeltaMap )
3405   Обновляет result операцией += с " WithQuantizationDeltaMap |"
3406 Если ( value & VideoEncodeFlagBitsKHR::eWithEmphasisMap )
3407   Обновляет result операцией += с " WithEmphasisMap |"
3409 Если ( result.size() > 1 )
3410   Записывает в result.back() значение '}'
3411 Иначе
3412   Записывает в result значение "{}"
3413 Возвращает result
```

<a id="sym-1981265"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3416 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeCapabilityFlagsKHR value)
```

Границы Ctags · строки 3416–3433

```
3418 Объявляет — std::string result = "{";
3419 Если ( value & VideoEncodeCapabilityFlagBitsKHR::ePrecedingExternallyEncodedBytes )
3420   Обновляет result операцией += с " PrecedingExternallyEncodedBytes |"
3421 Если ( value & VideoEncodeCapabilityFlagBitsKHR::eInsufficientBitstreamBufferRangeDetection )
3422   Обновляет result операцией += с " InsufficientBitstreamBufferRangeDetection |"
3423 Если ( value & VideoEncodeCapabilityFlagBitsKHR::eQuantizationDeltaMap )
3424   Обновляет result операцией += с " QuantizationDeltaMap |"
3425 Если ( value & VideoEncodeCapabilityFlagBitsKHR::eEmphasisMap )
3426   Обновляет result операцией += с " EmphasisMap |"
3428 Если ( result.size() > 1 )
3429   Записывает в result.back() значение '}'
3430 Иначе
3431   Записывает в result значение "{}"
3432 Возвращает result
```

<a id="sym-1981266"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3435 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeFeedbackFlagsKHR value)
```

Границы Ctags · строки 3435–3450

```
3437 Объявляет — std::string result = "{";
3438 Если ( value & VideoEncodeFeedbackFlagBitsKHR::eBitstreamBufferOffset )
3439   Обновляет result операцией += с " BitstreamBufferOffset |"
3440 Если ( value & VideoEncodeFeedbackFlagBitsKHR::eBitstreamBytesWritten )
3441   Обновляет result операцией += с " BitstreamBytesWritten |"
3442 Если ( value & VideoEncodeFeedbackFlagBitsKHR::eBitstreamHasOverrides )
3443   Обновляет result операцией += с " BitstreamHasOverrides |"
3445 Если ( result.size() > 1 )
3446   Записывает в result.back() значение '}'
3447 Иначе
3448   Записывает в result значение "{}"
3449 Возвращает result
```

<a id="sym-1981267"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3452 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeUsageFlagsKHR value)
```

Границы Ctags · строки 3452–3469

```
3454 Объявляет — std::string result = "{";
3455 Если ( value & VideoEncodeUsageFlagBitsKHR::eTranscoding )
3456   Обновляет result операцией += с " Transcoding |"
3457 Если ( value & VideoEncodeUsageFlagBitsKHR::eStreaming )
3458   Обновляет result операцией += с " Streaming |"
3459 Если ( value & VideoEncodeUsageFlagBitsKHR::eRecording )
3460   Обновляет result операцией += с " Recording |"
3461 Если ( value & VideoEncodeUsageFlagBitsKHR::eConferencing )
3462   Обновляет result операцией += с " Conferencing |"
3464 Если ( result.size() > 1 )
3465   Записывает в result.back() значение '}'
3466 Иначе
3467   Записывает в result значение "Default"
3468 Возвращает result
```

<a id="sym-1981268"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3471 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeContentFlagsKHR value)
```

Границы Ctags · строки 3471–3486

```
3473 Объявляет — std::string result = "{";
3474 Если ( value & VideoEncodeContentFlagBitsKHR::eCamera )
3475   Обновляет result операцией += с " Camera |"
3476 Если ( value & VideoEncodeContentFlagBitsKHR::eDesktop )
3477   Обновляет result операцией += с " Desktop |"
3478 Если ( value & VideoEncodeContentFlagBitsKHR::eRendered )
3479   Обновляет result операцией += с " Rendered |"
3481 Если ( result.size() > 1 )
3482   Записывает в result.back() значение '}'
3483 Иначе
3484   Записывает в result значение "Default"
3485 Возвращает result
```

<a id="sym-1981269"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3488 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRateControlFlagsKHR)
```

Границы Ctags · строки 3488–3491

```
3490 Возвращает "{}"
```

<a id="sym-1981270"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3493 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRateControlModeFlagsKHR value)
```

Границы Ctags · строки 3493–3508

```
3495 Объявляет — std::string result = "{";
3496 Если ( value & VideoEncodeRateControlModeFlagBitsKHR::eDisabled )
3497   Обновляет result операцией += с " Disabled |"
3498 Если ( value & VideoEncodeRateControlModeFlagBitsKHR::eCbr )
3499   Обновляет result операцией += с " Cbr |"
3500 Если ( value & VideoEncodeRateControlModeFlagBitsKHR::eVbr )
3501   Обновляет result операцией += с " Vbr |"
3503 Если ( result.size() > 1 )
3504   Записывает в result.back() значение '}'
3505 Иначе
3506   Записывает в result значение "Default"
3507 Возвращает result
```

<a id="sym-1981271"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3512 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DeviceDiagnosticsConfigFlagsNV value)
```

Границы Ctags · строки 3512–3529

```
3514 Объявляет — std::string result = "{";
3515 Если ( value & DeviceDiagnosticsConfigFlagBitsNV::eEnableShaderDebugInfo )
3516   Обновляет result операцией += с " EnableShaderDebugInfo |"
3517 Если ( value & DeviceDiagnosticsConfigFlagBitsNV::eEnableResourceTracking )
3518   Обновляет result операцией += с " EnableResourceTracking |"
3519 Если ( value & DeviceDiagnosticsConfigFlagBitsNV::eEnableAutomaticCheckpoints )
3520   Обновляет result операцией += с " EnableAutomaticCheckpoints |"
3521 Если ( value & DeviceDiagnosticsConfigFlagBitsNV::eEnableShaderErrorReporting )
3522   Обновляет result операцией += с " EnableShaderErrorReporting |"
3524 Если ( result.size() > 1 )
3525   Записывает в result.back() значение '}'
3526 Иначе
3527   Записывает в result значение "{}"
3528 Возвращает result
```

<a id="sym-1981272"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3533 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(TileShadingRenderPassFlagsQCOM value)
```

Границы Ctags · строки 3533–3546

```
3535 Объявляет — std::string result = "{";
3536 Если ( value & TileShadingRenderPassFlagBitsQCOM::eEnable )
3537   Обновляет result операцией += с " Enable |"
3538 Если ( value & TileShadingRenderPassFlagBitsQCOM::ePerTileExecution )
3539   Обновляет result операцией += с " PerTileExecution |"
3541 Если ( result.size() > 1 )
3542   Записывает в result.back() значение '}'
3543 Иначе
3544   Записывает в result значение "{}"
3545 Возвращает result
```

<a id="sym-1981273"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3551 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ExportMetalObjectTypeFlagsEXT value)
```

Границы Ctags · строки 3551–3572

```
3553 Объявляет — std::string result = "{";
3554 Если ( value & ExportMetalObjectTypeFlagBitsEXT::eMetalDevice )
3555   Обновляет result операцией += с " MetalDevice |"
3556 Если ( value & ExportMetalObjectTypeFlagBitsEXT::eMetalCommandQueue )
3557   Обновляет result операцией += с " MetalCommandQueue |"
3558 Если ( value & ExportMetalObjectTypeFlagBitsEXT::eMetalBuffer )
3559   Обновляет result операцией += с " MetalBuffer |"
3560 Если ( value & ExportMetalObjectTypeFlagBitsEXT::eMetalTexture )
3561   Обновляет result операцией += с " MetalTexture |"
3562 Если ( value & ExportMetalObjectTypeFlagBitsEXT::eMetalIosurface )
3563   Обновляет result операцией += с " MetalIosurface |"
3564 Если ( value & ExportMetalObjectTypeFlagBitsEXT::eMetalSharedEvent )
3565   Обновляет result операцией += с " MetalSharedEvent |"
3567 Если ( result.size() > 1 )
3568   Записывает в result.back() значение '}'
3569 Иначе
3570   Записывает в result значение "{}"
3571 Возвращает result
```

<a id="sym-1981274"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3577 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(GraphicsPipelineLibraryFlagsEXT value)
```

Границы Ctags · строки 3577–3594

```
3579 Объявляет — std::string result = "{";
3580 Если ( value & GraphicsPipelineLibraryFlagBitsEXT::eVertexInputInterface )
3581   Обновляет result операцией += с " VertexInputInterface |"
3582 Если ( value & GraphicsPipelineLibraryFlagBitsEXT::ePreRasterizationShaders )
3583   Обновляет result операцией += с " PreRasterizationShaders |"
3584 Если ( value & GraphicsPipelineLibraryFlagBitsEXT::eFragmentShader )
3585   Обновляет result операцией += с " FragmentShader |"
3586 Если ( value & GraphicsPipelineLibraryFlagBitsEXT::eFragmentOutputInterface )
3587   Обновляет result операцией += с " FragmentOutputInterface |"
3589 Если ( result.size() > 1 )
3590   Записывает в result.back() значение '}'
3591 Иначе
3592   Записывает в result значение "{}"
3593 Возвращает result
```

<a id="sym-1981275"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3598 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureMotionInfoFlagsNV)
```

Границы Ctags · строки 3598–3601

```
3600 Возвращает "{}"
```

<a id="sym-1981276"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3603 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureMotionInstanceFlagsNV)
```

Границы Ctags · строки 3603–3606

```
3605 Возвращает "{}"
```

<a id="sym-1981277"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3610 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ImageCompressionFlagsEXT value)
```

Границы Ctags · строки 3610–3625

```
3612 Объявляет — std::string result = "{";
3613 Если ( value & ImageCompressionFlagBitsEXT::eFixedRateDefault )
3614   Обновляет result операцией += с " FixedRateDefault |"
3615 Если ( value & ImageCompressionFlagBitsEXT::eFixedRateExplicit )
3616   Обновляет result операцией += с " FixedRateExplicit |"
3617 Если ( value & ImageCompressionFlagBitsEXT::eDisabled )
3618   Обновляет result операцией += с " Disabled |"
3620 Если ( result.size() > 1 )
3621   Записывает в result.back() значение '}'
3622 Иначе
3623   Записывает в result значение "Default"
3624 Возвращает result
```

<a id="sym-1981278"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3627 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ImageCompressionFixedRateFlagsEXT value)
```

Границы Ctags · строки 3627–3684

```
3629 Объявляет — std::string result = "{";
3630 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e1Bpc )
3631   Обновляет result операцией += с " 1Bpc |"
3632 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e2Bpc )
3633   Обновляет result операцией += с " 2Bpc |"
3634 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e3Bpc )
3635   Обновляет result операцией += с " 3Bpc |"
3636 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e4Bpc )
3637   Обновляет result операцией += с " 4Bpc |"
3638 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e5Bpc )
3639   Обновляет result операцией += с " 5Bpc |"
3640 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e6Bpc )
3641   Обновляет result операцией += с " 6Bpc |"
3642 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e7Bpc )
3643   Обновляет result операцией += с " 7Bpc |"
3644 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e8Bpc )
3645   Обновляет result операцией += с " 8Bpc |"
3646 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e9Bpc )
3647   Обновляет result операцией += с " 9Bpc |"
3648 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e10Bpc )
3649   Обновляет result операцией += с " 10Bpc |"
3650 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e11Bpc )
3651   Обновляет result операцией += с " 11Bpc |"
3652 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e12Bpc )
3653   Обновляет result операцией += с " 12Bpc |"
3654 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e13Bpc )
3655   Обновляет result операцией += с " 13Bpc |"
3656 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e14Bpc )
3657   Обновляет result операцией += с " 14Bpc |"
3658 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e15Bpc )
3659   Обновляет result операцией += с " 15Bpc |"
3660 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e16Bpc )
3661   Обновляет result операцией += с " 16Bpc |"
3662 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e17Bpc )
3663   Обновляет result операцией += с " 17Bpc |"
3664 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e18Bpc )
3665   Обновляет result операцией += с " 18Bpc |"
3666 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e19Bpc )
3667   Обновляет result операцией += с " 19Bpc |"
3668 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e20Bpc )
3669   Обновляет result операцией += с " 20Bpc |"
3670 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e21Bpc )
3671   Обновляет result операцией += с " 21Bpc |"
3672 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e22Bpc )
3673   Обновляет result операцией += с " 22Bpc |"
3674 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e23Bpc )
3675   Обновляет result операцией += с " 23Bpc |"
3676 Если ( value & ImageCompressionFixedRateFlagBitsEXT::e24Bpc )
3677   Обновляет result операцией += с " 24Bpc |"
3679 Если ( result.size() > 1 )
3680   Записывает в result.back() значение '}'
3681 Иначе
3682   Записывает в result значение "None"
3683 Возвращает result
```

<a id="sym-1981279"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3689 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DirectFBSurfaceCreateFlagsEXT)
```

Границы Ctags · строки 3689–3692

```
3691 Возвращает "{}"
```

<a id="sym-1981280"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3697 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DeviceAddressBindingFlagsEXT value)
```

Границы Ctags · строки 3697–3708

```
3699 Объявляет — std::string result = "{";
3700 Если ( value & DeviceAddressBindingFlagBitsEXT::eInternalObject )
3701   Обновляет result операцией += с " InternalObject |"
3703 Если ( result.size() > 1 )
3704   Записывает в result.back() значение '}'
3705 Иначе
3706   Записывает в result значение "{}"
3707 Возвращает result
```

<a id="sym-1981281"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3713 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageFormatConstraintsFlagsFUCHSIA)
```

Границы Ctags · строки 3713–3716

```
3715 Возвращает "{}"
```

<a id="sym-1981282"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3718 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ImageConstraintsInfoFlagsFUCHSIA value)
```

Границы Ctags · строки 3718–3737

```
3720 Объявляет — std::string result = "{";
3721 Если ( value & ImageConstraintsInfoFlagBitsFUCHSIA::eCpuReadRarely )
3722   Обновляет result операцией += с " CpuReadRarely |"
3723 Если ( value & ImageConstraintsInfoFlagBitsFUCHSIA::eCpuReadOften )
3724   Обновляет result операцией += с " CpuReadOften |"
3725 Если ( value & ImageConstraintsInfoFlagBitsFUCHSIA::eCpuWriteRarely )
3726   Обновляет result операцией += с " CpuWriteRarely |"
3727 Если ( value & ImageConstraintsInfoFlagBitsFUCHSIA::eCpuWriteOften )
3728   Обновляет result операцией += с " CpuWriteOften |"
3729 Если ( value & ImageConstraintsInfoFlagBitsFUCHSIA::eProtectedOptional )
3730   Обновляет result операцией += с " ProtectedOptional |"
3732 Если ( result.size() > 1 )
3733   Записывает в result.back() значение '}'
3734 Иначе
3735   Записывает в result значение "{}"
3736 Возвращает result
```

<a id="sym-1981283"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3742 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(FrameBoundaryFlagsEXT value)
```

Границы Ctags · строки 3742–3753

```
3744 Объявляет — std::string result = "{";
3745 Если ( value & FrameBoundaryFlagBitsEXT::eFrameEnd )
3746   Обновляет result операцией += с " FrameEnd |"
3748 Если ( result.size() > 1 )
3749   Записывает в result.back() значение '}'
3750 Иначе
3751   Записывает в result значение "{}"
3752 Возвращает result
```

<a id="sym-1981284"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3758 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ScreenSurfaceCreateFlagsQNX)
```

Границы Ctags · строки 3758–3761

```
3760 Возвращает "{}"
```

<a id="sym-1981285"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3766 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRgbModelConversionFlagsVALVE value)
```

Границы Ctags · строки 3766–3785

```
3768 Объявляет — std::string result = "{";
3769 Если ( value & VideoEncodeRgbModelConversionFlagBitsVALVE::eRgbIdentity )
3770   Обновляет result операцией += с " RgbIdentity |"
3771 Если ( value & VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcrIdentity )
3772   Обновляет result операцией += с " YcbcrIdentity |"
3773 Если ( value & VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcr709 )
3774   Обновляет result операцией += с " Ycbcr709 |"
3775 Если ( value & VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcr601 )
3776   Обновляет result операцией += с " Ycbcr601 |"
3777 Если ( value & VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcr2020 )
3778   Обновляет result операцией += с " Ycbcr2020 |"
3780 Если ( result.size() > 1 )
3781   Записывает в result.back() значение '}'
3782 Иначе
3783   Записывает в result значение "{}"
3784 Возвращает result
```

<a id="sym-1981286"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3787 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRgbRangeCompressionFlagsVALVE value)
```

Границы Ctags · строки 3787–3800

```
3789 Объявляет — std::string result = "{";
3790 Если ( value & VideoEncodeRgbRangeCompressionFlagBitsVALVE::eFullRange )
3791   Обновляет result операцией += с " FullRange |"
3792 Если ( value & VideoEncodeRgbRangeCompressionFlagBitsVALVE::eNarrowRange )
3793   Обновляет result операцией += с " NarrowRange |"
3795 Если ( result.size() > 1 )
3796   Записывает в result.back() значение '}'
3797 Иначе
3798   Записывает в result значение "{}"
3799 Возвращает result
```

<a id="sym-1981287"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3802 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRgbChromaOffsetFlagsVALVE value)
```

Границы Ctags · строки 3802–3815

```
3804 Объявляет — std::string result = "{";
3805 Если ( value & VideoEncodeRgbChromaOffsetFlagBitsVALVE::eCositedEven )
3806   Обновляет result операцией += с " CositedEven |"
3807 Если ( value & VideoEncodeRgbChromaOffsetFlagBitsVALVE::eMidpoint )
3808   Обновляет result операцией += с " Midpoint |"
3810 Если ( result.size() > 1 )
3811   Записывает в result.back() значение '}'
3812 Иначе
3813   Записывает в result значение "{}"
3814 Возвращает result
```

<a id="sym-1981288"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3819 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(BuildMicromapFlagsEXT value)
```

Границы Ctags · строки 3819–3834

```
3821 Объявляет — std::string result = "{";
3822 Если ( value & BuildMicromapFlagBitsEXT::ePreferFastTrace )
3823   Обновляет result операцией += с " PreferFastTrace |"
3824 Если ( value & BuildMicromapFlagBitsEXT::ePreferFastBuild )
3825   Обновляет result операцией += с " PreferFastBuild |"
3826 Если ( value & BuildMicromapFlagBitsEXT::eAllowCompaction )
3827   Обновляет result операцией += с " AllowCompaction |"
3829 Если ( result.size() > 1 )
3830   Записывает в result.back() значение '}'
3831 Иначе
3832   Записывает в result значение "{}"
3833 Возвращает result
```

<a id="sym-1981289"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3836 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(MicromapCreateFlagsEXT value)
```

Границы Ctags · строки 3836–3847

```
3838 Объявляет — std::string result = "{";
3839 Если ( value & MicromapCreateFlagBitsEXT::eDeviceAddressCaptureReplay )
3840   Обновляет result операцией += с " DeviceAddressCaptureReplay |"
3842 Если ( result.size() > 1 )
3843   Записывает в result.back() значение '}'
3844 Иначе
3845   Записывает в result значение "{}"
3846 Возвращает result
```

<a id="sym-1981290"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3851 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PhysicalDeviceSchedulingControlsFlagsARM value)
```

Границы Ctags · строки 3851–3862

```
3853 Объявляет — std::string result = "{";
3854 Если ( value & PhysicalDeviceSchedulingControlsFlagBitsARM::eShaderCoreCount )
3855   Обновляет result операцией += с " ShaderCoreCount |"
3857 Если ( result.size() > 1 )
3858   Записывает в result.back() значение '}'
3859 Иначе
3860   Записывает в result значение "{}"
3861 Возвращает result
```

<a id="sym-1981291"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3866 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DirectDriverLoadingFlagsLUNARG)
```

Границы Ctags · строки 3866–3869

```
3868 Возвращает "{}"
```

<a id="sym-1981292"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3873 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(TensorCreateFlagsARM value)
```

Границы Ctags · строки 3873–3890

```
3875 Объявляет — std::string result = "{";
3876 Если ( value & TensorCreateFlagBitsARM::eMutableFormat )
3877   Обновляет result операцией += с " MutableFormat |"
3878 Если ( value & TensorCreateFlagBitsARM::eProtected )
3879   Обновляет result операцией += с " Protected |"
3880 Если ( value & TensorCreateFlagBitsARM::eDescriptorHeapCaptureReplay )
3881   Обновляет result операцией += с " DescriptorHeapCaptureReplay |"
3882 Если ( value & TensorCreateFlagBitsARM::eDescriptorBufferCaptureReplay )
3883   Обновляет result операцией += с " DescriptorBufferCaptureReplay |"
3885 Если ( result.size() > 1 )
3886   Записывает в result.back() значение '}'
3887 Иначе
3888   Записывает в result значение "{}"
3889 Возвращает result
```

<a id="sym-1981293"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3892 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(TensorUsageFlagsARM value)
```

Границы Ctags · строки 3892–3911

```
3894 Объявляет — std::string result = "{";
3895 Если ( value & TensorUsageFlagBitsARM::eShader )
3896   Обновляет result операцией += с " Shader |"
3897 Если ( value & TensorUsageFlagBitsARM::eTransferSrc )
3898   Обновляет result операцией += с " TransferSrc |"
3899 Если ( value & TensorUsageFlagBitsARM::eTransferDst )
3900   Обновляет result операцией += с " TransferDst |"
3901 Если ( value & TensorUsageFlagBitsARM::eImageAliasing )
3902   Обновляет result операцией += с " ImageAliasing |"
3903 Если ( value & TensorUsageFlagBitsARM::eDataGraph )
3904   Обновляет result операцией += с " DataGraph |"
3906 Если ( result.size() > 1 )
3907   Записывает в result.back() значение '}'
3908 Иначе
3909   Записывает в result значение "{}"
3910 Возвращает result
```

<a id="sym-1981294"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3915 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowUsageFlagsNV value)
```

Границы Ctags · строки 3915–3934

```
3917 Объявляет — std::string result = "{";
3918 Если ( value & OpticalFlowUsageFlagBitsNV::eInput )
3919   Обновляет result операцией += с " Input |"
3920 Если ( value & OpticalFlowUsageFlagBitsNV::eOutput )
3921   Обновляет result операцией += с " Output |"
3922 Если ( value & OpticalFlowUsageFlagBitsNV::eHint )
3923   Обновляет result операцией += с " Hint |"
3924 Если ( value & OpticalFlowUsageFlagBitsNV::eCost )
3925   Обновляет result операцией += с " Cost |"
3926 Если ( value & OpticalFlowUsageFlagBitsNV::eGlobalFlow )
3927   Обновляет result операцией += с " GlobalFlow |"
3929 Если ( result.size() > 1 )
3930   Записывает в result.back() значение '}'
3931 Иначе
3932   Записывает в result значение "Unknown"
3933 Возвращает result
```

<a id="sym-1981295"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3936 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowGridSizeFlagsNV value)
```

Границы Ctags · строки 3936–3953

```
3938 Объявляет — std::string result = "{";
3939 Если ( value & OpticalFlowGridSizeFlagBitsNV::e1X1 )
3940   Обновляет result операцией += с " 1X1 |"
3941 Если ( value & OpticalFlowGridSizeFlagBitsNV::e2X2 )
3942   Обновляет result операцией += с " 2X2 |"
3943 Если ( value & OpticalFlowGridSizeFlagBitsNV::e4X4 )
3944   Обновляет result операцией += с " 4X4 |"
3945 Если ( value & OpticalFlowGridSizeFlagBitsNV::e8X8 )
3946   Обновляет result операцией += с " 8X8 |"
3948 Если ( result.size() > 1 )
3949   Записывает в result.back() значение '}'
3950 Иначе
3951   Записывает в result значение "Unknown"
3952 Возвращает result
```

<a id="sym-1981296"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3955 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowSessionCreateFlagsNV value)
```

Границы Ctags · строки 3955–3974

```
3957 Объявляет — std::string result = "{";
3958 Если ( value & OpticalFlowSessionCreateFlagBitsNV::eEnableHint )
3959   Обновляет result операцией += с " EnableHint |"
3960 Если ( value & OpticalFlowSessionCreateFlagBitsNV::eEnableCost )
3961   Обновляет result операцией += с " EnableCost |"
3962 Если ( value & OpticalFlowSessionCreateFlagBitsNV::eEnableGlobalFlow )
3963   Обновляет result операцией += с " EnableGlobalFlow |"
3964 Если ( value & OpticalFlowSessionCreateFlagBitsNV::eAllowRegions )
3965   Обновляет result операцией += с " AllowRegions |"
3966 Если ( value & OpticalFlowSessionCreateFlagBitsNV::eBothDirections )
3967   Обновляет result операцией += с " BothDirections |"
3969 Если ( result.size() > 1 )
3970   Записывает в result.back() значение '}'
3971 Иначе
3972   Записывает в result значение "{}"
3973 Возвращает result
```

<a id="sym-1981297"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3976 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowExecuteFlagsNV value)
```

Границы Ctags · строки 3976–3987

```
3978 Объявляет — std::string result = "{";
3979 Если ( value & OpticalFlowExecuteFlagBitsNV::eDisableTemporalHints )
3980   Обновляет result операцией += с " DisableTemporalHints |"
3982 Если ( result.size() > 1 )
3983   Записывает в result.back() значение '}'
3984 Иначе
3985   Записывает в result значение "{}"
3986 Возвращает result
```

<a id="sym-1981298"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 3991 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ShaderCreateFlagsEXT value)
```

Границы Ctags · строки 3991–4020

```
3993 Объявляет — std::string result = "{";
3994 Если ( value & ShaderCreateFlagBitsEXT::eLinkStage )
3995   Обновляет result операцией += с " LinkStage |"
3996 Если ( value & ShaderCreateFlagBitsEXT::eDescriptorHeap )
3997   Обновляет result операцией += с " DescriptorHeap |"
3998 Если ( value & ShaderCreateFlagBitsEXT::eAllowVaryingSubgroupSize )
3999   Обновляет result операцией += с " AllowVaryingSubgroupSize |"
4000 Если ( value & ShaderCreateFlagBitsEXT::eRequireFullSubgroups )
4001   Обновляет result операцией += с " RequireFullSubgroups |"
4002 Если ( value & ShaderCreateFlagBitsEXT::eNoTaskShader )
4003   Обновляет result операцией += с " NoTaskShader |"
4004 Если ( value & ShaderCreateFlagBitsEXT::eDispatchBase )
4005   Обновляет result операцией += с " DispatchBase |"
4006 Если ( value & ShaderCreateFlagBitsEXT::eFragmentShadingRateAttachment )
4007   Обновляет result операцией += с " FragmentShadingRateAttachment |"
4008 Если ( value & ShaderCreateFlagBitsEXT::eFragmentDensityMapAttachment )
4009   Обновляет result операцией += с " FragmentDensityMapAttachment |"
4010 Если ( value & ShaderCreateFlagBitsEXT::eIndirectBindable )
4011   Обновляет result операцией += с " IndirectBindable |"
4012 Если ( value & ShaderCreateFlagBitsEXT::e64BitIndexing )
4013   Обновляет result операцией += с " 64BitIndexing |"
4015 Если ( result.size() > 1 )
4016   Записывает в result.back() значение '}'
4017 Иначе
4018   Записывает в result значение "{}"
4019 Возвращает result
```

<a id="sym-1981299"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4024 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PresentScalingFlagsKHR value)
```

Границы Ctags · строки 4024–4039

```
4026 Объявляет — std::string result = "{";
4027 Если ( value & PresentScalingFlagBitsKHR::eOneToOne )
4028   Обновляет result операцией += с " OneToOne |"
4029 Если ( value & PresentScalingFlagBitsKHR::eAspectRatioStretch )
4030   Обновляет result операцией += с " AspectRatioStretch |"
4031 Если ( value & PresentScalingFlagBitsKHR::eStretch )
4032   Обновляет result операцией += с " Stretch |"
4034 Если ( result.size() > 1 )
4035   Записывает в result.back() значение '}'
4036 Иначе
4037   Записывает в result значение "{}"
4038 Возвращает result
```

<a id="sym-1981300"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4041 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PresentGravityFlagsKHR value)
```

Границы Ctags · строки 4041–4056

```
4043 Объявляет — std::string result = "{";
4044 Если ( value & PresentGravityFlagBitsKHR::eMin )
4045   Обновляет result операцией += с " Min |"
4046 Если ( value & PresentGravityFlagBitsKHR::eMax )
4047   Обновляет result операцией += с " Max |"
4048 Если ( value & PresentGravityFlagBitsKHR::eCentered )
4049   Обновляет result операцией += с " Centered |"
4051 Если ( result.size() > 1 )
4052   Записывает в result.back() значение '}'
4053 Иначе
4054   Записывает в result значение "{}"
4055 Возвращает result
```

<a id="sym-1981301"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4060 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphPipelineSessionCreateFlagsARM value)
```

Границы Ctags · строки 4060–4071

```
4062 Объявляет — std::string result = "{";
4063 Если ( value & DataGraphPipelineSessionCreateFlagBitsARM::eProtected )
4064   Обновляет result операцией += с " Protected |"
4066 Если ( result.size() > 1 )
4067   Записывает в result.back() значение '}'
4068 Иначе
4069   Записывает в result значение "{}"
4070 Возвращает result
```

<a id="sym-1981302"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4073 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphPipelineDispatchFlagsARM)
```

Границы Ctags · строки 4073–4076

```
4075 Возвращает "{}"
```

<a id="sym-1981303"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4080 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1CapabilityFlagsKHR value)
```

Границы Ctags · строки 4080–4101

```
4082 Объявляет — std::string result = "{";
4083 Если ( value & VideoEncodeAV1CapabilityFlagBitsKHR::ePerRateControlGroupMinMaxQIndex )
4084   Обновляет result операцией += с " PerRateControlGroupMinMaxQIndex |"
4085 Если ( value & VideoEncodeAV1CapabilityFlagBitsKHR::eGenerateObuExtensionHeader )
4086   Обновляет result операцией += с " GenerateObuExtensionHeader |"
4087 Если ( value & VideoEncodeAV1CapabilityFlagBitsKHR::ePrimaryReferenceCdfOnly )
4088   Обновляет result операцией += с " PrimaryReferenceCdfOnly |"
4089 Если ( value & VideoEncodeAV1CapabilityFlagBitsKHR::eFrameSizeOverride )
4090   Обновляет result операцией += с " FrameSizeOverride |"
4091 Если ( value & VideoEncodeAV1CapabilityFlagBitsKHR::eMotionVectorScaling )
4092   Обновляет result операцией += с " MotionVectorScaling |"
4093 Если ( value & VideoEncodeAV1CapabilityFlagBitsKHR::eCompoundPredictionIntraRefresh )
4094   Обновляет result операцией += с " CompoundPredictionIntraRefresh |"
4096 Если ( result.size() > 1 )
4097   Записывает в result.back() значение '}'
4098 Иначе
4099   Записывает в result значение "{}"
4100 Возвращает result
```

<a id="sym-1981304"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4103 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1StdFlagsKHR value)
```

Границы Ctags · строки 4103–4120

```
4105 Объявляет — std::string result = "{";
4106 Если ( value & VideoEncodeAV1StdFlagBitsKHR::eUniformTileSpacingFlagSet )
4107   Обновляет result операцией += с " UniformTileSpacingFlagSet |"
4108 Если ( value & VideoEncodeAV1StdFlagBitsKHR::eSkipModePresentUnset )
4109   Обновляет result операцией += с " SkipModePresentUnset |"
4110 Если ( value & VideoEncodeAV1StdFlagBitsKHR::ePrimaryRefFrame )
4111   Обновляет result операцией += с " PrimaryRefFrame |"
4112 Если ( value & VideoEncodeAV1StdFlagBitsKHR::eDeltaQ )
4113   Обновляет result операцией += с " DeltaQ |"
4115 Если ( result.size() > 1 )
4116   Записывает в result.back() значение '}'
4117 Иначе
4118   Записывает в result значение "{}"
4119 Возвращает result
```

<a id="sym-1981305"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4122 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1SuperblockSizeFlagsKHR value)
```

Границы Ctags · строки 4122–4135

```
4124 Объявляет — std::string result = "{";
4125 Если ( value & VideoEncodeAV1SuperblockSizeFlagBitsKHR::e64 )
4126   Обновляет result операцией += с " 64 |"
4127 Если ( value & VideoEncodeAV1SuperblockSizeFlagBitsKHR::e128 )
4128   Обновляет result операцией += с " 128 |"
4130 Если ( result.size() > 1 )
4131   Записывает в result.back() значение '}'
4132 Иначе
4133   Записывает в result значение "{}"
4134 Возвращает result
```

<a id="sym-1981306"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4137 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1RateControlFlagsKHR value)
```

Границы Ctags · строки 4137–4154

```
4139 Объявляет — std::string result = "{";
4140 Если ( value & VideoEncodeAV1RateControlFlagBitsKHR::eRegularGop )
4141   Обновляет result операцией += с " RegularGop |"
4142 Если ( value & VideoEncodeAV1RateControlFlagBitsKHR::eTemporalLayerPatternDyadic )
4143   Обновляет result операцией += с " TemporalLayerPatternDyadic |"
4144 Если ( value & VideoEncodeAV1RateControlFlagBitsKHR::eReferencePatternFlat )
4145   Обновляет result операцией += с " ReferencePatternFlat |"
4146 Если ( value & VideoEncodeAV1RateControlFlagBitsKHR::eReferencePatternDyadic )
4147   Обновляет result операцией += с " ReferencePatternDyadic |"
4149 Если ( result.size() > 1 )
4150   Записывает в result.back() значение '}'
4151 Иначе
4152   Записывает в result значение "{}"
4153 Возвращает result
```

<a id="sym-1981307"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4158 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(AddressCopyFlagsKHR value)
```

Границы Ctags · строки 4158–4173

```
4160 Объявляет — std::string result = "{";
4161 Если ( value & AddressCopyFlagBitsKHR::eDeviceLocal )
4162   Обновляет result операцией += с " DeviceLocal |"
4163 Если ( value & AddressCopyFlagBitsKHR::eSparse )
4164   Обновляет result операцией += с " Sparse |"
4165 Если ( value & AddressCopyFlagBitsKHR::eProtected )
4166   Обновляет result операцией += с " Protected |"
4168 Если ( result.size() > 1 )
4169   Записывает в result.back() значение '}'
4170 Иначе
4171   Записывает в result значение "{}"
4172 Возвращает result
```

<a id="sym-1981308"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4177 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(MemoryDecompressionMethodFlagsEXT value)
```

Границы Ctags · строки 4177–4188

```
4179 Объявляет — std::string result = "{";
4180 Если ( value & MemoryDecompressionMethodFlagBitsEXT::eGdeflate10 )
4181   Обновляет result операцией += с " Gdeflate10 |"
4183 Если ( result.size() > 1 )
4184   Записывает в result.back() значение '}'
4185 Иначе
4186   Записывает в result значение "{}"
4187 Возвращает result
```

<a id="sym-1981309"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4192 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeIntraRefreshModeFlagsKHR value)
```

Границы Ctags · строки 4192–4209

```
4194 Объявляет — std::string result = "{";
4195 Если ( value & VideoEncodeIntraRefreshModeFlagBitsKHR::ePerPicturePartition )
4196   Обновляет result операцией += с " PerPicturePartition |"
4197 Если ( value & VideoEncodeIntraRefreshModeFlagBitsKHR::eBlockBased )
4198   Обновляет result операцией += с " BlockBased |"
4199 Если ( value & VideoEncodeIntraRefreshModeFlagBitsKHR::eBlockRowBased )
4200   Обновляет result операцией += с " BlockRowBased |"
4201 Если ( value & VideoEncodeIntraRefreshModeFlagBitsKHR::eBlockColumnBased )
4202   Обновляет result операцией += с " BlockColumnBased |"
4204 Если ( result.size() > 1 )
4205   Записывает в result.back() значение '}'
4206 Иначе
4207   Записывает в result значение "None"
4208 Возвращает result
```

<a id="sym-1981310"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4213 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureClusterFlagsNV value)
```

Границы Ctags · строки 4213–4224

```
4215 Объявляет — std::string result = "{";
4216 Если ( value & ClusterAccelerationStructureClusterFlagBitsNV::eAllowDisableOpacityMicromaps )
4217   Обновляет result операцией += с " AllowDisableOpacityMicromaps |"
4219 Если ( result.size() > 1 )
4220   Записывает в result.back() значение '}'
4221 Иначе
4222   Записывает в result значение "{}"
4223 Возвращает result
```

<a id="sym-1981311"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4226 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureGeometryFlagsNV value)
```

Границы Ctags · строки 4226–4241

```
4228 Объявляет — std::string result = "{";
4229 Если ( value & ClusterAccelerationStructureGeometryFlagBitsNV::eCullDisable )
4230   Обновляет result операцией += с " CullDisable |"
4231 Если ( value & ClusterAccelerationStructureGeometryFlagBitsNV::eNoDuplicateAnyhitInvocation )
4232   Обновляет result операцией += с " NoDuplicateAnyhitInvocation |"
4233 Если ( value & ClusterAccelerationStructureGeometryFlagBitsNV::eOpaque )
4234   Обновляет result операцией += с " Opaque |"
4236 Если ( result.size() > 1 )
4237   Записывает в result.back() значение '}'
4238 Иначе
4239   Записывает в result значение "{}"
4240 Возвращает result
```

<a id="sym-1981312"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4243 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureAddressResolutionFlagsNV value)
```

Границы Ctags · строки 4243–4264

```
4245 Объявляет — std::string result = "{";
4246 Если ( value & ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedDstImplicitData )
4247   Обновляет result операцией += с " IndirectedDstImplicitData |"
4248 Если ( value & ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedScratchData )
4249   Обновляет result операцией += с " IndirectedScratchData |"
4250 Если ( value & ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedDstAddressArray )
4251   Обновляет result операцией += с " IndirectedDstAddressArray |"
4252 Если ( value & ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedDstSizesArray )
4253   Обновляет result операцией += с " IndirectedDstSizesArray |"
4254 Если ( value & ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedSrcInfosArray )
4255   Обновляет result операцией += с " IndirectedSrcInfosArray |"
4256 Если ( value & ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedSrcInfosCount )
4257   Обновляет result операцией += с " IndirectedSrcInfosCount |"
4259 Если ( result.size() > 1 )
4260   Записывает в result.back() значение '}'
4261 Иначе
4262   Записывает в result значение "None"
4263 Возвращает result
```

<a id="sym-1981313"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4266 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureIndexFormatFlagsNV value)
```

Границы Ctags · строки 4266–4281

```
4268 Объявляет — std::string result = "{";
4269 Если ( value & ClusterAccelerationStructureIndexFormatFlagBitsNV::e8 )
4270   Обновляет result операцией += с " 8 |"
4271 Если ( value & ClusterAccelerationStructureIndexFormatFlagBitsNV::e16 )
4272   Обновляет result операцией += с " 16 |"
4273 Если ( value & ClusterAccelerationStructureIndexFormatFlagBitsNV::e32 )
4274   Обновляет result операцией += с " 32 |"
4276 Если ( result.size() > 1 )
4277   Записывает в result.back() значение '}'
4278 Иначе
4279   Записывает в result значение "{}"
4280 Возвращает result
```

<a id="sym-1981314"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4285 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(PartitionedAccelerationStructureInstanceFlagsNV value)
```

Границы Ctags · строки 4285–4304

```
4287 Объявляет — std::string result = "{";
4288 Если ( value & PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagTriangleFacingCullDisable )
4289   Обновляет result операцией += с " FlagTriangleFacingCullDisable |"
4290 Если ( value & PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagTriangleFlipFacing )
4291   Обновляет result операцией += с " FlagTriangleFlipFacing |"
4292 Если ( value & PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagForceOpaque )
4293   Обновляет result операцией += с " FlagForceOpaque |"
4294 Если ( value & PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagForceNoOpaque )
4295   Обновляет result операцией += с " FlagForceNoOpaque |"
4296 Если ( value & PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagEnableExplicitBoundingBox )
4297   Обновляет result операцией += с " FlagEnableExplicitBoundingBox |"
4299 Если ( result.size() > 1 )
4300   Записывает в result.back() значение '}'
4301 Иначе
4302   Записывает в result значение "{}"
4303 Возвращает result
```

<a id="sym-1981315"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4308 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsLayoutUsageFlagsEXT value)
```

Границы Ctags · строки 4308–4321

```
4310 Объявляет — std::string result = "{";
4311 Если ( value & IndirectCommandsLayoutUsageFlagBitsEXT::eExplicitPreprocess )
4312   Обновляет result операцией += с " ExplicitPreprocess |"
4313 Если ( value & IndirectCommandsLayoutUsageFlagBitsEXT::eUnorderedSequences )
4314   Обновляет result операцией += с " UnorderedSequences |"
4316 Если ( result.size() > 1 )
4317   Записывает в result.back() значение '}'
4318 Иначе
4319   Записывает в result значение "{}"
4320 Возвращает result
```

<a id="sym-1981316"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4323 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsInputModeFlagsEXT value)
```

Границы Ctags · строки 4323–4336

```
4325 Объявляет — std::string result = "{";
4326 Если ( value & IndirectCommandsInputModeFlagBitsEXT::eVulkanIndexBuffer )
4327   Обновляет result операцией += с " VulkanIndexBuffer |"
4328 Если ( value & IndirectCommandsInputModeFlagBitsEXT::eDxgiIndexBuffer )
4329   Обновляет result операцией += с " DxgiIndexBuffer |"
4331 Если ( result.size() > 1 )
4332   Записывает в result.back() значение '}'
4333 Иначе
4334   Записывает в result значение "{}"
4335 Возвращает result
```

<a id="sym-1981317"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4340 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccessFlags3KHR)
```

Границы Ctags · строки 4340–4343

```
4342 Возвращает "None"
```

<a id="sym-1981318"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4348 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SurfaceCreateFlagsOHOS)
```

Границы Ctags · строки 4348–4351

```
4350 Возвращает "{}"
```

<a id="sym-1981319"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4356 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceCounterDescriptionFlagsARM)
```

Границы Ctags · строки 4356–4359

```
4358 Возвращает "{}"
```

<a id="sym-1981320"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4363 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(RenderingAttachmentFlagsKHR value)
```

Границы Ctags · строки 4363–4378

```
4365 Объявляет — std::string result = "{";
4366 Если ( value & RenderingAttachmentFlagBitsKHR::eInputAttachmentFeedback )
4367   Обновляет result операцией += с " InputAttachmentFeedback |"
4368 Если ( value & RenderingAttachmentFlagBitsKHR::eResolveSkipTransferFunction )
4369   Обновляет result операцией += с " ResolveSkipTransferFunction |"
4370 Если ( value & RenderingAttachmentFlagBitsKHR::eResolveEnableTransferFunction )
4371   Обновляет result операцией += с " ResolveEnableTransferFunction |"
4373 Если ( result.size() > 1 )
4374   Записывает в result.back() значение '}'
4375 Иначе
4376   Записывает в result значение "{}"
4377 Возвращает result
```

<a id="sym-1981321"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4380 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::to_string(ResolveImageFlagsKHR value)
```

Границы Ctags · строки 4380–4393

```
4382 Объявляет — std::string result = "{";
4383 Если ( value & ResolveImageFlagBitsKHR::eSkipTransferFunction )
4384   Обновляет result операцией += с " SkipTransferFunction |"
4385 Если ( value & ResolveImageFlagBitsKHR::eEnableTransferFunction )
4386   Обновляет result операцией += с " EnableTransferFunction |"
4388 Если ( result.size() > 1 )
4389   Записывает в result.back() значение '}'
4390 Иначе
4391   Записывает в result значение "{}"
4392 Возвращает result
```

<a id="sym-1981322"></a>

## VULKAN_HPP_NAMESPACE::toHexString

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4399 · function

```
VULKAN_HPP_INLINE std::string VULKAN_HPP_NAMESPACE::toHexString(uint32_t value)
```

Границы Ctags · строки 4399–4408

```
4401 Ветка препроцессора — #if __cpp_lib_format
4402   Возвращает std::format( "{:x}", value )
4403   Ветка препроцессора — #else
4404     Объявляет — std::stringstream stream;
4405     Операция — stream << std::hex << value
4406     Возвращает stream.str()
```

<a id="sym-1981323"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4412 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(Result value)
```

Границы Ctags · строки 4412–4470

```
4414 Выбор ветви — switch ( value )
4416   Ветка Result::eSuccess
4416     Возвращает "Success"
4417   Ветка Result::eNotReady
4417     Возвращает "NotReady"
4418   Ветка Result::eTimeout
4418     Возвращает "Timeout"
4419   Ветка Result::eEventSet
4419     Возвращает "EventSet"
4420   Ветка Result::eEventReset
4420     Возвращает "EventReset"
4421   Ветка Result::eIncomplete
4421     Возвращает "Incomplete"
4422   Ветка Result::eErrorOutOfHostMemory
4422     Возвращает "ErrorOutOfHostMemory"
4423   Ветка Result::eErrorOutOfDeviceMemory
4423     Возвращает "ErrorOutOfDeviceMemory"
4424   Ветка Result::eErrorInitializationFailed
4424     Возвращает "ErrorInitializationFailed"
4425   Ветка Result::eErrorDeviceLost
4425     Возвращает "ErrorDeviceLost"
4426   Ветка Result::eErrorMemoryMapFailed
4426     Возвращает "ErrorMemoryMapFailed"
4427   Ветка Result::eErrorLayerNotPresent
4427     Возвращает "ErrorLayerNotPresent"
4428   Ветка Result::eErrorExtensionNotPresent
4428     Возвращает "ErrorExtensionNotPresent"
4429   Ветка Result::eErrorFeatureNotPresent
4429     Возвращает "ErrorFeatureNotPresent"
4430   Ветка Result::eErrorIncompatibleDriver
4430     Возвращает "ErrorIncompatibleDriver"
4431   Ветка Result::eErrorTooManyObjects
4431     Возвращает "ErrorTooManyObjects"
4432   Ветка Result::eErrorFormatNotSupported
4432     Возвращает "ErrorFormatNotSupported"
4433   Ветка Result::eErrorFragmentedPool
4433     Возвращает "ErrorFragmentedPool"
4434   Ветка Result::eErrorUnknown
4434     Возвращает "ErrorUnknown"
4435   Ветка Result::eErrorValidationFailed
4435     Возвращает "ErrorValidationFailed"
4436   Ветка Result::eErrorOutOfPoolMemory
4436     Возвращает "ErrorOutOfPoolMemory"
4437   Ветка Result::eErrorInvalidExternalHandle
4437     Возвращает "ErrorInvalidExternalHandle"
4438   Ветка Result::eErrorInvalidOpaqueCaptureAddress
4438     Возвращает "ErrorInvalidOpaqueCaptureAddress"
4439   Ветка Result::eErrorFragmentation
4439     Возвращает "ErrorFragmentation"
4440   Ветка Result::ePipelineCompileRequired
4440     Возвращает "PipelineCompileRequired"
4441   Ветка Result::eErrorNotPermitted
4441     Возвращает "ErrorNotPermitted"
4442   Ветка Result::eErrorSurfaceLostKHR
4442     Возвращает "ErrorSurfaceLostKHR"
4443   Ветка Result::eErrorNativeWindowInUseKHR
4443     Возвращает "ErrorNativeWindowInUseKHR"
4444   Ветка Result::eSuboptimalKHR
4444     Возвращает "SuboptimalKHR"
4445   Ветка Result::eErrorOutOfDateKHR
4445     Возвращает "ErrorOutOfDateKHR"
4446   Ветка Result::eErrorIncompatibleDisplayKHR
4446     Возвращает "ErrorIncompatibleDisplayKHR"
4447   Ветка Result::eErrorInvalidShaderNV
4447     Возвращает "ErrorInvalidShaderNV"
4448   Ветка Result::eErrorImageUsageNotSupportedKHR
4448     Возвращает "ErrorImageUsageNotSupportedKHR"
4449   Ветка Result::eErrorVideoPictureLayoutNotSupportedKHR
4449     Возвращает "ErrorVideoPictureLayoutNotSupportedKHR"
4450   Ветка Result::eErrorVideoProfileOperationNotSupportedKHR
4450     Возвращает "ErrorVideoProfileOperationNotSupportedKHR"
4451   Ветка Result::eErrorVideoProfileFormatNotSupportedKHR
4451     Возвращает "ErrorVideoProfileFormatNotSupportedKHR"
4452   Ветка Result::eErrorVideoProfileCodecNotSupportedKHR
4452     Возвращает "ErrorVideoProfileCodecNotSupportedKHR"
4453   Ветка Result::eErrorVideoStdVersionNotSupportedKHR
4453     Возвращает "ErrorVideoStdVersionNotSupportedKHR"
4454   Ветка Result::eErrorInvalidDrmFormatModifierPlaneLayoutEXT
4454     Возвращает "ErrorInvalidDrmFormatModifierPlaneLayoutEXT"
4455   Ветка Result::eErrorPresentTimingQueueFullEXT
4455     Возвращает "ErrorPresentTimingQueueFullEXT"
4456   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WIN32_KHR )
4457     Ветка Result::eErrorFullScreenExclusiveModeLostEXT
4457       Возвращает "ErrorFullScreenExclusiveModeLostEXT"
4459   Ветка Result::eThreadIdleKHR
4459     Возвращает "ThreadIdleKHR"
4460   Ветка Result::eThreadDoneKHR
4460     Возвращает "ThreadDoneKHR"
4461   Ветка Result::eOperationDeferredKHR
4461     Возвращает "OperationDeferredKHR"
4462   Ветка Result::eOperationNotDeferredKHR
4462     Возвращает "OperationNotDeferredKHR"
4463   Ветка Result::eErrorInvalidVideoStdParametersKHR
4463     Возвращает "ErrorInvalidVideoStdParametersKHR"
4464   Ветка Result::eErrorCompressionExhaustedEXT
4464     Возвращает "ErrorCompressionExhaustedEXT"
4465   Ветка Result::eIncompatibleShaderBinaryEXT
4465     Возвращает "IncompatibleShaderBinaryEXT"
4466   Ветка Result::ePipelineBinaryMissingKHR
4466     Возвращает "PipelineBinaryMissingKHR"
4467   Ветка Result::eErrorNotEnoughSpaceKHR
4467     Возвращает "ErrorNotEnoughSpaceKHR"
4468   Ветка default
4468     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981324"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 4472 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(StructureType value)
```

Границы Ctags · строки 4472–5707

```
4474 Выбор ветви — switch ( value )
4476   Ветка StructureType::eApplicationInfo
4476     Возвращает "ApplicationInfo"
4477   Ветка StructureType::eInstanceCreateInfo
4477     Возвращает "InstanceCreateInfo"
4478   Ветка StructureType::eDeviceQueueCreateInfo
4478     Возвращает "DeviceQueueCreateInfo"
4479   Ветка StructureType::eDeviceCreateInfo
4479     Возвращает "DeviceCreateInfo"
4480   Ветка StructureType::eSubmitInfo
4480     Возвращает "SubmitInfo"
4481   Ветка StructureType::eMemoryAllocateInfo
4481     Возвращает "MemoryAllocateInfo"
4482   Ветка StructureType::eMappedMemoryRange
4482     Возвращает "MappedMemoryRange"
4483   Ветка StructureType::eBindSparseInfo
4483     Возвращает "BindSparseInfo"
4484   Ветка StructureType::eFenceCreateInfo
4484     Возвращает "FenceCreateInfo"
4485   Ветка StructureType::eSemaphoreCreateInfo
4485     Возвращает "SemaphoreCreateInfo"
4486   Ветка StructureType::eEventCreateInfo
4486     Возвращает "EventCreateInfo"
4487   Ветка StructureType::eQueryPoolCreateInfo
4487     Возвращает "QueryPoolCreateInfo"
4488   Ветка StructureType::eBufferCreateInfo
4488     Возвращает "BufferCreateInfo"
4489   Ветка StructureType::eBufferViewCreateInfo
4489     Возвращает "BufferViewCreateInfo"
4490   Ветка StructureType::eImageCreateInfo
4490     Возвращает "ImageCreateInfo"
4491   Ветка StructureType::eImageViewCreateInfo
4491     Возвращает "ImageViewCreateInfo"
4492   Ветка StructureType::eShaderModuleCreateInfo
4492     Возвращает "ShaderModuleCreateInfo"
4493   Ветка StructureType::ePipelineCacheCreateInfo
4493     Возвращает "PipelineCacheCreateInfo"
4494   Ветка StructureType::ePipelineShaderStageCreateInfo
4494     Возвращает "PipelineShaderStageCreateInfo"
4495   Ветка StructureType::ePipelineVertexInputStateCreateInfo
4495     Возвращает "PipelineVertexInputStateCreateInfo"
4496   Ветка StructureType::ePipelineInputAssemblyStateCreateInfo
4496     Возвращает "PipelineInputAssemblyStateCreateInfo"
4497   Ветка StructureType::ePipelineTessellationStateCreateInfo
4497     Возвращает "PipelineTessellationStateCreateInfo"
4498   Ветка StructureType::ePipelineViewportStateCreateInfo
4498     Возвращает "PipelineViewportStateCreateInfo"
4499   Ветка StructureType::ePipelineRasterizationStateCreateInfo
4499     Возвращает "PipelineRasterizationStateCreateInfo"
4500   Ветка StructureType::ePipelineMultisampleStateCreateInfo
4500     Возвращает "PipelineMultisampleStateCreateInfo"
4501   Ветка StructureType::ePipelineDepthStencilStateCreateInfo
4501     Возвращает "PipelineDepthStencilStateCreateInfo"
4502   Ветка StructureType::ePipelineColorBlendStateCreateInfo
4502     Возвращает "PipelineColorBlendStateCreateInfo"
4503   Ветка StructureType::ePipelineDynamicStateCreateInfo
4503     Возвращает "PipelineDynamicStateCreateInfo"
4504   Ветка StructureType::eGraphicsPipelineCreateInfo
4504     Возвращает "GraphicsPipelineCreateInfo"
4505   Ветка StructureType::eComputePipelineCreateInfo
4505     Возвращает "ComputePipelineCreateInfo"
4506   Ветка StructureType::ePipelineLayoutCreateInfo
4506     Возвращает "PipelineLayoutCreateInfo"
4507   Ветка StructureType::eSamplerCreateInfo
4507     Возвращает "SamplerCreateInfo"
4508   Ветка StructureType::eDescriptorSetLayoutCreateInfo
4508     Возвращает "DescriptorSetLayoutCreateInfo"
4509   Ветка StructureType::eDescriptorPoolCreateInfo
4509     Возвращает "DescriptorPoolCreateInfo"
4510   Ветка StructureType::eDescriptorSetAllocateInfo
4510     Возвращает "DescriptorSetAllocateInfo"
4511   Ветка StructureType::eWriteDescriptorSet
4511     Возвращает "WriteDescriptorSet"
4512   Ветка StructureType::eCopyDescriptorSet
4512     Возвращает "CopyDescriptorSet"
4513   Ветка StructureType::eFramebufferCreateInfo
4513     Возвращает "FramebufferCreateInfo"
4514   Ветка StructureType::eRenderPassCreateInfo
4514     Возвращает "RenderPassCreateInfo"
4515   Ветка StructureType::eCommandPoolCreateInfo
4515     Возвращает "CommandPoolCreateInfo"
4516   Ветка StructureType::eCommandBufferAllocateInfo
4516     Возвращает "CommandBufferAllocateInfo"
4517   Ветка StructureType::eCommandBufferInheritanceInfo
4517     Возвращает "CommandBufferInheritanceInfo"
4518   Ветка StructureType::eCommandBufferBeginInfo
4518     Возвращает "CommandBufferBeginInfo"
4519   Ветка StructureType::eRenderPassBeginInfo
4519     Возвращает "RenderPassBeginInfo"
4520   Ветка StructureType::eBufferMemoryBarrier
4520     Возвращает "BufferMemoryBarrier"
4521   Ветка StructureType::eImageMemoryBarrier
4521     Возвращает "ImageMemoryBarrier"
4522   Ветка StructureType::eMemoryBarrier
4522     Возвращает "MemoryBarrier"
4523   Ветка StructureType::eLoaderInstanceCreateInfo
4523     Возвращает "LoaderInstanceCreateInfo"
4524   Ветка StructureType::eLoaderDeviceCreateInfo
4524     Возвращает "LoaderDeviceCreateInfo"
4525   Ветка StructureType::eBindBufferMemoryInfo
4525     Возвращает "BindBufferMemoryInfo"
4526   Ветка StructureType::eBindImageMemoryInfo
4526     Возвращает "BindImageMemoryInfo"
4527   Ветка StructureType::eMemoryDedicatedRequirements
4527     Возвращает "MemoryDedicatedRequirements"
4528   Ветка StructureType::eMemoryDedicatedAllocateInfo
4528     Возвращает "MemoryDedicatedAllocateInfo"
4529   Ветка StructureType::eMemoryAllocateFlagsInfo
4529     Возвращает "MemoryAllocateFlagsInfo"
4530   Ветка StructureType::eDeviceGroupCommandBufferBeginInfo
4530     Возвращает "DeviceGroupCommandBufferBeginInfo"
4531   Ветка StructureType::eDeviceGroupSubmitInfo
4531     Возвращает "DeviceGroupSubmitInfo"
4532   Ветка StructureType::eDeviceGroupBindSparseInfo
4532     Возвращает "DeviceGroupBindSparseInfo"
4533   Ветка StructureType::eBindBufferMemoryDeviceGroupInfo
4533     Возвращает "BindBufferMemoryDeviceGroupInfo"
4534   Ветка StructureType::eBindImageMemoryDeviceGroupInfo
4534     Возвращает "BindImageMemoryDeviceGroupInfo"
4535   Ветка StructureType::ePhysicalDeviceGroupProperties
4535     Возвращает "PhysicalDeviceGroupProperties"
4536   Ветка StructureType::eDeviceGroupDeviceCreateInfo
4536     Возвращает "DeviceGroupDeviceCreateInfo"
4537   Ветка StructureType::eBufferMemoryRequirementsInfo2
4537     Возвращает "BufferMemoryRequirementsInfo2"
4538   Ветка StructureType::eImageMemoryRequirementsInfo2
4538     Возвращает "ImageMemoryRequirementsInfo2"
4539   Ветка StructureType::eImageSparseMemoryRequirementsInfo2
4539     Возвращает "ImageSparseMemoryRequirementsInfo2"
4540   Ветка StructureType::eMemoryRequirements2
4540     Возвращает "MemoryRequirements2"
4541   Ветка StructureType::eSparseImageMemoryRequirements2
4541     Возвращает "SparseImageMemoryRequirements2"
4542   Ветка StructureType::ePhysicalDeviceFeatures2
4542     Возвращает "PhysicalDeviceFeatures2"
4543   Ветка StructureType::ePhysicalDeviceProperties2
4543     Возвращает "PhysicalDeviceProperties2"
4544   Ветка StructureType::eFormatProperties2
4544     Возвращает "FormatProperties2"
4545   Ветка StructureType::eImageFormatProperties2
4545     Возвращает "ImageFormatProperties2"
4546   Ветка StructureType::ePhysicalDeviceImageFormatInfo2
4546     Возвращает "PhysicalDeviceImageFormatInfo2"
4547   Ветка StructureType::eQueueFamilyProperties2
4547     Возвращает "QueueFamilyProperties2"
4548   Ветка StructureType::ePhysicalDeviceMemoryProperties2
4548     Возвращает "PhysicalDeviceMemoryProperties2"
4549   Ветка StructureType::eSparseImageFormatProperties2
4549     Возвращает "SparseImageFormatProperties2"
4550   Ветка StructureType::ePhysicalDeviceSparseImageFormatInfo2
4550     Возвращает "PhysicalDeviceSparseImageFormatInfo2"
4551   Ветка StructureType::eImageViewUsageCreateInfo
4551     Возвращает "ImageViewUsageCreateInfo"
4552   Ветка StructureType::eProtectedSubmitInfo
4552     Возвращает "ProtectedSubmitInfo"
4553   Ветка StructureType::ePhysicalDeviceProtectedMemoryFeatures
4553     Возвращает "PhysicalDeviceProtectedMemoryFeatures"
4554   Ветка StructureType::ePhysicalDeviceProtectedMemoryProperties
4554     Возвращает "PhysicalDeviceProtectedMemoryProperties"
4555   Ветка StructureType::eDeviceQueueInfo2
4555     Возвращает "DeviceQueueInfo2"
4556   Ветка StructureType::ePhysicalDeviceExternalImageFormatInfo
4556     Возвращает "PhysicalDeviceExternalImageFormatInfo"
4557   Ветка StructureType::eExternalImageFormatProperties
4557     Возвращает "ExternalImageFormatProperties"
4558   Ветка StructureType::ePhysicalDeviceExternalBufferInfo
4558     Возвращает "PhysicalDeviceExternalBufferInfo"
4559   Ветка StructureType::eExternalBufferProperties
4559     Возвращает "ExternalBufferProperties"
4560   Ветка StructureType::ePhysicalDeviceIdProperties
4560     Возвращает "PhysicalDeviceIdProperties"
4561   Ветка StructureType::eExternalMemoryBufferCreateInfo
4561     Возвращает "ExternalMemoryBufferCreateInfo"
4562   Ветка StructureType::eExternalMemoryImageCreateInfo
4562     Возвращает "ExternalMemoryImageCreateInfo"
4563   Ветка StructureType::eExportMemoryAllocateInfo
4563     Возвращает "ExportMemoryAllocateInfo"
4564   Ветка StructureType::ePhysicalDeviceExternalFenceInfo
4564     Возвращает "PhysicalDeviceExternalFenceInfo"
4565   Ветка StructureType::eExternalFenceProperties
4565     Возвращает "ExternalFenceProperties"
4566   Ветка StructureType::eExportFenceCreateInfo
4566     Возвращает "ExportFenceCreateInfo"
4567   Ветка StructureType::eExportSemaphoreCreateInfo
4567     Возвращает "ExportSemaphoreCreateInfo"
4568   Ветка StructureType::ePhysicalDeviceExternalSemaphoreInfo
4568     Возвращает "PhysicalDeviceExternalSemaphoreInfo"
4569   Ветка StructureType::eExternalSemaphoreProperties
4569     Возвращает "ExternalSemaphoreProperties"
4570   Ветка StructureType::ePhysicalDeviceSubgroupProperties
4570     Возвращает "PhysicalDeviceSubgroupProperties"
4571   Ветка StructureType::ePhysicalDevice16BitStorageFeatures
4571     Возвращает "PhysicalDevice16BitStorageFeatures"
4572   Ветка StructureType::ePhysicalDeviceVariablePointersFeatures
4572     Возвращает "PhysicalDeviceVariablePointersFeatures"
4573   Ветка StructureType::eDescriptorUpdateTemplateCreateInfo
4573     Возвращает "DescriptorUpdateTemplateCreateInfo"
4574   Ветка StructureType::ePhysicalDeviceMaintenance3Properties
4574     Возвращает "PhysicalDeviceMaintenance3Properties"
4575   Ветка StructureType::eDescriptorSetLayoutSupport
4575     Возвращает "DescriptorSetLayoutSupport"
4576   Ветка StructureType::eSamplerYcbcrConversionCreateInfo
4576     Возвращает "SamplerYcbcrConversionCreateInfo"
4577   Ветка StructureType::eSamplerYcbcrConversionInfo
4577     Возвращает "SamplerYcbcrConversionInfo"
4578   Ветка StructureType::eBindImagePlaneMemoryInfo
4578     Возвращает "BindImagePlaneMemoryInfo"
4579   Ветка StructureType::eImagePlaneMemoryRequirementsInfo
4579     Возвращает "ImagePlaneMemoryRequirementsInfo"
4580   Ветка StructureType::ePhysicalDeviceSamplerYcbcrConversionFeatures
4580     Возвращает "PhysicalDeviceSamplerYcbcrConversionFeatures"
4581   Ветка StructureType::eSamplerYcbcrConversionImageFormatProperties
4581     Возвращает "SamplerYcbcrConversionImageFormatProperties"
4582   Ветка StructureType::eDeviceGroupRenderPassBeginInfo
4582     Возвращает "DeviceGroupRenderPassBeginInfo"
4583   Ветка StructureType::ePhysicalDevicePointClippingProperties
4583     Возвращает "PhysicalDevicePointClippingProperties"
4584   Ветка StructureType::eRenderPassInputAttachmentAspectCreateInfo
4584     Возвращает "RenderPassInputAttachmentAspectCreateInfo"
4585   Ветка StructureType::ePipelineTessellationDomainOriginStateCreateInfo
4585     Возвращает "PipelineTessellationDomainOriginStateCreateInfo"
4586   Ветка StructureType::eRenderPassMultiviewCreateInfo
4586     Возвращает "RenderPassMultiviewCreateInfo"
4587   Ветка StructureType::ePhysicalDeviceMultiviewFeatures
4587     Возвращает "PhysicalDeviceMultiviewFeatures"
4588   Ветка StructureType::ePhysicalDeviceMultiviewProperties
4588     Возвращает "PhysicalDeviceMultiviewProperties"
4589   Ветка StructureType::ePhysicalDeviceShaderDrawParametersFeatures
4589     Возвращает "PhysicalDeviceShaderDrawParametersFeatures"
4590   Ветка StructureType::ePhysicalDeviceVulkan11Features
4590     Возвращает "PhysicalDeviceVulkan11Features"
4591   Ветка StructureType::ePhysicalDeviceVulkan11Properties
4591     Возвращает "PhysicalDeviceVulkan11Properties"
4592   Ветка StructureType::ePhysicalDeviceVulkan12Features
4592     Возвращает "PhysicalDeviceVulkan12Features"
4593   Ветка StructureType::ePhysicalDeviceVulkan12Properties
4593     Возвращает "PhysicalDeviceVulkan12Properties"
4594   Ветка StructureType::eImageFormatListCreateInfo
4594     Возвращает "ImageFormatListCreateInfo"
4595   Ветка StructureType::ePhysicalDeviceDriverProperties
4595     Возвращает "PhysicalDeviceDriverProperties"
4596   Ветка StructureType::ePhysicalDeviceVulkanMemoryModelFeatures
4596     Возвращает "PhysicalDeviceVulkanMemoryModelFeatures"
4597   Ветка StructureType::ePhysicalDeviceHostQueryResetFeatures
4597     Возвращает "PhysicalDeviceHostQueryResetFeatures"
4598   Ветка StructureType::ePhysicalDeviceTimelineSemaphoreFeatures
4598     Возвращает "PhysicalDeviceTimelineSemaphoreFeatures"
4599   Ветка StructureType::ePhysicalDeviceTimelineSemaphoreProperties
4599     Возвращает "PhysicalDeviceTimelineSemaphoreProperties"
4600   Ветка StructureType::eSemaphoreTypeCreateInfo
4600     Возвращает "SemaphoreTypeCreateInfo"
4601   Ветка StructureType::eTimelineSemaphoreSubmitInfo
4601     Возвращает "TimelineSemaphoreSubmitInfo"
4602   Ветка StructureType::eSemaphoreWaitInfo
4602     Возвращает "SemaphoreWaitInfo"
4603   Ветка StructureType::eSemaphoreSignalInfo
4603     Возвращает "SemaphoreSignalInfo"
4604   Ветка StructureType::ePhysicalDeviceBufferDeviceAddressFeatures
4604     Возвращает "PhysicalDeviceBufferDeviceAddressFeatures"
4605   Ветка StructureType::eBufferDeviceAddressInfo
4605     Возвращает "BufferDeviceAddressInfo"
4606   Ветка StructureType::eBufferOpaqueCaptureAddressCreateInfo
4606     Возвращает "BufferOpaqueCaptureAddressCreateInfo"
4607   Ветка StructureType::eMemoryOpaqueCaptureAddressAllocateInfo
4607     Возвращает "MemoryOpaqueCaptureAddressAllocateInfo"
4608   Ветка StructureType::eDeviceMemoryOpaqueCaptureAddressInfo
4608     Возвращает "DeviceMemoryOpaqueCaptureAddressInfo"
4609   Ветка StructureType::ePhysicalDevice8BitStorageFeatures
4609     Возвращает "PhysicalDevice8BitStorageFeatures"
4610   Ветка StructureType::ePhysicalDeviceShaderAtomicInt64Features
4610     Возвращает "PhysicalDeviceShaderAtomicInt64Features"
4611   Ветка StructureType::ePhysicalDeviceShaderFloat16Int8Features
4611     Возвращает "PhysicalDeviceShaderFloat16Int8Features"
4612   Ветка StructureType::ePhysicalDeviceFloatControlsProperties
4612     Возвращает "PhysicalDeviceFloatControlsProperties"
4613   Ветка StructureType::eDescriptorSetLayoutBindingFlagsCreateInfo
4613     Возвращает "DescriptorSetLayoutBindingFlagsCreateInfo"
4614   Ветка StructureType::ePhysicalDeviceDescriptorIndexingFeatures
4614     Возвращает "PhysicalDeviceDescriptorIndexingFeatures"
4615   Ветка StructureType::ePhysicalDeviceDescriptorIndexingProperties
4615     Возвращает "PhysicalDeviceDescriptorIndexingProperties"
4616   Ветка StructureType::eDescriptorSetVariableDescriptorCountAllocateInfo
4616     Возвращает "DescriptorSetVariableDescriptorCountAllocateInfo"
4617   Ветка StructureType::eDescriptorSetVariableDescriptorCountLayoutSupport
4617     Возвращает "DescriptorSetVariableDescriptorCountLayoutSupport"
4618   Ветка StructureType::ePhysicalDeviceScalarBlockLayoutFeatures
4618     Возвращает "PhysicalDeviceScalarBlockLayoutFeatures"
4619   Ветка StructureType::ePhysicalDeviceSamplerFilterMinmaxProperties
4619     Возвращает "PhysicalDeviceSamplerFilterMinmaxProperties"
4620   Ветка StructureType::eSamplerReductionModeCreateInfo
4620     Возвращает "SamplerReductionModeCreateInfo"
4621   Ветка StructureType::ePhysicalDeviceUniformBufferStandardLayoutFeatures
4621     Возвращает "PhysicalDeviceUniformBufferStandardLayoutFeatures"
4622   Ветка StructureType::ePhysicalDeviceShaderSubgroupExtendedTypesFeatures
4622     Возвращает "PhysicalDeviceShaderSubgroupExtendedTypesFeatures"
4623   Ветка StructureType::eAttachmentDescription2
4623     Возвращает "AttachmentDescription2"
4624   Ветка StructureType::eAttachmentReference2
4624     Возвращает "AttachmentReference2"
4625   Ветка StructureType::eSubpassDescription2
4625     Возвращает "SubpassDescription2"
4626   Ветка StructureType::eSubpassDependency2
4626     Возвращает "SubpassDependency2"
4627   Ветка StructureType::eRenderPassCreateInfo2
4627     Возвращает "RenderPassCreateInfo2"
4628   Ветка StructureType::eSubpassBeginInfo
4628     Возвращает "SubpassBeginInfo"
4629   Ветка StructureType::eSubpassEndInfo
4629     Возвращает "SubpassEndInfo"
4630   Ветка StructureType::ePhysicalDeviceDepthStencilResolveProperties
4630     Возвращает "PhysicalDeviceDepthStencilResolveProperties"
4631   Ветка StructureType::eSubpassDescriptionDepthStencilResolve
4631     Возвращает "SubpassDescriptionDepthStencilResolve"
4632   Ветка StructureType::eImageStencilUsageCreateInfo
4632     Возвращает "ImageStencilUsageCreateInfo"
4633   Ветка StructureType::ePhysicalDeviceImagelessFramebufferFeatures
4633     Возвращает "PhysicalDeviceImagelessFramebufferFeatures"
4634   Ветка StructureType::eFramebufferAttachmentsCreateInfo
4634     Возвращает "FramebufferAttachmentsCreateInfo"
4635   Ветка StructureType::eFramebufferAttachmentImageInfo
4635     Возвращает "FramebufferAttachmentImageInfo"
4636   Ветка StructureType::eRenderPassAttachmentBeginInfo
4636     Возвращает "RenderPassAttachmentBeginInfo"
4637   Ветка StructureType::ePhysicalDeviceSeparateDepthStencilLayoutsFeatures
4637     Возвращает "PhysicalDeviceSeparateDepthStencilLayoutsFeatures"
4638   Ветка StructureType::eAttachmentReferenceStencilLayout
4638     Возвращает "AttachmentReferenceStencilLayout"
4639   Ветка StructureType::eAttachmentDescriptionStencilLayout
4639     Возвращает "AttachmentDescriptionStencilLayout"
4640   Ветка StructureType::ePhysicalDeviceVulkan13Features
4640     Возвращает "PhysicalDeviceVulkan13Features"
4641   Ветка StructureType::ePhysicalDeviceVulkan13Properties
4641     Возвращает "PhysicalDeviceVulkan13Properties"
4642   Ветка StructureType::ePhysicalDeviceToolProperties
4642     Возвращает "PhysicalDeviceToolProperties"
4643   Ветка StructureType::ePhysicalDevicePrivateDataFeatures
4643     Возвращает "PhysicalDevicePrivateDataFeatures"
4644   Ветка StructureType::eDevicePrivateDataCreateInfo
4644     Возвращает "DevicePrivateDataCreateInfo"
4645   Ветка StructureType::ePrivateDataSlotCreateInfo
4645     Возвращает "PrivateDataSlotCreateInfo"
4646   Ветка StructureType::eMemoryBarrier2
4646     Возвращает "MemoryBarrier2"
4647   Ветка StructureType::eBufferMemoryBarrier2
4647     Возвращает "BufferMemoryBarrier2"
4648   Ветка StructureType::eImageMemoryBarrier2
4648     Возвращает "ImageMemoryBarrier2"
4649   Ветка StructureType::eDependencyInfo
4649     Возвращает "DependencyInfo"
4650   Ветка StructureType::eSubmitInfo2
4650     Возвращает "SubmitInfo2"
4651   Ветка StructureType::eSemaphoreSubmitInfo
4651     Возвращает "SemaphoreSubmitInfo"
4652   Ветка StructureType::eCommandBufferSubmitInfo
4652     Возвращает "CommandBufferSubmitInfo"
4653   Ветка StructureType::ePhysicalDeviceSynchronization2Features
4653     Возвращает "PhysicalDeviceSynchronization2Features"
4654   Ветка StructureType::eCopyBufferInfo2
4654     Возвращает "CopyBufferInfo2"
4655   Ветка StructureType::eCopyImageInfo2
4655     Возвращает "CopyImageInfo2"
4656   Ветка StructureType::eCopyBufferToImageInfo2
4656     Возвращает "CopyBufferToImageInfo2"
4657   Ветка StructureType::eCopyImageToBufferInfo2
4657     Возвращает "CopyImageToBufferInfo2"
4658   Ветка StructureType::eBufferCopy2
4658     Возвращает "BufferCopy2"
4659   Ветка StructureType::eImageCopy2
4659     Возвращает "ImageCopy2"
4660   Ветка StructureType::eBufferImageCopy2
4660     Возвращает "BufferImageCopy2"
4661   Ветка StructureType::ePhysicalDeviceTextureCompressionAstcHdrFeatures
4661     Возвращает "PhysicalDeviceTextureCompressionAstcHdrFeatures"
4662   Ветка StructureType::eFormatProperties3
4662     Возвращает "FormatProperties3"
4663   Ветка StructureType::ePhysicalDeviceMaintenance4Features
4663     Возвращает "PhysicalDeviceMaintenance4Features"
4664   Ветка StructureType::ePhysicalDeviceMaintenance4Properties
4664     Возвращает "PhysicalDeviceMaintenance4Properties"
4665   Ветка StructureType::eDeviceBufferMemoryRequirements
4665     Возвращает "DeviceBufferMemoryRequirements"
4666   Ветка StructureType::eDeviceImageMemoryRequirements
4666     Возвращает "DeviceImageMemoryRequirements"
4667   Ветка StructureType::ePipelineCreationFeedbackCreateInfo
4667     Возвращает "PipelineCreationFeedbackCreateInfo"
4668   Ветка StructureType::ePhysicalDeviceShaderTerminateInvocationFeatures
4668     Возвращает "PhysicalDeviceShaderTerminateInvocationFeatures"
4669   Ветка StructureType::ePhysicalDeviceShaderDemoteToHelperInvocationFeatures
4669     Возвращает "PhysicalDeviceShaderDemoteToHelperInvocationFeatures"
4670   Ветка StructureType::ePhysicalDevicePipelineCreationCacheControlFeatures
4670     Возвращает "PhysicalDevicePipelineCreationCacheControlFeatures"
4671   Ветка StructureType::ePhysicalDeviceZeroInitializeWorkgroupMemoryFeatures
4671     Возвращает "PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures"
4672   Ветка StructureType::ePhysicalDeviceImageRobustnessFeatures
4672     Возвращает "PhysicalDeviceImageRobustnessFeatures"
4673   Ветка StructureType::ePhysicalDeviceSubgroupSizeControlProperties
4673     Возвращает "PhysicalDeviceSubgroupSizeControlProperties"
4674   Ветка StructureType::ePipelineShaderStageRequiredSubgroupSizeCreateInfo
4674     Возвращает "PipelineShaderStageRequiredSubgroupSizeCreateInfo"
4675   Ветка StructureType::ePhysicalDeviceSubgroupSizeControlFeatures
4675     Возвращает "PhysicalDeviceSubgroupSizeControlFeatures"
4676   Ветка StructureType::ePhysicalDeviceInlineUniformBlockFeatures
4676     Возвращает "PhysicalDeviceInlineUniformBlockFeatures"
4677   Ветка StructureType::ePhysicalDeviceInlineUniformBlockProperties
4677     Возвращает "PhysicalDeviceInlineUniformBlockProperties"
4678   Ветка StructureType::eWriteDescriptorSetInlineUniformBlock
4678     Возвращает "WriteDescriptorSetInlineUniformBlock"
4679   Ветка StructureType::eDescriptorPoolInlineUniformBlockCreateInfo
4679     Возвращает "DescriptorPoolInlineUniformBlockCreateInfo"
4680   Ветка StructureType::ePhysicalDeviceShaderIntegerDotProductFeatures
4680     Возвращает "PhysicalDeviceShaderIntegerDotProductFeatures"
4681   Ветка StructureType::ePhysicalDeviceShaderIntegerDotProductProperties
4681     Возвращает "PhysicalDeviceShaderIntegerDotProductProperties"
4682   Ветка StructureType::ePhysicalDeviceTexelBufferAlignmentProperties
4682     Возвращает "PhysicalDeviceTexelBufferAlignmentProperties"
4683   Ветка StructureType::eBlitImageInfo2
4683     Возвращает "BlitImageInfo2"
4684   Ветка StructureType::eResolveImageInfo2
4684     Возвращает "ResolveImageInfo2"
4685   Ветка StructureType::eImageBlit2
4685     Возвращает "ImageBlit2"
4686   Ветка StructureType::eImageResolve2
4686     Возвращает "ImageResolve2"
4687   Ветка StructureType::eRenderingInfo
4687     Возвращает "RenderingInfo"
4688   Ветка StructureType::eRenderingAttachmentInfo
4688     Возвращает "RenderingAttachmentInfo"
4689   Ветка StructureType::ePipelineRenderingCreateInfo
4689     Возвращает "PipelineRenderingCreateInfo"
4690   Ветка StructureType::ePhysicalDeviceDynamicRenderingFeatures
4690     Возвращает "PhysicalDeviceDynamicRenderingFeatures"
4691   Ветка StructureType::eCommandBufferInheritanceRenderingInfo
4691     Возвращает "CommandBufferInheritanceRenderingInfo"
4692   Ветка StructureType::ePhysicalDeviceVulkan14Features
4692     Возвращает "PhysicalDeviceVulkan14Features"
4693   Ветка StructureType::ePhysicalDeviceVulkan14Properties
4693     Возвращает "PhysicalDeviceVulkan14Properties"
4694   Ветка StructureType::eDeviceQueueGlobalPriorityCreateInfo
4694     Возвращает "DeviceQueueGlobalPriorityCreateInfo"
4695   Ветка StructureType::ePhysicalDeviceGlobalPriorityQueryFeatures
4695     Возвращает "PhysicalDeviceGlobalPriorityQueryFeatures"
4696   Ветка StructureType::eQueueFamilyGlobalPriorityProperties
4696     Возвращает "QueueFamilyGlobalPriorityProperties"
4697   Ветка StructureType::ePhysicalDeviceIndexTypeUint8Features
4697     Возвращает "PhysicalDeviceIndexTypeUint8Features"
4698   Ветка StructureType::eMemoryMapInfo
4698     Возвращает "MemoryMapInfo"
4699   Ветка StructureType::eMemoryUnmapInfo
4699     Возвращает "MemoryUnmapInfo"
4700   Ветка StructureType::ePhysicalDeviceMaintenance5Features
4700     Возвращает "PhysicalDeviceMaintenance5Features"
4701   Ветка StructureType::ePhysicalDeviceMaintenance5Properties
4701     Возвращает "PhysicalDeviceMaintenance5Properties"
4702   Ветка StructureType::eDeviceImageSubresourceInfo
4702     Возвращает "DeviceImageSubresourceInfo"
4703   Ветка StructureType::eSubresourceLayout2
4703     Возвращает "SubresourceLayout2"
4704   Ветка StructureType::eImageSubresource2
4704     Возвращает "ImageSubresource2"
4705   Ветка StructureType::eBufferUsageFlags2CreateInfo
4705     Возвращает "BufferUsageFlags2CreateInfo"
4706   Ветка StructureType::ePhysicalDeviceMaintenance6Features
4706     Возвращает "PhysicalDeviceMaintenance6Features"
4707   Ветка StructureType::ePhysicalDeviceMaintenance6Properties
4707     Возвращает "PhysicalDeviceMaintenance6Properties"
4708   Ветка StructureType::eBindMemoryStatus
4708     Возвращает "BindMemoryStatus"
4709   Ветка StructureType::ePhysicalDeviceHostImageCopyFeatures
4709     Возвращает "PhysicalDeviceHostImageCopyFeatures"
4710   Ветка StructureType::ePhysicalDeviceHostImageCopyProperties
4710     Возвращает "PhysicalDeviceHostImageCopyProperties"
4711   Ветка StructureType::eMemoryToImageCopy
4711     Возвращает "MemoryToImageCopy"
4712   Ветка StructureType::eImageToMemoryCopy
4712     Возвращает "ImageToMemoryCopy"
4713   Ветка StructureType::eCopyImageToMemoryInfo
4713     Возвращает "CopyImageToMemoryInfo"
4714   Ветка StructureType::eCopyMemoryToImageInfo
4714     Возвращает "CopyMemoryToImageInfo"
4715   Ветка StructureType::eHostImageLayoutTransitionInfo
4715     Возвращает "HostImageLayoutTransitionInfo"
4716   Ветка StructureType::eCopyImageToImageInfo
4716     Возвращает "CopyImageToImageInfo"
4717   Ветка StructureType::eSubresourceHostMemcpySize
4717     Возвращает "SubresourceHostMemcpySize"
4718   Ветка StructureType::eHostImageCopyDevicePerformanceQuery
4718     Возвращает "HostImageCopyDevicePerformanceQuery"
4719   Ветка StructureType::ePhysicalDeviceShaderSubgroupRotateFeatures
4719     Возвращает "PhysicalDeviceShaderSubgroupRotateFeatures"
4720   Ветка StructureType::ePhysicalDeviceShaderFloatControls2Features
4720     Возвращает "PhysicalDeviceShaderFloatControls2Features"
4721   Ветка StructureType::ePhysicalDeviceShaderExpectAssumeFeatures
4721     Возвращает "PhysicalDeviceShaderExpectAssumeFeatures"
4722   Ветка StructureType::ePipelineCreateFlags2CreateInfo
4722     Возвращает "PipelineCreateFlags2CreateInfo"
4723   Ветка StructureType::ePhysicalDevicePushDescriptorProperties
4723     Возвращает "PhysicalDevicePushDescriptorProperties"
4724   Ветка StructureType::eBindDescriptorSetsInfo
4724     Возвращает "BindDescriptorSetsInfo"
4725   Ветка StructureType::ePushConstantsInfo
4725     Возвращает "PushConstantsInfo"
4726   Ветка StructureType::ePushDescriptorSetInfo
4726     Возвращает "PushDescriptorSetInfo"
4727   Ветка StructureType::ePushDescriptorSetWithTemplateInfo
4727     Возвращает "PushDescriptorSetWithTemplateInfo"
4728   Ветка StructureType::ePhysicalDevicePipelineProtectedAccessFeatures
4728     Возвращает "PhysicalDevicePipelineProtectedAccessFeatures"
4729   Ветка StructureType::ePipelineRobustnessCreateInfo
4729     Возвращает "PipelineRobustnessCreateInfo"
4730   Ветка StructureType::ePhysicalDevicePipelineRobustnessFeatures
4730     Возвращает "PhysicalDevicePipelineRobustnessFeatures"
4731   Ветка StructureType::ePhysicalDevicePipelineRobustnessProperties
4731     Возвращает "PhysicalDevicePipelineRobustnessProperties"
4732   Ветка StructureType::ePhysicalDeviceLineRasterizationFeatures
4732     Возвращает "PhysicalDeviceLineRasterizationFeatures"
4733   Ветка StructureType::ePipelineRasterizationLineStateCreateInfo
4733     Возвращает "PipelineRasterizationLineStateCreateInfo"
4734   Ветка StructureType::ePhysicalDeviceLineRasterizationProperties
4734     Возвращает "PhysicalDeviceLineRasterizationProperties"
4735   Ветка StructureType::ePhysicalDeviceVertexAttributeDivisorProperties
4735     Возвращает "PhysicalDeviceVertexAttributeDivisorProperties"
4736   Ветка StructureType::ePipelineVertexInputDivisorStateCreateInfo
4736     Возвращает "PipelineVertexInputDivisorStateCreateInfo"
4737   Ветка StructureType::ePhysicalDeviceVertexAttributeDivisorFeatures
4737     Возвращает "PhysicalDeviceVertexAttributeDivisorFeatures"
4738   Ветка StructureType::eRenderingAreaInfo
4738     Возвращает "RenderingAreaInfo"
4739   Ветка StructureType::ePhysicalDeviceDynamicRenderingLocalReadFeatures
4739     Возвращает "PhysicalDeviceDynamicRenderingLocalReadFeatures"
4740   Ветка StructureType::eRenderingAttachmentLocationInfo
4740     Возвращает "RenderingAttachmentLocationInfo"
4741   Ветка StructureType::eRenderingInputAttachmentIndexInfo
4741     Возвращает "RenderingInputAttachmentIndexInfo"
4742   Ветка StructureType::eSwapchainCreateInfoKHR
4742     Возвращает "SwapchainCreateInfoKHR"
4743   Ветка StructureType::ePresentInfoKHR
4743     Возвращает "PresentInfoKHR"
4744   Ветка StructureType::eDeviceGroupPresentCapabilitiesKHR
4744     Возвращает "DeviceGroupPresentCapabilitiesKHR"
4745   Ветка StructureType::eImageSwapchainCreateInfoKHR
4745     Возвращает "ImageSwapchainCreateInfoKHR"
4746   Ветка StructureType::eBindImageMemorySwapchainInfoKHR
4746     Возвращает "BindImageMemorySwapchainInfoKHR"
4747   Ветка StructureType::eAcquireNextImageInfoKHR
4747     Возвращает "AcquireNextImageInfoKHR"
4748   Ветка StructureType::eDeviceGroupPresentInfoKHR
4748     Возвращает "DeviceGroupPresentInfoKHR"
4749   Ветка StructureType::eDeviceGroupSwapchainCreateInfoKHR
4749     Возвращает "DeviceGroupSwapchainCreateInfoKHR"
4750   Ветка StructureType::eDisplayModeCreateInfoKHR
4750     Возвращает "DisplayModeCreateInfoKHR"
4751   Ветка StructureType::eDisplaySurfaceCreateInfoKHR
4751     Возвращает "DisplaySurfaceCreateInfoKHR"
4752   Ветка StructureType::eDisplayPresentInfoKHR
4752     Возвращает "DisplayPresentInfoKHR"
4753   Ветка препроцессора — #if defined( VK_USE_PLATFORM_XLIB_KHR )
4754     Ветка StructureType::eXlibSurfaceCreateInfoKHR
4754       Возвращает "XlibSurfaceCreateInfoKHR"
4756   Ветка препроцессора — #if defined( VK_USE_PLATFORM_XCB_KHR )
4757     Ветка StructureType::eXcbSurfaceCreateInfoKHR
4757       Возвращает "XcbSurfaceCreateInfoKHR"
4759   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WAYLAND_KHR )
4760     Ветка StructureType::eWaylandSurfaceCreateInfoKHR
4760       Возвращает "WaylandSurfaceCreateInfoKHR"
4762   Ветка препроцессора — #if defined( VK_USE_PLATFORM_ANDROID_KHR )
4763     Ветка StructureType::eAndroidSurfaceCreateInfoKHR
4763       Возвращает "AndroidSurfaceCreateInfoKHR"
4765   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WIN32_KHR )
4766     Ветка StructureType::eWin32SurfaceCreateInfoKHR
4766       Возвращает "Win32SurfaceCreateInfoKHR"
4768   Ветка StructureType::eDebugReportCallbackCreateInfoEXT
4768     Возвращает "DebugReportCallbackCreateInfoEXT"
4769   Ветка StructureType::ePipelineRasterizationStateRasterizationOrderAMD
4769     Возвращает "PipelineRasterizationStateRasterizationOrderAMD"
4770   Ветка StructureType::eDebugMarkerObjectNameInfoEXT
4770     Возвращает "DebugMarkerObjectNameInfoEXT"
4771   Ветка StructureType::eDebugMarkerObjectTagInfoEXT
4771     Возвращает "DebugMarkerObjectTagInfoEXT"
4772   Ветка StructureType::eDebugMarkerMarkerInfoEXT
4772     Возвращает "DebugMarkerMarkerInfoEXT"
4773   Ветка StructureType::eVideoProfileInfoKHR
4773     Возвращает "VideoProfileInfoKHR"
4774   Ветка StructureType::eVideoCapabilitiesKHR
4774     Возвращает "VideoCapabilitiesKHR"
4775   Ветка StructureType::eVideoPictureResourceInfoKHR
4775     Возвращает "VideoPictureResourceInfoKHR"
4776   Ветка StructureType::eVideoSessionMemoryRequirementsKHR
4776     Возвращает "VideoSessionMemoryRequirementsKHR"
4777   Ветка StructureType::eBindVideoSessionMemoryInfoKHR
4777     Возвращает "BindVideoSessionMemoryInfoKHR"
4778   Ветка StructureType::eVideoSessionCreateInfoKHR
4778     Возвращает "VideoSessionCreateInfoKHR"
4779   Ветка StructureType::eVideoSessionParametersCreateInfoKHR
4779     Возвращает "VideoSessionParametersCreateInfoKHR"
4780   Ветка StructureType::eVideoSessionParametersUpdateInfoKHR
4780     Возвращает "VideoSessionParametersUpdateInfoKHR"
4781   Ветка StructureType::eVideoBeginCodingInfoKHR
4781     Возвращает "VideoBeginCodingInfoKHR"
4782   Ветка StructureType::eVideoEndCodingInfoKHR
4782     Возвращает "VideoEndCodingInfoKHR"
4783   Ветка StructureType::eVideoCodingControlInfoKHR
4783     Возвращает "VideoCodingControlInfoKHR"
4784   Ветка StructureType::eVideoReferenceSlotInfoKHR
4784     Возвращает "VideoReferenceSlotInfoKHR"
4785   Ветка StructureType::eQueueFamilyVideoPropertiesKHR
4785     Возвращает "QueueFamilyVideoPropertiesKHR"
4786   Ветка StructureType::eVideoProfileListInfoKHR
4786     Возвращает "VideoProfileListInfoKHR"
4787   Ветка StructureType::ePhysicalDeviceVideoFormatInfoKHR
4787     Возвращает "PhysicalDeviceVideoFormatInfoKHR"
4788   Ветка StructureType::eVideoFormatPropertiesKHR
4788     Возвращает "VideoFormatPropertiesKHR"
4789   Ветка StructureType::eQueueFamilyQueryResultStatusPropertiesKHR
4789     Возвращает "QueueFamilyQueryResultStatusPropertiesKHR"
4790   Ветка StructureType::eVideoDecodeInfoKHR
4790     Возвращает "VideoDecodeInfoKHR"
4791   Ветка StructureType::eVideoDecodeCapabilitiesKHR
4791     Возвращает "VideoDecodeCapabilitiesKHR"
4792   Ветка StructureType::eVideoDecodeUsageInfoKHR
4792     Возвращает "VideoDecodeUsageInfoKHR"
4793   Ветка StructureType::eDedicatedAllocationImageCreateInfoNV
4793     Возвращает "DedicatedAllocationImageCreateInfoNV"
4794   Ветка StructureType::eDedicatedAllocationBufferCreateInfoNV
4794     Возвращает "DedicatedAllocationBufferCreateInfoNV"
4795   Ветка StructureType::eDedicatedAllocationMemoryAllocateInfoNV
4795     Возвращает "DedicatedAllocationMemoryAllocateInfoNV"
4796   Ветка StructureType::ePhysicalDeviceTransformFeedbackFeaturesEXT
4796     Возвращает "PhysicalDeviceTransformFeedbackFeaturesEXT"
4797   Ветка StructureType::ePhysicalDeviceTransformFeedbackPropertiesEXT
4797     Возвращает "PhysicalDeviceTransformFeedbackPropertiesEXT"
4798   Ветка StructureType::ePipelineRasterizationStateStreamCreateInfoEXT
4798     Возвращает "PipelineRasterizationStateStreamCreateInfoEXT"
4799   Ветка StructureType::eCuModuleCreateInfoNVX
4799     Возвращает "CuModuleCreateInfoNVX"
4800   Ветка StructureType::eCuFunctionCreateInfoNVX
4800     Возвращает "CuFunctionCreateInfoNVX"
4801   Ветка StructureType::eCuLaunchInfoNVX
4801     Возвращает "CuLaunchInfoNVX"
4802   Ветка StructureType::eCuModuleTexturingModeCreateInfoNVX
4802     Возвращает "CuModuleTexturingModeCreateInfoNVX"
4803   Ветка StructureType::eImageViewHandleInfoNVX
4803     Возвращает "ImageViewHandleInfoNVX"
4804   Ветка StructureType::eImageViewAddressPropertiesNVX
4804     Возвращает "ImageViewAddressPropertiesNVX"
4805   Ветка StructureType::eVideoEncodeH264CapabilitiesKHR
4805     Возвращает "VideoEncodeH264CapabilitiesKHR"
4806   Ветка StructureType::eVideoEncodeH264SessionParametersCreateInfoKHR
4806     Возвращает "VideoEncodeH264SessionParametersCreateInfoKHR"
4807   Ветка StructureType::eVideoEncodeH264SessionParametersAddInfoKHR
4807     Возвращает "VideoEncodeH264SessionParametersAddInfoKHR"
4808   Ветка StructureType::eVideoEncodeH264PictureInfoKHR
4808     Возвращает "VideoEncodeH264PictureInfoKHR"
4809   Ветка StructureType::eVideoEncodeH264DpbSlotInfoKHR
4809     Возвращает "VideoEncodeH264DpbSlotInfoKHR"
4810   Ветка StructureType::eVideoEncodeH264NaluSliceInfoKHR
4810     Возвращает "VideoEncodeH264NaluSliceInfoKHR"
4811   Ветка StructureType::eVideoEncodeH264GopRemainingFrameInfoKHR
4811     Возвращает "VideoEncodeH264GopRemainingFrameInfoKHR"
4812   Ветка StructureType::eVideoEncodeH264ProfileInfoKHR
4812     Возвращает "VideoEncodeH264ProfileInfoKHR"
4813   Ветка StructureType::eVideoEncodeH264RateControlInfoKHR
4813     Возвращает "VideoEncodeH264RateControlInfoKHR"
4814   Ветка StructureType::eVideoEncodeH264RateControlLayerInfoKHR
4814     Возвращает "VideoEncodeH264RateControlLayerInfoKHR"
4815   Ветка StructureType::eVideoEncodeH264SessionCreateInfoKHR
4815     Возвращает "VideoEncodeH264SessionCreateInfoKHR"
4816   Ветка StructureType::eVideoEncodeH264QualityLevelPropertiesKHR
4816     Возвращает "VideoEncodeH264QualityLevelPropertiesKHR"
4817   Ветка StructureType::eVideoEncodeH264SessionParametersGetInfoKHR
4817     Возвращает "VideoEncodeH264SessionParametersGetInfoKHR"
4818   Ветка StructureType::eVideoEncodeH264SessionParametersFeedbackInfoKHR
4818     Возвращает "VideoEncodeH264SessionParametersFeedbackInfoKHR"
4819   Ветка StructureType::eVideoEncodeH265CapabilitiesKHR
4819     Возвращает "VideoEncodeH265CapabilitiesKHR"
4820   Ветка StructureType::eVideoEncodeH265SessionParametersCreateInfoKHR
4820     Возвращает "VideoEncodeH265SessionParametersCreateInfoKHR"
4821   Ветка StructureType::eVideoEncodeH265SessionParametersAddInfoKHR
4821     Возвращает "VideoEncodeH265SessionParametersAddInfoKHR"
4822   Ветка StructureType::eVideoEncodeH265PictureInfoKHR
4822     Возвращает "VideoEncodeH265PictureInfoKHR"
4823   Ветка StructureType::eVideoEncodeH265DpbSlotInfoKHR
4823     Возвращает "VideoEncodeH265DpbSlotInfoKHR"
4824   Ветка StructureType::eVideoEncodeH265NaluSliceSegmentInfoKHR
4824     Возвращает "VideoEncodeH265NaluSliceSegmentInfoKHR"
4825   Ветка StructureType::eVideoEncodeH265GopRemainingFrameInfoKHR
4825     Возвращает "VideoEncodeH265GopRemainingFrameInfoKHR"
4826   Ветка StructureType::eVideoEncodeH265ProfileInfoKHR
4826     Возвращает "VideoEncodeH265ProfileInfoKHR"
4827   Ветка StructureType::eVideoEncodeH265RateControlInfoKHR
4827     Возвращает "VideoEncodeH265RateControlInfoKHR"
4828   Ветка StructureType::eVideoEncodeH265RateControlLayerInfoKHR
4828     Возвращает "VideoEncodeH265RateControlLayerInfoKHR"
4829   Ветка StructureType::eVideoEncodeH265SessionCreateInfoKHR
4829     Возвращает "VideoEncodeH265SessionCreateInfoKHR"
4830   Ветка StructureType::eVideoEncodeH265QualityLevelPropertiesKHR
4830     Возвращает "VideoEncodeH265QualityLevelPropertiesKHR"
4831   Ветка StructureType::eVideoEncodeH265SessionParametersGetInfoKHR
4831     Возвращает "VideoEncodeH265SessionParametersGetInfoKHR"
4832   Ветка StructureType::eVideoEncodeH265SessionParametersFeedbackInfoKHR
4832     Возвращает "VideoEncodeH265SessionParametersFeedbackInfoKHR"
4833   Ветка StructureType::eVideoDecodeH264CapabilitiesKHR
4833     Возвращает "VideoDecodeH264CapabilitiesKHR"
4834   Ветка StructureType::eVideoDecodeH264PictureInfoKHR
4834     Возвращает "VideoDecodeH264PictureInfoKHR"
4835   Ветка StructureType::eVideoDecodeH264ProfileInfoKHR
4835     Возвращает "VideoDecodeH264ProfileInfoKHR"
4836   Ветка StructureType::eVideoDecodeH264SessionParametersCreateInfoKHR
4836     Возвращает "VideoDecodeH264SessionParametersCreateInfoKHR"
4837   Ветка StructureType::eVideoDecodeH264SessionParametersAddInfoKHR
4837     Возвращает "VideoDecodeH264SessionParametersAddInfoKHR"
4838   Ветка StructureType::eVideoDecodeH264DpbSlotInfoKHR
4838     Возвращает "VideoDecodeH264DpbSlotInfoKHR"
4839   Ветка StructureType::eTextureLodGatherFormatPropertiesAMD
4839     Возвращает "TextureLodGatherFormatPropertiesAMD"
4840   Ветка препроцессора — #if defined( VK_USE_PLATFORM_GGP )
4841     Ветка StructureType::eStreamDescriptorSurfaceCreateInfoGGP
4841       Возвращает "StreamDescriptorSurfaceCreateInfoGGP"
4843   Ветка StructureType::ePhysicalDeviceCornerSampledImageFeaturesNV
4843     Возвращает "PhysicalDeviceCornerSampledImageFeaturesNV"
4844   Ветка StructureType::eExternalMemoryImageCreateInfoNV
4844     Возвращает "ExternalMemoryImageCreateInfoNV"
4845   Ветка StructureType::eExportMemoryAllocateInfoNV
4845     Возвращает "ExportMemoryAllocateInfoNV"
4846   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WIN32_KHR )
4847     Ветка StructureType::eImportMemoryWin32HandleInfoNV
4847       Возвращает "ImportMemoryWin32HandleInfoNV"
4848     Ветка StructureType::eExportMemoryWin32HandleInfoNV
4848       Возвращает "ExportMemoryWin32HandleInfoNV"
4849     Ветка StructureType::eWin32KeyedMutexAcquireReleaseInfoNV
4849       Возвращает "Win32KeyedMutexAcquireReleaseInfoNV"
4851   Ветка StructureType::eValidationFlagsEXT
4851     Возвращает "ValidationFlagsEXT"
4852   Ветка препроцессора — #if defined( VK_USE_PLATFORM_VI_NN )
4853     Ветка StructureType::eViSurfaceCreateInfoNN
4853       Возвращает "ViSurfaceCreateInfoNN"
4855   Ветка StructureType::eImageViewAstcDecodeModeEXT
4855     Возвращает "ImageViewAstcDecodeModeEXT"
4856   Ветка StructureType::ePhysicalDeviceAstcDecodeFeaturesEXT
4856     Возвращает "PhysicalDeviceAstcDecodeFeaturesEXT"
4857   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WIN32_KHR )
4858     Ветка StructureType::eImportMemoryWin32HandleInfoKHR
4858       Возвращает "ImportMemoryWin32HandleInfoKHR"
4859     Ветка StructureType::eExportMemoryWin32HandleInfoKHR
4859       Возвращает "ExportMemoryWin32HandleInfoKHR"
4860     Ветка StructureType::eMemoryWin32HandlePropertiesKHR
4860       Возвращает "MemoryWin32HandlePropertiesKHR"
4861     Ветка StructureType::eMemoryGetWin32HandleInfoKHR
4861       Возвращает "MemoryGetWin32HandleInfoKHR"
4863   Ветка StructureType::eImportMemoryFdInfoKHR
4863     Возвращает "ImportMemoryFdInfoKHR"
4864   Ветка StructureType::eMemoryFdPropertiesKHR
4864     Возвращает "MemoryFdPropertiesKHR"
4865   Ветка StructureType::eMemoryGetFdInfoKHR
4865     Возвращает "MemoryGetFdInfoKHR"
4866   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WIN32_KHR )
4867     Ветка StructureType::eWin32KeyedMutexAcquireReleaseInfoKHR
4867       Возвращает "Win32KeyedMutexAcquireReleaseInfoKHR"
4868     Ветка StructureType::eImportSemaphoreWin32HandleInfoKHR
4868       Возвращает "ImportSemaphoreWin32HandleInfoKHR"
4869     Ветка StructureType::eExportSemaphoreWin32HandleInfoKHR
4869       Возвращает "ExportSemaphoreWin32HandleInfoKHR"
4870     Ветка StructureType::eD3D12FenceSubmitInfoKHR
4870       Возвращает "D3D12FenceSubmitInfoKHR"
4871     Ветка StructureType::eSemaphoreGetWin32HandleInfoKHR
4871       Возвращает "SemaphoreGetWin32HandleInfoKHR"
4873   Ветка StructureType::eImportSemaphoreFdInfoKHR
4873     Возвращает "ImportSemaphoreFdInfoKHR"
4874   Ветка StructureType::eSemaphoreGetFdInfoKHR
4874     Возвращает "SemaphoreGetFdInfoKHR"
4875   Ветка StructureType::eCommandBufferInheritanceConditionalRenderingInfoEXT
4875     Возвращает "CommandBufferInheritanceConditionalRenderingInfoEXT"
4876   Ветка StructureType::ePhysicalDeviceConditionalRenderingFeaturesEXT
4876     Возвращает "PhysicalDeviceConditionalRenderingFeaturesEXT"
4877   Ветка StructureType::eConditionalRenderingBeginInfoEXT
4877     Возвращает "ConditionalRenderingBeginInfoEXT"
4878   Ветка StructureType::ePresentRegionsKHR
4878     Возвращает "PresentRegionsKHR"
4879   Ветка StructureType::ePipelineViewportWScalingStateCreateInfoNV
4879     Возвращает "PipelineViewportWScalingStateCreateInfoNV"
4880   Ветка StructureType::eSurfaceCapabilities2EXT
4880     Возвращает "SurfaceCapabilities2EXT"
4881   Ветка StructureType::eDisplayPowerInfoEXT
4881     Возвращает "DisplayPowerInfoEXT"
4882   Ветка StructureType::eDeviceEventInfoEXT
4882     Возвращает "DeviceEventInfoEXT"
4883   Ветка StructureType::eDisplayEventInfoEXT
4883     Возвращает "DisplayEventInfoEXT"
4884   Ветка StructureType::eSwapchainCounterCreateInfoEXT
4884     Возвращает "SwapchainCounterCreateInfoEXT"
4885   Ветка StructureType::ePresentTimesInfoGOOGLE
4885     Возвращает "PresentTimesInfoGOOGLE"
4886   Ветка StructureType::ePhysicalDeviceMultiviewPerViewAttributesPropertiesNVX
4886     Возвращает "PhysicalDeviceMultiviewPerViewAttributesPropertiesNVX"
4887   Ветка StructureType::eMultiviewPerViewAttributesInfoNVX
4887     Возвращает "MultiviewPerViewAttributesInfoNVX"
4888   Ветка StructureType::ePipelineViewportSwizzleStateCreateInfoNV
4888     Возвращает "PipelineViewportSwizzleStateCreateInfoNV"
4889   Ветка StructureType::ePhysicalDeviceDiscardRectanglePropertiesEXT
4889     Возвращает "PhysicalDeviceDiscardRectanglePropertiesEXT"
4890   Ветка StructureType::ePipelineDiscardRectangleStateCreateInfoEXT
4890     Возвращает "PipelineDiscardRectangleStateCreateInfoEXT"
4891   Ветка StructureType::ePhysicalDeviceConservativeRasterizationPropertiesEXT
4891     Возвращает "PhysicalDeviceConservativeRasterizationPropertiesEXT"
4892   Ветка StructureType::ePipelineRasterizationConservativeStateCreateInfoEXT
4892     Возвращает "PipelineRasterizationConservativeStateCreateInfoEXT"
4893   Ветка StructureType::ePhysicalDeviceDepthClipEnableFeaturesEXT
4893     Возвращает "PhysicalDeviceDepthClipEnableFeaturesEXT"
4894   Ветка StructureType::ePipelineRasterizationDepthClipStateCreateInfoEXT
4894     Возвращает "PipelineRasterizationDepthClipStateCreateInfoEXT"
4895   Ветка StructureType::eHdrMetadataEXT
4895     Возвращает "HdrMetadataEXT"
4896   Ветка StructureType::ePhysicalDeviceRelaxedLineRasterizationFeaturesIMG
4896     Возвращает "PhysicalDeviceRelaxedLineRasterizationFeaturesIMG"
4897   Ветка StructureType::eSharedPresentSurfaceCapabilitiesKHR
4897     Возвращает "SharedPresentSurfaceCapabilitiesKHR"
4898   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WIN32_KHR )
4899     Ветка StructureType::eImportFenceWin32HandleInfoKHR
4899       Возвращает "ImportFenceWin32HandleInfoKHR"
4900     Ветка StructureType::eExportFenceWin32HandleInfoKHR
4900       Возвращает "ExportFenceWin32HandleInfoKHR"
4901     Ветка StructureType::eFenceGetWin32HandleInfoKHR
4901       Возвращает "FenceGetWin32HandleInfoKHR"
4903   Ветка StructureType::eImportFenceFdInfoKHR
4903     Возвращает "ImportFenceFdInfoKHR"
4904   Ветка StructureType::eFenceGetFdInfoKHR
4904     Возвращает "FenceGetFdInfoKHR"
4905   Ветка StructureType::ePhysicalDevicePerformanceQueryFeaturesKHR
4905     Возвращает "PhysicalDevicePerformanceQueryFeaturesKHR"
4906   Ветка StructureType::ePhysicalDevicePerformanceQueryPropertiesKHR
4906     Возвращает "PhysicalDevicePerformanceQueryPropertiesKHR"
4907   Ветка StructureType::eQueryPoolPerformanceCreateInfoKHR
4907     Возвращает "QueryPoolPerformanceCreateInfoKHR"
4908   Ветка StructureType::ePerformanceQuerySubmitInfoKHR
4908     Возвращает "PerformanceQuerySubmitInfoKHR"
4909   Ветка StructureType::eAcquireProfilingLockInfoKHR
4909     Возвращает "AcquireProfilingLockInfoKHR"
4910   Ветка StructureType::ePerformanceCounterKHR
4910     Возвращает "PerformanceCounterKHR"
4911   Ветка StructureType::ePerformanceCounterDescriptionKHR
4911     Возвращает "PerformanceCounterDescriptionKHR"
4912   Ветка StructureType::ePhysicalDeviceSurfaceInfo2KHR
4912     Возвращает "PhysicalDeviceSurfaceInfo2KHR"
4913   Ветка StructureType::eSurfaceCapabilities2KHR
4913     Возвращает "SurfaceCapabilities2KHR"
4914   Ветка StructureType::eSurfaceFormat2KHR
4914     Возвращает "SurfaceFormat2KHR"
4915   Ветка StructureType::eDisplayProperties2KHR
4915     Возвращает "DisplayProperties2KHR"
4916   Ветка StructureType::eDisplayPlaneProperties2KHR
4916     Возвращает "DisplayPlaneProperties2KHR"
4917   Ветка StructureType::eDisplayModeProperties2KHR
4917     Возвращает "DisplayModeProperties2KHR"
4918   Ветка StructureType::eDisplayPlaneInfo2KHR
4918     Возвращает "DisplayPlaneInfo2KHR"
4919   Ветка StructureType::eDisplayPlaneCapabilities2KHR
4919     Возвращает "DisplayPlaneCapabilities2KHR"
4920   Ветка препроцессора — #if defined( VK_USE_PLATFORM_IOS_MVK )
4921     Ветка StructureType::eIosSurfaceCreateInfoMVK
4921       Возвращает "IosSurfaceCreateInfoMVK"
4923   Ветка препроцессора — #if defined( VK_USE_PLATFORM_MACOS_MVK )
4924     Ветка StructureType::eMacosSurfaceCreateInfoMVK
4924       Возвращает "MacosSurfaceCreateInfoMVK"
4926   Ветка StructureType::eDebugUtilsObjectNameInfoEXT
4926     Возвращает "DebugUtilsObjectNameInfoEXT"
4927   Ветка StructureType::eDebugUtilsObjectTagInfoEXT
4927     Возвращает "DebugUtilsObjectTagInfoEXT"
4928   Ветка StructureType::eDebugUtilsLabelEXT
4928     Возвращает "DebugUtilsLabelEXT"
4929   Ветка StructureType::eDebugUtilsMessengerCallbackDataEXT
4929     Возвращает "DebugUtilsMessengerCallbackDataEXT"
4930   Ветка StructureType::eDebugUtilsMessengerCreateInfoEXT
4930     Возвращает "DebugUtilsMessengerCreateInfoEXT"
4931   Ветка препроцессора — #if defined( VK_USE_PLATFORM_ANDROID_KHR )
4932     Ветка StructureType::eAndroidHardwareBufferUsageANDROID
4932       Возвращает "AndroidHardwareBufferUsageANDROID"
4933     Ветка StructureType::eAndroidHardwareBufferPropertiesANDROID
4933       Возвращает "AndroidHardwareBufferPropertiesANDROID"
4934     Ветка StructureType::eAndroidHardwareBufferFormatPropertiesANDROID
4934       Возвращает "AndroidHardwareBufferFormatPropertiesANDROID"
4935     Ветка StructureType::eImportAndroidHardwareBufferInfoANDROID
4935       Возвращает "ImportAndroidHardwareBufferInfoANDROID"
4936     Ветка StructureType::eMemoryGetAndroidHardwareBufferInfoANDROID
4936       Возвращает "MemoryGetAndroidHardwareBufferInfoANDROID"
4937     Ветка StructureType::eExternalFormatANDROID
4937       Возвращает "ExternalFormatANDROID"
4938     Ветка StructureType::eAndroidHardwareBufferFormatProperties2ANDROID
4938       Возвращает "AndroidHardwareBufferFormatProperties2ANDROID"
4940   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
4941     Ветка StructureType::ePhysicalDeviceShaderEnqueueFeaturesAMDX
4941       Возвращает "PhysicalDeviceShaderEnqueueFeaturesAMDX"
4942     Ветка StructureType::ePhysicalDeviceShaderEnqueuePropertiesAMDX
4942       Возвращает "PhysicalDeviceShaderEnqueuePropertiesAMDX"
4943     Ветка StructureType::eExecutionGraphPipelineScratchSizeAMDX
4943       Возвращает "ExecutionGraphPipelineScratchSizeAMDX"
4944     Ветка StructureType::eExecutionGraphPipelineCreateInfoAMDX
4944       Возвращает "ExecutionGraphPipelineCreateInfoAMDX"
4945     Ветка StructureType::ePipelineShaderStageNodeCreateInfoAMDX
4945       Возвращает "PipelineShaderStageNodeCreateInfoAMDX"
4947   Ветка StructureType::eTexelBufferDescriptorInfoEXT
4947     Возвращает "TexelBufferDescriptorInfoEXT"
4948   Ветка StructureType::eImageDescriptorInfoEXT
4948     Возвращает "ImageDescriptorInfoEXT"
4949   Ветка StructureType::eResourceDescriptorInfoEXT
4949     Возвращает "ResourceDescriptorInfoEXT"
4950   Ветка StructureType::eBindHeapInfoEXT
4950     Возвращает "BindHeapInfoEXT"
4951   Ветка StructureType::ePushDataInfoEXT
4951     Возвращает "PushDataInfoEXT"
4952   Ветка StructureType::eDescriptorSetAndBindingMappingEXT
4952     Возвращает "DescriptorSetAndBindingMappingEXT"
4953   Ветка StructureType::eShaderDescriptorSetAndBindingMappingInfoEXT
4953     Возвращает "ShaderDescriptorSetAndBindingMappingInfoEXT"
4954   Ветка StructureType::eOpaqueCaptureDataCreateInfoEXT
4954     Возвращает "OpaqueCaptureDataCreateInfoEXT"
4955   Ветка StructureType::ePhysicalDeviceDescriptorHeapPropertiesEXT
4955     Возвращает "PhysicalDeviceDescriptorHeapPropertiesEXT"
4956   Ветка StructureType::ePhysicalDeviceDescriptorHeapFeaturesEXT
4956     Возвращает "PhysicalDeviceDescriptorHeapFeaturesEXT"
4957   Ветка StructureType::eCommandBufferInheritanceDescriptorHeapInfoEXT
4957     Возвращает "CommandBufferInheritanceDescriptorHeapInfoEXT"
4958   Ветка StructureType::eSamplerCustomBorderColorIndexCreateInfoEXT
4958     Возвращает "SamplerCustomBorderColorIndexCreateInfoEXT"
4959   Ветка StructureType::eIndirectCommandsLayoutPushDataTokenNV
4959     Возвращает "IndirectCommandsLayoutPushDataTokenNV"
4960   Ветка StructureType::eSubsampledImageFormatPropertiesEXT
4960     Возвращает "SubsampledImageFormatPropertiesEXT"
4961   Ветка StructureType::ePhysicalDeviceDescriptorHeapTensorPropertiesARM
4961     Возвращает "PhysicalDeviceDescriptorHeapTensorPropertiesARM"
4962   Ветка StructureType::eAttachmentSampleCountInfoAMD
4962     Возвращает "AttachmentSampleCountInfoAMD"
4963   Ветка StructureType::ePhysicalDeviceShaderBfloat16FeaturesKHR
4963     Возвращает "PhysicalDeviceShaderBfloat16FeaturesKHR"
4964   Ветка StructureType::eSampleLocationsInfoEXT
4964     Возвращает "SampleLocationsInfoEXT"
4965   Ветка StructureType::eRenderPassSampleLocationsBeginInfoEXT
4965     Возвращает "RenderPassSampleLocationsBeginInfoEXT"
4966   Ветка StructureType::ePipelineSampleLocationsStateCreateInfoEXT
4966     Возвращает "PipelineSampleLocationsStateCreateInfoEXT"
4967   Ветка StructureType::ePhysicalDeviceSampleLocationsPropertiesEXT
4967     Возвращает "PhysicalDeviceSampleLocationsPropertiesEXT"
4968   Ветка StructureType::eMultisamplePropertiesEXT
4968     Возвращает "MultisamplePropertiesEXT"
4969   Ветка StructureType::ePhysicalDeviceBlendOperationAdvancedFeaturesEXT
4969     Возвращает "PhysicalDeviceBlendOperationAdvancedFeaturesEXT"
4970   Ветка StructureType::ePhysicalDeviceBlendOperationAdvancedPropertiesEXT
4970     Возвращает "PhysicalDeviceBlendOperationAdvancedPropertiesEXT"
4971   Ветка StructureType::ePipelineColorBlendAdvancedStateCreateInfoEXT
4971     Возвращает "PipelineColorBlendAdvancedStateCreateInfoEXT"
4972   Ветка StructureType::ePipelineCoverageToColorStateCreateInfoNV
4972     Возвращает "PipelineCoverageToColorStateCreateInfoNV"
4973   Ветка StructureType::eWriteDescriptorSetAccelerationStructureKHR
4973     Возвращает "WriteDescriptorSetAccelerationStructureKHR"
4974   Ветка StructureType::eAccelerationStructureBuildGeometryInfoKHR
4974     Возвращает "AccelerationStructureBuildGeometryInfoKHR"
4975   Ветка StructureType::eAccelerationStructureDeviceAddressInfoKHR
4975     Возвращает "AccelerationStructureDeviceAddressInfoKHR"
4976   Ветка StructureType::eAccelerationStructureGeometryAabbsDataKHR
4976     Возвращает "AccelerationStructureGeometryAabbsDataKHR"
4977   Ветка StructureType::eAccelerationStructureGeometryInstancesDataKHR
4977     Возвращает "AccelerationStructureGeometryInstancesDataKHR"
4978   Ветка StructureType::eAccelerationStructureGeometryTrianglesDataKHR
4978     Возвращает "AccelerationStructureGeometryTrianglesDataKHR"
4979   Ветка StructureType::eAccelerationStructureGeometryKHR
4979     Возвращает "AccelerationStructureGeometryKHR"
4980   Ветка StructureType::eAccelerationStructureVersionInfoKHR
4980     Возвращает "AccelerationStructureVersionInfoKHR"
4981   Ветка StructureType::eCopyAccelerationStructureInfoKHR
4981     Возвращает "CopyAccelerationStructureInfoKHR"
4982   Ветка StructureType::eCopyAccelerationStructureToMemoryInfoKHR
4982     Возвращает "CopyAccelerationStructureToMemoryInfoKHR"
4983   Ветка StructureType::eCopyMemoryToAccelerationStructureInfoKHR
4983     Возвращает "CopyMemoryToAccelerationStructureInfoKHR"
4984   Ветка StructureType::ePhysicalDeviceAccelerationStructureFeaturesKHR
4984     Возвращает "PhysicalDeviceAccelerationStructureFeaturesKHR"
4985   Ветка StructureType::ePhysicalDeviceAccelerationStructurePropertiesKHR
4985     Возвращает "PhysicalDeviceAccelerationStructurePropertiesKHR"
4986   Ветка StructureType::eAccelerationStructureCreateInfoKHR
4986     Возвращает "AccelerationStructureCreateInfoKHR"
4987   Ветка StructureType::eAccelerationStructureBuildSizesInfoKHR
4987     Возвращает "AccelerationStructureBuildSizesInfoKHR"
4988   Ветка StructureType::ePhysicalDeviceRayTracingPipelineFeaturesKHR
4988     Возвращает "PhysicalDeviceRayTracingPipelineFeaturesKHR"
4989   Ветка StructureType::ePhysicalDeviceRayTracingPipelinePropertiesKHR
4989     Возвращает "PhysicalDeviceRayTracingPipelinePropertiesKHR"
4990   Ветка StructureType::eRayTracingPipelineCreateInfoKHR
4990     Возвращает "RayTracingPipelineCreateInfoKHR"
4991   Ветка StructureType::eRayTracingShaderGroupCreateInfoKHR
4991     Возвращает "RayTracingShaderGroupCreateInfoKHR"
4992   Ветка StructureType::eRayTracingPipelineInterfaceCreateInfoKHR
4992     Возвращает "RayTracingPipelineInterfaceCreateInfoKHR"
4993   Ветка StructureType::ePhysicalDeviceRayQueryFeaturesKHR
4993     Возвращает "PhysicalDeviceRayQueryFeaturesKHR"
4994   Ветка StructureType::ePipelineCoverageModulationStateCreateInfoNV
4994     Возвращает "PipelineCoverageModulationStateCreateInfoNV"
4995   Ветка StructureType::ePhysicalDeviceShaderSmBuiltinsFeaturesNV
4995     Возвращает "PhysicalDeviceShaderSmBuiltinsFeaturesNV"
4996   Ветка StructureType::ePhysicalDeviceShaderSmBuiltinsPropertiesNV
4996     Возвращает "PhysicalDeviceShaderSmBuiltinsPropertiesNV"
4997   Ветка StructureType::eDrmFormatModifierPropertiesListEXT
4997     Возвращает "DrmFormatModifierPropertiesListEXT"
4998   Ветка StructureType::ePhysicalDeviceImageDrmFormatModifierInfoEXT
4998     Возвращает "PhysicalDeviceImageDrmFormatModifierInfoEXT"
4999   Ветка StructureType::eImageDrmFormatModifierListCreateInfoEXT
4999     Возвращает "ImageDrmFormatModifierListCreateInfoEXT"
5000   Ветка StructureType::eImageDrmFormatModifierExplicitCreateInfoEXT
5000     Возвращает "ImageDrmFormatModifierExplicitCreateInfoEXT"
5001   Ветка StructureType::eImageDrmFormatModifierPropertiesEXT
5001     Возвращает "ImageDrmFormatModifierPropertiesEXT"
5002   Ветка StructureType::eDrmFormatModifierPropertiesList2EXT
5002     Возвращает "DrmFormatModifierPropertiesList2EXT"
5003   Ветка StructureType::eValidationCacheCreateInfoEXT
5003     Возвращает "ValidationCacheCreateInfoEXT"
5004   Ветка StructureType::eShaderModuleValidationCacheCreateInfoEXT
5004     Возвращает "ShaderModuleValidationCacheCreateInfoEXT"
5005   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
5006     Ветка StructureType::ePhysicalDevicePortabilitySubsetFeaturesKHR
5006       Возвращает "PhysicalDevicePortabilitySubsetFeaturesKHR"
5007     Ветка StructureType::ePhysicalDevicePortabilitySubsetPropertiesKHR
5007       Возвращает "PhysicalDevicePortabilitySubsetPropertiesKHR"
5009   Ветка StructureType::ePipelineViewportShadingRateImageStateCreateInfoNV
5009     Возвращает "PipelineViewportShadingRateImageStateCreateInfoNV"
5010   Ветка StructureType::ePhysicalDeviceShadingRateImageFeaturesNV
5010     Возвращает "PhysicalDeviceShadingRateImageFeaturesNV"
5011   Ветка StructureType::ePhysicalDeviceShadingRateImagePropertiesNV
5011     Возвращает "PhysicalDeviceShadingRateImagePropertiesNV"
5012   Ветка StructureType::ePipelineViewportCoarseSampleOrderStateCreateInfoNV
5012     Возвращает "PipelineViewportCoarseSampleOrderStateCreateInfoNV"
5013   Ветка StructureType::eRayTracingPipelineCreateInfoNV
5013     Возвращает "RayTracingPipelineCreateInfoNV"
5014   Ветка StructureType::eAccelerationStructureCreateInfoNV
5014     Возвращает "AccelerationStructureCreateInfoNV"
5015   Ветка StructureType::eGeometryNV
5015     Возвращает "GeometryNV"
5016   Ветка StructureType::eGeometryTrianglesNV
5016     Возвращает "GeometryTrianglesNV"
5017   Ветка StructureType::eGeometryAabbNV
5017     Возвращает "GeometryAabbNV"
5018   Ветка StructureType::eBindAccelerationStructureMemoryInfoNV
5018     Возвращает "BindAccelerationStructureMemoryInfoNV"
5019   Ветка StructureType::eWriteDescriptorSetAccelerationStructureNV
5019     Возвращает "WriteDescriptorSetAccelerationStructureNV"
5020   Ветка StructureType::eAccelerationStructureMemoryRequirementsInfoNV
5020     Возвращает "AccelerationStructureMemoryRequirementsInfoNV"
5021   Ветка StructureType::ePhysicalDeviceRayTracingPropertiesNV
5021     Возвращает "PhysicalDeviceRayTracingPropertiesNV"
5022   Ветка StructureType::eRayTracingShaderGroupCreateInfoNV
5022     Возвращает "RayTracingShaderGroupCreateInfoNV"
5023   Ветка StructureType::eAccelerationStructureInfoNV
5023     Возвращает "AccelerationStructureInfoNV"
5024   Ветка StructureType::ePhysicalDeviceRepresentativeFragmentTestFeaturesNV
5024     Возвращает "PhysicalDeviceRepresentativeFragmentTestFeaturesNV"
5025   Ветка StructureType::ePipelineRepresentativeFragmentTestStateCreateInfoNV
5025     Возвращает "PipelineRepresentativeFragmentTestStateCreateInfoNV"
5026   Ветка StructureType::ePhysicalDeviceImageViewImageFormatInfoEXT
5026     Возвращает "PhysicalDeviceImageViewImageFormatInfoEXT"
5027   Ветка StructureType::eFilterCubicImageViewImageFormatPropertiesEXT
5027     Возвращает "FilterCubicImageViewImageFormatPropertiesEXT"
5028   Ветка StructureType::eImportMemoryHostPointerInfoEXT
5028     Возвращает "ImportMemoryHostPointerInfoEXT"
5029   Ветка StructureType::eMemoryHostPointerPropertiesEXT
5029     Возвращает "MemoryHostPointerPropertiesEXT"
5030   Ветка StructureType::ePhysicalDeviceExternalMemoryHostPropertiesEXT
5030     Возвращает "PhysicalDeviceExternalMemoryHostPropertiesEXT"
5031   Ветка StructureType::ePhysicalDeviceShaderClockFeaturesKHR
5031     Возвращает "PhysicalDeviceShaderClockFeaturesKHR"
5032   Ветка StructureType::ePipelineCompilerControlCreateInfoAMD
5032     Возвращает "PipelineCompilerControlCreateInfoAMD"
5033   Ветка StructureType::ePhysicalDeviceShaderCorePropertiesAMD
5033     Возвращает "PhysicalDeviceShaderCorePropertiesAMD"
5034   Ветка StructureType::eVideoDecodeH265CapabilitiesKHR
5034     Возвращает "VideoDecodeH265CapabilitiesKHR"
5035   Ветка StructureType::eVideoDecodeH265SessionParametersCreateInfoKHR
5035     Возвращает "VideoDecodeH265SessionParametersCreateInfoKHR"
5036   Ветка StructureType::eVideoDecodeH265SessionParametersAddInfoKHR
5036     Возвращает "VideoDecodeH265SessionParametersAddInfoKHR"
5037   Ветка StructureType::eVideoDecodeH265ProfileInfoKHR
5037     Возвращает "VideoDecodeH265ProfileInfoKHR"
5038   Ветка StructureType::eVideoDecodeH265PictureInfoKHR
5038     Возвращает "VideoDecodeH265PictureInfoKHR"
5039   Ветка StructureType::eVideoDecodeH265DpbSlotInfoKHR
5039     Возвращает "VideoDecodeH265DpbSlotInfoKHR"
5040   Ветка StructureType::eDeviceMemoryOverallocationCreateInfoAMD
5040     Возвращает "DeviceMemoryOverallocationCreateInfoAMD"
5041   Ветка StructureType::ePhysicalDeviceVertexAttributeDivisorPropertiesEXT
5041     Возвращает "PhysicalDeviceVertexAttributeDivisorPropertiesEXT"
5042   Ветка препроцессора — #if defined( VK_USE_PLATFORM_GGP )
5043     Ветка StructureType::ePresentFrameTokenGGP
5043       Возвращает "PresentFrameTokenGGP"
5045   Ветка StructureType::ePhysicalDeviceMeshShaderFeaturesNV
5045     Возвращает "PhysicalDeviceMeshShaderFeaturesNV"
5046   Ветка StructureType::ePhysicalDeviceMeshShaderPropertiesNV
5046     Возвращает "PhysicalDeviceMeshShaderPropertiesNV"
5047   Ветка StructureType::ePhysicalDeviceShaderImageFootprintFeaturesNV
5047     Возвращает "PhysicalDeviceShaderImageFootprintFeaturesNV"
5048   Ветка StructureType::ePipelineViewportExclusiveScissorStateCreateInfoNV
5048     Возвращает "PipelineViewportExclusiveScissorStateCreateInfoNV"
5049   Ветка StructureType::ePhysicalDeviceExclusiveScissorFeaturesNV
5049     Возвращает "PhysicalDeviceExclusiveScissorFeaturesNV"
5050   Ветка StructureType::eCheckpointDataNV
5050     Возвращает "CheckpointDataNV"
5051   Ветка StructureType::eQueueFamilyCheckpointPropertiesNV
5051     Возвращает "QueueFamilyCheckpointPropertiesNV"
5052   Ветка StructureType::eQueueFamilyCheckpointProperties2NV
5052     Возвращает "QueueFamilyCheckpointProperties2NV"
5053   Ветка StructureType::eCheckpointData2NV
5053     Возвращает "CheckpointData2NV"
5054   Ветка StructureType::ePhysicalDevicePresentTimingFeaturesEXT
5054     Возвращает "PhysicalDevicePresentTimingFeaturesEXT"
5055   Ветка StructureType::eSwapchainTimingPropertiesEXT
5055     Возвращает "SwapchainTimingPropertiesEXT"
5056   Ветка StructureType::eSwapchainTimeDomainPropertiesEXT
5056     Возвращает "SwapchainTimeDomainPropertiesEXT"
5057   Ветка StructureType::ePresentTimingsInfoEXT
5057     Возвращает "PresentTimingsInfoEXT"
5058   Ветка StructureType::ePresentTimingInfoEXT
5058     Возвращает "PresentTimingInfoEXT"
5059   Ветка StructureType::ePastPresentationTimingInfoEXT
5059     Возвращает "PastPresentationTimingInfoEXT"
5060   Ветка StructureType::ePastPresentationTimingPropertiesEXT
5060     Возвращает "PastPresentationTimingPropertiesEXT"
5061   Ветка StructureType::ePastPresentationTimingEXT
5061     Возвращает "PastPresentationTimingEXT"
5062   Ветка StructureType::ePresentTimingSurfaceCapabilitiesEXT
5062     Возвращает "PresentTimingSurfaceCapabilitiesEXT"
5063   Ветка StructureType::eSwapchainCalibratedTimestampInfoEXT
5063     Возвращает "SwapchainCalibratedTimestampInfoEXT"
5064   Ветка StructureType::ePhysicalDeviceShaderIntegerFunctions2FeaturesINTEL
5064     Возвращает "PhysicalDeviceShaderIntegerFunctions2FeaturesINTEL"
5065   Ветка StructureType::eQueryPoolPerformanceQueryCreateInfoINTEL
5065     Возвращает "QueryPoolPerformanceQueryCreateInfoINTEL"
5066   Ветка StructureType::eInitializePerformanceApiInfoINTEL
5066     Возвращает "InitializePerformanceApiInfoINTEL"
5067   Ветка StructureType::ePerformanceMarkerInfoINTEL
5067     Возвращает "PerformanceMarkerInfoINTEL"
5068   Ветка StructureType::ePerformanceStreamMarkerInfoINTEL
5068     Возвращает "PerformanceStreamMarkerInfoINTEL"
5069   Ветка StructureType::ePerformanceOverrideInfoINTEL
5069     Возвращает "PerformanceOverrideInfoINTEL"
5070   Ветка StructureType::ePerformanceConfigurationAcquireInfoINTEL
5070     Возвращает "PerformanceConfigurationAcquireInfoINTEL"
5071   Ветка StructureType::ePhysicalDevicePciBusInfoPropertiesEXT
5071     Возвращает "PhysicalDevicePciBusInfoPropertiesEXT"
5072   Ветка StructureType::eDisplayNativeHdrSurfaceCapabilitiesAMD
5072     Возвращает "DisplayNativeHdrSurfaceCapabilitiesAMD"
5073   Ветка StructureType::eSwapchainDisplayNativeHdrCreateInfoAMD
5073     Возвращает "SwapchainDisplayNativeHdrCreateInfoAMD"
5074   Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
5075     Ветка StructureType::eImagepipeSurfaceCreateInfoFUCHSIA
5075       Возвращает "ImagepipeSurfaceCreateInfoFUCHSIA"
5077   Ветка препроцессора — #if defined( VK_USE_PLATFORM_METAL_EXT )
5078     Ветка StructureType::eMetalSurfaceCreateInfoEXT
5078       Возвращает "MetalSurfaceCreateInfoEXT"
5080   Ветка StructureType::ePhysicalDeviceFragmentDensityMapFeaturesEXT
5080     Возвращает "PhysicalDeviceFragmentDensityMapFeaturesEXT"
5081   Ветка StructureType::ePhysicalDeviceFragmentDensityMapPropertiesEXT
5081     Возвращает "PhysicalDeviceFragmentDensityMapPropertiesEXT"
5082   Ветка StructureType::eRenderPassFragmentDensityMapCreateInfoEXT
5082     Возвращает "RenderPassFragmentDensityMapCreateInfoEXT"
5083   Ветка StructureType::eRenderingFragmentDensityMapAttachmentInfoEXT
5083     Возвращает "RenderingFragmentDensityMapAttachmentInfoEXT"
5084   Ветка StructureType::eFragmentShadingRateAttachmentInfoKHR
5084     Возвращает "FragmentShadingRateAttachmentInfoKHR"
5085   Ветка StructureType::ePipelineFragmentShadingRateStateCreateInfoKHR
5085     Возвращает "PipelineFragmentShadingRateStateCreateInfoKHR"
5086   Ветка StructureType::ePhysicalDeviceFragmentShadingRatePropertiesKHR
5086     Возвращает "PhysicalDeviceFragmentShadingRatePropertiesKHR"
5087   Ветка StructureType::ePhysicalDeviceFragmentShadingRateFeaturesKHR
5087     Возвращает "PhysicalDeviceFragmentShadingRateFeaturesKHR"
5088   Ветка StructureType::ePhysicalDeviceFragmentShadingRateKHR
5088     Возвращает "PhysicalDeviceFragmentShadingRateKHR"
5089   Ветка StructureType::eRenderingFragmentShadingRateAttachmentInfoKHR
5089     Возвращает "RenderingFragmentShadingRateAttachmentInfoKHR"
5090   Ветка StructureType::ePhysicalDeviceShaderCoreProperties2AMD
5090     Возвращает "PhysicalDeviceShaderCoreProperties2AMD"
5091   Ветка StructureType::ePhysicalDeviceCoherentMemoryFeaturesAMD
5091     Возвращает "PhysicalDeviceCoherentMemoryFeaturesAMD"
5092   Ветка StructureType::ePhysicalDeviceShaderImageAtomicInt64FeaturesEXT
5092     Возвращает "PhysicalDeviceShaderImageAtomicInt64FeaturesEXT"
5093   Ветка StructureType::ePhysicalDeviceShaderQuadControlFeaturesKHR
5093     Возвращает "PhysicalDeviceShaderQuadControlFeaturesKHR"
5094   Ветка StructureType::ePhysicalDeviceMemoryBudgetPropertiesEXT
5094     Возвращает "PhysicalDeviceMemoryBudgetPropertiesEXT"
5095   Ветка StructureType::ePhysicalDeviceMemoryPriorityFeaturesEXT
5095     Возвращает "PhysicalDeviceMemoryPriorityFeaturesEXT"
5096   Ветка StructureType::eMemoryPriorityAllocateInfoEXT
5096     Возвращает "MemoryPriorityAllocateInfoEXT"
5097   Ветка StructureType::eSurfaceProtectedCapabilitiesKHR
5097     Возвращает "SurfaceProtectedCapabilitiesKHR"
5098   Ветка StructureType::ePhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV
5098     Возвращает "PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV"
5099   Ветка StructureType::ePhysicalDeviceBufferDeviceAddressFeaturesEXT
5099     Возвращает "PhysicalDeviceBufferDeviceAddressFeaturesEXT"
5100   Ветка StructureType::eBufferDeviceAddressCreateInfoEXT
5100     Возвращает "BufferDeviceAddressCreateInfoEXT"
5101   Ветка StructureType::eValidationFeaturesEXT
5101     Возвращает "ValidationFeaturesEXT"
5102   Ветка StructureType::ePhysicalDevicePresentWaitFeaturesKHR
5102     Возвращает "PhysicalDevicePresentWaitFeaturesKHR"
5103   Ветка StructureType::ePhysicalDeviceCooperativeMatrixFeaturesNV
5103     Возвращает "PhysicalDeviceCooperativeMatrixFeaturesNV"
5104   Ветка StructureType::eCooperativeMatrixPropertiesNV
5104     Возвращает "CooperativeMatrixPropertiesNV"
5105   Ветка StructureType::ePhysicalDeviceCooperativeMatrixPropertiesNV
5105     Возвращает "PhysicalDeviceCooperativeMatrixPropertiesNV"
5106   Ветка StructureType::ePhysicalDeviceCoverageReductionModeFeaturesNV
5106     Возвращает "PhysicalDeviceCoverageReductionModeFeaturesNV"
5107   Ветка StructureType::ePipelineCoverageReductionStateCreateInfoNV
5107     Возвращает "PipelineCoverageReductionStateCreateInfoNV"
5108   Ветка StructureType::eFramebufferMixedSamplesCombinationNV
5108     Возвращает "FramebufferMixedSamplesCombinationNV"
5109   Ветка StructureType::ePhysicalDeviceFragmentShaderInterlockFeaturesEXT
5109     Возвращает "PhysicalDeviceFragmentShaderInterlockFeaturesEXT"
5110   Ветка StructureType::ePhysicalDeviceYcbcrImageArraysFeaturesEXT
5110     Возвращает "PhysicalDeviceYcbcrImageArraysFeaturesEXT"
5111   Ветка StructureType::ePhysicalDeviceProvokingVertexFeaturesEXT
5111     Возвращает "PhysicalDeviceProvokingVertexFeaturesEXT"
5112   Ветка StructureType::ePipelineRasterizationProvokingVertexStateCreateInfoEXT
5112     Возвращает "PipelineRasterizationProvokingVertexStateCreateInfoEXT"
5113   Ветка StructureType::ePhysicalDeviceProvokingVertexPropertiesEXT
5113     Возвращает "PhysicalDeviceProvokingVertexPropertiesEXT"
5114   Ветка препроцессора — #if defined( VK_USE_PLATFORM_WIN32_KHR )
5115     Ветка StructureType::eSurfaceFullScreenExclusiveInfoEXT
5115       Возвращает "SurfaceFullScreenExclusiveInfoEXT"
5116     Ветка StructureType::eSurfaceCapabilitiesFullScreenExclusiveEXT
5116       Возвращает "SurfaceCapabilitiesFullScreenExclusiveEXT"
5117     Ветка StructureType::eSurfaceFullScreenExclusiveWin32InfoEXT
5117       Возвращает "SurfaceFullScreenExclusiveWin32InfoEXT"
5119   Ветка StructureType::eHeadlessSurfaceCreateInfoEXT
5119     Возвращает "HeadlessSurfaceCreateInfoEXT"
5120   Ветка StructureType::ePhysicalDeviceShaderAtomicFloatFeaturesEXT
5120     Возвращает "PhysicalDeviceShaderAtomicFloatFeaturesEXT"
5121   Ветка StructureType::ePhysicalDeviceExtendedDynamicStateFeaturesEXT
5121     Возвращает "PhysicalDeviceExtendedDynamicStateFeaturesEXT"
5122   Ветка StructureType::ePhysicalDevicePipelineExecutablePropertiesFeaturesKHR
5122     Возвращает "PhysicalDevicePipelineExecutablePropertiesFeaturesKHR"
5123   Ветка StructureType::ePipelineInfoKHR
5123     Возвращает "PipelineInfoKHR"
5124   Ветка StructureType::ePipelineExecutablePropertiesKHR
5124     Возвращает "PipelineExecutablePropertiesKHR"
5125   Ветка StructureType::ePipelineExecutableInfoKHR
5125     Возвращает "PipelineExecutableInfoKHR"
5126   Ветка StructureType::ePipelineExecutableStatisticKHR
5126     Возвращает "PipelineExecutableStatisticKHR"
5127   Ветка StructureType::ePipelineExecutableInternalRepresentationKHR
5127     Возвращает "PipelineExecutableInternalRepresentationKHR"
5128   Ветка StructureType::ePhysicalDeviceMapMemoryPlacedFeaturesEXT
5128     Возвращает "PhysicalDeviceMapMemoryPlacedFeaturesEXT"
5129   Ветка StructureType::ePhysicalDeviceMapMemoryPlacedPropertiesEXT
5129     Возвращает "PhysicalDeviceMapMemoryPlacedPropertiesEXT"
5130   Ветка StructureType::eMemoryMapPlacedInfoEXT
5130     Возвращает "MemoryMapPlacedInfoEXT"
5131   Ветка StructureType::ePhysicalDeviceShaderAtomicFloat2FeaturesEXT
5131     Возвращает "PhysicalDeviceShaderAtomicFloat2FeaturesEXT"
5132   Ветка StructureType::ePhysicalDeviceDeviceGeneratedCommandsPropertiesNV
5132     Возвращает "PhysicalDeviceDeviceGeneratedCommandsPropertiesNV"
5133   Ветка StructureType::eGraphicsShaderGroupCreateInfoNV
5133     Возвращает "GraphicsShaderGroupCreateInfoNV"
5134   Ветка StructureType::eGraphicsPipelineShaderGroupsCreateInfoNV
5134     Возвращает "GraphicsPipelineShaderGroupsCreateInfoNV"
5135   Ветка StructureType::eIndirectCommandsLayoutTokenNV
5135     Возвращает "IndirectCommandsLayoutTokenNV"
5136   Ветка StructureType::eIndirectCommandsLayoutCreateInfoNV
5136     Возвращает "IndirectCommandsLayoutCreateInfoNV"
5137   Ветка StructureType::eGeneratedCommandsInfoNV
5137     Возвращает "GeneratedCommandsInfoNV"
5138   Ветка StructureType::eGeneratedCommandsMemoryRequirementsInfoNV
5138     Возвращает "GeneratedCommandsMemoryRequirementsInfoNV"
5139   Ветка StructureType::ePhysicalDeviceDeviceGeneratedCommandsFeaturesNV
5139     Возвращает "PhysicalDeviceDeviceGeneratedCommandsFeaturesNV"
5140   Ветка StructureType::ePhysicalDeviceInheritedViewportScissorFeaturesNV
5140     Возвращает "PhysicalDeviceInheritedViewportScissorFeaturesNV"
5141   Ветка StructureType::eCommandBufferInheritanceViewportScissorInfoNV
5141     Возвращает "CommandBufferInheritanceViewportScissorInfoNV"
5142   Ветка StructureType::ePhysicalDeviceTexelBufferAlignmentFeaturesEXT
5142     Возвращает "PhysicalDeviceTexelBufferAlignmentFeaturesEXT"
5143   Ветка StructureType::eCommandBufferInheritanceRenderPassTransformInfoQCOM
5143     Возвращает "CommandBufferInheritanceRenderPassTransformInfoQCOM"
5144   Ветка StructureType::eRenderPassTransformBeginInfoQCOM
5144     Возвращает "RenderPassTransformBeginInfoQCOM"
5145   Ветка StructureType::ePhysicalDeviceDepthBiasControlFeaturesEXT
5145     Возвращает "PhysicalDeviceDepthBiasControlFeaturesEXT"
5146   Ветка StructureType::eDepthBiasInfoEXT
5146     Возвращает "DepthBiasInfoEXT"
5147   Ветка StructureType::eDepthBiasRepresentationInfoEXT
5147     Возвращает "DepthBiasRepresentationInfoEXT"
5148   Ветка StructureType::ePhysicalDeviceDeviceMemoryReportFeaturesEXT
5148     Возвращает "PhysicalDeviceDeviceMemoryReportFeaturesEXT"
5149   Ветка StructureType::eDeviceDeviceMemoryReportCreateInfoEXT
5149     Возвращает "DeviceDeviceMemoryReportCreateInfoEXT"
5150   Ветка StructureType::eDeviceMemoryReportCallbackDataEXT
5150     Возвращает "DeviceMemoryReportCallbackDataEXT"
5151   Ветка StructureType::eSamplerCustomBorderColorCreateInfoEXT
5151     Возвращает "SamplerCustomBorderColorCreateInfoEXT"
5152   Ветка StructureType::ePhysicalDeviceCustomBorderColorPropertiesEXT
5152     Возвращает "PhysicalDeviceCustomBorderColorPropertiesEXT"
5153   Ветка StructureType::ePhysicalDeviceCustomBorderColorFeaturesEXT
5153     Возвращает "PhysicalDeviceCustomBorderColorFeaturesEXT"
5154   Ветка StructureType::ePhysicalDeviceTextureCompressionAstc3DFeaturesEXT
5154     Возвращает "PhysicalDeviceTextureCompressionAstc3DFeaturesEXT"
5155   Ветка StructureType::ePipelineLibraryCreateInfoKHR
5155     Возвращает "PipelineLibraryCreateInfoKHR"
5156   Ветка StructureType::ePhysicalDevicePresentBarrierFeaturesNV
5156     Возвращает "PhysicalDevicePresentBarrierFeaturesNV"
5157   Ветка StructureType::eSurfaceCapabilitiesPresentBarrierNV
5157     Возвращает "SurfaceCapabilitiesPresentBarrierNV"
5158   Ветка StructureType::eSwapchainPresentBarrierCreateInfoNV
5158     Возвращает "SwapchainPresentBarrierCreateInfoNV"
5159   Ветка StructureType::ePresentIdKHR
5159     Возвращает "PresentIdKHR"
5160   Ветка StructureType::ePhysicalDevicePresentIdFeaturesKHR
5160     Возвращает "PhysicalDevicePresentIdFeaturesKHR"
5161   Ветка StructureType::eVideoEncodeInfoKHR
5161     Возвращает "VideoEncodeInfoKHR"
5162   Ветка StructureType::eVideoEncodeRateControlInfoKHR
5162     Возвращает "VideoEncodeRateControlInfoKHR"
5163   Ветка StructureType::eVideoEncodeRateControlLayerInfoKHR
5163     Возвращает "VideoEncodeRateControlLayerInfoKHR"
5164   Ветка StructureType::eVideoEncodeCapabilitiesKHR
5164     Возвращает "VideoEncodeCapabilitiesKHR"
5165   Ветка StructureType::eVideoEncodeUsageInfoKHR
5165     Возвращает "VideoEncodeUsageInfoKHR"
5166   Ветка StructureType::eQueryPoolVideoEncodeFeedbackCreateInfoKHR
5166     Возвращает "QueryPoolVideoEncodeFeedbackCreateInfoKHR"
5167   Ветка StructureType::ePhysicalDeviceVideoEncodeQualityLevelInfoKHR
5167     Возвращает "PhysicalDeviceVideoEncodeQualityLevelInfoKHR"
5168   Ветка StructureType::eVideoEncodeQualityLevelPropertiesKHR
5168     Возвращает "VideoEncodeQualityLevelPropertiesKHR"
5169   Ветка StructureType::eVideoEncodeQualityLevelInfoKHR
5169     Возвращает "VideoEncodeQualityLevelInfoKHR"
5170   Ветка StructureType::eVideoEncodeSessionParametersGetInfoKHR
5170     Возвращает "VideoEncodeSessionParametersGetInfoKHR"
5171   Ветка StructureType::eVideoEncodeSessionParametersFeedbackInfoKHR
5171     Возвращает "VideoEncodeSessionParametersFeedbackInfoKHR"
5172   Ветка StructureType::ePhysicalDeviceDiagnosticsConfigFeaturesNV
5172     Возвращает "PhysicalDeviceDiagnosticsConfigFeaturesNV"
5173   Ветка StructureType::eDeviceDiagnosticsConfigCreateInfoNV
5173     Возвращает "DeviceDiagnosticsConfigCreateInfoNV"
5174   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
5175     Ветка StructureType::eCudaModuleCreateInfoNV
5175       Возвращает "CudaModuleCreateInfoNV"
5176     Ветка StructureType::eCudaFunctionCreateInfoNV
5176       Возвращает "CudaFunctionCreateInfoNV"
5177     Ветка StructureType::eCudaLaunchInfoNV
5177       Возвращает "CudaLaunchInfoNV"
5178     Ветка StructureType::ePhysicalDeviceCudaKernelLaunchFeaturesNV
5178       Возвращает "PhysicalDeviceCudaKernelLaunchFeaturesNV"
5179     Ветка StructureType::ePhysicalDeviceCudaKernelLaunchPropertiesNV
5179       Возвращает "PhysicalDeviceCudaKernelLaunchPropertiesNV"
5181   Ветка StructureType::ePhysicalDeviceTileShadingFeaturesQCOM
5181     Возвращает "PhysicalDeviceTileShadingFeaturesQCOM"
5182   Ветка StructureType::ePhysicalDeviceTileShadingPropertiesQCOM
5182     Возвращает "PhysicalDeviceTileShadingPropertiesQCOM"
5183   Ветка StructureType::eRenderPassTileShadingCreateInfoQCOM
5183     Возвращает "RenderPassTileShadingCreateInfoQCOM"
5184   Ветка StructureType::ePerTileBeginInfoQCOM
5184     Возвращает "PerTileBeginInfoQCOM"
5185   Ветка StructureType::ePerTileEndInfoQCOM
5185     Возвращает "PerTileEndInfoQCOM"
5186   Ветка StructureType::eDispatchTileInfoQCOM
5186     Возвращает "DispatchTileInfoQCOM"
5187   Ветка StructureType::eQueryLowLatencySupportNV
5187     Возвращает "QueryLowLatencySupportNV"
5188   Ветка препроцессора — #if defined( VK_USE_PLATFORM_METAL_EXT )
5189     Ветка StructureType::eExportMetalObjectCreateInfoEXT
5189       Возвращает "ExportMetalObjectCreateInfoEXT"
5190     Ветка StructureType::eExportMetalObjectsInfoEXT
5190       Возвращает "ExportMetalObjectsInfoEXT"
5191     Ветка StructureType::eExportMetalDeviceInfoEXT
5191       Возвращает "ExportMetalDeviceInfoEXT"
5192     Ветка StructureType::eExportMetalCommandQueueInfoEXT
5192       Возвращает "ExportMetalCommandQueueInfoEXT"
5193     Ветка StructureType::eExportMetalBufferInfoEXT
5193       Возвращает "ExportMetalBufferInfoEXT"
5194     Ветка StructureType::eImportMetalBufferInfoEXT
5194       Возвращает "ImportMetalBufferInfoEXT"
5195     Ветка StructureType::eExportMetalTextureInfoEXT
5195       Возвращает "ExportMetalTextureInfoEXT"
5196     Ветка StructureType::eImportMetalTextureInfoEXT
5196       Возвращает "ImportMetalTextureInfoEXT"
5197     Ветка StructureType::eExportMetalIoSurfaceInfoEXT
5197       Возвращает "ExportMetalIoSurfaceInfoEXT"
5198     Ветка StructureType::eImportMetalIoSurfaceInfoEXT
5198       Возвращает "ImportMetalIoSurfaceInfoEXT"
5199     Ветка StructureType::eExportMetalSharedEventInfoEXT
5199       Возвращает "ExportMetalSharedEventInfoEXT"
5200     Ветка StructureType::eImportMetalSharedEventInfoEXT
5200       Возвращает "ImportMetalSharedEventInfoEXT"
5202   Ветка StructureType::ePhysicalDeviceDescriptorBufferPropertiesEXT
5202     Возвращает "PhysicalDeviceDescriptorBufferPropertiesEXT"
5203   Ветка StructureType::ePhysicalDeviceDescriptorBufferDensityMapPropertiesEXT
5203     Возвращает "PhysicalDeviceDescriptorBufferDensityMapPropertiesEXT"
5204   Ветка StructureType::ePhysicalDeviceDescriptorBufferFeaturesEXT
5204     Возвращает "PhysicalDeviceDescriptorBufferFeaturesEXT"
5205   Ветка StructureType::eDescriptorAddressInfoEXT
5205     Возвращает "DescriptorAddressInfoEXT"
5206   Ветка StructureType::eDescriptorGetInfoEXT
5206     Возвращает "DescriptorGetInfoEXT"
5207   Ветка StructureType::eBufferCaptureDescriptorDataInfoEXT
5207     Возвращает "BufferCaptureDescriptorDataInfoEXT"
5208   Ветка StructureType::eImageCaptureDescriptorDataInfoEXT
5208     Возвращает "ImageCaptureDescriptorDataInfoEXT"
5209   Ветка StructureType::eImageViewCaptureDescriptorDataInfoEXT
5209     Возвращает "ImageViewCaptureDescriptorDataInfoEXT"
5210   Ветка StructureType::eSamplerCaptureDescriptorDataInfoEXT
5210     Возвращает "SamplerCaptureDescriptorDataInfoEXT"
5211   Ветка StructureType::eOpaqueCaptureDescriptorDataCreateInfoEXT
5211     Возвращает "OpaqueCaptureDescriptorDataCreateInfoEXT"
5212   Ветка StructureType::eDescriptorBufferBindingInfoEXT
5212     Возвращает "DescriptorBufferBindingInfoEXT"
5213   Ветка StructureType::eDescriptorBufferBindingPushDescriptorBufferHandleEXT
5213     Возвращает "DescriptorBufferBindingPushDescriptorBufferHandleEXT"
5214   Ветка StructureType::eAccelerationStructureCaptureDescriptorDataInfoEXT
5214     Возвращает "AccelerationStructureCaptureDescriptorDataInfoEXT"
5215   Ветка StructureType::ePhysicalDeviceGraphicsPipelineLibraryFeaturesEXT
5215     Возвращает "PhysicalDeviceGraphicsPipelineLibraryFeaturesEXT"
5216   Ветка StructureType::ePhysicalDeviceGraphicsPipelineLibraryPropertiesEXT
5216     Возвращает "PhysicalDeviceGraphicsPipelineLibraryPropertiesEXT"
5217   Ветка StructureType::eGraphicsPipelineLibraryCreateInfoEXT
5217     Возвращает "GraphicsPipelineLibraryCreateInfoEXT"
5218   Ветка StructureType::ePhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD
5218     Возвращает "PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD"
5219   Ветка StructureType::ePhysicalDeviceFragmentShaderBarycentricFeaturesKHR
5219     Возвращает "PhysicalDeviceFragmentShaderBarycentricFeaturesKHR"
5220   Ветка StructureType::ePhysicalDeviceFragmentShaderBarycentricPropertiesKHR
5220     Возвращает "PhysicalDeviceFragmentShaderBarycentricPropertiesKHR"
5221   Ветка StructureType::ePhysicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR
5221     Возвращает "PhysicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR"
5222   Ветка StructureType::ePhysicalDeviceFragmentShadingRateEnumsPropertiesNV
5222     Возвращает "PhysicalDeviceFragmentShadingRateEnumsPropertiesNV"
5223   Ветка StructureType::ePhysicalDeviceFragmentShadingRateEnumsFeaturesNV
5223     Возвращает "PhysicalDeviceFragmentShadingRateEnumsFeaturesNV"
5224   Ветка StructureType::ePipelineFragmentShadingRateEnumStateCreateInfoNV
5224     Возвращает "PipelineFragmentShadingRateEnumStateCreateInfoNV"
5225   Ветка StructureType::eAccelerationStructureGeometryMotionTrianglesDataNV
5225     Возвращает "AccelerationStructureGeometryMotionTrianglesDataNV"
5226   Ветка StructureType::ePhysicalDeviceRayTracingMotionBlurFeaturesNV
5226     Возвращает "PhysicalDeviceRayTracingMotionBlurFeaturesNV"
5227   Ветка StructureType::eAccelerationStructureMotionInfoNV
5227     Возвращает "AccelerationStructureMotionInfoNV"
5228   Ветка StructureType::ePhysicalDeviceMeshShaderFeaturesEXT
5228     Возвращает "PhysicalDeviceMeshShaderFeaturesEXT"
5229   Ветка StructureType::ePhysicalDeviceMeshShaderPropertiesEXT
5229     Возвращает "PhysicalDeviceMeshShaderPropertiesEXT"
5230   Ветка StructureType::ePhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT
5230     Возвращает "PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT"
5231   Ветка StructureType::ePhysicalDeviceFragmentDensityMap2FeaturesEXT
5231     Возвращает "PhysicalDeviceFragmentDensityMap2FeaturesEXT"
5232   Ветка StructureType::ePhysicalDeviceFragmentDensityMap2PropertiesEXT
5232     Возвращает "PhysicalDeviceFragmentDensityMap2PropertiesEXT"
5233   Ветка StructureType::eCopyCommandTransformInfoQCOM
5233     Возвращает "CopyCommandTransformInfoQCOM"
5234   Ветка StructureType::ePhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR
5234     Возвращает "PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR"
5235   Ветка StructureType::ePhysicalDeviceImageCompressionControlFeaturesEXT
5235     Возвращает "PhysicalDeviceImageCompressionControlFeaturesEXT"
5236   Ветка StructureType::eImageCompressionControlEXT
5236     Возвращает "ImageCompressionControlEXT"
5237   Ветка StructureType::eImageCompressionPropertiesEXT
5237     Возвращает "ImageCompressionPropertiesEXT"
5238   Ветка StructureType::ePhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT
5238     Возвращает "PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT"
5239   Ветка StructureType::ePhysicalDevice4444FormatsFeaturesEXT
5239     Возвращает "PhysicalDevice4444FormatsFeaturesEXT"
5240   Ветка StructureType::ePhysicalDeviceFaultFeaturesEXT
5240     Возвращает "PhysicalDeviceFaultFeaturesEXT"
5241   Ветка StructureType::eDeviceFaultCountsEXT
5241     Возвращает "DeviceFaultCountsEXT"
5242   Ветка StructureType::eDeviceFaultInfoEXT
5242     Возвращает "DeviceFaultInfoEXT"
5243   Ветка StructureType::ePhysicalDeviceRgba10X6FormatsFeaturesEXT
5243     Возвращает "PhysicalDeviceRgba10X6FormatsFeaturesEXT"
5244   Ветка препроцессора — #if defined( VK_USE_PLATFORM_DIRECTFB_EXT )
5245     Ветка StructureType::eDirectfbSurfaceCreateInfoEXT
5245       Возвращает "DirectfbSurfaceCreateInfoEXT"
5247   Ветка StructureType::ePhysicalDeviceVertexInputDynamicStateFeaturesEXT
5247     Возвращает "PhysicalDeviceVertexInputDynamicStateFeaturesEXT"
5248   Ветка StructureType::eVertexInputBindingDescription2EXT
5248     Возвращает "VertexInputBindingDescription2EXT"
5249   Ветка StructureType::eVertexInputAttributeDescription2EXT
5249     Возвращает "VertexInputAttributeDescription2EXT"
5250   Ветка StructureType::ePhysicalDeviceDrmPropertiesEXT
5250     Возвращает "PhysicalDeviceDrmPropertiesEXT"
5251   Ветка StructureType::ePhysicalDeviceAddressBindingReportFeaturesEXT
5251     Возвращает "PhysicalDeviceAddressBindingReportFeaturesEXT"
5252   Ветка StructureType::eDeviceAddressBindingCallbackDataEXT
5252     Возвращает "DeviceAddressBindingCallbackDataEXT"
5253   Ветка StructureType::ePhysicalDeviceDepthClipControlFeaturesEXT
5253     Возвращает "PhysicalDeviceDepthClipControlFeaturesEXT"
5254   Ветка StructureType::ePipelineViewportDepthClipControlCreateInfoEXT
5254     Возвращает "PipelineViewportDepthClipControlCreateInfoEXT"
5255   Ветка StructureType::ePhysicalDevicePrimitiveTopologyListRestartFeaturesEXT
5255     Возвращает "PhysicalDevicePrimitiveTopologyListRestartFeaturesEXT"
5256   Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
5257     Ветка StructureType::eImportMemoryZirconHandleInfoFUCHSIA
5257       Возвращает "ImportMemoryZirconHandleInfoFUCHSIA"
5258     Ветка StructureType::eMemoryZirconHandlePropertiesFUCHSIA
5258       Возвращает "MemoryZirconHandlePropertiesFUCHSIA"
5259     Ветка StructureType::eMemoryGetZirconHandleInfoFUCHSIA
5259       Возвращает "MemoryGetZirconHandleInfoFUCHSIA"
5260     Ветка StructureType::eImportSemaphoreZirconHandleInfoFUCHSIA
5260       Возвращает "ImportSemaphoreZirconHandleInfoFUCHSIA"
5261     Ветка StructureType::eSemaphoreGetZirconHandleInfoFUCHSIA
5261       Возвращает "SemaphoreGetZirconHandleInfoFUCHSIA"
5262     Ветка StructureType::eBufferCollectionCreateInfoFUCHSIA
5262       Возвращает "BufferCollectionCreateInfoFUCHSIA"
5263     Ветка StructureType::eImportMemoryBufferCollectionFUCHSIA
5263       Возвращает "ImportMemoryBufferCollectionFUCHSIA"
5264     Ветка StructureType::eBufferCollectionImageCreateInfoFUCHSIA
5264       Возвращает "BufferCollectionImageCreateInfoFUCHSIA"
5265     Ветка StructureType::eBufferCollectionPropertiesFUCHSIA
5265       Возвращает "BufferCollectionPropertiesFUCHSIA"
5266     Ветка StructureType::eBufferConstraintsInfoFUCHSIA
5266       Возвращает "BufferConstraintsInfoFUCHSIA"
5267     Ветка StructureType::eBufferCollectionBufferCreateInfoFUCHSIA
5267       Возвращает "BufferCollectionBufferCreateInfoFUCHSIA"
5268     Ветка StructureType::eImageConstraintsInfoFUCHSIA
5268       Возвращает "ImageConstraintsInfoFUCHSIA"
5269     Ветка StructureType::eImageFormatConstraintsInfoFUCHSIA
5269       Возвращает "ImageFormatConstraintsInfoFUCHSIA"
5270     Ветка StructureType::eSysmemColorSpaceFUCHSIA
5270       Возвращает "SysmemColorSpaceFUCHSIA"
5271     Ветка StructureType::eBufferCollectionConstraintsInfoFUCHSIA
5271       Возвращает "BufferCollectionConstraintsInfoFUCHSIA"
5273   Ветка StructureType::eSubpassShadingPipelineCreateInfoHUAWEI
5273     Возвращает "SubpassShadingPipelineCreateInfoHUAWEI"
5274   Ветка StructureType::ePhysicalDeviceSubpassShadingFeaturesHUAWEI
5274     Возвращает "PhysicalDeviceSubpassShadingFeaturesHUAWEI"
5275   Ветка StructureType::ePhysicalDeviceSubpassShadingPropertiesHUAWEI
5275     Возвращает "PhysicalDeviceSubpassShadingPropertiesHUAWEI"
5276   Ветка StructureType::ePhysicalDeviceInvocationMaskFeaturesHUAWEI
5276     Возвращает "PhysicalDeviceInvocationMaskFeaturesHUAWEI"
5277   Ветка StructureType::eMemoryGetRemoteAddressInfoNV
5277     Возвращает "MemoryGetRemoteAddressInfoNV"
5278   Ветка StructureType::ePhysicalDeviceExternalMemoryRdmaFeaturesNV
5278     Возвращает "PhysicalDeviceExternalMemoryRdmaFeaturesNV"
5279   Ветка StructureType::ePipelinePropertiesIdentifierEXT
5279     Возвращает "PipelinePropertiesIdentifierEXT"
5280   Ветка StructureType::ePhysicalDevicePipelinePropertiesFeaturesEXT
5280     Возвращает "PhysicalDevicePipelinePropertiesFeaturesEXT"
5281   Ветка StructureType::ePhysicalDeviceFrameBoundaryFeaturesEXT
5281     Возвращает "PhysicalDeviceFrameBoundaryFeaturesEXT"
5282   Ветка StructureType::eFrameBoundaryEXT
5282     Возвращает "FrameBoundaryEXT"
5283   Ветка StructureType::ePhysicalDeviceMultisampledRenderToSingleSampledFeaturesEXT
5283     Возвращает "PhysicalDeviceMultisampledRenderToSingleSampledFeaturesEXT"
5284   Ветка StructureType::eSubpassResolvePerformanceQueryEXT
5284     Возвращает "SubpassResolvePerformanceQueryEXT"
5285   Ветка StructureType::eMultisampledRenderToSingleSampledInfoEXT
5285     Возвращает "MultisampledRenderToSingleSampledInfoEXT"
5286   Ветка StructureType::ePhysicalDeviceExtendedDynamicState2FeaturesEXT
5286     Возвращает "PhysicalDeviceExtendedDynamicState2FeaturesEXT"
5287   Ветка препроцессора — #if defined( VK_USE_PLATFORM_SCREEN_QNX )
5288     Ветка StructureType::eScreenSurfaceCreateInfoQNX
5288       Возвращает "ScreenSurfaceCreateInfoQNX"
5290   Ветка StructureType::ePhysicalDeviceColorWriteEnableFeaturesEXT
5290     Возвращает "PhysicalDeviceColorWriteEnableFeaturesEXT"
5291   Ветка StructureType::ePipelineColorWriteCreateInfoEXT
5291     Возвращает "PipelineColorWriteCreateInfoEXT"
5292   Ветка StructureType::ePhysicalDevicePrimitivesGeneratedQueryFeaturesEXT
5292     Возвращает "PhysicalDevicePrimitivesGeneratedQueryFeaturesEXT"
5293   Ветка StructureType::ePhysicalDeviceRayTracingMaintenance1FeaturesKHR
5293     Возвращает "PhysicalDeviceRayTracingMaintenance1FeaturesKHR"
5294   Ветка StructureType::ePhysicalDeviceShaderUntypedPointersFeaturesKHR
5294     Возвращает "PhysicalDeviceShaderUntypedPointersFeaturesKHR"
5295   Ветка StructureType::ePhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE
5295     Возвращает "PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE"
5296   Ветка StructureType::eVideoEncodeRgbConversionCapabilitiesVALVE
5296     Возвращает "VideoEncodeRgbConversionCapabilitiesVALVE"
5297   Ветка StructureType::eVideoEncodeProfileRgbConversionInfoVALVE
5297     Возвращает "VideoEncodeProfileRgbConversionInfoVALVE"
5298   Ветка StructureType::eVideoEncodeSessionRgbConversionCreateInfoVALVE
5298     Возвращает "VideoEncodeSessionRgbConversionCreateInfoVALVE"
5299   Ветка StructureType::ePhysicalDeviceImageViewMinLodFeaturesEXT
5299     Возвращает "PhysicalDeviceImageViewMinLodFeaturesEXT"
5300   Ветка StructureType::eImageViewMinLodCreateInfoEXT
5300     Возвращает "ImageViewMinLodCreateInfoEXT"
5301   Ветка StructureType::ePhysicalDeviceMultiDrawFeaturesEXT
5301     Возвращает "PhysicalDeviceMultiDrawFeaturesEXT"
5302   Ветка StructureType::ePhysicalDeviceMultiDrawPropertiesEXT
5302     Возвращает "PhysicalDeviceMultiDrawPropertiesEXT"
5303   Ветка StructureType::ePhysicalDeviceImage2DViewOf3DFeaturesEXT
5303     Возвращает "PhysicalDeviceImage2DViewOf3DFeaturesEXT"
5304   Ветка StructureType::ePhysicalDeviceShaderTileImageFeaturesEXT
5304     Возвращает "PhysicalDeviceShaderTileImageFeaturesEXT"
5305   Ветка StructureType::ePhysicalDeviceShaderTileImagePropertiesEXT
5305     Возвращает "PhysicalDeviceShaderTileImagePropertiesEXT"
5306   Ветка StructureType::eMicromapBuildInfoEXT
5306     Возвращает "MicromapBuildInfoEXT"
5307   Ветка StructureType::eMicromapVersionInfoEXT
5307     Возвращает "MicromapVersionInfoEXT"
5308   Ветка StructureType::eCopyMicromapInfoEXT
5308     Возвращает "CopyMicromapInfoEXT"
5309   Ветка StructureType::eCopyMicromapToMemoryInfoEXT
5309     Возвращает "CopyMicromapToMemoryInfoEXT"
5310   Ветка StructureType::eCopyMemoryToMicromapInfoEXT
5310     Возвращает "CopyMemoryToMicromapInfoEXT"
5311   Ветка StructureType::ePhysicalDeviceOpacityMicromapFeaturesEXT
5311     Возвращает "PhysicalDeviceOpacityMicromapFeaturesEXT"
5312   Ветка StructureType::ePhysicalDeviceOpacityMicromapPropertiesEXT
5312     Возвращает "PhysicalDeviceOpacityMicromapPropertiesEXT"
5313   Ветка StructureType::eMicromapCreateInfoEXT
5313     Возвращает "MicromapCreateInfoEXT"
5314   Ветка StructureType::eMicromapBuildSizesInfoEXT
5314     Возвращает "MicromapBuildSizesInfoEXT"
5315   Ветка StructureType::eAccelerationStructureTrianglesOpacityMicromapEXT
5315     Возвращает "AccelerationStructureTrianglesOpacityMicromapEXT"
5316   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
5317     Ветка StructureType::ePhysicalDeviceDisplacementMicromapFeaturesNV
5317       Возвращает "PhysicalDeviceDisplacementMicromapFeaturesNV"
5318     Ветка StructureType::ePhysicalDeviceDisplacementMicromapPropertiesNV
5318       Возвращает "PhysicalDeviceDisplacementMicromapPropertiesNV"
5319     Ветка StructureType::eAccelerationStructureTrianglesDisplacementMicromapNV
5319       Возвращает "AccelerationStructureTrianglesDisplacementMicromapNV"
5321   Ветка StructureType::ePhysicalDeviceClusterCullingShaderFeaturesHUAWEI
5321     Возвращает "PhysicalDeviceClusterCullingShaderFeaturesHUAWEI"
5322   Ветка StructureType::ePhysicalDeviceClusterCullingShaderPropertiesHUAWEI
5322     Возвращает "PhysicalDeviceClusterCullingShaderPropertiesHUAWEI"
5323   Ветка StructureType::ePhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI
5323     Возвращает "PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI"
5324   Ветка StructureType::ePhysicalDeviceBorderColorSwizzleFeaturesEXT
5324     Возвращает "PhysicalDeviceBorderColorSwizzleFeaturesEXT"
5325   Ветка StructureType::eSamplerBorderColorComponentMappingCreateInfoEXT
5325     Возвращает "SamplerBorderColorComponentMappingCreateInfoEXT"
5326   Ветка StructureType::ePhysicalDevicePageableDeviceLocalMemoryFeaturesEXT
5326     Возвращает "PhysicalDevicePageableDeviceLocalMemoryFeaturesEXT"
5327   Ветка StructureType::ePhysicalDeviceShaderCorePropertiesARM
5327     Возвращает "PhysicalDeviceShaderCorePropertiesARM"
5328   Ветка StructureType::eDeviceQueueShaderCoreControlCreateInfoARM
5328     Возвращает "DeviceQueueShaderCoreControlCreateInfoARM"
5329   Ветка StructureType::ePhysicalDeviceSchedulingControlsFeaturesARM
5329     Возвращает "PhysicalDeviceSchedulingControlsFeaturesARM"
5330   Ветка StructureType::ePhysicalDeviceSchedulingControlsPropertiesARM
5330     Возвращает "PhysicalDeviceSchedulingControlsPropertiesARM"
5331   Ветка StructureType::ePhysicalDeviceImageSlicedViewOf3DFeaturesEXT
5331     Возвращает "PhysicalDeviceImageSlicedViewOf3DFeaturesEXT"
5332   Ветка StructureType::eImageViewSlicedCreateInfoEXT
5332     Возвращает "ImageViewSlicedCreateInfoEXT"
5333   Ветка StructureType::ePhysicalDeviceDescriptorSetHostMappingFeaturesVALVE
5333     Возвращает "PhysicalDeviceDescriptorSetHostMappingFeaturesVALVE"
5334   Ветка StructureType::eDescriptorSetBindingReferenceVALVE
5334     Возвращает "DescriptorSetBindingReferenceVALVE"
5335   Ветка StructureType::eDescriptorSetLayoutHostMappingInfoVALVE
5335     Возвращает "DescriptorSetLayoutHostMappingInfoVALVE"
5336   Ветка StructureType::ePhysicalDeviceNonSeamlessCubeMapFeaturesEXT
5336     Возвращает "PhysicalDeviceNonSeamlessCubeMapFeaturesEXT"
5337   Ветка StructureType::ePhysicalDeviceRenderPassStripedFeaturesARM
5337     Возвращает "PhysicalDeviceRenderPassStripedFeaturesARM"
5338   Ветка StructureType::ePhysicalDeviceRenderPassStripedPropertiesARM
5338     Возвращает "PhysicalDeviceRenderPassStripedPropertiesARM"
5339   Ветка StructureType::eRenderPassStripeBeginInfoARM
5339     Возвращает "RenderPassStripeBeginInfoARM"
5340   Ветка StructureType::eRenderPassStripeInfoARM
5340     Возвращает "RenderPassStripeInfoARM"
5341   Ветка StructureType::eRenderPassStripeSubmitInfoARM
5341     Возвращает "RenderPassStripeSubmitInfoARM"
5342   Ветка StructureType::ePhysicalDeviceCopyMemoryIndirectFeaturesNV
5342     Возвращает "PhysicalDeviceCopyMemoryIndirectFeaturesNV"
5343   Ветка StructureType::ePhysicalDeviceDeviceGeneratedCommandsComputeFeaturesNV
5343     Возвращает "PhysicalDeviceDeviceGeneratedCommandsComputeFeaturesNV"
5344   Ветка StructureType::eComputePipelineIndirectBufferInfoNV
5344     Возвращает "ComputePipelineIndirectBufferInfoNV"
5345   Ветка StructureType::ePipelineIndirectDeviceAddressInfoNV
5345     Возвращает "PipelineIndirectDeviceAddressInfoNV"
5346   Ветка StructureType::ePhysicalDeviceRayTracingLinearSweptSpheresFeaturesNV
5346     Возвращает "PhysicalDeviceRayTracingLinearSweptSpheresFeaturesNV"
5347   Ветка StructureType::eAccelerationStructureGeometryLinearSweptSpheresDataNV
5347     Возвращает "AccelerationStructureGeometryLinearSweptSpheresDataNV"
5348   Ветка StructureType::eAccelerationStructureGeometrySpheresDataNV
5348     Возвращает "AccelerationStructureGeometrySpheresDataNV"
5349   Ветка StructureType::ePhysicalDeviceLinearColorAttachmentFeaturesNV
5349     Возвращает "PhysicalDeviceLinearColorAttachmentFeaturesNV"
5350   Ветка StructureType::ePhysicalDeviceShaderMaximalReconvergenceFeaturesKHR
5350     Возвращает "PhysicalDeviceShaderMaximalReconvergenceFeaturesKHR"
5351   Ветка StructureType::ePhysicalDeviceImageCompressionControlSwapchainFeaturesEXT
5351     Возвращает "PhysicalDeviceImageCompressionControlSwapchainFeaturesEXT"
5352   Ветка StructureType::ePhysicalDeviceImageProcessingFeaturesQCOM
5352     Возвращает "PhysicalDeviceImageProcessingFeaturesQCOM"
5353   Ветка StructureType::ePhysicalDeviceImageProcessingPropertiesQCOM
5353     Возвращает "PhysicalDeviceImageProcessingPropertiesQCOM"
5354   Ветка StructureType::eImageViewSampleWeightCreateInfoQCOM
5354     Возвращает "ImageViewSampleWeightCreateInfoQCOM"
5355   Ветка StructureType::ePhysicalDeviceNestedCommandBufferFeaturesEXT
5355     Возвращает "PhysicalDeviceNestedCommandBufferFeaturesEXT"
5356   Ветка StructureType::ePhysicalDeviceNestedCommandBufferPropertiesEXT
5356     Возвращает "PhysicalDeviceNestedCommandBufferPropertiesEXT"
5357   Ветка препроцессора — #if defined( VK_USE_PLATFORM_OHOS )
5358     Ветка StructureType::eNativeBufferUsageOHOS
5358       Возвращает "NativeBufferUsageOHOS"
5359     Ветка StructureType::eNativeBufferPropertiesOHOS
5359       Возвращает "NativeBufferPropertiesOHOS"
5360     Ветка StructureType::eNativeBufferFormatPropertiesOHOS
5360       Возвращает "NativeBufferFormatPropertiesOHOS"
5361     Ветка StructureType::eImportNativeBufferInfoOHOS
5361       Возвращает "ImportNativeBufferInfoOHOS"
5362     Ветка StructureType::eMemoryGetNativeBufferInfoOHOS
5362       Возвращает "MemoryGetNativeBufferInfoOHOS"
5363     Ветка StructureType::eExternalFormatOHOS
5363       Возвращает "ExternalFormatOHOS"
5365   Ветка StructureType::eExternalMemoryAcquireUnmodifiedEXT
5365     Возвращает "ExternalMemoryAcquireUnmodifiedEXT"
5366   Ветка StructureType::ePhysicalDeviceExtendedDynamicState3FeaturesEXT
5366     Возвращает "PhysicalDeviceExtendedDynamicState3FeaturesEXT"
5367   Ветка StructureType::ePhysicalDeviceExtendedDynamicState3PropertiesEXT
5367     Возвращает "PhysicalDeviceExtendedDynamicState3PropertiesEXT"
5368   Ветка StructureType::ePhysicalDeviceSubpassMergeFeedbackFeaturesEXT
5368     Возвращает "PhysicalDeviceSubpassMergeFeedbackFeaturesEXT"
5369   Ветка StructureType::eRenderPassCreationControlEXT
5369     Возвращает "RenderPassCreationControlEXT"
5370   Ветка StructureType::eRenderPassCreationFeedbackCreateInfoEXT
5370     Возвращает "RenderPassCreationFeedbackCreateInfoEXT"
5371   Ветка StructureType::eRenderPassSubpassFeedbackCreateInfoEXT
5371     Возвращает "RenderPassSubpassFeedbackCreateInfoEXT"
5372   Ветка StructureType::eDirectDriverLoadingInfoLUNARG
5372     Возвращает "DirectDriverLoadingInfoLUNARG"
5373   Ветка StructureType::eDirectDriverLoadingListLUNARG
5373     Возвращает "DirectDriverLoadingListLUNARG"
5374   Ветка StructureType::eTensorCreateInfoARM
5374     Возвращает "TensorCreateInfoARM"
5375   Ветка StructureType::eTensorViewCreateInfoARM
5375     Возвращает "TensorViewCreateInfoARM"
5376   Ветка StructureType::eBindTensorMemoryInfoARM
5376     Возвращает "BindTensorMemoryInfoARM"
5377   Ветка StructureType::eWriteDescriptorSetTensorARM
5377     Возвращает "WriteDescriptorSetTensorARM"
5378   Ветка StructureType::ePhysicalDeviceTensorPropertiesARM
5378     Возвращает "PhysicalDeviceTensorPropertiesARM"
5379   Ветка StructureType::eTensorFormatPropertiesARM
5379     Возвращает "TensorFormatPropertiesARM"
5380   Ветка StructureType::eTensorDescriptionARM
5380     Возвращает "TensorDescriptionARM"
5381   Ветка StructureType::eTensorMemoryRequirementsInfoARM
5381     Возвращает "TensorMemoryRequirementsInfoARM"
5382   Ветка StructureType::eTensorMemoryBarrierARM
5382     Возвращает "TensorMemoryBarrierARM"
5383   Ветка StructureType::ePhysicalDeviceTensorFeaturesARM
5383     Возвращает "PhysicalDeviceTensorFeaturesARM"
5384   Ветка StructureType::eDeviceTensorMemoryRequirementsARM
5384     Возвращает "DeviceTensorMemoryRequirementsARM"
5385   Ветка StructureType::eCopyTensorInfoARM
5385     Возвращает "CopyTensorInfoARM"
5386   Ветка StructureType::eTensorCopyARM
5386     Возвращает "TensorCopyARM"
5387   Ветка StructureType::eTensorDependencyInfoARM
5387     Возвращает "TensorDependencyInfoARM"
5388   Ветка StructureType::eMemoryDedicatedAllocateInfoTensorARM
5388     Возвращает "MemoryDedicatedAllocateInfoTensorARM"
5389   Ветка StructureType::ePhysicalDeviceExternalTensorInfoARM
5389     Возвращает "PhysicalDeviceExternalTensorInfoARM"
5390   Ветка StructureType::eExternalTensorPropertiesARM
5390     Возвращает "ExternalTensorPropertiesARM"
5391   Ветка StructureType::eExternalMemoryTensorCreateInfoARM
5391     Возвращает "ExternalMemoryTensorCreateInfoARM"
5392   Ветка StructureType::ePhysicalDeviceDescriptorBufferTensorFeaturesARM
5392     Возвращает "PhysicalDeviceDescriptorBufferTensorFeaturesARM"
5393   Ветка StructureType::ePhysicalDeviceDescriptorBufferTensorPropertiesARM
5393     Возвращает "PhysicalDeviceDescriptorBufferTensorPropertiesARM"
5394   Ветка StructureType::eDescriptorGetTensorInfoARM
5394     Возвращает "DescriptorGetTensorInfoARM"
5395   Ветка StructureType::eTensorCaptureDescriptorDataInfoARM
5395     Возвращает "TensorCaptureDescriptorDataInfoARM"
5396   Ветка StructureType::eTensorViewCaptureDescriptorDataInfoARM
5396     Возвращает "TensorViewCaptureDescriptorDataInfoARM"
5397   Ветка StructureType::eFrameBoundaryTensorsARM
5397     Возвращает "FrameBoundaryTensorsARM"
5398   Ветка StructureType::ePhysicalDeviceShaderModuleIdentifierFeaturesEXT
5398     Возвращает "PhysicalDeviceShaderModuleIdentifierFeaturesEXT"
5399   Ветка StructureType::ePhysicalDeviceShaderModuleIdentifierPropertiesEXT
5399     Возвращает "PhysicalDeviceShaderModuleIdentifierPropertiesEXT"
5400   Ветка StructureType::ePipelineShaderStageModuleIdentifierCreateInfoEXT
5400     Возвращает "PipelineShaderStageModuleIdentifierCreateInfoEXT"
5401   Ветка StructureType::eShaderModuleIdentifierEXT
5401     Возвращает "ShaderModuleIdentifierEXT"
5402   Ветка StructureType::ePhysicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT
5402     Возвращает "PhysicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT"
5403   Ветка StructureType::ePhysicalDeviceOpticalFlowFeaturesNV
5403     Возвращает "PhysicalDeviceOpticalFlowFeaturesNV"
5404   Ветка StructureType::ePhysicalDeviceOpticalFlowPropertiesNV
5404     Возвращает "PhysicalDeviceOpticalFlowPropertiesNV"
5405   Ветка StructureType::eOpticalFlowImageFormatInfoNV
5405     Возвращает "OpticalFlowImageFormatInfoNV"
5406   Ветка StructureType::eOpticalFlowImageFormatPropertiesNV
5406     Возвращает "OpticalFlowImageFormatPropertiesNV"
5407   Ветка StructureType::eOpticalFlowSessionCreateInfoNV
5407     Возвращает "OpticalFlowSessionCreateInfoNV"
5408   Ветка StructureType::eOpticalFlowExecuteInfoNV
5408     Возвращает "OpticalFlowExecuteInfoNV"
5409   Ветка StructureType::eOpticalFlowSessionCreatePrivateDataInfoNV
5409     Возвращает "OpticalFlowSessionCreatePrivateDataInfoNV"
5410   Ветка StructureType::ePhysicalDeviceLegacyDitheringFeaturesEXT
5410     Возвращает "PhysicalDeviceLegacyDitheringFeaturesEXT"
5411   Ветка препроцессора — #if defined( VK_USE_PLATFORM_ANDROID_KHR )
5412     Ветка StructureType::ePhysicalDeviceExternalFormatResolveFeaturesANDROID
5412       Возвращает "PhysicalDeviceExternalFormatResolveFeaturesANDROID"
5413     Ветка StructureType::ePhysicalDeviceExternalFormatResolvePropertiesANDROID
5413       Возвращает "PhysicalDeviceExternalFormatResolvePropertiesANDROID"
5414     Ветка StructureType::eAndroidHardwareBufferFormatResolvePropertiesANDROID
5414       Возвращает "AndroidHardwareBufferFormatResolvePropertiesANDROID"
5416   Ветка StructureType::ePhysicalDeviceAntiLagFeaturesAMD
5416     Возвращает "PhysicalDeviceAntiLagFeaturesAMD"
5417   Ветка StructureType::eAntiLagDataAMD
5417     Возвращает "AntiLagDataAMD"
5418   Ветка StructureType::eAntiLagPresentationInfoAMD
5418     Возвращает "AntiLagPresentationInfoAMD"
5419   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
5420     Ветка StructureType::ePhysicalDeviceDenseGeometryFormatFeaturesAMDX
5420       Возвращает "PhysicalDeviceDenseGeometryFormatFeaturesAMDX"
5421     Ветка StructureType::eAccelerationStructureDenseGeometryFormatTrianglesDataAMDX
5421       Возвращает "AccelerationStructureDenseGeometryFormatTrianglesDataAMDX"
5423   Ветка StructureType::eSurfaceCapabilitiesPresentId2KHR
5423     Возвращает "SurfaceCapabilitiesPresentId2KHR"
5424   Ветка StructureType::ePresentId2KHR
5424     Возвращает "PresentId2KHR"
5425   Ветка StructureType::ePhysicalDevicePresentId2FeaturesKHR
5425     Возвращает "PhysicalDevicePresentId2FeaturesKHR"
5426   Ветка StructureType::eSurfaceCapabilitiesPresentWait2KHR
5426     Возвращает "SurfaceCapabilitiesPresentWait2KHR"
5427   Ветка StructureType::ePhysicalDevicePresentWait2FeaturesKHR
5427     Возвращает "PhysicalDevicePresentWait2FeaturesKHR"
5428   Ветка StructureType::ePresentWait2InfoKHR
5428     Возвращает "PresentWait2InfoKHR"
5429   Ветка StructureType::ePhysicalDeviceRayTracingPositionFetchFeaturesKHR
5429     Возвращает "PhysicalDeviceRayTracingPositionFetchFeaturesKHR"
5430   Ветка StructureType::ePhysicalDeviceShaderObjectFeaturesEXT
5430     Возвращает "PhysicalDeviceShaderObjectFeaturesEXT"
5431   Ветка StructureType::ePhysicalDeviceShaderObjectPropertiesEXT
5431     Возвращает "PhysicalDeviceShaderObjectPropertiesEXT"
5432   Ветка StructureType::eShaderCreateInfoEXT
5432     Возвращает "ShaderCreateInfoEXT"
5433   Ветка StructureType::ePhysicalDevicePipelineBinaryFeaturesKHR
5433     Возвращает "PhysicalDevicePipelineBinaryFeaturesKHR"
5434   Ветка StructureType::ePipelineBinaryCreateInfoKHR
5434     Возвращает "PipelineBinaryCreateInfoKHR"
5435   Ветка StructureType::ePipelineBinaryInfoKHR
5435     Возвращает "PipelineBinaryInfoKHR"
5436   Ветка StructureType::ePipelineBinaryKeyKHR
5436     Возвращает "PipelineBinaryKeyKHR"
5437   Ветка StructureType::ePhysicalDevicePipelineBinaryPropertiesKHR
5437     Возвращает "PhysicalDevicePipelineBinaryPropertiesKHR"
5438   Ветка StructureType::eReleaseCapturedPipelineDataInfoKHR
5438     Возвращает "ReleaseCapturedPipelineDataInfoKHR"
5439   Ветка StructureType::ePipelineBinaryDataInfoKHR
5439     Возвращает "PipelineBinaryDataInfoKHR"
5440   Ветка StructureType::ePipelineCreateInfoKHR
5440     Возвращает "PipelineCreateInfoKHR"
5441   Ветка StructureType::eDevicePipelineBinaryInternalCacheControlKHR
5441     Возвращает "DevicePipelineBinaryInternalCacheControlKHR"
5442   Ветка StructureType::ePipelineBinaryHandlesInfoKHR
5442     Возвращает "PipelineBinaryHandlesInfoKHR"
5443   Ветка StructureType::ePhysicalDeviceTilePropertiesFeaturesQCOM
5443     Возвращает "PhysicalDeviceTilePropertiesFeaturesQCOM"
5444   Ветка StructureType::eTilePropertiesQCOM
5444     Возвращает "TilePropertiesQCOM"
5445   Ветка StructureType::ePhysicalDeviceAmigoProfilingFeaturesSEC
5445     Возвращает "PhysicalDeviceAmigoProfilingFeaturesSEC"
5446   Ветка StructureType::eAmigoProfilingSubmitInfoSEC
5446     Возвращает "AmigoProfilingSubmitInfoSEC"
5447   Ветка StructureType::eSurfacePresentModeKHR
5447     Возвращает "SurfacePresentModeKHR"
5448   Ветка StructureType::eSurfacePresentScalingCapabilitiesKHR
5448     Возвращает "SurfacePresentScalingCapabilitiesKHR"
5449   Ветка StructureType::eSurfacePresentModeCompatibilityKHR
5449     Возвращает "SurfacePresentModeCompatibilityKHR"
5450   Ветка StructureType::ePhysicalDeviceSwapchainMaintenance1FeaturesKHR
5450     Возвращает "PhysicalDeviceSwapchainMaintenance1FeaturesKHR"
5451   Ветка StructureType::eSwapchainPresentFenceInfoKHR
5451     Возвращает "SwapchainPresentFenceInfoKHR"
5452   Ветка StructureType::eSwapchainPresentModesCreateInfoKHR
5452     Возвращает "SwapchainPresentModesCreateInfoKHR"
5453   Ветка StructureType::eSwapchainPresentModeInfoKHR
5453     Возвращает "SwapchainPresentModeInfoKHR"
5454   Ветка StructureType::eSwapchainPresentScalingCreateInfoKHR
5454     Возвращает "SwapchainPresentScalingCreateInfoKHR"
5455   Ветка StructureType::eReleaseSwapchainImagesInfoKHR
5455     Возвращает "ReleaseSwapchainImagesInfoKHR"
5456   Ветка StructureType::ePhysicalDeviceMultiviewPerViewViewportsFeaturesQCOM
5456     Возвращает "PhysicalDeviceMultiviewPerViewViewportsFeaturesQCOM"
5457   Ветка StructureType::ePhysicalDeviceRayTracingInvocationReorderFeaturesNV
5457     Возвращает "PhysicalDeviceRayTracingInvocationReorderFeaturesNV"
5458   Ветка StructureType::ePhysicalDeviceRayTracingInvocationReorderPropertiesNV
5458     Возвращает "PhysicalDeviceRayTracingInvocationReorderPropertiesNV"
5459   Ветка StructureType::ePhysicalDeviceCooperativeVectorFeaturesNV
5459     Возвращает "PhysicalDeviceCooperativeVectorFeaturesNV"
5460   Ветка StructureType::ePhysicalDeviceCooperativeVectorPropertiesNV
5460     Возвращает "PhysicalDeviceCooperativeVectorPropertiesNV"
5461   Ветка StructureType::eCooperativeVectorPropertiesNV
5461     Возвращает "CooperativeVectorPropertiesNV"
5462   Ветка StructureType::eConvertCooperativeVectorMatrixInfoNV
5462     Возвращает "ConvertCooperativeVectorMatrixInfoNV"
5463   Ветка StructureType::ePhysicalDeviceExtendedSparseAddressSpaceFeaturesNV
5463     Возвращает "PhysicalDeviceExtendedSparseAddressSpaceFeaturesNV"
5464   Ветка StructureType::ePhysicalDeviceExtendedSparseAddressSpacePropertiesNV
5464     Возвращает "PhysicalDeviceExtendedSparseAddressSpacePropertiesNV"
5465   Ветка StructureType::ePhysicalDeviceMutableDescriptorTypeFeaturesEXT
5465     Возвращает "PhysicalDeviceMutableDescriptorTypeFeaturesEXT"
5466   Ветка StructureType::eMutableDescriptorTypeCreateInfoEXT
5466     Возвращает "MutableDescriptorTypeCreateInfoEXT"
5467   Ветка StructureType::ePhysicalDeviceLegacyVertexAttributesFeaturesEXT
5467     Возвращает "PhysicalDeviceLegacyVertexAttributesFeaturesEXT"
5468   Ветка StructureType::ePhysicalDeviceLegacyVertexAttributesPropertiesEXT
5468     Возвращает "PhysicalDeviceLegacyVertexAttributesPropertiesEXT"
5469   Ветка StructureType::eLayerSettingsCreateInfoEXT
5469     Возвращает "LayerSettingsCreateInfoEXT"
5470   Ветка StructureType::ePhysicalDeviceShaderCoreBuiltinsFeaturesARM
5470     Возвращает "PhysicalDeviceShaderCoreBuiltinsFeaturesARM"
5471   Ветка StructureType::ePhysicalDeviceShaderCoreBuiltinsPropertiesARM
5471     Возвращает "PhysicalDeviceShaderCoreBuiltinsPropertiesARM"
5472   Ветка StructureType::ePhysicalDevicePipelineLibraryGroupHandlesFeaturesEXT
5472     Возвращает "PhysicalDevicePipelineLibraryGroupHandlesFeaturesEXT"
5473   Ветка StructureType::ePhysicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT
5473     Возвращает "PhysicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT"
5474   Ветка StructureType::ePhysicalDeviceInternallySynchronizedQueuesFeaturesKHR
5474     Возвращает "PhysicalDeviceInternallySynchronizedQueuesFeaturesKHR"
5475   Ветка StructureType::eLatencySleepModeInfoNV
5475     Возвращает "LatencySleepModeInfoNV"
5476   Ветка StructureType::eLatencySleepInfoNV
5476     Возвращает "LatencySleepInfoNV"
5477   Ветка StructureType::eSetLatencyMarkerInfoNV
5477     Возвращает "SetLatencyMarkerInfoNV"
5478   Ветка StructureType::eGetLatencyMarkerInfoNV
5478     Возвращает "GetLatencyMarkerInfoNV"
5479   Ветка StructureType::eLatencyTimingsFrameReportNV
5479     Возвращает "LatencyTimingsFrameReportNV"
5480   Ветка StructureType::eLatencySubmissionPresentIdNV
5480     Возвращает "LatencySubmissionPresentIdNV"
5481   Ветка StructureType::eOutOfBandQueueTypeInfoNV
5481     Возвращает "OutOfBandQueueTypeInfoNV"
5482   Ветка StructureType::eSwapchainLatencyCreateInfoNV
5482     Возвращает "SwapchainLatencyCreateInfoNV"
5483   Ветка StructureType::eLatencySurfaceCapabilitiesNV
5483     Возвращает "LatencySurfaceCapabilitiesNV"
5484   Ветка StructureType::ePhysicalDeviceCooperativeMatrixFeaturesKHR
5484     Возвращает "PhysicalDeviceCooperativeMatrixFeaturesKHR"
5485   Ветка StructureType::eCooperativeMatrixPropertiesKHR
5485     Возвращает "CooperativeMatrixPropertiesKHR"
5486   Ветка StructureType::ePhysicalDeviceCooperativeMatrixPropertiesKHR
5486     Возвращает "PhysicalDeviceCooperativeMatrixPropertiesKHR"
5487   Ветка StructureType::eDataGraphPipelineCreateInfoARM
5487     Возвращает "DataGraphPipelineCreateInfoARM"
5488   Ветка StructureType::eDataGraphPipelineSessionCreateInfoARM
5488     Возвращает "DataGraphPipelineSessionCreateInfoARM"
5489   Ветка StructureType::eDataGraphPipelineResourceInfoARM
5489     Возвращает "DataGraphPipelineResourceInfoARM"
5490   Ветка StructureType::eDataGraphPipelineConstantARM
5490     Возвращает "DataGraphPipelineConstantARM"
5491   Ветка StructureType::eDataGraphPipelineSessionMemoryRequirementsInfoARM
5491     Возвращает "DataGraphPipelineSessionMemoryRequirementsInfoARM"
5492   Ветка StructureType::eBindDataGraphPipelineSessionMemoryInfoARM
5492     Возвращает "BindDataGraphPipelineSessionMemoryInfoARM"
5493   Ветка StructureType::ePhysicalDeviceDataGraphFeaturesARM
5493     Возвращает "PhysicalDeviceDataGraphFeaturesARM"
5494   Ветка StructureType::eDataGraphPipelineShaderModuleCreateInfoARM
5494     Возвращает "DataGraphPipelineShaderModuleCreateInfoARM"
5495   Ветка StructureType::eDataGraphPipelinePropertyQueryResultARM
5495     Возвращает "DataGraphPipelinePropertyQueryResultARM"
5496   Ветка StructureType::eDataGraphPipelineInfoARM
5496     Возвращает "DataGraphPipelineInfoARM"
5497   Ветка StructureType::eDataGraphPipelineCompilerControlCreateInfoARM
5497     Возвращает "DataGraphPipelineCompilerControlCreateInfoARM"
5498   Ветка StructureType::eDataGraphPipelineSessionBindPointRequirementsInfoARM
5498     Возвращает "DataGraphPipelineSessionBindPointRequirementsInfoARM"
5499   Ветка StructureType::eDataGraphPipelineSessionBindPointRequirementARM
5499     Возвращает "DataGraphPipelineSessionBindPointRequirementARM"
5500   Ветка StructureType::eDataGraphPipelineIdentifierCreateInfoARM
5500     Возвращает "DataGraphPipelineIdentifierCreateInfoARM"
5501   Ветка StructureType::eDataGraphPipelineDispatchInfoARM
5501     Возвращает "DataGraphPipelineDispatchInfoARM"
5502   Ветка StructureType::eDataGraphProcessingEngineCreateInfoARM
5502     Возвращает "DataGraphProcessingEngineCreateInfoARM"
5503   Ветка StructureType::eQueueFamilyDataGraphProcessingEnginePropertiesARM
5503     Возвращает "QueueFamilyDataGraphProcessingEnginePropertiesARM"
5504   Ветка StructureType::eQueueFamilyDataGraphPropertiesARM
5504     Возвращает "QueueFamilyDataGraphPropertiesARM"
5505   Ветка StructureType::ePhysicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM
5505     Возвращает "PhysicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM"
5506   Ветка StructureType::eDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM
5506     Возвращает "DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM"
5507   Ветка StructureType::ePhysicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM
5507     Возвращает "PhysicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM"
5508   Ветка StructureType::eMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM
5508     Возвращает "MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM"
5509   Ветка StructureType::ePhysicalDeviceComputeShaderDerivativesFeaturesKHR
5509     Возвращает "PhysicalDeviceComputeShaderDerivativesFeaturesKHR"
5510   Ветка StructureType::ePhysicalDeviceComputeShaderDerivativesPropertiesKHR
5510     Возвращает "PhysicalDeviceComputeShaderDerivativesPropertiesKHR"
5511   Ветка StructureType::eVideoDecodeAv1CapabilitiesKHR
5511     Возвращает "VideoDecodeAv1CapabilitiesKHR"
5512   Ветка StructureType::eVideoDecodeAv1PictureInfoKHR
5512     Возвращает "VideoDecodeAv1PictureInfoKHR"
5513   Ветка StructureType::eVideoDecodeAv1ProfileInfoKHR
5513     Возвращает "VideoDecodeAv1ProfileInfoKHR"
5514   Ветка StructureType::eVideoDecodeAv1SessionParametersCreateInfoKHR
5514     Возвращает "VideoDecodeAv1SessionParametersCreateInfoKHR"
5515   Ветка StructureType::eVideoDecodeAv1DpbSlotInfoKHR
5515     Возвращает "VideoDecodeAv1DpbSlotInfoKHR"
5516   Ветка StructureType::eVideoEncodeAv1CapabilitiesKHR
5516     Возвращает "VideoEncodeAv1CapabilitiesKHR"
5517   Ветка StructureType::eVideoEncodeAv1SessionParametersCreateInfoKHR
5517     Возвращает "VideoEncodeAv1SessionParametersCreateInfoKHR"
5518   Ветка StructureType::eVideoEncodeAv1PictureInfoKHR
5518     Возвращает "VideoEncodeAv1PictureInfoKHR"
5519   Ветка StructureType::eVideoEncodeAv1DpbSlotInfoKHR
5519     Возвращает "VideoEncodeAv1DpbSlotInfoKHR"
5520   Ветка StructureType::ePhysicalDeviceVideoEncodeAv1FeaturesKHR
5520     Возвращает "PhysicalDeviceVideoEncodeAv1FeaturesKHR"
5521   Ветка StructureType::eVideoEncodeAv1ProfileInfoKHR
5521     Возвращает "VideoEncodeAv1ProfileInfoKHR"
5522   Ветка StructureType::eVideoEncodeAv1RateControlInfoKHR
5522     Возвращает "VideoEncodeAv1RateControlInfoKHR"
5523   Ветка StructureType::eVideoEncodeAv1RateControlLayerInfoKHR
5523     Возвращает "VideoEncodeAv1RateControlLayerInfoKHR"
5524   Ветка StructureType::eVideoEncodeAv1QualityLevelPropertiesKHR
5524     Возвращает "VideoEncodeAv1QualityLevelPropertiesKHR"
5525   Ветка StructureType::eVideoEncodeAv1SessionCreateInfoKHR
5525     Возвращает "VideoEncodeAv1SessionCreateInfoKHR"
5526   Ветка StructureType::eVideoEncodeAv1GopRemainingFrameInfoKHR
5526     Возвращает "VideoEncodeAv1GopRemainingFrameInfoKHR"
5527   Ветка StructureType::ePhysicalDeviceVideoDecodeVp9FeaturesKHR
5527     Возвращает "PhysicalDeviceVideoDecodeVp9FeaturesKHR"
5528   Ветка StructureType::eVideoDecodeVp9CapabilitiesKHR
5528     Возвращает "VideoDecodeVp9CapabilitiesKHR"
5529   Ветка StructureType::eVideoDecodeVp9PictureInfoKHR
5529     Возвращает "VideoDecodeVp9PictureInfoKHR"
5530   Ветка StructureType::eVideoDecodeVp9ProfileInfoKHR
5530     Возвращает "VideoDecodeVp9ProfileInfoKHR"
5531   Ветка StructureType::ePhysicalDeviceVideoMaintenance1FeaturesKHR
5531     Возвращает "PhysicalDeviceVideoMaintenance1FeaturesKHR"
5532   Ветка StructureType::eVideoInlineQueryInfoKHR
5532     Возвращает "VideoInlineQueryInfoKHR"
5533   Ветка StructureType::ePhysicalDevicePerStageDescriptorSetFeaturesNV
5533     Возвращает "PhysicalDevicePerStageDescriptorSetFeaturesNV"
5534   Ветка StructureType::ePhysicalDeviceImageProcessing2FeaturesQCOM
5534     Возвращает "PhysicalDeviceImageProcessing2FeaturesQCOM"
5535   Ветка StructureType::ePhysicalDeviceImageProcessing2PropertiesQCOM
5535     Возвращает "PhysicalDeviceImageProcessing2PropertiesQCOM"
5536   Ветка StructureType::eSamplerBlockMatchWindowCreateInfoQCOM
5536     Возвращает "SamplerBlockMatchWindowCreateInfoQCOM"
5537   Ветка StructureType::eSamplerCubicWeightsCreateInfoQCOM
5537     Возвращает "SamplerCubicWeightsCreateInfoQCOM"
5538   Ветка StructureType::ePhysicalDeviceCubicWeightsFeaturesQCOM
5538     Возвращает "PhysicalDeviceCubicWeightsFeaturesQCOM"
5539   Ветка StructureType::eBlitImageCubicWeightsInfoQCOM
5539     Возвращает "BlitImageCubicWeightsInfoQCOM"
5540   Ветка StructureType::ePhysicalDeviceYcbcrDegammaFeaturesQCOM
5540     Возвращает "PhysicalDeviceYcbcrDegammaFeaturesQCOM"
5541   Ветка StructureType::eSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM
5541     Возвращает "SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM"
5542   Ветка StructureType::ePhysicalDeviceCubicClampFeaturesQCOM
5542     Возвращает "PhysicalDeviceCubicClampFeaturesQCOM"
5543   Ветка StructureType::ePhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT
5543     Возвращает "PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT"
5544   Ветка StructureType::ePhysicalDeviceUnifiedImageLayoutsFeaturesKHR
5544     Возвращает "PhysicalDeviceUnifiedImageLayoutsFeaturesKHR"
5545   Ветка StructureType::eAttachmentFeedbackLoopInfoEXT
5545     Возвращает "AttachmentFeedbackLoopInfoEXT"
5546   Ветка препроцессора — #if defined( VK_USE_PLATFORM_SCREEN_QNX )
5547     Ветка StructureType::eScreenBufferPropertiesQNX
5547       Возвращает "ScreenBufferPropertiesQNX"
5548     Ветка StructureType::eScreenBufferFormatPropertiesQNX
5548       Возвращает "ScreenBufferFormatPropertiesQNX"
5549     Ветка StructureType::eImportScreenBufferInfoQNX
5549       Возвращает "ImportScreenBufferInfoQNX"
5550     Ветка StructureType::eExternalFormatQNX
5550       Возвращает "ExternalFormatQNX"
5551     Ветка StructureType::ePhysicalDeviceExternalMemoryScreenBufferFeaturesQNX
5551       Возвращает "PhysicalDeviceExternalMemoryScreenBufferFeaturesQNX"
5553   Ветка StructureType::ePhysicalDeviceLayeredDriverPropertiesMSFT
5553     Возвращает "PhysicalDeviceLayeredDriverPropertiesMSFT"
5554   Ветка StructureType::eCalibratedTimestampInfoKHR
5554     Возвращает "CalibratedTimestampInfoKHR"
5555   Ветка StructureType::eSetDescriptorBufferOffsetsInfoEXT
5555     Возвращает "SetDescriptorBufferOffsetsInfoEXT"
5556   Ветка StructureType::eBindDescriptorBufferEmbeddedSamplersInfoEXT
5556     Возвращает "BindDescriptorBufferEmbeddedSamplersInfoEXT"
5557   Ветка StructureType::ePhysicalDeviceDescriptorPoolOverallocationFeaturesNV
5557     Возвращает "PhysicalDeviceDescriptorPoolOverallocationFeaturesNV"
5558   Ветка StructureType::ePhysicalDeviceTileMemoryHeapFeaturesQCOM
5558     Возвращает "PhysicalDeviceTileMemoryHeapFeaturesQCOM"
5559   Ветка StructureType::ePhysicalDeviceTileMemoryHeapPropertiesQCOM
5559     Возвращает "PhysicalDeviceTileMemoryHeapPropertiesQCOM"
5560   Ветка StructureType::eTileMemoryRequirementsQCOM
5560     Возвращает "TileMemoryRequirementsQCOM"
5561   Ветка StructureType::eTileMemoryBindInfoQCOM
5561     Возвращает "TileMemoryBindInfoQCOM"
5562   Ветка StructureType::eTileMemorySizeInfoQCOM
5562     Возвращает "TileMemorySizeInfoQCOM"
5563   Ветка StructureType::ePhysicalDeviceCopyMemoryIndirectFeaturesKHR
5563     Возвращает "PhysicalDeviceCopyMemoryIndirectFeaturesKHR"
5564   Ветка StructureType::ePhysicalDeviceCopyMemoryIndirectPropertiesKHR
5564     Возвращает "PhysicalDeviceCopyMemoryIndirectPropertiesKHR"
5565   Ветка StructureType::eCopyMemoryIndirectInfoKHR
5565     Возвращает "CopyMemoryIndirectInfoKHR"
5566   Ветка StructureType::eCopyMemoryToImageIndirectInfoKHR
5566     Возвращает "CopyMemoryToImageIndirectInfoKHR"
5567   Ветка StructureType::ePhysicalDeviceMemoryDecompressionFeaturesEXT
5567     Возвращает "PhysicalDeviceMemoryDecompressionFeaturesEXT"
5568   Ветка StructureType::ePhysicalDeviceMemoryDecompressionPropertiesEXT
5568     Возвращает "PhysicalDeviceMemoryDecompressionPropertiesEXT"
5569   Ветка StructureType::eDecompressMemoryInfoEXT
5569     Возвращает "DecompressMemoryInfoEXT"
5570   Ветка StructureType::eDisplaySurfaceStereoCreateInfoNV
5570     Возвращает "DisplaySurfaceStereoCreateInfoNV"
5571   Ветка StructureType::eDisplayModeStereoPropertiesNV
5571     Возвращает "DisplayModeStereoPropertiesNV"
5572   Ветка StructureType::eVideoEncodeIntraRefreshCapabilitiesKHR
5572     Возвращает "VideoEncodeIntraRefreshCapabilitiesKHR"
5573   Ветка StructureType::eVideoEncodeSessionIntraRefreshCreateInfoKHR
5573     Возвращает "VideoEncodeSessionIntraRefreshCreateInfoKHR"
5574   Ветка StructureType::eVideoEncodeIntraRefreshInfoKHR
5574     Возвращает "VideoEncodeIntraRefreshInfoKHR"
5575   Ветка StructureType::eVideoReferenceIntraRefreshInfoKHR
5575     Возвращает "VideoReferenceIntraRefreshInfoKHR"
5576   Ветка StructureType::ePhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR
5576     Возвращает "PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR"
5577   Ветка StructureType::eVideoEncodeQuantizationMapCapabilitiesKHR
5577     Возвращает "VideoEncodeQuantizationMapCapabilitiesKHR"
5578   Ветка StructureType::eVideoFormatQuantizationMapPropertiesKHR
5578     Возвращает "VideoFormatQuantizationMapPropertiesKHR"
5579   Ветка StructureType::eVideoEncodeQuantizationMapInfoKHR
5579     Возвращает "VideoEncodeQuantizationMapInfoKHR"
5580   Ветка StructureType::eVideoEncodeQuantizationMapSessionParametersCreateInfoKHR
5580     Возвращает "VideoEncodeQuantizationMapSessionParametersCreateInfoKHR"
5581   Ветка StructureType::ePhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR
5581     Возвращает "PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR"
5582   Ветка StructureType::eVideoEncodeH264QuantizationMapCapabilitiesKHR
5582     Возвращает "VideoEncodeH264QuantizationMapCapabilitiesKHR"
5583   Ветка StructureType::eVideoEncodeH265QuantizationMapCapabilitiesKHR
5583     Возвращает "VideoEncodeH265QuantizationMapCapabilitiesKHR"
5584   Ветка StructureType::eVideoFormatH265QuantizationMapPropertiesKHR
5584     Возвращает "VideoFormatH265QuantizationMapPropertiesKHR"
5585   Ветка StructureType::eVideoEncodeAv1QuantizationMapCapabilitiesKHR
5585     Возвращает "VideoEncodeAv1QuantizationMapCapabilitiesKHR"
5586   Ветка StructureType::eVideoFormatAv1QuantizationMapPropertiesKHR
5586     Возвращает "VideoFormatAv1QuantizationMapPropertiesKHR"
5587   Ветка StructureType::ePhysicalDeviceRawAccessChainsFeaturesNV
5587     Возвращает "PhysicalDeviceRawAccessChainsFeaturesNV"
5588   Ветка StructureType::eExternalComputeQueueDeviceCreateInfoNV
5588     Возвращает "ExternalComputeQueueDeviceCreateInfoNV"
5589   Ветка StructureType::eExternalComputeQueueCreateInfoNV
5589     Возвращает "ExternalComputeQueueCreateInfoNV"
5590   Ветка StructureType::eExternalComputeQueueDataParamsNV
5590     Возвращает "ExternalComputeQueueDataParamsNV"
5591   Ветка StructureType::ePhysicalDeviceExternalComputeQueuePropertiesNV
5591     Возвращает "PhysicalDeviceExternalComputeQueuePropertiesNV"
5592   Ветка StructureType::ePhysicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR
5592     Возвращает "PhysicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR"
5593   Ветка StructureType::ePhysicalDeviceCommandBufferInheritanceFeaturesNV
5593     Возвращает "PhysicalDeviceCommandBufferInheritanceFeaturesNV"
5594   Ветка StructureType::ePhysicalDeviceMaintenance7FeaturesKHR
5594     Возвращает "PhysicalDeviceMaintenance7FeaturesKHR"
5595   Ветка StructureType::ePhysicalDeviceMaintenance7PropertiesKHR
5595     Возвращает "PhysicalDeviceMaintenance7PropertiesKHR"
5596   Ветка StructureType::ePhysicalDeviceLayeredApiPropertiesListKHR
5596     Возвращает "PhysicalDeviceLayeredApiPropertiesListKHR"
5597   Ветка StructureType::ePhysicalDeviceLayeredApiPropertiesKHR
5597     Возвращает "PhysicalDeviceLayeredApiPropertiesKHR"
5598   Ветка StructureType::ePhysicalDeviceLayeredApiVulkanPropertiesKHR
5598     Возвращает "PhysicalDeviceLayeredApiVulkanPropertiesKHR"
5599   Ветка StructureType::ePhysicalDeviceShaderAtomicFloat16VectorFeaturesNV
5599     Возвращает "PhysicalDeviceShaderAtomicFloat16VectorFeaturesNV"
5600   Ветка StructureType::ePhysicalDeviceShaderReplicatedCompositesFeaturesEXT
5600     Возвращает "PhysicalDeviceShaderReplicatedCompositesFeaturesEXT"
5601   Ветка StructureType::ePhysicalDeviceShaderFloat8FeaturesEXT
5601     Возвращает "PhysicalDeviceShaderFloat8FeaturesEXT"
5602   Ветка StructureType::ePhysicalDeviceRayTracingValidationFeaturesNV
5602     Возвращает "PhysicalDeviceRayTracingValidationFeaturesNV"
5603   Ветка StructureType::ePhysicalDeviceClusterAccelerationStructureFeaturesNV
5603     Возвращает "PhysicalDeviceClusterAccelerationStructureFeaturesNV"
5604   Ветка StructureType::ePhysicalDeviceClusterAccelerationStructurePropertiesNV
5604     Возвращает "PhysicalDeviceClusterAccelerationStructurePropertiesNV"
5605   Ветка StructureType::eClusterAccelerationStructureClustersBottomLevelInputNV
5605     Возвращает "ClusterAccelerationStructureClustersBottomLevelInputNV"
5606   Ветка StructureType::eClusterAccelerationStructureTriangleClusterInputNV
5606     Возвращает "ClusterAccelerationStructureTriangleClusterInputNV"
5607   Ветка StructureType::eClusterAccelerationStructureMoveObjectsInputNV
5607     Возвращает "ClusterAccelerationStructureMoveObjectsInputNV"
5608   Ветка StructureType::eClusterAccelerationStructureInputInfoNV
5608     Возвращает "ClusterAccelerationStructureInputInfoNV"
5609   Ветка StructureType::eClusterAccelerationStructureCommandsInfoNV
5609     Возвращает "ClusterAccelerationStructureCommandsInfoNV"
5610   Ветка StructureType::eRayTracingPipelineClusterAccelerationStructureCreateInfoNV
5610     Возвращает "RayTracingPipelineClusterAccelerationStructureCreateInfoNV"
5611   Ветка StructureType::ePhysicalDevicePartitionedAccelerationStructureFeaturesNV
5611     Возвращает "PhysicalDevicePartitionedAccelerationStructureFeaturesNV"
5612   Ветка StructureType::ePhysicalDevicePartitionedAccelerationStructurePropertiesNV
5612     Возвращает "PhysicalDevicePartitionedAccelerationStructurePropertiesNV"
5613   Ветка StructureType::eWriteDescriptorSetPartitionedAccelerationStructureNV
5613     Возвращает "WriteDescriptorSetPartitionedAccelerationStructureNV"
5614   Ветка StructureType::ePartitionedAccelerationStructureInstancesInputNV
5614     Возвращает "PartitionedAccelerationStructureInstancesInputNV"
5615   Ветка StructureType::eBuildPartitionedAccelerationStructureInfoNV
5615     Возвращает "BuildPartitionedAccelerationStructureInfoNV"
5616   Ветка StructureType::ePartitionedAccelerationStructureFlagsNV
5616     Возвращает "PartitionedAccelerationStructureFlagsNV"
5617   Ветка StructureType::ePhysicalDeviceDeviceGeneratedCommandsFeaturesEXT
5617     Возвращает "PhysicalDeviceDeviceGeneratedCommandsFeaturesEXT"
5618   Ветка StructureType::ePhysicalDeviceDeviceGeneratedCommandsPropertiesEXT
5618     Возвращает "PhysicalDeviceDeviceGeneratedCommandsPropertiesEXT"
5619   Ветка StructureType::eGeneratedCommandsMemoryRequirementsInfoEXT
5619     Возвращает "GeneratedCommandsMemoryRequirementsInfoEXT"
5620   Ветка StructureType::eIndirectExecutionSetCreateInfoEXT
5620     Возвращает "IndirectExecutionSetCreateInfoEXT"
5621   Ветка StructureType::eGeneratedCommandsInfoEXT
5621     Возвращает "GeneratedCommandsInfoEXT"
5622   Ветка StructureType::eIndirectCommandsLayoutCreateInfoEXT
5622     Возвращает "IndirectCommandsLayoutCreateInfoEXT"
5623   Ветка StructureType::eIndirectCommandsLayoutTokenEXT
5623     Возвращает "IndirectCommandsLayoutTokenEXT"
5624   Ветка StructureType::eWriteIndirectExecutionSetPipelineEXT
5624     Возвращает "WriteIndirectExecutionSetPipelineEXT"
5625   Ветка StructureType::eWriteIndirectExecutionSetShaderEXT
5625     Возвращает "WriteIndirectExecutionSetShaderEXT"
5626   Ветка StructureType::eIndirectExecutionSetPipelineInfoEXT
5626     Возвращает "IndirectExecutionSetPipelineInfoEXT"
5627   Ветка StructureType::eIndirectExecutionSetShaderInfoEXT
5627     Возвращает "IndirectExecutionSetShaderInfoEXT"
5628   Ветка StructureType::eIndirectExecutionSetShaderLayoutInfoEXT
5628     Возвращает "IndirectExecutionSetShaderLayoutInfoEXT"
5629   Ветка StructureType::eGeneratedCommandsPipelineInfoEXT
5629     Возвращает "GeneratedCommandsPipelineInfoEXT"
5630   Ветка StructureType::eGeneratedCommandsShaderInfoEXT
5630     Возвращает "GeneratedCommandsShaderInfoEXT"
5631   Ветка StructureType::ePhysicalDeviceMaintenance8FeaturesKHR
5631     Возвращает "PhysicalDeviceMaintenance8FeaturesKHR"
5632   Ветка StructureType::eMemoryBarrierAccessFlags3KHR
5632     Возвращает "MemoryBarrierAccessFlags3KHR"
5633   Ветка StructureType::ePhysicalDeviceImageAlignmentControlFeaturesMESA
5633     Возвращает "PhysicalDeviceImageAlignmentControlFeaturesMESA"
5634   Ветка StructureType::ePhysicalDeviceImageAlignmentControlPropertiesMESA
5634     Возвращает "PhysicalDeviceImageAlignmentControlPropertiesMESA"
5635   Ветка StructureType::eImageAlignmentControlCreateInfoMESA
5635     Возвращает "ImageAlignmentControlCreateInfoMESA"
5636   Ветка StructureType::ePhysicalDeviceShaderFmaFeaturesKHR
5636     Возвращает "PhysicalDeviceShaderFmaFeaturesKHR"
5637   Ветка StructureType::ePushConstantBankInfoNV
5637     Возвращает "PushConstantBankInfoNV"
5638   Ветка StructureType::ePhysicalDevicePushConstantBankFeaturesNV
5638     Возвращает "PhysicalDevicePushConstantBankFeaturesNV"
5639   Ветка StructureType::ePhysicalDevicePushConstantBankPropertiesNV
5639     Возвращает "PhysicalDevicePushConstantBankPropertiesNV"
5640   Ветка StructureType::ePhysicalDeviceRayTracingInvocationReorderFeaturesEXT
5640     Возвращает "PhysicalDeviceRayTracingInvocationReorderFeaturesEXT"
5641   Ветка StructureType::ePhysicalDeviceRayTracingInvocationReorderPropertiesEXT
5641     Возвращает "PhysicalDeviceRayTracingInvocationReorderPropertiesEXT"
5642   Ветка StructureType::ePhysicalDeviceDepthClampControlFeaturesEXT
5642     Возвращает "PhysicalDeviceDepthClampControlFeaturesEXT"
5643   Ветка StructureType::ePipelineViewportDepthClampControlCreateInfoEXT
5643     Возвращает "PipelineViewportDepthClampControlCreateInfoEXT"
5644   Ветка StructureType::ePhysicalDeviceMaintenance9FeaturesKHR
5644     Возвращает "PhysicalDeviceMaintenance9FeaturesKHR"
5645   Ветка StructureType::ePhysicalDeviceMaintenance9PropertiesKHR
5645     Возвращает "PhysicalDeviceMaintenance9PropertiesKHR"
5646   Ветка StructureType::eQueueFamilyOwnershipTransferPropertiesKHR
5646     Возвращает "QueueFamilyOwnershipTransferPropertiesKHR"
5647   Ветка StructureType::ePhysicalDeviceVideoMaintenance2FeaturesKHR
5647     Возвращает "PhysicalDeviceVideoMaintenance2FeaturesKHR"
5648   Ветка StructureType::eVideoDecodeH264InlineSessionParametersInfoKHR
5648     Возвращает "VideoDecodeH264InlineSessionParametersInfoKHR"
5649   Ветка StructureType::eVideoDecodeH265InlineSessionParametersInfoKHR
5649     Возвращает "VideoDecodeH265InlineSessionParametersInfoKHR"
5650   Ветка StructureType::eVideoDecodeAv1InlineSessionParametersInfoKHR
5650     Возвращает "VideoDecodeAv1InlineSessionParametersInfoKHR"
5651   Ветка препроцессора — #if defined( VK_USE_PLATFORM_OHOS )
5652     Ветка StructureType::eSurfaceCreateInfoOHOS
5652       Возвращает "SurfaceCreateInfoOHOS"
5654   Ветка StructureType::ePhysicalDeviceHdrVividFeaturesHUAWEI
5654     Возвращает "PhysicalDeviceHdrVividFeaturesHUAWEI"
5655   Ветка StructureType::eHdrVividDynamicMetadataHUAWEI
5655     Возвращает "HdrVividDynamicMetadataHUAWEI"
5656   Ветка StructureType::ePhysicalDeviceCooperativeMatrix2FeaturesNV
5656     Возвращает "PhysicalDeviceCooperativeMatrix2FeaturesNV"
5657   Ветка StructureType::eCooperativeMatrixFlexibleDimensionsPropertiesNV
5657     Возвращает "CooperativeMatrixFlexibleDimensionsPropertiesNV"
5658   Ветка StructureType::ePhysicalDeviceCooperativeMatrix2PropertiesNV
5658     Возвращает "PhysicalDeviceCooperativeMatrix2PropertiesNV"
5659   Ветка StructureType::ePhysicalDevicePipelineOpacityMicromapFeaturesARM
5659     Возвращает "PhysicalDevicePipelineOpacityMicromapFeaturesARM"
5660   Ветка препроцессора — #if defined( VK_USE_PLATFORM_METAL_EXT )
5661     Ветка StructureType::eImportMemoryMetalHandleInfoEXT
5661       Возвращает "ImportMemoryMetalHandleInfoEXT"
5662     Ветка StructureType::eMemoryMetalHandlePropertiesEXT
5662       Возвращает "MemoryMetalHandlePropertiesEXT"
5663     Ветка StructureType::eMemoryGetMetalHandleInfoEXT
5663       Возвращает "MemoryGetMetalHandleInfoEXT"
5665   Ветка StructureType::ePhysicalDeviceDepthClampZeroOneFeaturesKHR
5665     Возвращает "PhysicalDeviceDepthClampZeroOneFeaturesKHR"
5666   Ветка StructureType::ePhysicalDevicePerformanceCountersByRegionFeaturesARM
5666     Возвращает "PhysicalDevicePerformanceCountersByRegionFeaturesARM"
5667   Ветка StructureType::ePhysicalDevicePerformanceCountersByRegionPropertiesARM
5667     Возвращает "PhysicalDevicePerformanceCountersByRegionPropertiesARM"
5668   Ветка StructureType::ePerformanceCounterARM
5668     Возвращает "PerformanceCounterARM"
5669   Ветка StructureType::ePerformanceCounterDescriptionARM
5669     Возвращает "PerformanceCounterDescriptionARM"
5670   Ветка StructureType::eRenderPassPerformanceCountersByRegionBeginInfoARM
5670     Возвращает "RenderPassPerformanceCountersByRegionBeginInfoARM"
5671   Ветка StructureType::ePhysicalDeviceVertexAttributeRobustnessFeaturesEXT
5671     Возвращает "PhysicalDeviceVertexAttributeRobustnessFeaturesEXT"
5672   Ветка StructureType::ePhysicalDeviceFormatPackFeaturesARM
5672     Возвращает "PhysicalDeviceFormatPackFeaturesARM"
5673   Ветка StructureType::ePhysicalDeviceFragmentDensityMapLayeredFeaturesVALVE
5673     Возвращает "PhysicalDeviceFragmentDensityMapLayeredFeaturesVALVE"
5674   Ветка StructureType::ePhysicalDeviceFragmentDensityMapLayeredPropertiesVALVE
5674     Возвращает "PhysicalDeviceFragmentDensityMapLayeredPropertiesVALVE"
5675   Ветка StructureType::ePipelineFragmentDensityMapLayeredCreateInfoVALVE
5675     Возвращает "PipelineFragmentDensityMapLayeredCreateInfoVALVE"
5676   Ветка StructureType::ePhysicalDeviceRobustness2FeaturesKHR
5676     Возвращает "PhysicalDeviceRobustness2FeaturesKHR"
5677   Ветка StructureType::ePhysicalDeviceRobustness2PropertiesKHR
5677     Возвращает "PhysicalDeviceRobustness2PropertiesKHR"
5678   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
5679     Ветка StructureType::eSetPresentConfigNV
5679       Возвращает "SetPresentConfigNV"
5680     Ветка StructureType::ePhysicalDevicePresentMeteringFeaturesNV
5680       Возвращает "PhysicalDevicePresentMeteringFeaturesNV"
5682   Ветка StructureType::ePhysicalDeviceFragmentDensityMapOffsetFeaturesEXT
5682     Возвращает "PhysicalDeviceFragmentDensityMapOffsetFeaturesEXT"
5683   Ветка StructureType::ePhysicalDeviceFragmentDensityMapOffsetPropertiesEXT
5683     Возвращает "PhysicalDeviceFragmentDensityMapOffsetPropertiesEXT"
5684   Ветка StructureType::eRenderPassFragmentDensityMapOffsetEndInfoEXT
5684     Возвращает "RenderPassFragmentDensityMapOffsetEndInfoEXT"
5685   Ветка StructureType::ePhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT
5685     Возвращает "PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT"
5686   Ветка StructureType::ePhysicalDevicePresentModeFifoLatestReadyFeaturesKHR
5686     Возвращает "PhysicalDevicePresentModeFifoLatestReadyFeaturesKHR"
5687   Ветка StructureType::ePhysicalDeviceShader64BitIndexingFeaturesEXT
5687     Возвращает "PhysicalDeviceShader64BitIndexingFeaturesEXT"
5688   Ветка StructureType::ePhysicalDeviceCustomResolveFeaturesEXT
5688     Возвращает "PhysicalDeviceCustomResolveFeaturesEXT"
5689   Ветка StructureType::eBeginCustomResolveInfoEXT
5689     Возвращает "BeginCustomResolveInfoEXT"
5690   Ветка StructureType::eCustomResolveCreateInfoEXT
5690     Возвращает "CustomResolveCreateInfoEXT"
5691   Ветка StructureType::ePhysicalDeviceDataGraphModelFeaturesQCOM
5691     Возвращает "PhysicalDeviceDataGraphModelFeaturesQCOM"
5692   Ветка StructureType::eDataGraphPipelineBuiltinModelCreateInfoQCOM
5692     Возвращает "DataGraphPipelineBuiltinModelCreateInfoQCOM"
5693   Ветка StructureType::ePhysicalDeviceMaintenance10FeaturesKHR
5693     Возвращает "PhysicalDeviceMaintenance10FeaturesKHR"
5694   Ветка StructureType::ePhysicalDeviceMaintenance10PropertiesKHR
5694     Возвращает "PhysicalDeviceMaintenance10PropertiesKHR"
5695   Ветка StructureType::eRenderingAttachmentFlagsInfoKHR
5695     Возвращает "RenderingAttachmentFlagsInfoKHR"
5696   Ветка StructureType::eRenderingEndInfoKHR
5696     Возвращает "RenderingEndInfoKHR"
5697   Ветка StructureType::eResolveImageModeInfoKHR
5697     Возвращает "ResolveImageModeInfoKHR"
5698   Ветка StructureType::ePhysicalDeviceShaderLongVectorFeaturesEXT
5698     Возвращает "PhysicalDeviceShaderLongVectorFeaturesEXT"
5699   Ветка StructureType::ePhysicalDeviceShaderLongVectorPropertiesEXT
5699     Возвращает "PhysicalDeviceShaderLongVectorPropertiesEXT"
5700   Ветка StructureType::ePhysicalDevicePipelineCacheIncrementalModeFeaturesSEC
5700     Возвращает "PhysicalDevicePipelineCacheIncrementalModeFeaturesSEC"
5701   Ветка StructureType::ePhysicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT
5701     Возвращает "PhysicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT"
5702   Ветка StructureType::eComputeOccupancyPriorityParametersNV
5702     Возвращает "ComputeOccupancyPriorityParametersNV"
5703   Ветка StructureType::ePhysicalDeviceComputeOccupancyPriorityFeaturesNV
5703     Возвращает "PhysicalDeviceComputeOccupancyPriorityFeaturesNV"
5704   Ветка StructureType::ePhysicalDeviceShaderSubgroupPartitionedFeaturesEXT
5704     Возвращает "PhysicalDeviceShaderSubgroupPartitionedFeaturesEXT"
5705   Ветка default
5705     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981325"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 5709 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ObjectType value)
```

Границы Ctags · строки 5709–5777

```
5711 Выбор ветви — switch ( value )
5713   Ветка ObjectType::eUnknown
5713     Возвращает "Unknown"
5714   Ветка ObjectType::eInstance
5714     Возвращает "Instance"
5715   Ветка ObjectType::ePhysicalDevice
5715     Возвращает "PhysicalDevice"
5716   Ветка ObjectType::eDevice
5716     Возвращает "Device"
5717   Ветка ObjectType::eQueue
5717     Возвращает "Queue"
5718   Ветка ObjectType::eSemaphore
5718     Возвращает "Semaphore"
5719   Ветка ObjectType::eCommandBuffer
5719     Возвращает "CommandBuffer"
5720   Ветка ObjectType::eFence
5720     Возвращает "Fence"
5721   Ветка ObjectType::eDeviceMemory
5721     Возвращает "DeviceMemory"
5722   Ветка ObjectType::eBuffer
5722     Возвращает "Buffer"
5723   Ветка ObjectType::eImage
5723     Возвращает "Image"
5724   Ветка ObjectType::eEvent
5724     Возвращает "Event"
5725   Ветка ObjectType::eQueryPool
5725     Возвращает "QueryPool"
5726   Ветка ObjectType::eBufferView
5726     Возвращает "BufferView"
5727   Ветка ObjectType::eImageView
5727     Возвращает "ImageView"
5728   Ветка ObjectType::eShaderModule
5728     Возвращает "ShaderModule"
5729   Ветка ObjectType::ePipelineCache
5729     Возвращает "PipelineCache"
5730   Ветка ObjectType::ePipelineLayout
5730     Возвращает "PipelineLayout"
5731   Ветка ObjectType::eRenderPass
5731     Возвращает "RenderPass"
5732   Ветка ObjectType::ePipeline
5732     Возвращает "Pipeline"
5733   Ветка ObjectType::eDescriptorSetLayout
5733     Возвращает "DescriptorSetLayout"
5734   Ветка ObjectType::eSampler
5734     Возвращает "Sampler"
5735   Ветка ObjectType::eDescriptorPool
5735     Возвращает "DescriptorPool"
5736   Ветка ObjectType::eDescriptorSet
5736     Возвращает "DescriptorSet"
5737   Ветка ObjectType::eFramebuffer
5737     Возвращает "Framebuffer"
5738   Ветка ObjectType::eCommandPool
5738     Возвращает "CommandPool"
5739   Ветка ObjectType::eDescriptorUpdateTemplate
5739     Возвращает "DescriptorUpdateTemplate"
5740   Ветка ObjectType::eSamplerYcbcrConversion
5740     Возвращает "SamplerYcbcrConversion"
5741   Ветка ObjectType::ePrivateDataSlot
5741     Возвращает "PrivateDataSlot"
5742   Ветка ObjectType::eSurfaceKHR
5742     Возвращает "SurfaceKHR"
5743   Ветка ObjectType::eSwapchainKHR
5743     Возвращает "SwapchainKHR"
5744   Ветка ObjectType::eDisplayKHR
5744     Возвращает "DisplayKHR"
5745   Ветка ObjectType::eDisplayModeKHR
5745     Возвращает "DisplayModeKHR"
5746   Ветка ObjectType::eDebugReportCallbackEXT
5746     Возвращает "DebugReportCallbackEXT"
5747   Ветка ObjectType::eVideoSessionKHR
5747     Возвращает "VideoSessionKHR"
5748   Ветка ObjectType::eVideoSessionParametersKHR
5748     Возвращает "VideoSessionParametersKHR"
5749   Ветка ObjectType::eCuModuleNVX
5749     Возвращает "CuModuleNVX"
5750   Ветка ObjectType::eCuFunctionNVX
5750     Возвращает "CuFunctionNVX"
5751   Ветка ObjectType::eDebugUtilsMessengerEXT
5751     Возвращает "DebugUtilsMessengerEXT"
5752   Ветка ObjectType::eAccelerationStructureKHR
5752     Возвращает "AccelerationStructureKHR"
5753   Ветка ObjectType::eValidationCacheEXT
5753     Возвращает "ValidationCacheEXT"
5754   Ветка ObjectType::eAccelerationStructureNV
5754     Возвращает "AccelerationStructureNV"
5755   Ветка ObjectType::ePerformanceConfigurationINTEL
5755     Возвращает "PerformanceConfigurationINTEL"
5756   Ветка ObjectType::eDeferredOperationKHR
5756     Возвращает "DeferredOperationKHR"
5757   Ветка ObjectType::eIndirectCommandsLayoutNV
5757     Возвращает "IndirectCommandsLayoutNV"
5758   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
5759     Ветка ObjectType::eCudaModuleNV
5759       Возвращает "CudaModuleNV"
5760     Ветка ObjectType::eCudaFunctionNV
5760       Возвращает "CudaFunctionNV"
5762   Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
5763     Ветка ObjectType::eBufferCollectionFUCHSIA
5763       Возвращает "BufferCollectionFUCHSIA"
5765   Ветка ObjectType::eMicromapEXT
5765     Возвращает "MicromapEXT"
5766   Ветка ObjectType::eTensorARM
5766     Возвращает "TensorARM"
5767   Ветка ObjectType::eTensorViewARM
5767     Возвращает "TensorViewARM"
5768   Ветка ObjectType::eOpticalFlowSessionNV
5768     Возвращает "OpticalFlowSessionNV"
5769   Ветка ObjectType::eShaderEXT
5769     Возвращает "ShaderEXT"
5770   Ветка ObjectType::ePipelineBinaryKHR
5770     Возвращает "PipelineBinaryKHR"
5771   Ветка ObjectType::eDataGraphPipelineSessionARM
5771     Возвращает "DataGraphPipelineSessionARM"
5772   Ветка ObjectType::eExternalComputeQueueNV
5772     Возвращает "ExternalComputeQueueNV"
5773   Ветка ObjectType::eIndirectCommandsLayoutEXT
5773     Возвращает "IndirectCommandsLayoutEXT"
5774   Ветка ObjectType::eIndirectExecutionSetEXT
5774     Возвращает "IndirectExecutionSetEXT"
5775   Ветка default
5775     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981326"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 5779 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VendorId value)
```

Границы Ctags · строки 5779–5793

```
5781 Выбор ветви — switch ( value )
5783   Ветка VendorId::eKhronos
5783     Возвращает "Khronos"
5784   Ветка VendorId::eVIV
5784     Возвращает "VIV"
5785   Ветка VendorId::eVSI
5785     Возвращает "VSI"
5786   Ветка VendorId::eKazan
5786     Возвращает "Kazan"
5787   Ветка VendorId::eCodeplay
5787     Возвращает "Codeplay"
5788   Ветка VendorId::eMESA
5788     Возвращает "MESA"
5789   Ветка VendorId::ePocl
5789     Возвращает "Pocl"
5790   Ветка VendorId::eMobileye
5790     Возвращает "Mobileye"
5791   Ветка default
5791     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981327"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 5795 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(Format value)
```

Границы Ctags · строки 5795–6096

```
5797 Выбор ветви — switch ( value )
5799   Ветка Format::eUndefined
5799     Возвращает "Undefined"
5800   Ветка Format::eR4G4UnormPack8
5800     Возвращает "R4G4UnormPack8"
5801   Ветка Format::eR4G4B4A4UnormPack16
5801     Возвращает "R4G4B4A4UnormPack16"
5802   Ветка Format::eB4G4R4A4UnormPack16
5802     Возвращает "B4G4R4A4UnormPack16"
5803   Ветка Format::eR5G6B5UnormPack16
5803     Возвращает "R5G6B5UnormPack16"
5804   Ветка Format::eB5G6R5UnormPack16
5804     Возвращает "B5G6R5UnormPack16"
5805   Ветка Format::eR5G5B5A1UnormPack16
5805     Возвращает "R5G5B5A1UnormPack16"
5806   Ветка Format::eB5G5R5A1UnormPack16
5806     Возвращает "B5G5R5A1UnormPack16"
5807   Ветка Format::eA1R5G5B5UnormPack16
5807     Возвращает "A1R5G5B5UnormPack16"
5808   Ветка Format::eR8Unorm
5808     Возвращает "R8Unorm"
5809   Ветка Format::eR8Snorm
5809     Возвращает "R8Snorm"
5810   Ветка Format::eR8Uscaled
5810     Возвращает "R8Uscaled"
5811   Ветка Format::eR8Sscaled
5811     Возвращает "R8Sscaled"
5812   Ветка Format::eR8Uint
5812     Возвращает "R8Uint"
5813   Ветка Format::eR8Sint
5813     Возвращает "R8Sint"
5814   Ветка Format::eR8Srgb
5814     Возвращает "R8Srgb"
5815   Ветка Format::eR8G8Unorm
5815     Возвращает "R8G8Unorm"
5816   Ветка Format::eR8G8Snorm
5816     Возвращает "R8G8Snorm"
5817   Ветка Format::eR8G8Uscaled
5817     Возвращает "R8G8Uscaled"
5818   Ветка Format::eR8G8Sscaled
5818     Возвращает "R8G8Sscaled"
5819   Ветка Format::eR8G8Uint
5819     Возвращает "R8G8Uint"
5820   Ветка Format::eR8G8Sint
5820     Возвращает "R8G8Sint"
5821   Ветка Format::eR8G8Srgb
5821     Возвращает "R8G8Srgb"
5822   Ветка Format::eR8G8B8Unorm
5822     Возвращает "R8G8B8Unorm"
5823   Ветка Format::eR8G8B8Snorm
5823     Возвращает "R8G8B8Snorm"
5824   Ветка Format::eR8G8B8Uscaled
5824     Возвращает "R8G8B8Uscaled"
5825   Ветка Format::eR8G8B8Sscaled
5825     Возвращает "R8G8B8Sscaled"
5826   Ветка Format::eR8G8B8Uint
5826     Возвращает "R8G8B8Uint"
5827   Ветка Format::eR8G8B8Sint
5827     Возвращает "R8G8B8Sint"
5828   Ветка Format::eR8G8B8Srgb
5828     Возвращает "R8G8B8Srgb"
5829   Ветка Format::eB8G8R8Unorm
5829     Возвращает "B8G8R8Unorm"
5830   Ветка Format::eB8G8R8Snorm
5830     Возвращает "B8G8R8Snorm"
5831   Ветка Format::eB8G8R8Uscaled
5831     Возвращает "B8G8R8Uscaled"
5832   Ветка Format::eB8G8R8Sscaled
5832     Возвращает "B8G8R8Sscaled"
5833   Ветка Format::eB8G8R8Uint
5833     Возвращает "B8G8R8Uint"
5834   Ветка Format::eB8G8R8Sint
5834     Возвращает "B8G8R8Sint"
5835   Ветка Format::eB8G8R8Srgb
5835     Возвращает "B8G8R8Srgb"
5836   Ветка Format::eR8G8B8A8Unorm
5836     Возвращает "R8G8B8A8Unorm"
5837   Ветка Format::eR8G8B8A8Snorm
5837     Возвращает "R8G8B8A8Snorm"
5838   Ветка Format::eR8G8B8A8Uscaled
5838     Возвращает "R8G8B8A8Uscaled"
5839   Ветка Format::eR8G8B8A8Sscaled
5839     Возвращает "R8G8B8A8Sscaled"
5840   Ветка Format::eR8G8B8A8Uint
5840     Возвращает "R8G8B8A8Uint"
5841   Ветка Format::eR8G8B8A8Sint
5841     Возвращает "R8G8B8A8Sint"
5842   Ветка Format::eR8G8B8A8Srgb
5842     Возвращает "R8G8B8A8Srgb"
5843   Ветка Format::eB8G8R8A8Unorm
5843     Возвращает "B8G8R8A8Unorm"
5844   Ветка Format::eB8G8R8A8Snorm
5844     Возвращает "B8G8R8A8Snorm"
5845   Ветка Format::eB8G8R8A8Uscaled
5845     Возвращает "B8G8R8A8Uscaled"
5846   Ветка Format::eB8G8R8A8Sscaled
5846     Возвращает "B8G8R8A8Sscaled"
5847   Ветка Format::eB8G8R8A8Uint
5847     Возвращает "B8G8R8A8Uint"
5848   Ветка Format::eB8G8R8A8Sint
5848     Возвращает "B8G8R8A8Sint"
5849   Ветка Format::eB8G8R8A8Srgb
5849     Возвращает "B8G8R8A8Srgb"
5850   Ветка Format::eA8B8G8R8UnormPack32
5850     Возвращает "A8B8G8R8UnormPack32"
5851   Ветка Format::eA8B8G8R8SnormPack32
5851     Возвращает "A8B8G8R8SnormPack32"
5852   Ветка Format::eA8B8G8R8UscaledPack32
5852     Возвращает "A8B8G8R8UscaledPack32"
5853   Ветка Format::eA8B8G8R8SscaledPack32
5853     Возвращает "A8B8G8R8SscaledPack32"
5854   Ветка Format::eA8B8G8R8UintPack32
5854     Возвращает "A8B8G8R8UintPack32"
5855   Ветка Format::eA8B8G8R8SintPack32
5855     Возвращает "A8B8G8R8SintPack32"
5856   Ветка Format::eA8B8G8R8SrgbPack32
5856     Возвращает "A8B8G8R8SrgbPack32"
5857   Ветка Format::eA2R10G10B10UnormPack32
5857     Возвращает "A2R10G10B10UnormPack32"
5858   Ветка Format::eA2R10G10B10SnormPack32
5858     Возвращает "A2R10G10B10SnormPack32"
5859   Ветка Format::eA2R10G10B10UscaledPack32
5859     Возвращает "A2R10G10B10UscaledPack32"
5860   Ветка Format::eA2R10G10B10SscaledPack32
5860     Возвращает "A2R10G10B10SscaledPack32"
5861   Ветка Format::eA2R10G10B10UintPack32
5861     Возвращает "A2R10G10B10UintPack32"
5862   Ветка Format::eA2R10G10B10SintPack32
5862     Возвращает "A2R10G10B10SintPack32"
5863   Ветка Format::eA2B10G10R10UnormPack32
5863     Возвращает "A2B10G10R10UnormPack32"
5864   Ветка Format::eA2B10G10R10SnormPack32
5864     Возвращает "A2B10G10R10SnormPack32"
5865   Ветка Format::eA2B10G10R10UscaledPack32
5865     Возвращает "A2B10G10R10UscaledPack32"
5866   Ветка Format::eA2B10G10R10SscaledPack32
5866     Возвращает "A2B10G10R10SscaledPack32"
5867   Ветка Format::eA2B10G10R10UintPack32
5867     Возвращает "A2B10G10R10UintPack32"
5868   Ветка Format::eA2B10G10R10SintPack32
5868     Возвращает "A2B10G10R10SintPack32"
5869   Ветка Format::eR16Unorm
5869     Возвращает "R16Unorm"
5870   Ветка Format::eR16Snorm
5870     Возвращает "R16Snorm"
5871   Ветка Format::eR16Uscaled
5871     Возвращает "R16Uscaled"
5872   Ветка Format::eR16Sscaled
5872     Возвращает "R16Sscaled"
5873   Ветка Format::eR16Uint
5873     Возвращает "R16Uint"
5874   Ветка Format::eR16Sint
5874     Возвращает "R16Sint"
5875   Ветка Format::eR16Sfloat
5875     Возвращает "R16Sfloat"
5876   Ветка Format::eR16G16Unorm
5876     Возвращает "R16G16Unorm"
5877   Ветка Format::eR16G16Snorm
5877     Возвращает "R16G16Snorm"
5878   Ветка Format::eR16G16Uscaled
5878     Возвращает "R16G16Uscaled"
5879   Ветка Format::eR16G16Sscaled
5879     Возвращает "R16G16Sscaled"
5880   Ветка Format::eR16G16Uint
5880     Возвращает "R16G16Uint"
5881   Ветка Format::eR16G16Sint
5881     Возвращает "R16G16Sint"
5882   Ветка Format::eR16G16Sfloat
5882     Возвращает "R16G16Sfloat"
5883   Ветка Format::eR16G16B16Unorm
5883     Возвращает "R16G16B16Unorm"
5884   Ветка Format::eR16G16B16Snorm
5884     Возвращает "R16G16B16Snorm"
5885   Ветка Format::eR16G16B16Uscaled
5885     Возвращает "R16G16B16Uscaled"
5886   Ветка Format::eR16G16B16Sscaled
5886     Возвращает "R16G16B16Sscaled"
5887   Ветка Format::eR16G16B16Uint
5887     Возвращает "R16G16B16Uint"
5888   Ветка Format::eR16G16B16Sint
5888     Возвращает "R16G16B16Sint"
5889   Ветка Format::eR16G16B16Sfloat
5889     Возвращает "R16G16B16Sfloat"
5890   Ветка Format::eR16G16B16A16Unorm
5890     Возвращает "R16G16B16A16Unorm"
5891   Ветка Format::eR16G16B16A16Snorm
5891     Возвращает "R16G16B16A16Snorm"
5892   Ветка Format::eR16G16B16A16Uscaled
5892     Возвращает "R16G16B16A16Uscaled"
5893   Ветка Format::eR16G16B16A16Sscaled
5893     Возвращает "R16G16B16A16Sscaled"
5894   Ветка Format::eR16G16B16A16Uint
5894     Возвращает "R16G16B16A16Uint"
5895   Ветка Format::eR16G16B16A16Sint
5895     Возвращает "R16G16B16A16Sint"
5896   Ветка Format::eR16G16B16A16Sfloat
5896     Возвращает "R16G16B16A16Sfloat"
5897   Ветка Format::eR32Uint
5897     Возвращает "R32Uint"
5898   Ветка Format::eR32Sint
5898     Возвращает "R32Sint"
5899   Ветка Format::eR32Sfloat
5899     Возвращает "R32Sfloat"
5900   Ветка Format::eR32G32Uint
5900     Возвращает "R32G32Uint"
5901   Ветка Format::eR32G32Sint
5901     Возвращает "R32G32Sint"
5902   Ветка Format::eR32G32Sfloat
5902     Возвращает "R32G32Sfloat"
5903   Ветка Format::eR32G32B32Uint
5903     Возвращает "R32G32B32Uint"
5904   Ветка Format::eR32G32B32Sint
5904     Возвращает "R32G32B32Sint"
5905   Ветка Format::eR32G32B32Sfloat
5905     Возвращает "R32G32B32Sfloat"
5906   Ветка Format::eR32G32B32A32Uint
5906     Возвращает "R32G32B32A32Uint"
5907   Ветка Format::eR32G32B32A32Sint
5907     Возвращает "R32G32B32A32Sint"
5908   Ветка Format::eR32G32B32A32Sfloat
5908     Возвращает "R32G32B32A32Sfloat"
5909   Ветка Format::eR64Uint
5909     Возвращает "R64Uint"
5910   Ветка Format::eR64Sint
5910     Возвращает "R64Sint"
5911   Ветка Format::eR64Sfloat
5911     Возвращает "R64Sfloat"
5912   Ветка Format::eR64G64Uint
5912     Возвращает "R64G64Uint"
5913   Ветка Format::eR64G64Sint
5913     Возвращает "R64G64Sint"
5914   Ветка Format::eR64G64Sfloat
5914     Возвращает "R64G64Sfloat"
5915   Ветка Format::eR64G64B64Uint
5915     Возвращает "R64G64B64Uint"
5916   Ветка Format::eR64G64B64Sint
5916     Возвращает "R64G64B64Sint"
5917   Ветка Format::eR64G64B64Sfloat
5917     Возвращает "R64G64B64Sfloat"
5918   Ветка Format::eR64G64B64A64Uint
5918     Возвращает "R64G64B64A64Uint"
5919   Ветка Format::eR64G64B64A64Sint
5919     Возвращает "R64G64B64A64Sint"
5920   Ветка Format::eR64G64B64A64Sfloat
5920     Возвращает "R64G64B64A64Sfloat"
5921   Ветка Format::eB10G11R11UfloatPack32
5921     Возвращает "B10G11R11UfloatPack32"
5922   Ветка Format::eE5B9G9R9UfloatPack32
5922     Возвращает "E5B9G9R9UfloatPack32"
5923   Ветка Format::eD16Unorm
5923     Возвращает "D16Unorm"
5924   Ветка Format::eX8D24UnormPack32
5924     Возвращает "X8D24UnormPack32"
5925   Ветка Format::eD32Sfloat
5925     Возвращает "D32Sfloat"
5926   Ветка Format::eS8Uint
5926     Возвращает "S8Uint"
5927   Ветка Format::eD16UnormS8Uint
5927     Возвращает "D16UnormS8Uint"
5928   Ветка Format::eD24UnormS8Uint
5928     Возвращает "D24UnormS8Uint"
5929   Ветка Format::eD32SfloatS8Uint
5929     Возвращает "D32SfloatS8Uint"
5930   Ветка Format::eBc1RgbUnormBlock
5930     Возвращает "Bc1RgbUnormBlock"
5931   Ветка Format::eBc1RgbSrgbBlock
5931     Возвращает "Bc1RgbSrgbBlock"
5932   Ветка Format::eBc1RgbaUnormBlock
5932     Возвращает "Bc1RgbaUnormBlock"
5933   Ветка Format::eBc1RgbaSrgbBlock
5933     Возвращает "Bc1RgbaSrgbBlock"
5934   Ветка Format::eBc2UnormBlock
5934     Возвращает "Bc2UnormBlock"
5935   Ветка Format::eBc2SrgbBlock
5935     Возвращает "Bc2SrgbBlock"
5936   Ветка Format::eBc3UnormBlock
5936     Возвращает "Bc3UnormBlock"
5937   Ветка Format::eBc3SrgbBlock
5937     Возвращает "Bc3SrgbBlock"
5938   Ветка Format::eBc4UnormBlock
5938     Возвращает "Bc4UnormBlock"
5939   Ветка Format::eBc4SnormBlock
5939     Возвращает "Bc4SnormBlock"
5940   Ветка Format::eBc5UnormBlock
5940     Возвращает "Bc5UnormBlock"
5941   Ветка Format::eBc5SnormBlock
5941     Возвращает "Bc5SnormBlock"
5942   Ветка Format::eBc6HUfloatBlock
5942     Возвращает "Bc6HUfloatBlock"
5943   Ветка Format::eBc6HSfloatBlock
5943     Возвращает "Bc6HSfloatBlock"
5944   Ветка Format::eBc7UnormBlock
5944     Возвращает "Bc7UnormBlock"
5945   Ветка Format::eBc7SrgbBlock
5945     Возвращает "Bc7SrgbBlock"
5946   Ветка Format::eEtc2R8G8B8UnormBlock
5946     Возвращает "Etc2R8G8B8UnormBlock"
5947   Ветка Format::eEtc2R8G8B8SrgbBlock
5947     Возвращает "Etc2R8G8B8SrgbBlock"
5948   Ветка Format::eEtc2R8G8B8A1UnormBlock
5948     Возвращает "Etc2R8G8B8A1UnormBlock"
5949   Ветка Format::eEtc2R8G8B8A1SrgbBlock
5949     Возвращает "Etc2R8G8B8A1SrgbBlock"
5950   Ветка Format::eEtc2R8G8B8A8UnormBlock
5950     Возвращает "Etc2R8G8B8A8UnormBlock"
5951   Ветка Format::eEtc2R8G8B8A8SrgbBlock
5951     Возвращает "Etc2R8G8B8A8SrgbBlock"
5952   Ветка Format::eEacR11UnormBlock
5952     Возвращает "EacR11UnormBlock"
5953   Ветка Format::eEacR11SnormBlock
5953     Возвращает "EacR11SnormBlock"
5954   Ветка Format::eEacR11G11UnormBlock
5954     Возвращает "EacR11G11UnormBlock"
5955   Ветка Format::eEacR11G11SnormBlock
5955     Возвращает "EacR11G11SnormBlock"
5956   Ветка Format::eAstc4x4UnormBlock
5956     Возвращает "Astc4x4UnormBlock"
5957   Ветка Format::eAstc4x4SrgbBlock
5957     Возвращает "Astc4x4SrgbBlock"
5958   Ветка Format::eAstc5x4UnormBlock
5958     Возвращает "Astc5x4UnormBlock"
5959   Ветка Format::eAstc5x4SrgbBlock
5959     Возвращает "Astc5x4SrgbBlock"
5960   Ветка Format::eAstc5x5UnormBlock
5960     Возвращает "Astc5x5UnormBlock"
5961   Ветка Format::eAstc5x5SrgbBlock
5961     Возвращает "Astc5x5SrgbBlock"
5962   Ветка Format::eAstc6x5UnormBlock
5962     Возвращает "Astc6x5UnormBlock"
5963   Ветка Format::eAstc6x5SrgbBlock
5963     Возвращает "Astc6x5SrgbBlock"
5964   Ветка Format::eAstc6x6UnormBlock
5964     Возвращает "Astc6x6UnormBlock"
5965   Ветка Format::eAstc6x6SrgbBlock
5965     Возвращает "Astc6x6SrgbBlock"
5966   Ветка Format::eAstc8x5UnormBlock
5966     Возвращает "Astc8x5UnormBlock"
5967   Ветка Format::eAstc8x5SrgbBlock
5967     Возвращает "Astc8x5SrgbBlock"
5968   Ветка Format::eAstc8x6UnormBlock
5968     Возвращает "Astc8x6UnormBlock"
5969   Ветка Format::eAstc8x6SrgbBlock
5969     Возвращает "Astc8x6SrgbBlock"
5970   Ветка Format::eAstc8x8UnormBlock
5970     Возвращает "Astc8x8UnormBlock"
5971   Ветка Format::eAstc8x8SrgbBlock
5971     Возвращает "Astc8x8SrgbBlock"
5972   Ветка Format::eAstc10x5UnormBlock
5972     Возвращает "Astc10x5UnormBlock"
5973   Ветка Format::eAstc10x5SrgbBlock
5973     Возвращает "Astc10x5SrgbBlock"
5974   Ветка Format::eAstc10x6UnormBlock
5974     Возвращает "Astc10x6UnormBlock"
5975   Ветка Format::eAstc10x6SrgbBlock
5975     Возвращает "Astc10x6SrgbBlock"
5976   Ветка Format::eAstc10x8UnormBlock
5976     Возвращает "Astc10x8UnormBlock"
5977   Ветка Format::eAstc10x8SrgbBlock
5977     Возвращает "Astc10x8SrgbBlock"
5978   Ветка Format::eAstc10x10UnormBlock
5978     Возвращает "Astc10x10UnormBlock"
5979   Ветка Format::eAstc10x10SrgbBlock
5979     Возвращает "Astc10x10SrgbBlock"
5980   Ветка Format::eAstc12x10UnormBlock
5980     Возвращает "Astc12x10UnormBlock"
5981   Ветка Format::eAstc12x10SrgbBlock
5981     Возвращает "Astc12x10SrgbBlock"
5982   Ветка Format::eAstc12x12UnormBlock
5982     Возвращает "Astc12x12UnormBlock"
5983   Ветка Format::eAstc12x12SrgbBlock
5983     Возвращает "Astc12x12SrgbBlock"
5984   Ветка Format::eG8B8G8R8422Unorm
5984     Возвращает "G8B8G8R8422Unorm"
5985   Ветка Format::eB8G8R8G8422Unorm
5985     Возвращает "B8G8R8G8422Unorm"
5986   Ветка Format::eG8B8R83Plane420Unorm
5986     Возвращает "G8B8R83Plane420Unorm"
5987   Ветка Format::eG8B8R82Plane420Unorm
5987     Возвращает "G8B8R82Plane420Unorm"
5988   Ветка Format::eG8B8R83Plane422Unorm
5988     Возвращает "G8B8R83Plane422Unorm"
5989   Ветка Format::eG8B8R82Plane422Unorm
5989     Возвращает "G8B8R82Plane422Unorm"
5990   Ветка Format::eG8B8R83Plane444Unorm
5990     Возвращает "G8B8R83Plane444Unorm"
5991   Ветка Format::eR10X6UnormPack16
5991     Возвращает "R10X6UnormPack16"
5992   Ветка Format::eR10X6G10X6Unorm2Pack16
5992     Возвращает "R10X6G10X6Unorm2Pack16"
5993   Ветка Format::eR10X6G10X6B10X6A10X6Unorm4Pack16
5993     Возвращает "R10X6G10X6B10X6A10X6Unorm4Pack16"
5994   Ветка Format::eG10X6B10X6G10X6R10X6422Unorm4Pack16
5994     Возвращает "G10X6B10X6G10X6R10X6422Unorm4Pack16"
5995   Ветка Format::eB10X6G10X6R10X6G10X6422Unorm4Pack16
5995     Возвращает "B10X6G10X6R10X6G10X6422Unorm4Pack16"
5996   Ветка Format::eG10X6B10X6R10X63Plane420Unorm3Pack16
5996     Возвращает "G10X6B10X6R10X63Plane420Unorm3Pack16"
5997   Ветка Format::eG10X6B10X6R10X62Plane420Unorm3Pack16
5997     Возвращает "G10X6B10X6R10X62Plane420Unorm3Pack16"
5998   Ветка Format::eG10X6B10X6R10X63Plane422Unorm3Pack16
5998     Возвращает "G10X6B10X6R10X63Plane422Unorm3Pack16"
5999   Ветка Format::eG10X6B10X6R10X62Plane422Unorm3Pack16
5999     Возвращает "G10X6B10X6R10X62Plane422Unorm3Pack16"
6000   Ветка Format::eG10X6B10X6R10X63Plane444Unorm3Pack16
6000     Возвращает "G10X6B10X6R10X63Plane444Unorm3Pack16"
6001   Ветка Format::eR12X4UnormPack16
6001     Возвращает "R12X4UnormPack16"
6002   Ветка Format::eR12X4G12X4Unorm2Pack16
6002     Возвращает "R12X4G12X4Unorm2Pack16"
6003   Ветка Format::eR12X4G12X4B12X4A12X4Unorm4Pack16
6003     Возвращает "R12X4G12X4B12X4A12X4Unorm4Pack16"
6004   Ветка Format::eG12X4B12X4G12X4R12X4422Unorm4Pack16
6004     Возвращает "G12X4B12X4G12X4R12X4422Unorm4Pack16"
6005   Ветка Format::eB12X4G12X4R12X4G12X4422Unorm4Pack16
6005     Возвращает "B12X4G12X4R12X4G12X4422Unorm4Pack16"
6006   Ветка Format::eG12X4B12X4R12X43Plane420Unorm3Pack16
6006     Возвращает "G12X4B12X4R12X43Plane420Unorm3Pack16"
6007   Ветка Format::eG12X4B12X4R12X42Plane420Unorm3Pack16
6007     Возвращает "G12X4B12X4R12X42Plane420Unorm3Pack16"
6008   Ветка Format::eG12X4B12X4R12X43Plane422Unorm3Pack16
6008     Возвращает "G12X4B12X4R12X43Plane422Unorm3Pack16"
6009   Ветка Format::eG12X4B12X4R12X42Plane422Unorm3Pack16
6009     Возвращает "G12X4B12X4R12X42Plane422Unorm3Pack16"
6010   Ветка Format::eG12X4B12X4R12X43Plane444Unorm3Pack16
6010     Возвращает "G12X4B12X4R12X43Plane444Unorm3Pack16"
6011   Ветка Format::eG16B16G16R16422Unorm
6011     Возвращает "G16B16G16R16422Unorm"
6012   Ветка Format::eB16G16R16G16422Unorm
6012     Возвращает "B16G16R16G16422Unorm"
6013   Ветка Format::eG16B16R163Plane420Unorm
6013     Возвращает "G16B16R163Plane420Unorm"
6014   Ветка Format::eG16B16R162Plane420Unorm
6014     Возвращает "G16B16R162Plane420Unorm"
6015   Ветка Format::eG16B16R163Plane422Unorm
6015     Возвращает "G16B16R163Plane422Unorm"
6016   Ветка Format::eG16B16R162Plane422Unorm
6016     Возвращает "G16B16R162Plane422Unorm"
6017   Ветка Format::eG16B16R163Plane444Unorm
6017     Возвращает "G16B16R163Plane444Unorm"
6018   Ветка Format::eG8B8R82Plane444Unorm
6018     Возвращает "G8B8R82Plane444Unorm"
6019   Ветка Format::eG10X6B10X6R10X62Plane444Unorm3Pack16
6019     Возвращает "G10X6B10X6R10X62Plane444Unorm3Pack16"
6020   Ветка Format::eG12X4B12X4R12X42Plane444Unorm3Pack16
6020     Возвращает "G12X4B12X4R12X42Plane444Unorm3Pack16"
6021   Ветка Format::eG16B16R162Plane444Unorm
6021     Возвращает "G16B16R162Plane444Unorm"
6022   Ветка Format::eA4R4G4B4UnormPack16
6022     Возвращает "A4R4G4B4UnormPack16"
6023   Ветка Format::eA4B4G4R4UnormPack16
6023     Возвращает "A4B4G4R4UnormPack16"
6024   Ветка Format::eAstc4x4SfloatBlock
6024     Возвращает "Astc4x4SfloatBlock"
6025   Ветка Format::eAstc5x4SfloatBlock
6025     Возвращает "Astc5x4SfloatBlock"
6026   Ветка Format::eAstc5x5SfloatBlock
6026     Возвращает "Astc5x5SfloatBlock"
6027   Ветка Format::eAstc6x5SfloatBlock
6027     Возвращает "Astc6x5SfloatBlock"
6028   Ветка Format::eAstc6x6SfloatBlock
6028     Возвращает "Astc6x6SfloatBlock"
6029   Ветка Format::eAstc8x5SfloatBlock
6029     Возвращает "Astc8x5SfloatBlock"
6030   Ветка Format::eAstc8x6SfloatBlock
6030     Возвращает "Astc8x6SfloatBlock"
6031   Ветка Format::eAstc8x8SfloatBlock
6031     Возвращает "Astc8x8SfloatBlock"
6032   Ветка Format::eAstc10x5SfloatBlock
6032     Возвращает "Astc10x5SfloatBlock"
6033   Ветка Format::eAstc10x6SfloatBlock
6033     Возвращает "Astc10x6SfloatBlock"
6034   Ветка Format::eAstc10x8SfloatBlock
6034     Возвращает "Astc10x8SfloatBlock"
6035   Ветка Format::eAstc10x10SfloatBlock
6035     Возвращает "Astc10x10SfloatBlock"
6036   Ветка Format::eAstc12x10SfloatBlock
6036     Возвращает "Astc12x10SfloatBlock"
6037   Ветка Format::eAstc12x12SfloatBlock
6037     Возвращает "Astc12x12SfloatBlock"
6038   Ветка Format::eA1B5G5R5UnormPack16
6038     Возвращает "A1B5G5R5UnormPack16"
6039   Ветка Format::eA8Unorm
6039     Возвращает "A8Unorm"
6040   Ветка Format::ePvrtc12BppUnormBlockIMG
6040     Возвращает "Pvrtc12BppUnormBlockIMG"
6041   Ветка Format::ePvrtc14BppUnormBlockIMG
6041     Возвращает "Pvrtc14BppUnormBlockIMG"
6042   Ветка Format::ePvrtc22BppUnormBlockIMG
6042     Возвращает "Pvrtc22BppUnormBlockIMG"
6043   Ветка Format::ePvrtc24BppUnormBlockIMG
6043     Возвращает "Pvrtc24BppUnormBlockIMG"
6044   Ветка Format::ePvrtc12BppSrgbBlockIMG
6044     Возвращает "Pvrtc12BppSrgbBlockIMG"
6045   Ветка Format::ePvrtc14BppSrgbBlockIMG
6045     Возвращает "Pvrtc14BppSrgbBlockIMG"
6046   Ветка Format::ePvrtc22BppSrgbBlockIMG
6046     Возвращает "Pvrtc22BppSrgbBlockIMG"
6047   Ветка Format::ePvrtc24BppSrgbBlockIMG
6047     Возвращает "Pvrtc24BppSrgbBlockIMG"
6048   Ветка Format::eAstc3x3x3UnormBlockEXT
6048     Возвращает "Astc3x3x3UnormBlockEXT"
6049   Ветка Format::eAstc3x3x3SrgbBlockEXT
6049     Возвращает "Astc3x3x3SrgbBlockEXT"
6050   Ветка Format::eAstc3x3x3SfloatBlockEXT
6050     Возвращает "Astc3x3x3SfloatBlockEXT"
6051   Ветка Format::eAstc4x3x3UnormBlockEXT
6051     Возвращает "Astc4x3x3UnormBlockEXT"
6052   Ветка Format::eAstc4x3x3SrgbBlockEXT
6052     Возвращает "Astc4x3x3SrgbBlockEXT"
6053   Ветка Format::eAstc4x3x3SfloatBlockEXT
6053     Возвращает "Astc4x3x3SfloatBlockEXT"
6054   Ветка Format::eAstc4x4x3UnormBlockEXT
6054     Возвращает "Astc4x4x3UnormBlockEXT"
6055   Ветка Format::eAstc4x4x3SrgbBlockEXT
6055     Возвращает "Astc4x4x3SrgbBlockEXT"
6056   Ветка Format::eAstc4x4x3SfloatBlockEXT
6056     Возвращает "Astc4x4x3SfloatBlockEXT"
6057   Ветка Format::eAstc4x4x4UnormBlockEXT
6057     Возвращает "Astc4x4x4UnormBlockEXT"
6058   Ветка Format::eAstc4x4x4SrgbBlockEXT
6058     Возвращает "Astc4x4x4SrgbBlockEXT"
6059   Ветка Format::eAstc4x4x4SfloatBlockEXT
6059     Возвращает "Astc4x4x4SfloatBlockEXT"
6060   Ветка Format::eAstc5x4x4UnormBlockEXT
6060     Возвращает "Astc5x4x4UnormBlockEXT"
6061   Ветка Format::eAstc5x4x4SrgbBlockEXT
6061     Возвращает "Astc5x4x4SrgbBlockEXT"
6062   Ветка Format::eAstc5x4x4SfloatBlockEXT
6062     Возвращает "Astc5x4x4SfloatBlockEXT"
6063   Ветка Format::eAstc5x5x4UnormBlockEXT
6063     Возвращает "Astc5x5x4UnormBlockEXT"
6064   Ветка Format::eAstc5x5x4SrgbBlockEXT
6064     Возвращает "Astc5x5x4SrgbBlockEXT"
6065   Ветка Format::eAstc5x5x4SfloatBlockEXT
6065     Возвращает "Astc5x5x4SfloatBlockEXT"
6066   Ветка Format::eAstc5x5x5UnormBlockEXT
6066     Возвращает "Astc5x5x5UnormBlockEXT"
6067   Ветка Format::eAstc5x5x5SrgbBlockEXT
6067     Возвращает "Astc5x5x5SrgbBlockEXT"
6068   Ветка Format::eAstc5x5x5SfloatBlockEXT
6068     Возвращает "Astc5x5x5SfloatBlockEXT"
6069   Ветка Format::eAstc6x5x5UnormBlockEXT
6069     Возвращает "Astc6x5x5UnormBlockEXT"
6070   Ветка Format::eAstc6x5x5SrgbBlockEXT
6070     Возвращает "Astc6x5x5SrgbBlockEXT"
6071   Ветка Format::eAstc6x5x5SfloatBlockEXT
6071     Возвращает "Astc6x5x5SfloatBlockEXT"
6072   Ветка Format::eAstc6x6x5UnormBlockEXT
6072     Возвращает "Astc6x6x5UnormBlockEXT"
6073   Ветка Format::eAstc6x6x5SrgbBlockEXT
6073     Возвращает "Astc6x6x5SrgbBlockEXT"
6074   Ветка Format::eAstc6x6x5SfloatBlockEXT
6074     Возвращает "Astc6x6x5SfloatBlockEXT"
6075   Ветка Format::eAstc6x6x6UnormBlockEXT
6075     Возвращает "Astc6x6x6UnormBlockEXT"
6076   Ветка Format::eAstc6x6x6SrgbBlockEXT
6076     Возвращает "Astc6x6x6SrgbBlockEXT"
6077   Ветка Format::eAstc6x6x6SfloatBlockEXT
6077     Возвращает "Astc6x6x6SfloatBlockEXT"
6078   Ветка Format::eR8BoolARM
6078     Возвращает "R8BoolARM"
6079   Ветка Format::eR16G16Sfixed5NV
6079     Возвращает "R16G16Sfixed5NV"
6080   Ветка Format::eR10X6UintPack16ARM
6080     Возвращает "R10X6UintPack16ARM"
6081   Ветка Format::eR10X6G10X6Uint2Pack16ARM
6081     Возвращает "R10X6G10X6Uint2Pack16ARM"
6082   Ветка Format::eR10X6G10X6B10X6A10X6Uint4Pack16ARM
6082     Возвращает "R10X6G10X6B10X6A10X6Uint4Pack16ARM"
6083   Ветка Format::eR12X4UintPack16ARM
6083     Возвращает "R12X4UintPack16ARM"
6084   Ветка Format::eR12X4G12X4Uint2Pack16ARM
6084     Возвращает "R12X4G12X4Uint2Pack16ARM"
6085   Ветка Format::eR12X4G12X4B12X4A12X4Uint4Pack16ARM
6085     Возвращает "R12X4G12X4B12X4A12X4Uint4Pack16ARM"
6086   Ветка Format::eR14X2UintPack16ARM
6086     Возвращает "R14X2UintPack16ARM"
6087   Ветка Format::eR14X2G14X2Uint2Pack16ARM
6087     Возвращает "R14X2G14X2Uint2Pack16ARM"
6088   Ветка Format::eR14X2G14X2B14X2A14X2Uint4Pack16ARM
6088     Возвращает "R14X2G14X2B14X2A14X2Uint4Pack16ARM"
6089   Ветка Format::eR14X2UnormPack16ARM
6089     Возвращает "R14X2UnormPack16ARM"
6090   Ветка Format::eR14X2G14X2Unorm2Pack16ARM
6090     Возвращает "R14X2G14X2Unorm2Pack16ARM"
6091   Ветка Format::eR14X2G14X2B14X2A14X2Unorm4Pack16ARM
6091     Возвращает "R14X2G14X2B14X2A14X2Unorm4Pack16ARM"
6092   Ветка Format::eG14X2B14X2R14X22Plane420Unorm3Pack16ARM
6092     Возвращает "G14X2B14X2R14X22Plane420Unorm3Pack16ARM"
6093   Ветка Format::eG14X2B14X2R14X22Plane422Unorm3Pack16ARM
6093     Возвращает "G14X2B14X2R14X22Plane422Unorm3Pack16ARM"
6094   Ветка default
6094     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981328"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6098 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FormatFeatureFlagBits value)
```

Границы Ctags · строки 6098–6136

```
6100 Выбор ветви — switch ( value )
6102   Ветка FormatFeatureFlagBits::eSampledImage
6102     Возвращает "SampledImage"
6103   Ветка FormatFeatureFlagBits::eStorageImage
6103     Возвращает "StorageImage"
6104   Ветка FormatFeatureFlagBits::eStorageImageAtomic
6104     Возвращает "StorageImageAtomic"
6105   Ветка FormatFeatureFlagBits::eUniformTexelBuffer
6105     Возвращает "UniformTexelBuffer"
6106   Ветка FormatFeatureFlagBits::eStorageTexelBuffer
6106     Возвращает "StorageTexelBuffer"
6107   Ветка FormatFeatureFlagBits::eStorageTexelBufferAtomic
6107     Возвращает "StorageTexelBufferAtomic"
6108   Ветка FormatFeatureFlagBits::eVertexBuffer
6108     Возвращает "VertexBuffer"
6109   Ветка FormatFeatureFlagBits::eColorAttachment
6109     Возвращает "ColorAttachment"
6110   Ветка FormatFeatureFlagBits::eColorAttachmentBlend
6110     Возвращает "ColorAttachmentBlend"
6111   Ветка FormatFeatureFlagBits::eDepthStencilAttachment
6111     Возвращает "DepthStencilAttachment"
6112   Ветка FormatFeatureFlagBits::eBlitSrc
6112     Возвращает "BlitSrc"
6113   Ветка FormatFeatureFlagBits::eBlitDst
6113     Возвращает "BlitDst"
6114   Ветка FormatFeatureFlagBits::eSampledImageFilterLinear
6114     Возвращает "SampledImageFilterLinear"
6115   Ветка FormatFeatureFlagBits::eTransferSrc
6115     Возвращает "TransferSrc"
6116   Ветка FormatFeatureFlagBits::eTransferDst
6116     Возвращает "TransferDst"
6117   Ветка FormatFeatureFlagBits::eMidpointChromaSamples
6117     Возвращает "MidpointChromaSamples"
6118   Ветка FormatFeatureFlagBits::eSampledImageYcbcrConversionLinearFilter
6118     Возвращает "SampledImageYcbcrConversionLinearFilter"
6119   Ветка FormatFeatureFlagBits::eSampledImageYcbcrConversionSeparateReconstructionFilter
6119     Возвращает "SampledImageYcbcrConversionSeparateReconstructionFilter"
6120   Ветка FormatFeatureFlagBits::eSampledImageYcbcrConversionChromaReconstructionExplicit
6120     Возвращает "SampledImageYcbcrConversionChromaReconstructionExplicit"
6121   Ветка FormatFeatureFlagBits::eSampledImageYcbcrConversionChromaReconstructionExplicitForceable
6122     Возвращает "SampledImageYcbcrConversionChromaReconstructionExplicitForceable"
6123   Ветка FormatFeatureFlagBits::eDisjoint
6123     Возвращает "Disjoint"
6124   Ветка FormatFeatureFlagBits::eCositedChromaSamples
6124     Возвращает "CositedChromaSamples"
6125   Ветка FormatFeatureFlagBits::eSampledImageFilterMinmax
6125     Возвращает "SampledImageFilterMinmax"
6126   Ветка FormatFeatureFlagBits::eVideoDecodeOutputKHR
6126     Возвращает "VideoDecodeOutputKHR"
6127   Ветка FormatFeatureFlagBits::eVideoDecodeDpbKHR
6127     Возвращает "VideoDecodeDpbKHR"
6128   Ветка FormatFeatureFlagBits::eAccelerationStructureVertexBufferKHR
6128     Возвращает "AccelerationStructureVertexBufferKHR"
6129   Ветка FormatFeatureFlagBits::eSampledImageFilterCubicEXT
6129     Возвращает "SampledImageFilterCubicEXT"
6130   Ветка FormatFeatureFlagBits::eFragmentDensityMapEXT
6130     Возвращает "FragmentDensityMapEXT"
6131   Ветка FormatFeatureFlagBits::eFragmentShadingRateAttachmentKHR
6131     Возвращает "FragmentShadingRateAttachmentKHR"
6132   Ветка FormatFeatureFlagBits::eVideoEncodeInputKHR
6132     Возвращает "VideoEncodeInputKHR"
6133   Ветка FormatFeatureFlagBits::eVideoEncodeDpbKHR
6133     Возвращает "VideoEncodeDpbKHR"
6134   Ветка default
6134     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981329"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6138 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageCreateFlagBits value)
```

Границы Ctags · строки 6138–6164

```
6140 Выбор ветви — switch ( value )
6142   Ветка ImageCreateFlagBits::eSparseBinding
6142     Возвращает "SparseBinding"
6143   Ветка ImageCreateFlagBits::eSparseResidency
6143     Возвращает "SparseResidency"
6144   Ветка ImageCreateFlagBits::eSparseAliased
6144     Возвращает "SparseAliased"
6145   Ветка ImageCreateFlagBits::eMutableFormat
6145     Возвращает "MutableFormat"
6146   Ветка ImageCreateFlagBits::eCubeCompatible
6146     Возвращает "CubeCompatible"
6147   Ветка ImageCreateFlagBits::eAlias
6147     Возвращает "Alias"
6148   Ветка ImageCreateFlagBits::eSplitInstanceBindRegions
6148     Возвращает "SplitInstanceBindRegions"
6149   Ветка ImageCreateFlagBits::e2DArrayCompatible
6149     Возвращает "2DArrayCompatible"
6150   Ветка ImageCreateFlagBits::eBlockTexelViewCompatible
6150     Возвращает "BlockTexelViewCompatible"
6151   Ветка ImageCreateFlagBits::eExtendedUsage
6151     Возвращает "ExtendedUsage"
6152   Ветка ImageCreateFlagBits::eProtected
6152     Возвращает "Protected"
6153   Ветка ImageCreateFlagBits::eDisjoint
6153     Возвращает "Disjoint"
6154   Ветка ImageCreateFlagBits::eCornerSampledNV
6154     Возвращает "CornerSampledNV"
6155   Ветка ImageCreateFlagBits::eDescriptorHeapCaptureReplayEXT
6155     Возвращает "DescriptorHeapCaptureReplayEXT"
6156   Ветка ImageCreateFlagBits::eSampleLocationsCompatibleDepthEXT
6156     Возвращает "SampleLocationsCompatibleDepthEXT"
6157   Ветка ImageCreateFlagBits::eSubsampledEXT
6157     Возвращает "SubsampledEXT"
6158   Ветка ImageCreateFlagBits::eMultisampledRenderToSingleSampledEXT
6158     Возвращает "MultisampledRenderToSingleSampledEXT"
6159   Ветка ImageCreateFlagBits::e2DViewCompatibleEXT
6159     Возвращает "2DViewCompatibleEXT"
6160   Ветка ImageCreateFlagBits::eVideoProfileIndependentKHR
6160     Возвращает "VideoProfileIndependentKHR"
6161   Ветка ImageCreateFlagBits::eFragmentDensityMapOffsetEXT
6161     Возвращает "FragmentDensityMapOffsetEXT"
6162   Ветка default
6162     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981330"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6166 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageTiling value)
```

Границы Ctags · строки 6166–6175

```
6168 Выбор ветви — switch ( value )
6170   Ветка ImageTiling::eOptimal
6170     Возвращает "Optimal"
6171   Ветка ImageTiling::eLinear
6171     Возвращает "Linear"
6172   Ветка ImageTiling::eDrmFormatModifierEXT
6172     Возвращает "DrmFormatModifierEXT"
6173   Ветка default
6173     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981331"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6177 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageType value)
```

Границы Ctags · строки 6177–6186

```
6179 Выбор ветви — switch ( value )
6181   Ветка ImageType::e1D
6181     Возвращает "1D"
6182   Ветка ImageType::e2D
6182     Возвращает "2D"
6183   Ветка ImageType::e3D
6183     Возвращает "3D"
6184   Ветка default
6184     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981332"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6188 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageUsageFlagBits value)
```

Границы Ctags · строки 6188–6219

```
6190 Выбор ветви — switch ( value )
6192   Ветка ImageUsageFlagBits::eTransferSrc
6192     Возвращает "TransferSrc"
6193   Ветка ImageUsageFlagBits::eTransferDst
6193     Возвращает "TransferDst"
6194   Ветка ImageUsageFlagBits::eSampled
6194     Возвращает "Sampled"
6195   Ветка ImageUsageFlagBits::eStorage
6195     Возвращает "Storage"
6196   Ветка ImageUsageFlagBits::eColorAttachment
6196     Возвращает "ColorAttachment"
6197   Ветка ImageUsageFlagBits::eDepthStencilAttachment
6197     Возвращает "DepthStencilAttachment"
6198   Ветка ImageUsageFlagBits::eTransientAttachment
6198     Возвращает "TransientAttachment"
6199   Ветка ImageUsageFlagBits::eInputAttachment
6199     Возвращает "InputAttachment"
6200   Ветка ImageUsageFlagBits::eHostTransfer
6200     Возвращает "HostTransfer"
6201   Ветка ImageUsageFlagBits::eVideoDecodeDstKHR
6201     Возвращает "VideoDecodeDstKHR"
6202   Ветка ImageUsageFlagBits::eVideoDecodeSrcKHR
6202     Возвращает "VideoDecodeSrcKHR"
6203   Ветка ImageUsageFlagBits::eVideoDecodeDpbKHR
6203     Возвращает "VideoDecodeDpbKHR"
6204   Ветка ImageUsageFlagBits::eFragmentDensityMapEXT
6204     Возвращает "FragmentDensityMapEXT"
6205   Ветка ImageUsageFlagBits::eFragmentShadingRateAttachmentKHR
6205     Возвращает "FragmentShadingRateAttachmentKHR"
6206   Ветка ImageUsageFlagBits::eVideoEncodeDstKHR
6206     Возвращает "VideoEncodeDstKHR"
6207   Ветка ImageUsageFlagBits::eVideoEncodeSrcKHR
6207     Возвращает "VideoEncodeSrcKHR"
6208   Ветка ImageUsageFlagBits::eVideoEncodeDpbKHR
6208     Возвращает "VideoEncodeDpbKHR"
6209   Ветка ImageUsageFlagBits::eAttachmentFeedbackLoopEXT
6209     Возвращает "AttachmentFeedbackLoopEXT"
6210   Ветка ImageUsageFlagBits::eInvocationMaskHUAWEI
6210     Возвращает "InvocationMaskHUAWEI"
6211   Ветка ImageUsageFlagBits::eSampleWeightQCOM
6211     Возвращает "SampleWeightQCOM"
6212   Ветка ImageUsageFlagBits::eSampleBlockMatchQCOM
6212     Возвращает "SampleBlockMatchQCOM"
6213   Ветка ImageUsageFlagBits::eTensorAliasingARM
6213     Возвращает "TensorAliasingARM"
6214   Ветка ImageUsageFlagBits::eTileMemoryQCOM
6214     Возвращает "TileMemoryQCOM"
6215   Ветка ImageUsageFlagBits::eVideoEncodeQuantizationDeltaMapKHR
6215     Возвращает "VideoEncodeQuantizationDeltaMapKHR"
6216   Ветка ImageUsageFlagBits::eVideoEncodeEmphasisMapKHR
6216     Возвращает "VideoEncodeEmphasisMapKHR"
6217   Ветка default
6217     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981333"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6221 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(InstanceCreateFlagBits value)
```

Границы Ctags · строки 6221–6228

```
6223 Выбор ветви — switch ( value )
6225   Ветка InstanceCreateFlagBits::eEnumeratePortabilityKHR
6225     Возвращает "EnumeratePortabilityKHR"
6226   Ветка default
6226     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981334"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6230 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(InternalAllocationType value)
```

Границы Ctags · строки 6230–6237

```
6232 Выбор ветви — switch ( value )
6234   Ветка InternalAllocationType::eExecutable
6234     Возвращает "Executable"
6235   Ветка default
6235     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981335"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6239 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MemoryHeapFlagBits value)
```

Границы Ctags · строки 6239–6248

```
6241 Выбор ветви — switch ( value )
6243   Ветка MemoryHeapFlagBits::eDeviceLocal
6243     Возвращает "DeviceLocal"
6244   Ветка MemoryHeapFlagBits::eMultiInstance
6244     Возвращает "MultiInstance"
6245   Ветка MemoryHeapFlagBits::eTileMemoryQCOM
6245     Возвращает "TileMemoryQCOM"
6246   Ветка default
6246     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981336"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6250 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MemoryPropertyFlagBits value)
```

Границы Ctags · строки 6250–6265

```
6252 Выбор ветви — switch ( value )
6254   Ветка MemoryPropertyFlagBits::eDeviceLocal
6254     Возвращает "DeviceLocal"
6255   Ветка MemoryPropertyFlagBits::eHostVisible
6255     Возвращает "HostVisible"
6256   Ветка MemoryPropertyFlagBits::eHostCoherent
6256     Возвращает "HostCoherent"
6257   Ветка MemoryPropertyFlagBits::eHostCached
6257     Возвращает "HostCached"
6258   Ветка MemoryPropertyFlagBits::eLazilyAllocated
6258     Возвращает "LazilyAllocated"
6259   Ветка MemoryPropertyFlagBits::eProtected
6259     Возвращает "Protected"
6260   Ветка MemoryPropertyFlagBits::eDeviceCoherentAMD
6260     Возвращает "DeviceCoherentAMD"
6261   Ветка MemoryPropertyFlagBits::eDeviceUncachedAMD
6261     Возвращает "DeviceUncachedAMD"
6262   Ветка MemoryPropertyFlagBits::eRdmaCapableNV
6262     Возвращает "RdmaCapableNV"
6263   Ветка default
6263     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981337"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6267 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PhysicalDeviceType value)
```

Границы Ctags · строки 6267–6278

```
6269 Выбор ветви — switch ( value )
6271   Ветка PhysicalDeviceType::eOther
6271     Возвращает "Other"
6272   Ветка PhysicalDeviceType::eIntegratedGpu
6272     Возвращает "IntegratedGpu"
6273   Ветка PhysicalDeviceType::eDiscreteGpu
6273     Возвращает "DiscreteGpu"
6274   Ветка PhysicalDeviceType::eVirtualGpu
6274     Возвращает "VirtualGpu"
6275   Ветка PhysicalDeviceType::eCpu
6275     Возвращает "Cpu"
6276   Ветка default
6276     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981338"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6280 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueueFlagBits value)
```

Границы Ctags · строки 6280–6295

```
6282 Выбор ветви — switch ( value )
6284   Ветка QueueFlagBits::eGraphics
6284     Возвращает "Graphics"
6285   Ветка QueueFlagBits::eCompute
6285     Возвращает "Compute"
6286   Ветка QueueFlagBits::eTransfer
6286     Возвращает "Transfer"
6287   Ветка QueueFlagBits::eSparseBinding
6287     Возвращает "SparseBinding"
6288   Ветка QueueFlagBits::eProtected
6288     Возвращает "Protected"
6289   Ветка QueueFlagBits::eVideoDecodeKHR
6289     Возвращает "VideoDecodeKHR"
6290   Ветка QueueFlagBits::eVideoEncodeKHR
6290     Возвращает "VideoEncodeKHR"
6291   Ветка QueueFlagBits::eOpticalFlowNV
6291     Возвращает "OpticalFlowNV"
6292   Ветка QueueFlagBits::eDataGraphARM
6292     Возвращает "DataGraphARM"
6293   Ветка default
6293     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981339"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6297 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SampleCountFlagBits value)
```

Границы Ctags · строки 6297–6310

```
6299 Выбор ветви — switch ( value )
6301   Ветка SampleCountFlagBits::e1
6301     Возвращает "1"
6302   Ветка SampleCountFlagBits::e2
6302     Возвращает "2"
6303   Ветка SampleCountFlagBits::e4
6303     Возвращает "4"
6304   Ветка SampleCountFlagBits::e8
6304     Возвращает "8"
6305   Ветка SampleCountFlagBits::e16
6305     Возвращает "16"
6306   Ветка SampleCountFlagBits::e32
6306     Возвращает "32"
6307   Ветка SampleCountFlagBits::e64
6307     Возвращает "64"
6308   Ветка default
6308     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981340"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6312 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SystemAllocationScope value)
```

Границы Ctags · строки 6312–6323

```
6314 Выбор ветви — switch ( value )
6316   Ветка SystemAllocationScope::eCommand
6316     Возвращает "Command"
6317   Ветка SystemAllocationScope::eObject
6317     Возвращает "Object"
6318   Ветка SystemAllocationScope::eCache
6318     Возвращает "Cache"
6319   Ветка SystemAllocationScope::eDevice
6319     Возвращает "Device"
6320   Ветка SystemAllocationScope::eInstance
6320     Возвращает "Instance"
6321   Ветка default
6321     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981341"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6325 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceCreateFlagBits)
```

Границы Ctags · строки 6325–6328

```
6327 Возвращает "(void)"
```

<a id="sym-1981342"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6330 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceQueueCreateFlagBits value)
```

Границы Ctags · строки 6330–6338

```
6332 Выбор ветви — switch ( value )
6334   Ветка DeviceQueueCreateFlagBits::eProtected
6334     Возвращает "Protected"
6335   Ветка DeviceQueueCreateFlagBits::eInternallySynchronizedKHR
6335     Возвращает "InternallySynchronizedKHR"
6336   Ветка default
6336     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981343"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6340 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineStageFlagBits value)
```

Границы Ctags · строки 6340–6373

```
6342 Выбор ветви — switch ( value )
6344   Ветка PipelineStageFlagBits::eTopOfPipe
6344     Возвращает "TopOfPipe"
6345   Ветка PipelineStageFlagBits::eDrawIndirect
6345     Возвращает "DrawIndirect"
6346   Ветка PipelineStageFlagBits::eVertexInput
6346     Возвращает "VertexInput"
6347   Ветка PipelineStageFlagBits::eVertexShader
6347     Возвращает "VertexShader"
6348   Ветка PipelineStageFlagBits::eTessellationControlShader
6348     Возвращает "TessellationControlShader"
6349   Ветка PipelineStageFlagBits::eTessellationEvaluationShader
6349     Возвращает "TessellationEvaluationShader"
6350   Ветка PipelineStageFlagBits::eGeometryShader
6350     Возвращает "GeometryShader"
6351   Ветка PipelineStageFlagBits::eFragmentShader
6351     Возвращает "FragmentShader"
6352   Ветка PipelineStageFlagBits::eEarlyFragmentTests
6352     Возвращает "EarlyFragmentTests"
6353   Ветка PipelineStageFlagBits::eLateFragmentTests
6353     Возвращает "LateFragmentTests"
6354   Ветка PipelineStageFlagBits::eColorAttachmentOutput
6354     Возвращает "ColorAttachmentOutput"
6355   Ветка PipelineStageFlagBits::eComputeShader
6355     Возвращает "ComputeShader"
6356   Ветка PipelineStageFlagBits::eTransfer
6356     Возвращает "Transfer"
6357   Ветка PipelineStageFlagBits::eBottomOfPipe
6357     Возвращает "BottomOfPipe"
6358   Ветка PipelineStageFlagBits::eHost
6358     Возвращает "Host"
6359   Ветка PipelineStageFlagBits::eAllGraphics
6359     Возвращает "AllGraphics"
6360   Ветка PipelineStageFlagBits::eAllCommands
6360     Возвращает "AllCommands"
6361   Ветка PipelineStageFlagBits::eNone
6361     Возвращает "None"
6362   Ветка PipelineStageFlagBits::eTransformFeedbackEXT
6362     Возвращает "TransformFeedbackEXT"
6363   Ветка PipelineStageFlagBits::eConditionalRenderingEXT
6363     Возвращает "ConditionalRenderingEXT"
6364   Ветка PipelineStageFlagBits::eAccelerationStructureBuildKHR
6364     Возвращает "AccelerationStructureBuildKHR"
6365   Ветка PipelineStageFlagBits::eRayTracingShaderKHR
6365     Возвращает "RayTracingShaderKHR"
6366   Ветка PipelineStageFlagBits::eFragmentDensityProcessEXT
6366     Возвращает "FragmentDensityProcessEXT"
6367   Ветка PipelineStageFlagBits::eFragmentShadingRateAttachmentKHR
6367     Возвращает "FragmentShadingRateAttachmentKHR"
6368   Ветка PipelineStageFlagBits::eTaskShaderEXT
6368     Возвращает "TaskShaderEXT"
6369   Ветка PipelineStageFlagBits::eMeshShaderEXT
6369     Возвращает "MeshShaderEXT"
6370   Ветка PipelineStageFlagBits::eCommandPreprocessEXT
6370     Возвращает "CommandPreprocessEXT"
6371   Ветка default
6371     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981344"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6375 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MemoryMapFlagBits value)
```

Границы Ctags · строки 6375–6382

```
6377 Выбор ветви — switch ( value )
6379   Ветка MemoryMapFlagBits::ePlacedEXT
6379     Возвращает "PlacedEXT"
6380   Ветка default
6380     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981345"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6384 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageAspectFlagBits value)
```

Границы Ctags · строки 6384–6402

```
6386 Выбор ветви — switch ( value )
6388   Ветка ImageAspectFlagBits::eColor
6388     Возвращает "Color"
6389   Ветка ImageAspectFlagBits::eDepth
6389     Возвращает "Depth"
6390   Ветка ImageAspectFlagBits::eStencil
6390     Возвращает "Stencil"
6391   Ветка ImageAspectFlagBits::eMetadata
6391     Возвращает "Metadata"
6392   Ветка ImageAspectFlagBits::ePlane0
6392     Возвращает "Plane0"
6393   Ветка ImageAspectFlagBits::ePlane1
6393     Возвращает "Plane1"
6394   Ветка ImageAspectFlagBits::ePlane2
6394     Возвращает "Plane2"
6395   Ветка ImageAspectFlagBits::eNone
6395     Возвращает "None"
6396   Ветка ImageAspectFlagBits::eMemoryPlane0EXT
6396     Возвращает "MemoryPlane0EXT"
6397   Ветка ImageAspectFlagBits::eMemoryPlane1EXT
6397     Возвращает "MemoryPlane1EXT"
6398   Ветка ImageAspectFlagBits::eMemoryPlane2EXT
6398     Возвращает "MemoryPlane2EXT"
6399   Ветка ImageAspectFlagBits::eMemoryPlane3EXT
6399     Возвращает "MemoryPlane3EXT"
6400   Ветка default
6400     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981346"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6404 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SparseImageFormatFlagBits value)
```

Границы Ctags · строки 6404–6413

```
6406 Выбор ветви — switch ( value )
6408   Ветка SparseImageFormatFlagBits::eSingleMiptail
6408     Возвращает "SingleMiptail"
6409   Ветка SparseImageFormatFlagBits::eAlignedMipSize
6409     Возвращает "AlignedMipSize"
6410   Ветка SparseImageFormatFlagBits::eNonstandardBlockSize
6410     Возвращает "NonstandardBlockSize"
6411   Ветка default
6411     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981347"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6415 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SparseMemoryBindFlagBits value)
```

Границы Ctags · строки 6415–6422

```
6417 Выбор ветви — switch ( value )
6419   Ветка SparseMemoryBindFlagBits::eMetadata
6419     Возвращает "Metadata"
6420   Ветка default
6420     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981348"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6424 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FenceCreateFlagBits value)
```

Границы Ctags · строки 6424–6431

```
6426 Выбор ветви — switch ( value )
6428   Ветка FenceCreateFlagBits::eSignaled
6428     Возвращает "Signaled"
6429   Ветка default
6429     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981349"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6433 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SemaphoreCreateFlagBits)
```

Границы Ctags · строки 6433–6436

```
6435 Возвращает "(void)"
```

<a id="sym-1981350"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6438 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueryPoolCreateFlagBits value)
```

Границы Ctags · строки 6438–6445

```
6440 Выбор ветви — switch ( value )
6442   Ветка QueryPoolCreateFlagBits::eResetKHR
6442     Возвращает "ResetKHR"
6443   Ветка default
6443     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981351"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6447 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueryResultFlagBits value)
```

Границы Ctags · строки 6447–6458

```
6449 Выбор ветви — switch ( value )
6451   Ветка QueryResultFlagBits::e64
6451     Возвращает "64"
6452   Ветка QueryResultFlagBits::eWait
6452     Возвращает "Wait"
6453   Ветка QueryResultFlagBits::eWithAvailability
6453     Возвращает "WithAvailability"
6454   Ветка QueryResultFlagBits::ePartial
6454     Возвращает "Partial"
6455   Ветка QueryResultFlagBits::eWithStatusKHR
6455     Возвращает "WithStatusKHR"
6456   Ветка default
6456     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981352"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6460 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueryType value)
```

Границы Ctags · строки 6460–6483

```
6462 Выбор ветви — switch ( value )
6464   Ветка QueryType::eOcclusion
6464     Возвращает "Occlusion"
6465   Ветка QueryType::ePipelineStatistics
6465     Возвращает "PipelineStatistics"
6466   Ветка QueryType::eTimestamp
6466     Возвращает "Timestamp"
6467   Ветка QueryType::eResultStatusOnlyKHR
6467     Возвращает "ResultStatusOnlyKHR"
6468   Ветка QueryType::eTransformFeedbackStreamEXT
6468     Возвращает "TransformFeedbackStreamEXT"
6469   Ветка QueryType::ePerformanceQueryKHR
6469     Возвращает "PerformanceQueryKHR"
6470   Ветка QueryType::eAccelerationStructureCompactedSizeKHR
6470     Возвращает "AccelerationStructureCompactedSizeKHR"
6471   Ветка QueryType::eAccelerationStructureSerializationSizeKHR
6471     Возвращает "AccelerationStructureSerializationSizeKHR"
6472   Ветка QueryType::eAccelerationStructureCompactedSizeNV
6472     Возвращает "AccelerationStructureCompactedSizeNV"
6473   Ветка QueryType::ePerformanceQueryINTEL
6473     Возвращает "PerformanceQueryINTEL"
6474   Ветка QueryType::eVideoEncodeFeedbackKHR
6474     Возвращает "VideoEncodeFeedbackKHR"
6475   Ветка QueryType::eMeshPrimitivesGeneratedEXT
6475     Возвращает "MeshPrimitivesGeneratedEXT"
6476   Ветка QueryType::ePrimitivesGeneratedEXT
6476     Возвращает "PrimitivesGeneratedEXT"
6477   Ветка QueryType::eAccelerationStructureSerializationBottomLevelPointersKHR
6477     Возвращает "AccelerationStructureSerializationBottomLevelPointersKHR"
6478   Ветка QueryType::eAccelerationStructureSizeKHR
6478     Возвращает "AccelerationStructureSizeKHR"
6479   Ветка QueryType::eMicromapSerializationSizeEXT
6479     Возвращает "MicromapSerializationSizeEXT"
6480   Ветка QueryType::eMicromapCompactedSizeEXT
6480     Возвращает "MicromapCompactedSizeEXT"
6481   Ветка default
6481     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981353"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6485 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BufferCreateFlagBits value)
```

Границы Ctags · строки 6485–6498

```
6487 Выбор ветви — switch ( value )
6489   Ветка BufferCreateFlagBits::eSparseBinding
6489     Возвращает "SparseBinding"
6490   Ветка BufferCreateFlagBits::eSparseResidency
6490     Возвращает "SparseResidency"
6491   Ветка BufferCreateFlagBits::eSparseAliased
6491     Возвращает "SparseAliased"
6492   Ветка BufferCreateFlagBits::eProtected
6492     Возвращает "Protected"
6493   Ветка BufferCreateFlagBits::eDeviceAddressCaptureReplay
6493     Возвращает "DeviceAddressCaptureReplay"
6494   Ветка BufferCreateFlagBits::eDescriptorBufferCaptureReplayEXT
6494     Возвращает "DescriptorBufferCaptureReplayEXT"
6495   Ветка BufferCreateFlagBits::eVideoProfileIndependentKHR
6495     Возвращает "VideoProfileIndependentKHR"
6496   Ветка default
6496     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981354"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6500 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BufferUsageFlagBits value)
```

Границы Ctags · строки 6500–6536

```
6502 Выбор ветви — switch ( value )
6504   Ветка BufferUsageFlagBits::eTransferSrc
6504     Возвращает "TransferSrc"
6505   Ветка BufferUsageFlagBits::eTransferDst
6505     Возвращает "TransferDst"
6506   Ветка BufferUsageFlagBits::eUniformTexelBuffer
6506     Возвращает "UniformTexelBuffer"
6507   Ветка BufferUsageFlagBits::eStorageTexelBuffer
6507     Возвращает "StorageTexelBuffer"
6508   Ветка BufferUsageFlagBits::eUniformBuffer
6508     Возвращает "UniformBuffer"
6509   Ветка BufferUsageFlagBits::eStorageBuffer
6509     Возвращает "StorageBuffer"
6510   Ветка BufferUsageFlagBits::eIndexBuffer
6510     Возвращает "IndexBuffer"
6511   Ветка BufferUsageFlagBits::eVertexBuffer
6511     Возвращает "VertexBuffer"
6512   Ветка BufferUsageFlagBits::eIndirectBuffer
6512     Возвращает "IndirectBuffer"
6513   Ветка BufferUsageFlagBits::eShaderDeviceAddress
6513     Возвращает "ShaderDeviceAddress"
6514   Ветка BufferUsageFlagBits::eVideoDecodeSrcKHR
6514     Возвращает "VideoDecodeSrcKHR"
6515   Ветка BufferUsageFlagBits::eVideoDecodeDstKHR
6515     Возвращает "VideoDecodeDstKHR"
6516   Ветка BufferUsageFlagBits::eTransformFeedbackBufferEXT
6516     Возвращает "TransformFeedbackBufferEXT"
6517   Ветка BufferUsageFlagBits::eTransformFeedbackCounterBufferEXT
6517     Возвращает "TransformFeedbackCounterBufferEXT"
6518   Ветка BufferUsageFlagBits::eConditionalRenderingEXT
6518     Возвращает "ConditionalRenderingEXT"
6519   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
6520     Ветка BufferUsageFlagBits::eExecutionGraphScratchAMDX
6520       Возвращает "ExecutionGraphScratchAMDX"
6522   Ветка BufferUsageFlagBits::eDescriptorHeapEXT
6522     Возвращает "DescriptorHeapEXT"
6523   Ветка BufferUsageFlagBits::eAccelerationStructureBuildInputReadOnlyKHR
6523     Возвращает "AccelerationStructureBuildInputReadOnlyKHR"
6524   Ветка BufferUsageFlagBits::eAccelerationStructureStorageKHR
6524     Возвращает "AccelerationStructureStorageKHR"
6525   Ветка BufferUsageFlagBits::eShaderBindingTableKHR
6525     Возвращает "ShaderBindingTableKHR"
6526   Ветка BufferUsageFlagBits::eVideoEncodeDstKHR
6526     Возвращает "VideoEncodeDstKHR"
6527   Ветка BufferUsageFlagBits::eVideoEncodeSrcKHR
6527     Возвращает "VideoEncodeSrcKHR"
6528   Ветка BufferUsageFlagBits::eSamplerDescriptorBufferEXT
6528     Возвращает "SamplerDescriptorBufferEXT"
6529   Ветка BufferUsageFlagBits::eResourceDescriptorBufferEXT
6529     Возвращает "ResourceDescriptorBufferEXT"
6530   Ветка BufferUsageFlagBits::ePushDescriptorsDescriptorBufferEXT
6530     Возвращает "PushDescriptorsDescriptorBufferEXT"
6531   Ветка BufferUsageFlagBits::eMicromapBuildInputReadOnlyEXT
6531     Возвращает "MicromapBuildInputReadOnlyEXT"
6532   Ветка BufferUsageFlagBits::eMicromapStorageEXT
6532     Возвращает "MicromapStorageEXT"
6533   Ветка BufferUsageFlagBits::eTileMemoryQCOM
6533     Возвращает "TileMemoryQCOM"
6534   Ветка default
6534     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981355"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6538 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SharingMode value)
```

Границы Ctags · строки 6538–6546

```
6540 Выбор ветви — switch ( value )
6542   Ветка SharingMode::eExclusive
6542     Возвращает "Exclusive"
6543   Ветка SharingMode::eConcurrent
6543     Возвращает "Concurrent"
6544   Ветка default
6544     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981356"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6548 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageLayout value)
```

Границы Ctags · строки 6548–6586

```
6550 Выбор ветви — switch ( value )
6552   Ветка ImageLayout::eUndefined
6552     Возвращает "Undefined"
6553   Ветка ImageLayout::eGeneral
6553     Возвращает "General"
6554   Ветка ImageLayout::eColorAttachmentOptimal
6554     Возвращает "ColorAttachmentOptimal"
6555   Ветка ImageLayout::eDepthStencilAttachmentOptimal
6555     Возвращает "DepthStencilAttachmentOptimal"
6556   Ветка ImageLayout::eDepthStencilReadOnlyOptimal
6556     Возвращает "DepthStencilReadOnlyOptimal"
6557   Ветка ImageLayout::eShaderReadOnlyOptimal
6557     Возвращает "ShaderReadOnlyOptimal"
6558   Ветка ImageLayout::eTransferSrcOptimal
6558     Возвращает "TransferSrcOptimal"
6559   Ветка ImageLayout::eTransferDstOptimal
6559     Возвращает "TransferDstOptimal"
6560   Ветка ImageLayout::ePreinitialized
6560     Возвращает "Preinitialized"
6561   Ветка ImageLayout::eDepthReadOnlyStencilAttachmentOptimal
6561     Возвращает "DepthReadOnlyStencilAttachmentOptimal"
6562   Ветка ImageLayout::eDepthAttachmentStencilReadOnlyOptimal
6562     Возвращает "DepthAttachmentStencilReadOnlyOptimal"
6563   Ветка ImageLayout::eDepthAttachmentOptimal
6563     Возвращает "DepthAttachmentOptimal"
6564   Ветка ImageLayout::eDepthReadOnlyOptimal
6564     Возвращает "DepthReadOnlyOptimal"
6565   Ветка ImageLayout::eStencilAttachmentOptimal
6565     Возвращает "StencilAttachmentOptimal"
6566   Ветка ImageLayout::eStencilReadOnlyOptimal
6566     Возвращает "StencilReadOnlyOptimal"
6567   Ветка ImageLayout::eReadOnlyOptimal
6567     Возвращает "ReadOnlyOptimal"
6568   Ветка ImageLayout::eAttachmentOptimal
6568     Возвращает "AttachmentOptimal"
6569   Ветка ImageLayout::eRenderingLocalRead
6569     Возвращает "RenderingLocalRead"
6570   Ветка ImageLayout::ePresentSrcKHR
6570     Возвращает "PresentSrcKHR"
6571   Ветка ImageLayout::eVideoDecodeDstKHR
6571     Возвращает "VideoDecodeDstKHR"
6572   Ветка ImageLayout::eVideoDecodeSrcKHR
6572     Возвращает "VideoDecodeSrcKHR"
6573   Ветка ImageLayout::eVideoDecodeDpbKHR
6573     Возвращает "VideoDecodeDpbKHR"
6574   Ветка ImageLayout::eSharedPresentKHR
6574     Возвращает "SharedPresentKHR"
6575   Ветка ImageLayout::eFragmentDensityMapOptimalEXT
6575     Возвращает "FragmentDensityMapOptimalEXT"
6576   Ветка ImageLayout::eFragmentShadingRateAttachmentOptimalKHR
6576     Возвращает "FragmentShadingRateAttachmentOptimalKHR"
6577   Ветка ImageLayout::eVideoEncodeDstKHR
6577     Возвращает "VideoEncodeDstKHR"
6578   Ветка ImageLayout::eVideoEncodeSrcKHR
6578     Возвращает "VideoEncodeSrcKHR"
6579   Ветка ImageLayout::eVideoEncodeDpbKHR
6579     Возвращает "VideoEncodeDpbKHR"
6580   Ветка ImageLayout::eAttachmentFeedbackLoopOptimalEXT
6580     Возвращает "AttachmentFeedbackLoopOptimalEXT"
6581   Ветка ImageLayout::eTensorAliasingARM
6581     Возвращает "TensorAliasingARM"
6582   Ветка ImageLayout::eVideoEncodeQuantizationMapKHR
6582     Возвращает "VideoEncodeQuantizationMapKHR"
6583   Ветка ImageLayout::eZeroInitializedEXT
6583     Возвращает "ZeroInitializedEXT"
6584   Ветка default
6584     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981357"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6588 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ComponentSwizzle value)
```

Границы Ctags · строки 6588–6601

```
6590 Выбор ветви — switch ( value )
6592   Ветка ComponentSwizzle::eIdentity
6592     Возвращает "Identity"
6593   Ветка ComponentSwizzle::eZero
6593     Возвращает "Zero"
6594   Ветка ComponentSwizzle::eOne
6594     Возвращает "One"
6595   Ветка ComponentSwizzle::eR
6595     Возвращает "R"
6596   Ветка ComponentSwizzle::eG
6596     Возвращает "G"
6597   Ветка ComponentSwizzle::eB
6597     Возвращает "B"
6598   Ветка ComponentSwizzle::eA
6598     Возвращает "A"
6599   Ветка default
6599     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981358"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6603 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageViewCreateFlagBits value)
```

Границы Ctags · строки 6603–6612

```
6605 Выбор ветви — switch ( value )
6607   Ветка ImageViewCreateFlagBits::eFragmentDensityMapDynamicEXT
6607     Возвращает "FragmentDensityMapDynamicEXT"
6608   Ветка ImageViewCreateFlagBits::eDescriptorBufferCaptureReplayEXT
6608     Возвращает "DescriptorBufferCaptureReplayEXT"
6609   Ветка ImageViewCreateFlagBits::eFragmentDensityMapDeferredEXT
6609     Возвращает "FragmentDensityMapDeferredEXT"
6610   Ветка default
6610     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981359"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6614 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageViewType value)
```

Границы Ctags · строки 6614–6627

```
6616 Выбор ветви — switch ( value )
6618   Ветка ImageViewType::e1D
6618     Возвращает "1D"
6619   Ветка ImageViewType::e2D
6619     Возвращает "2D"
6620   Ветка ImageViewType::e3D
6620     Возвращает "3D"
6621   Ветка ImageViewType::eCube
6621     Возвращает "Cube"
6622   Ветка ImageViewType::e1DArray
6622     Возвращает "1DArray"
6623   Ветка ImageViewType::e2DArray
6623     Возвращает "2DArray"
6624   Ветка ImageViewType::eCubeArray
6624     Возвращает "CubeArray"
6625   Ветка default
6625     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981360"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6629 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccessFlagBits value)
```

Границы Ctags · строки 6629–6664

```
6631 Выбор ветви — switch ( value )
6633   Ветка AccessFlagBits::eIndirectCommandRead
6633     Возвращает "IndirectCommandRead"
6634   Ветка AccessFlagBits::eIndexRead
6634     Возвращает "IndexRead"
6635   Ветка AccessFlagBits::eVertexAttributeRead
6635     Возвращает "VertexAttributeRead"
6636   Ветка AccessFlagBits::eUniformRead
6636     Возвращает "UniformRead"
6637   Ветка AccessFlagBits::eInputAttachmentRead
6637     Возвращает "InputAttachmentRead"
6638   Ветка AccessFlagBits::eShaderRead
6638     Возвращает "ShaderRead"
6639   Ветка AccessFlagBits::eShaderWrite
6639     Возвращает "ShaderWrite"
6640   Ветка AccessFlagBits::eColorAttachmentRead
6640     Возвращает "ColorAttachmentRead"
6641   Ветка AccessFlagBits::eColorAttachmentWrite
6641     Возвращает "ColorAttachmentWrite"
6642   Ветка AccessFlagBits::eDepthStencilAttachmentRead
6642     Возвращает "DepthStencilAttachmentRead"
6643   Ветка AccessFlagBits::eDepthStencilAttachmentWrite
6643     Возвращает "DepthStencilAttachmentWrite"
6644   Ветка AccessFlagBits::eTransferRead
6644     Возвращает "TransferRead"
6645   Ветка AccessFlagBits::eTransferWrite
6645     Возвращает "TransferWrite"
6646   Ветка AccessFlagBits::eHostRead
6646     Возвращает "HostRead"
6647   Ветка AccessFlagBits::eHostWrite
6647     Возвращает "HostWrite"
6648   Ветка AccessFlagBits::eMemoryRead
6648     Возвращает "MemoryRead"
6649   Ветка AccessFlagBits::eMemoryWrite
6649     Возвращает "MemoryWrite"
6650   Ветка AccessFlagBits::eNone
6650     Возвращает "None"
6651   Ветка AccessFlagBits::eTransformFeedbackWriteEXT
6651     Возвращает "TransformFeedbackWriteEXT"
6652   Ветка AccessFlagBits::eTransformFeedbackCounterReadEXT
6652     Возвращает "TransformFeedbackCounterReadEXT"
6653   Ветка AccessFlagBits::eTransformFeedbackCounterWriteEXT
6653     Возвращает "TransformFeedbackCounterWriteEXT"
6654   Ветка AccessFlagBits::eConditionalRenderingReadEXT
6654     Возвращает "ConditionalRenderingReadEXT"
6655   Ветка AccessFlagBits::eColorAttachmentReadNoncoherentEXT
6655     Возвращает "ColorAttachmentReadNoncoherentEXT"
6656   Ветка AccessFlagBits::eAccelerationStructureReadKHR
6656     Возвращает "AccelerationStructureReadKHR"
6657   Ветка AccessFlagBits::eAccelerationStructureWriteKHR
6657     Возвращает "AccelerationStructureWriteKHR"
6658   Ветка AccessFlagBits::eFragmentDensityMapReadEXT
6658     Возвращает "FragmentDensityMapReadEXT"
6659   Ветка AccessFlagBits::eFragmentShadingRateAttachmentReadKHR
6659     Возвращает "FragmentShadingRateAttachmentReadKHR"
6660   Ветка AccessFlagBits::eCommandPreprocessReadEXT
6660     Возвращает "CommandPreprocessReadEXT"
6661   Ветка AccessFlagBits::eCommandPreprocessWriteEXT
6661     Возвращает "CommandPreprocessWriteEXT"
6662   Ветка default
6662     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981361"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6666 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DependencyFlagBits value)
```

Границы Ctags · строки 6666–6678

```
6668 Выбор ветви — switch ( value )
6670   Ветка DependencyFlagBits::eByRegion
6670     Возвращает "ByRegion"
6671   Ветка DependencyFlagBits::eDeviceGroup
6671     Возвращает "DeviceGroup"
6672   Ветка DependencyFlagBits::eViewLocal
6672     Возвращает "ViewLocal"
6673   Ветка DependencyFlagBits::eFeedbackLoopEXT
6673     Возвращает "FeedbackLoopEXT"
6674   Ветка DependencyFlagBits::eQueueFamilyOwnershipTransferUseAllStagesKHR
6674     Возвращает "QueueFamilyOwnershipTransferUseAllStagesKHR"
6675   Ветка DependencyFlagBits::eAsymmetricEventKHR
6675     Возвращает "AsymmetricEventKHR"
6676   Ветка default
6676     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981362"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6680 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CommandPoolCreateFlagBits value)
```

Границы Ctags · строки 6680–6689

```
6682 Выбор ветви — switch ( value )
6684   Ветка CommandPoolCreateFlagBits::eTransient
6684     Возвращает "Transient"
6685   Ветка CommandPoolCreateFlagBits::eResetCommandBuffer
6685     Возвращает "ResetCommandBuffer"
6686   Ветка CommandPoolCreateFlagBits::eProtected
6686     Возвращает "Protected"
6687   Ветка default
6687     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981363"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6691 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CommandPoolResetFlagBits value)
```

Границы Ctags · строки 6691–6698

```
6693 Выбор ветви — switch ( value )
6695   Ветка CommandPoolResetFlagBits::eReleaseResources
6695     Возвращает "ReleaseResources"
6696   Ветка default
6696     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981364"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6700 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CommandBufferLevel value)
```

Границы Ctags · строки 6700–6708

```
6702 Выбор ветви — switch ( value )
6704   Ветка CommandBufferLevel::ePrimary
6704     Возвращает "Primary"
6705   Ветка CommandBufferLevel::eSecondary
6705     Возвращает "Secondary"
6706   Ветка default
6706     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981365"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6710 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CommandBufferResetFlagBits value)
```

Границы Ctags · строки 6710–6717

```
6712 Выбор ветви — switch ( value )
6714   Ветка CommandBufferResetFlagBits::eReleaseResources
6714     Возвращает "ReleaseResources"
6715   Ветка default
6715     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981366"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6719 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CommandBufferUsageFlagBits value)
```

Границы Ctags · строки 6719–6728

```
6721 Выбор ветви — switch ( value )
6723   Ветка CommandBufferUsageFlagBits::eOneTimeSubmit
6723     Возвращает "OneTimeSubmit"
6724   Ветка CommandBufferUsageFlagBits::eRenderPassContinue
6724     Возвращает "RenderPassContinue"
6725   Ветка CommandBufferUsageFlagBits::eSimultaneousUse
6725     Возвращает "SimultaneousUse"
6726   Ветка default
6726     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981367"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6730 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueryControlFlagBits value)
```

Границы Ctags · строки 6730–6737

```
6732 Выбор ветви — switch ( value )
6734   Ветка QueryControlFlagBits::ePrecise
6734     Возвращает "Precise"
6735   Ветка default
6735     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981368"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6739 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndexType value)
```

Границы Ctags · строки 6739–6749

```
6741 Выбор ветви — switch ( value )
6743   Ветка IndexType::eUint16
6743     Возвращает "Uint16"
6744   Ветка IndexType::eUint32
6744     Возвращает "Uint32"
6745   Ветка IndexType::eUint8
6745     Возвращает "Uint8"
6746   Ветка IndexType::eNoneKHR
6746     Возвращает "NoneKHR"
6747   Ветка default
6747     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981369"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6751 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCacheHeaderVersion value)
```

Границы Ctags · строки 6751–6759

```
6753 Выбор ветви — switch ( value )
6755   Ветка PipelineCacheHeaderVersion::eOne
6755     Возвращает "One"
6756   Ветка PipelineCacheHeaderVersion::eDataGraphQCOM
6756     Возвращает "DataGraphQCOM"
6757   Ветка default
6757     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981370"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6761 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(EventCreateFlagBits value)
```

Границы Ctags · строки 6761–6768

```
6763 Выбор ветви — switch ( value )
6765   Ветка EventCreateFlagBits::eDeviceOnly
6765     Возвращает "DeviceOnly"
6766   Ветка default
6766     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981371"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6770 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BufferViewCreateFlagBits)
```

Границы Ctags · строки 6770–6773

```
6772 Возвращает "(void)"
```

<a id="sym-1981372"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6775 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderModuleCreateFlagBits)
```

Границы Ctags · строки 6775–6778

```
6777 Возвращает "(void)"
```

<a id="sym-1981373"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6780 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCacheCreateFlagBits value)
```

Границы Ctags · строки 6780–6788

```
6782 Выбор ветви — switch ( value )
6784   Ветка PipelineCacheCreateFlagBits::eExternallySynchronized
6784     Возвращает "ExternallySynchronized"
6785   Ветка PipelineCacheCreateFlagBits::eInternallySynchronizedMergeKHR
6785     Возвращает "InternallySynchronizedMergeKHR"
6786   Ветка default
6786     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981374"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6790 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCreateFlagBits value)
```

Границы Ctags · строки 6790–6829

```
6792 Выбор ветви — switch ( value )
6794   Ветка PipelineCreateFlagBits::eDisableOptimization
6794     Возвращает "DisableOptimization"
6795   Ветка PipelineCreateFlagBits::eAllowDerivatives
6795     Возвращает "AllowDerivatives"
6796   Ветка PipelineCreateFlagBits::eDerivative
6796     Возвращает "Derivative"
6797   Ветка PipelineCreateFlagBits::eDispatchBase
6797     Возвращает "DispatchBase"
6798   Ветка PipelineCreateFlagBits::eViewIndexFromDeviceIndex
6798     Возвращает "ViewIndexFromDeviceIndex"
6799   Ветка PipelineCreateFlagBits::eFailOnPipelineCompileRequired
6799     Возвращает "FailOnPipelineCompileRequired"
6800   Ветка PipelineCreateFlagBits::eEarlyReturnOnFailure
6800     Возвращает "EarlyReturnOnFailure"
6801   Ветка PipelineCreateFlagBits::eNoProtectedAccess
6801     Возвращает "NoProtectedAccess"
6802   Ветка PipelineCreateFlagBits::eProtectedAccessOnly
6802     Возвращает "ProtectedAccessOnly"
6803   Ветка PipelineCreateFlagBits::eRayTracingNoNullAnyHitShadersKHR
6803     Возвращает "RayTracingNoNullAnyHitShadersKHR"
6804   Ветка PipelineCreateFlagBits::eRayTracingNoNullClosestHitShadersKHR
6804     Возвращает "RayTracingNoNullClosestHitShadersKHR"
6805   Ветка PipelineCreateFlagBits::eRayTracingNoNullMissShadersKHR
6805     Возвращает "RayTracingNoNullMissShadersKHR"
6806   Ветка PipelineCreateFlagBits::eRayTracingNoNullIntersectionShadersKHR
6806     Возвращает "RayTracingNoNullIntersectionShadersKHR"
6807   Ветка PipelineCreateFlagBits::eRayTracingSkipTrianglesKHR
6807     Возвращает "RayTracingSkipTrianglesKHR"
6808   Ветка PipelineCreateFlagBits::eRayTracingSkipAabbsKHR
6808     Возвращает "RayTracingSkipAabbsKHR"
6809   Ветка PipelineCreateFlagBits::eRayTracingShaderGroupHandleCaptureReplayKHR
6809     Возвращает "RayTracingShaderGroupHandleCaptureReplayKHR"
6810   Ветка PipelineCreateFlagBits::eDeferCompileNV
6810     Возвращает "DeferCompileNV"
6811   Ветка PipelineCreateFlagBits::eRenderingFragmentDensityMapAttachmentEXT
6811     Возвращает "RenderingFragmentDensityMapAttachmentEXT"
6812   Ветка PipelineCreateFlagBits::eRenderingFragmentShadingRateAttachmentKHR
6812     Возвращает "RenderingFragmentShadingRateAttachmentKHR"
6813   Ветка PipelineCreateFlagBits::eCaptureStatisticsKHR
6813     Возвращает "CaptureStatisticsKHR"
6814   Ветка PipelineCreateFlagBits::eCaptureInternalRepresentationsKHR
6814     Возвращает "CaptureInternalRepresentationsKHR"
6815   Ветка PipelineCreateFlagBits::eIndirectBindableNV
6815     Возвращает "IndirectBindableNV"
6816   Ветка PipelineCreateFlagBits::eLibraryKHR
6816     Возвращает "LibraryKHR"
6817   Ветка PipelineCreateFlagBits::eDescriptorBufferEXT
6817     Возвращает "DescriptorBufferEXT"
6818   Ветка PipelineCreateFlagBits::eRetainLinkTimeOptimizationInfoEXT
6818     Возвращает "RetainLinkTimeOptimizationInfoEXT"
6819   Ветка PipelineCreateFlagBits::eLinkTimeOptimizationEXT
6819     Возвращает "LinkTimeOptimizationEXT"
6820   Ветка PipelineCreateFlagBits::eRayTracingAllowMotionNV
6820     Возвращает "RayTracingAllowMotionNV"
6821   Ветка PipelineCreateFlagBits::eColorAttachmentFeedbackLoopEXT
6821     Возвращает "ColorAttachmentFeedbackLoopEXT"
6822   Ветка PipelineCreateFlagBits::eDepthStencilAttachmentFeedbackLoopEXT
6822     Возвращает "DepthStencilAttachmentFeedbackLoopEXT"
6823   Ветка PipelineCreateFlagBits::eRayTracingOpacityMicromapEXT
6823     Возвращает "RayTracingOpacityMicromapEXT"
6824   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
6825     Ветка PipelineCreateFlagBits::eRayTracingDisplacementMicromapNV
6825       Возвращает "RayTracingDisplacementMicromapNV"
6827   Ветка default
6827     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981375"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6831 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineShaderStageCreateFlagBits value)
```

Границы Ctags · строки 6831–6839

```
6833 Выбор ветви — switch ( value )
6835   Ветка PipelineShaderStageCreateFlagBits::eAllowVaryingSubgroupSize
6835     Возвращает "AllowVaryingSubgroupSize"
6836   Ветка PipelineShaderStageCreateFlagBits::eRequireFullSubgroups
6836     Возвращает "RequireFullSubgroups"
6837   Ветка default
6837     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981376"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6841 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderStageFlagBits value)
```

Границы Ctags · строки 6841–6865

```
6843 Выбор ветви — switch ( value )
6845   Ветка ShaderStageFlagBits::eVertex
6845     Возвращает "Vertex"
6846   Ветка ShaderStageFlagBits::eTessellationControl
6846     Возвращает "TessellationControl"
6847   Ветка ShaderStageFlagBits::eTessellationEvaluation
6847     Возвращает "TessellationEvaluation"
6848   Ветка ShaderStageFlagBits::eGeometry
6848     Возвращает "Geometry"
6849   Ветка ShaderStageFlagBits::eFragment
6849     Возвращает "Fragment"
6850   Ветка ShaderStageFlagBits::eCompute
6850     Возвращает "Compute"
6851   Ветка ShaderStageFlagBits::eAllGraphics
6851     Возвращает "AllGraphics"
6852   Ветка ShaderStageFlagBits::eAll
6852     Возвращает "All"
6853   Ветка ShaderStageFlagBits::eRaygenKHR
6853     Возвращает "RaygenKHR"
6854   Ветка ShaderStageFlagBits::eAnyHitKHR
6854     Возвращает "AnyHitKHR"
6855   Ветка ShaderStageFlagBits::eClosestHitKHR
6855     Возвращает "ClosestHitKHR"
6856   Ветка ShaderStageFlagBits::eMissKHR
6856     Возвращает "MissKHR"
6857   Ветка ShaderStageFlagBits::eIntersectionKHR
6857     Возвращает "IntersectionKHR"
6858   Ветка ShaderStageFlagBits::eCallableKHR
6858     Возвращает "CallableKHR"
6859   Ветка ShaderStageFlagBits::eTaskEXT
6859     Возвращает "TaskEXT"
6860   Ветка ShaderStageFlagBits::eMeshEXT
6860     Возвращает "MeshEXT"
6861   Ветка ShaderStageFlagBits::eSubpassShadingHUAWEI
6861     Возвращает "SubpassShadingHUAWEI"
6862   Ветка ShaderStageFlagBits::eClusterCullingHUAWEI
6862     Возвращает "ClusterCullingHUAWEI"
6863   Ветка default
6863     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981377"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6867 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineLayoutCreateFlagBits value)
```

Границы Ctags · строки 6867–6874

```
6869 Выбор ветви — switch ( value )
6871   Ветка PipelineLayoutCreateFlagBits::eIndependentSetsEXT
6871     Возвращает "IndependentSetsEXT"
6872   Ветка default
6872     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981378"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6876 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BorderColor value)
```

Границы Ctags · строки 6876–6890

```
6878 Выбор ветви — switch ( value )
6880   Ветка BorderColor::eFloatTransparentBlack
6880     Возвращает "FloatTransparentBlack"
6881   Ветка BorderColor::eIntTransparentBlack
6881     Возвращает "IntTransparentBlack"
6882   Ветка BorderColor::eFloatOpaqueBlack
6882     Возвращает "FloatOpaqueBlack"
6883   Ветка BorderColor::eIntOpaqueBlack
6883     Возвращает "IntOpaqueBlack"
6884   Ветка BorderColor::eFloatOpaqueWhite
6884     Возвращает "FloatOpaqueWhite"
6885   Ветка BorderColor::eIntOpaqueWhite
6885     Возвращает "IntOpaqueWhite"
6886   Ветка BorderColor::eFloatCustomEXT
6886     Возвращает "FloatCustomEXT"
6887   Ветка BorderColor::eIntCustomEXT
6887     Возвращает "IntCustomEXT"
6888   Ветка default
6888     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981379"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6892 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(Filter value)
```

Границы Ctags · строки 6892–6901

```
6894 Выбор ветви — switch ( value )
6896   Ветка Filter::eNearest
6896     Возвращает "Nearest"
6897   Ветка Filter::eLinear
6897     Возвращает "Linear"
6898   Ветка Filter::eCubicEXT
6898     Возвращает "CubicEXT"
6899   Ветка default
6899     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981380"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6903 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SamplerAddressMode value)
```

Границы Ctags · строки 6903–6914

```
6905 Выбор ветви — switch ( value )
6907   Ветка SamplerAddressMode::eRepeat
6907     Возвращает "Repeat"
6908   Ветка SamplerAddressMode::eMirroredRepeat
6908     Возвращает "MirroredRepeat"
6909   Ветка SamplerAddressMode::eClampToEdge
6909     Возвращает "ClampToEdge"
6910   Ветка SamplerAddressMode::eClampToBorder
6910     Возвращает "ClampToBorder"
6911   Ветка SamplerAddressMode::eMirrorClampToEdge
6911     Возвращает "MirrorClampToEdge"
6912   Ветка default
6912     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981381"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6916 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SamplerCreateFlagBits value)
```

Границы Ctags · строки 6916–6927

```
6918 Выбор ветви — switch ( value )
6920   Ветка SamplerCreateFlagBits::eSubsampledEXT
6920     Возвращает "SubsampledEXT"
6921   Ветка SamplerCreateFlagBits::eSubsampledCoarseReconstructionEXT
6921     Возвращает "SubsampledCoarseReconstructionEXT"
6922   Ветка SamplerCreateFlagBits::eDescriptorBufferCaptureReplayEXT
6922     Возвращает "DescriptorBufferCaptureReplayEXT"
6923   Ветка SamplerCreateFlagBits::eNonSeamlessCubeMapEXT
6923     Возвращает "NonSeamlessCubeMapEXT"
6924   Ветка SamplerCreateFlagBits::eImageProcessingQCOM
6924     Возвращает "ImageProcessingQCOM"
6925   Ветка default
6925     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981382"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6929 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SamplerMipmapMode value)
```

Границы Ctags · строки 6929–6937

```
6931 Выбор ветви — switch ( value )
6933   Ветка SamplerMipmapMode::eNearest
6933     Возвращает "Nearest"
6934   Ветка SamplerMipmapMode::eLinear
6934     Возвращает "Linear"
6935   Ветка default
6935     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981383"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6939 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorPoolCreateFlagBits value)
```

Границы Ctags · строки 6939–6950

```
6941 Выбор ветви — switch ( value )
6943   Ветка DescriptorPoolCreateFlagBits::eFreeDescriptorSet
6943     Возвращает "FreeDescriptorSet"
6944   Ветка DescriptorPoolCreateFlagBits::eUpdateAfterBind
6944     Возвращает "UpdateAfterBind"
6945   Ветка DescriptorPoolCreateFlagBits::eHostOnlyEXT
6945     Возвращает "HostOnlyEXT"
6946   Ветка DescriptorPoolCreateFlagBits::eAllowOverallocationSetsNV
6946     Возвращает "AllowOverallocationSetsNV"
6947   Ветка DescriptorPoolCreateFlagBits::eAllowOverallocationPoolsNV
6947     Возвращает "AllowOverallocationPoolsNV"
6948   Ветка default
6948     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981384"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6952 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorSetLayoutCreateFlagBits value)
```

Границы Ctags · строки 6952–6965

```
6954 Выбор ветви — switch ( value )
6956   Ветка DescriptorSetLayoutCreateFlagBits::eUpdateAfterBindPool
6956     Возвращает "UpdateAfterBindPool"
6957   Ветка DescriptorSetLayoutCreateFlagBits::ePushDescriptor
6957     Возвращает "PushDescriptor"
6958   Ветка DescriptorSetLayoutCreateFlagBits::eDescriptorBufferEXT
6958     Возвращает "DescriptorBufferEXT"
6959   Ветка DescriptorSetLayoutCreateFlagBits::eEmbeddedImmutableSamplersEXT
6959     Возвращает "EmbeddedImmutableSamplersEXT"
6960   Ветка DescriptorSetLayoutCreateFlagBits::eIndirectBindableNV
6960     Возвращает "IndirectBindableNV"
6961   Ветка DescriptorSetLayoutCreateFlagBits::eHostOnlyPoolEXT
6961     Возвращает "HostOnlyPoolEXT"
6962   Ветка DescriptorSetLayoutCreateFlagBits::ePerStageNV
6962     Возвращает "PerStageNV"
6963   Ветка default
6963     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981385"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6967 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorType value)
```

Границы Ctags · строки 6967–6992

```
6969 Выбор ветви — switch ( value )
6971   Ветка DescriptorType::eSampler
6971     Возвращает "Sampler"
6972   Ветка DescriptorType::eCombinedImageSampler
6972     Возвращает "CombinedImageSampler"
6973   Ветка DescriptorType::eSampledImage
6973     Возвращает "SampledImage"
6974   Ветка DescriptorType::eStorageImage
6974     Возвращает "StorageImage"
6975   Ветка DescriptorType::eUniformTexelBuffer
6975     Возвращает "UniformTexelBuffer"
6976   Ветка DescriptorType::eStorageTexelBuffer
6976     Возвращает "StorageTexelBuffer"
6977   Ветка DescriptorType::eUniformBuffer
6977     Возвращает "UniformBuffer"
6978   Ветка DescriptorType::eStorageBuffer
6978     Возвращает "StorageBuffer"
6979   Ветка DescriptorType::eUniformBufferDynamic
6979     Возвращает "UniformBufferDynamic"
6980   Ветка DescriptorType::eStorageBufferDynamic
6980     Возвращает "StorageBufferDynamic"
6981   Ветка DescriptorType::eInputAttachment
6981     Возвращает "InputAttachment"
6982   Ветка DescriptorType::eInlineUniformBlock
6982     Возвращает "InlineUniformBlock"
6983   Ветка DescriptorType::eAccelerationStructureKHR
6983     Возвращает "AccelerationStructureKHR"
6984   Ветка DescriptorType::eAccelerationStructureNV
6984     Возвращает "AccelerationStructureNV"
6985   Ветка DescriptorType::eSampleWeightImageQCOM
6985     Возвращает "SampleWeightImageQCOM"
6986   Ветка DescriptorType::eBlockMatchImageQCOM
6986     Возвращает "BlockMatchImageQCOM"
6987   Ветка DescriptorType::eTensorARM
6987     Возвращает "TensorARM"
6988   Ветка DescriptorType::eMutableEXT
6988     Возвращает "MutableEXT"
6989   Ветка DescriptorType::ePartitionedAccelerationStructureNV
6989     Возвращает "PartitionedAccelerationStructureNV"
6990   Ветка default
6990     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981386"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6994 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorPoolResetFlagBits)
```

Границы Ctags · строки 6994–6997

```
6996 Возвращает "(void)"
```

<a id="sym-1981387"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 6999 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueryPipelineStatisticFlagBits value)
```

Границы Ctags · строки 6999–7019

```
7001 Выбор ветви — switch ( value )
7003   Ветка QueryPipelineStatisticFlagBits::eInputAssemblyVertices
7003     Возвращает "InputAssemblyVertices"
7004   Ветка QueryPipelineStatisticFlagBits::eInputAssemblyPrimitives
7004     Возвращает "InputAssemblyPrimitives"
7005   Ветка QueryPipelineStatisticFlagBits::eVertexShaderInvocations
7005     Возвращает "VertexShaderInvocations"
7006   Ветка QueryPipelineStatisticFlagBits::eGeometryShaderInvocations
7006     Возвращает "GeometryShaderInvocations"
7007   Ветка QueryPipelineStatisticFlagBits::eGeometryShaderPrimitives
7007     Возвращает "GeometryShaderPrimitives"
7008   Ветка QueryPipelineStatisticFlagBits::eClippingInvocations
7008     Возвращает "ClippingInvocations"
7009   Ветка QueryPipelineStatisticFlagBits::eClippingPrimitives
7009     Возвращает "ClippingPrimitives"
7010   Ветка QueryPipelineStatisticFlagBits::eFragmentShaderInvocations
7010     Возвращает "FragmentShaderInvocations"
7011   Ветка QueryPipelineStatisticFlagBits::eTessellationControlShaderPatches
7011     Возвращает "TessellationControlShaderPatches"
7012   Ветка QueryPipelineStatisticFlagBits::eTessellationEvaluationShaderInvocations
7012     Возвращает "TessellationEvaluationShaderInvocations"
7013   Ветка QueryPipelineStatisticFlagBits::eComputeShaderInvocations
7013     Возвращает "ComputeShaderInvocations"
7014   Ветка QueryPipelineStatisticFlagBits::eTaskShaderInvocationsEXT
7014     Возвращает "TaskShaderInvocationsEXT"
7015   Ветка QueryPipelineStatisticFlagBits::eMeshShaderInvocationsEXT
7015     Возвращает "MeshShaderInvocationsEXT"
7016   Ветка QueryPipelineStatisticFlagBits::eClusterCullingShaderInvocationsHUAWEI
7016     Возвращает "ClusterCullingShaderInvocationsHUAWEI"
7017   Ветка default
7017     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981388"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7021 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineBindPoint value)
```

Границы Ctags · строки 7021–7035

```
7023 Выбор ветви — switch ( value )
7025   Ветка PipelineBindPoint::eGraphics
7025     Возвращает "Graphics"
7026   Ветка PipelineBindPoint::eCompute
7026     Возвращает "Compute"
7027   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
7028     Ветка PipelineBindPoint::eExecutionGraphAMDX
7028       Возвращает "ExecutionGraphAMDX"
7030   Ветка PipelineBindPoint::eRayTracingKHR
7030     Возвращает "RayTracingKHR"
7031   Ветка PipelineBindPoint::eSubpassShadingHUAWEI
7031     Возвращает "SubpassShadingHUAWEI"
7032   Ветка PipelineBindPoint::eDataGraphARM
7032     Возвращает "DataGraphARM"
7033   Ветка default
7033     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981389"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7037 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BlendFactor value)
```

Границы Ctags · строки 7037–7062

```
7039 Выбор ветви — switch ( value )
7041   Ветка BlendFactor::eZero
7041     Возвращает "Zero"
7042   Ветка BlendFactor::eOne
7042     Возвращает "One"
7043   Ветка BlendFactor::eSrcColor
7043     Возвращает "SrcColor"
7044   Ветка BlendFactor::eOneMinusSrcColor
7044     Возвращает "OneMinusSrcColor"
7045   Ветка BlendFactor::eDstColor
7045     Возвращает "DstColor"
7046   Ветка BlendFactor::eOneMinusDstColor
7046     Возвращает "OneMinusDstColor"
7047   Ветка BlendFactor::eSrcAlpha
7047     Возвращает "SrcAlpha"
7048   Ветка BlendFactor::eOneMinusSrcAlpha
7048     Возвращает "OneMinusSrcAlpha"
7049   Ветка BlendFactor::eDstAlpha
7049     Возвращает "DstAlpha"
7050   Ветка BlendFactor::eOneMinusDstAlpha
7050     Возвращает "OneMinusDstAlpha"
7051   Ветка BlendFactor::eConstantColor
7051     Возвращает "ConstantColor"
7052   Ветка BlendFactor::eOneMinusConstantColor
7052     Возвращает "OneMinusConstantColor"
7053   Ветка BlendFactor::eConstantAlpha
7053     Возвращает "ConstantAlpha"
7054   Ветка BlendFactor::eOneMinusConstantAlpha
7054     Возвращает "OneMinusConstantAlpha"
7055   Ветка BlendFactor::eSrcAlphaSaturate
7055     Возвращает "SrcAlphaSaturate"
7056   Ветка BlendFactor::eSrc1Color
7056     Возвращает "Src1Color"
7057   Ветка BlendFactor::eOneMinusSrc1Color
7057     Возвращает "OneMinusSrc1Color"
7058   Ветка BlendFactor::eSrc1Alpha
7058     Возвращает "Src1Alpha"
7059   Ветка BlendFactor::eOneMinusSrc1Alpha
7059     Возвращает "OneMinusSrc1Alpha"
7060   Ветка default
7060     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981390"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7064 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BlendOp value)
```

Границы Ctags · строки 7064–7121

```
7066 Выбор ветви — switch ( value )
7068   Ветка BlendOp::eAdd
7068     Возвращает "Add"
7069   Ветка BlendOp::eSubtract
7069     Возвращает "Subtract"
7070   Ветка BlendOp::eReverseSubtract
7070     Возвращает "ReverseSubtract"
7071   Ветка BlendOp::eMin
7071     Возвращает "Min"
7072   Ветка BlendOp::eMax
7072     Возвращает "Max"
7073   Ветка BlendOp::eZeroEXT
7073     Возвращает "ZeroEXT"
7074   Ветка BlendOp::eSrcEXT
7074     Возвращает "SrcEXT"
7075   Ветка BlendOp::eDstEXT
7075     Возвращает "DstEXT"
7076   Ветка BlendOp::eSrcOverEXT
7076     Возвращает "SrcOverEXT"
7077   Ветка BlendOp::eDstOverEXT
7077     Возвращает "DstOverEXT"
7078   Ветка BlendOp::eSrcInEXT
7078     Возвращает "SrcInEXT"
7079   Ветка BlendOp::eDstInEXT
7079     Возвращает "DstInEXT"
7080   Ветка BlendOp::eSrcOutEXT
7080     Возвращает "SrcOutEXT"
7081   Ветка BlendOp::eDstOutEXT
7081     Возвращает "DstOutEXT"
7082   Ветка BlendOp::eSrcAtopEXT
7082     Возвращает "SrcAtopEXT"
7083   Ветка BlendOp::eDstAtopEXT
7083     Возвращает "DstAtopEXT"
7084   Ветка BlendOp::eXorEXT
7084     Возвращает "XorEXT"
7085   Ветка BlendOp::eMultiplyEXT
7085     Возвращает "MultiplyEXT"
7086   Ветка BlendOp::eScreenEXT
7086     Возвращает "ScreenEXT"
7087   Ветка BlendOp::eOverlayEXT
7087     Возвращает "OverlayEXT"
7088   Ветка BlendOp::eDarkenEXT
7088     Возвращает "DarkenEXT"
7089   Ветка BlendOp::eLightenEXT
7089     Возвращает "LightenEXT"
7090   Ветка BlendOp::eColordodgeEXT
7090     Возвращает "ColordodgeEXT"
7091   Ветка BlendOp::eColorburnEXT
7091     Возвращает "ColorburnEXT"
7092   Ветка BlendOp::eHardlightEXT
7092     Возвращает "HardlightEXT"
7093   Ветка BlendOp::eSoftlightEXT
7093     Возвращает "SoftlightEXT"
7094   Ветка BlendOp::eDifferenceEXT
7094     Возвращает "DifferenceEXT"
7095   Ветка BlendOp::eExclusionEXT
7095     Возвращает "ExclusionEXT"
7096   Ветка BlendOp::eInvertEXT
7096     Возвращает "InvertEXT"
7097   Ветка BlendOp::eInvertRgbEXT
7097     Возвращает "InvertRgbEXT"
7098   Ветка BlendOp::eLineardodgeEXT
7098     Возвращает "LineardodgeEXT"
7099   Ветка BlendOp::eLinearburnEXT
7099     Возвращает "LinearburnEXT"
7100   Ветка BlendOp::eVividlightEXT
7100     Возвращает "VividlightEXT"
7101   Ветка BlendOp::eLinearlightEXT
7101     Возвращает "LinearlightEXT"
7102   Ветка BlendOp::ePinlightEXT
7102     Возвращает "PinlightEXT"
7103   Ветка BlendOp::eHardmixEXT
7103     Возвращает "HardmixEXT"
7104   Ветка BlendOp::eHslHueEXT
7104     Возвращает "HslHueEXT"
7105   Ветка BlendOp::eHslSaturationEXT
7105     Возвращает "HslSaturationEXT"
7106   Ветка BlendOp::eHslColorEXT
7106     Возвращает "HslColorEXT"
7107   Ветка BlendOp::eHslLuminosityEXT
7107     Возвращает "HslLuminosityEXT"
7108   Ветка BlendOp::ePlusEXT
7108     Возвращает "PlusEXT"
7109   Ветка BlendOp::ePlusClampedEXT
7109     Возвращает "PlusClampedEXT"
7110   Ветка BlendOp::ePlusClampedAlphaEXT
7110     Возвращает "PlusClampedAlphaEXT"
7111   Ветка BlendOp::ePlusDarkerEXT
7111     Возвращает "PlusDarkerEXT"
7112   Ветка BlendOp::eMinusEXT
7112     Возвращает "MinusEXT"
7113   Ветка BlendOp::eMinusClampedEXT
7113     Возвращает "MinusClampedEXT"
7114   Ветка BlendOp::eContrastEXT
7114     Возвращает "ContrastEXT"
7115   Ветка BlendOp::eInvertOvgEXT
7115     Возвращает "InvertOvgEXT"
7116   Ветка BlendOp::eRedEXT
7116     Возвращает "RedEXT"
7117   Ветка BlendOp::eGreenEXT
7117     Возвращает "GreenEXT"
7118   Ветка BlendOp::eBlueEXT
7118     Возвращает "BlueEXT"
7119   Ветка default
7119     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981391"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7123 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ColorComponentFlagBits value)
```

Границы Ctags · строки 7123–7133

```
7125 Выбор ветви — switch ( value )
7127   Ветка ColorComponentFlagBits::eR
7127     Возвращает "R"
7128   Ветка ColorComponentFlagBits::eG
7128     Возвращает "G"
7129   Ветка ColorComponentFlagBits::eB
7129     Возвращает "B"
7130   Ветка ColorComponentFlagBits::eA
7130     Возвращает "A"
7131   Ветка default
7131     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981392"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7135 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CompareOp value)
```

Границы Ctags · строки 7135–7149

```
7137 Выбор ветви — switch ( value )
7139   Ветка CompareOp::eNever
7139     Возвращает "Never"
7140   Ветка CompareOp::eLess
7140     Возвращает "Less"
7141   Ветка CompareOp::eEqual
7141     Возвращает "Equal"
7142   Ветка CompareOp::eLessOrEqual
7142     Возвращает "LessOrEqual"
7143   Ветка CompareOp::eGreater
7143     Возвращает "Greater"
7144   Ветка CompareOp::eNotEqual
7144     Возвращает "NotEqual"
7145   Ветка CompareOp::eGreaterOrEqual
7145     Возвращает "GreaterOrEqual"
7146   Ветка CompareOp::eAlways
7146     Возвращает "Always"
7147   Ветка default
7147     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981393"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7151 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CullModeFlagBits value)
```

Границы Ctags · строки 7151–7161

```
7153 Выбор ветви — switch ( value )
7155   Ветка CullModeFlagBits::eNone
7155     Возвращает "None"
7156   Ветка CullModeFlagBits::eFront
7156     Возвращает "Front"
7157   Ветка CullModeFlagBits::eBack
7157     Возвращает "Back"
7158   Ветка CullModeFlagBits::eFrontAndBack
7158     Возвращает "FrontAndBack"
7159   Ветка default
7159     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981394"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7163 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DynamicState value)
```

Границы Ctags · строки 7163–7242

```
7165 Выбор ветви — switch ( value )
7167   Ветка DynamicState::eViewport
7167     Возвращает "Viewport"
7168   Ветка DynamicState::eScissor
7168     Возвращает "Scissor"
7169   Ветка DynamicState::eLineWidth
7169     Возвращает "LineWidth"
7170   Ветка DynamicState::eDepthBias
7170     Возвращает "DepthBias"
7171   Ветка DynamicState::eBlendConstants
7171     Возвращает "BlendConstants"
7172   Ветка DynamicState::eDepthBounds
7172     Возвращает "DepthBounds"
7173   Ветка DynamicState::eStencilCompareMask
7173     Возвращает "StencilCompareMask"
7174   Ветка DynamicState::eStencilWriteMask
7174     Возвращает "StencilWriteMask"
7175   Ветка DynamicState::eStencilReference
7175     Возвращает "StencilReference"
7176   Ветка DynamicState::eCullMode
7176     Возвращает "CullMode"
7177   Ветка DynamicState::eFrontFace
7177     Возвращает "FrontFace"
7178   Ветка DynamicState::ePrimitiveTopology
7178     Возвращает "PrimitiveTopology"
7179   Ветка DynamicState::eViewportWithCount
7179     Возвращает "ViewportWithCount"
7180   Ветка DynamicState::eScissorWithCount
7180     Возвращает "ScissorWithCount"
7181   Ветка DynamicState::eVertexInputBindingStride
7181     Возвращает "VertexInputBindingStride"
7182   Ветка DynamicState::eDepthTestEnable
7182     Возвращает "DepthTestEnable"
7183   Ветка DynamicState::eDepthWriteEnable
7183     Возвращает "DepthWriteEnable"
7184   Ветка DynamicState::eDepthCompareOp
7184     Возвращает "DepthCompareOp"
7185   Ветка DynamicState::eDepthBoundsTestEnable
7185     Возвращает "DepthBoundsTestEnable"
7186   Ветка DynamicState::eStencilTestEnable
7186     Возвращает "StencilTestEnable"
7187   Ветка DynamicState::eStencilOp
7187     Возвращает "StencilOp"
7188   Ветка DynamicState::eRasterizerDiscardEnable
7188     Возвращает "RasterizerDiscardEnable"
7189   Ветка DynamicState::eDepthBiasEnable
7189     Возвращает "DepthBiasEnable"
7190   Ветка DynamicState::ePrimitiveRestartEnable
7190     Возвращает "PrimitiveRestartEnable"
7191   Ветка DynamicState::eLineStipple
7191     Возвращает "LineStipple"
7192   Ветка DynamicState::eViewportWScalingNV
7192     Возвращает "ViewportWScalingNV"
7193   Ветка DynamicState::eDiscardRectangleEXT
7193     Возвращает "DiscardRectangleEXT"
7194   Ветка DynamicState::eDiscardRectangleEnableEXT
7194     Возвращает "DiscardRectangleEnableEXT"
7195   Ветка DynamicState::eDiscardRectangleModeEXT
7195     Возвращает "DiscardRectangleModeEXT"
7196   Ветка DynamicState::eSampleLocationsEXT
7196     Возвращает "SampleLocationsEXT"
7197   Ветка DynamicState::eRayTracingPipelineStackSizeKHR
7197     Возвращает "RayTracingPipelineStackSizeKHR"
7198   Ветка DynamicState::eViewportShadingRatePaletteNV
7198     Возвращает "ViewportShadingRatePaletteNV"
7199   Ветка DynamicState::eViewportCoarseSampleOrderNV
7199     Возвращает "ViewportCoarseSampleOrderNV"
7200   Ветка DynamicState::eExclusiveScissorEnableNV
7200     Возвращает "ExclusiveScissorEnableNV"
7201   Ветка DynamicState::eExclusiveScissorNV
7201     Возвращает "ExclusiveScissorNV"
7202   Ветка DynamicState::eFragmentShadingRateKHR
7202     Возвращает "FragmentShadingRateKHR"
7203   Ветка DynamicState::eVertexInputEXT
7203     Возвращает "VertexInputEXT"
7204   Ветка DynamicState::ePatchControlPointsEXT
7204     Возвращает "PatchControlPointsEXT"
7205   Ветка DynamicState::eLogicOpEXT
7205     Возвращает "LogicOpEXT"
7206   Ветка DynamicState::eColorWriteEnableEXT
7206     Возвращает "ColorWriteEnableEXT"
7207   Ветка DynamicState::eDepthClampEnableEXT
7207     Возвращает "DepthClampEnableEXT"
7208   Ветка DynamicState::ePolygonModeEXT
7208     Возвращает "PolygonModeEXT"
7209   Ветка DynamicState::eRasterizationSamplesEXT
7209     Возвращает "RasterizationSamplesEXT"
7210   Ветка DynamicState::eSampleMaskEXT
7210     Возвращает "SampleMaskEXT"
7211   Ветка DynamicState::eAlphaToCoverageEnableEXT
7211     Возвращает "AlphaToCoverageEnableEXT"
7212   Ветка DynamicState::eAlphaToOneEnableEXT
7212     Возвращает "AlphaToOneEnableEXT"
7213   Ветка DynamicState::eLogicOpEnableEXT
7213     Возвращает "LogicOpEnableEXT"
7214   Ветка DynamicState::eColorBlendEnableEXT
7214     Возвращает "ColorBlendEnableEXT"
7215   Ветка DynamicState::eColorBlendEquationEXT
7215     Возвращает "ColorBlendEquationEXT"
7216   Ветка DynamicState::eColorWriteMaskEXT
7216     Возвращает "ColorWriteMaskEXT"
7217   Ветка DynamicState::eTessellationDomainOriginEXT
7217     Возвращает "TessellationDomainOriginEXT"
7218   Ветка DynamicState::eRasterizationStreamEXT
7218     Возвращает "RasterizationStreamEXT"
7219   Ветка DynamicState::eConservativeRasterizationModeEXT
7219     Возвращает "ConservativeRasterizationModeEXT"
7220   Ветка DynamicState::eExtraPrimitiveOverestimationSizeEXT
7220     Возвращает "ExtraPrimitiveOverestimationSizeEXT"
7221   Ветка DynamicState::eDepthClipEnableEXT
7221     Возвращает "DepthClipEnableEXT"
7222   Ветка DynamicState::eSampleLocationsEnableEXT
7222     Возвращает "SampleLocationsEnableEXT"
7223   Ветка DynamicState::eColorBlendAdvancedEXT
7223     Возвращает "ColorBlendAdvancedEXT"
7224   Ветка DynamicState::eProvokingVertexModeEXT
7224     Возвращает "ProvokingVertexModeEXT"
7225   Ветка DynamicState::eLineRasterizationModeEXT
7225     Возвращает "LineRasterizationModeEXT"
7226   Ветка DynamicState::eLineStippleEnableEXT
7226     Возвращает "LineStippleEnableEXT"
7227   Ветка DynamicState::eDepthClipNegativeOneToOneEXT
7227     Возвращает "DepthClipNegativeOneToOneEXT"
7228   Ветка DynamicState::eViewportWScalingEnableNV
7228     Возвращает "ViewportWScalingEnableNV"
7229   Ветка DynamicState::eViewportSwizzleNV
7229     Возвращает "ViewportSwizzleNV"
7230   Ветка DynamicState::eCoverageToColorEnableNV
7230     Возвращает "CoverageToColorEnableNV"
7231   Ветка DynamicState::eCoverageToColorLocationNV
7231     Возвращает "CoverageToColorLocationNV"
7232   Ветка DynamicState::eCoverageModulationModeNV
7232     Возвращает "CoverageModulationModeNV"
7233   Ветка DynamicState::eCoverageModulationTableEnableNV
7233     Возвращает "CoverageModulationTableEnableNV"
7234   Ветка DynamicState::eCoverageModulationTableNV
7234     Возвращает "CoverageModulationTableNV"
7235   Ветка DynamicState::eShadingRateImageEnableNV
7235     Возвращает "ShadingRateImageEnableNV"
7236   Ветка DynamicState::eRepresentativeFragmentTestEnableNV
7236     Возвращает "RepresentativeFragmentTestEnableNV"
7237   Ветка DynamicState::eCoverageReductionModeNV
7237     Возвращает "CoverageReductionModeNV"
7238   Ветка DynamicState::eAttachmentFeedbackLoopEnableEXT
7238     Возвращает "AttachmentFeedbackLoopEnableEXT"
7239   Ветка DynamicState::eDepthClampRangeEXT
7239     Возвращает "DepthClampRangeEXT"
7240   Ветка default
7240     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981395"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7244 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FrontFace value)
```

Границы Ctags · строки 7244–7252

```
7246 Выбор ветви — switch ( value )
7248   Ветка FrontFace::eCounterClockwise
7248     Возвращает "CounterClockwise"
7249   Ветка FrontFace::eClockwise
7249     Возвращает "Clockwise"
7250   Ветка default
7250     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981396"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7254 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(LogicOp value)
```

Границы Ctags · строки 7254–7276

```
7256 Выбор ветви — switch ( value )
7258   Ветка LogicOp::eClear
7258     Возвращает "Clear"
7259   Ветка LogicOp::eAnd
7259     Возвращает "And"
7260   Ветка LogicOp::eAndReverse
7260     Возвращает "AndReverse"
7261   Ветка LogicOp::eCopy
7261     Возвращает "Copy"
7262   Ветка LogicOp::eAndInverted
7262     Возвращает "AndInverted"
7263   Ветка LogicOp::eNoOp
7263     Возвращает "NoOp"
7264   Ветка LogicOp::eXor
7264     Возвращает "Xor"
7265   Ветка LogicOp::eOr
7265     Возвращает "Or"
7266   Ветка LogicOp::eNor
7266     Возвращает "Nor"
7267   Ветка LogicOp::eEquivalent
7267     Возвращает "Equivalent"
7268   Ветка LogicOp::eInvert
7268     Возвращает "Invert"
7269   Ветка LogicOp::eOrReverse
7269     Возвращает "OrReverse"
7270   Ветка LogicOp::eCopyInverted
7270     Возвращает "CopyInverted"
7271   Ветка LogicOp::eOrInverted
7271     Возвращает "OrInverted"
7272   Ветка LogicOp::eNand
7272     Возвращает "Nand"
7273   Ветка LogicOp::eSet
7273     Возвращает "Set"
7274   Ветка default
7274     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981397"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7278 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PolygonMode value)
```

Границы Ctags · строки 7278–7288

```
7280 Выбор ветви — switch ( value )
7282   Ветка PolygonMode::eFill
7282     Возвращает "Fill"
7283   Ветка PolygonMode::eLine
7283     Возвращает "Line"
7284   Ветка PolygonMode::ePoint
7284     Возвращает "Point"
7285   Ветка PolygonMode::eFillRectangleNV
7285     Возвращает "FillRectangleNV"
7286   Ветка default
7286     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981398"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7290 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PrimitiveTopology value)
```

Границы Ctags · строки 7290–7307

```
7292 Выбор ветви — switch ( value )
7294   Ветка PrimitiveTopology::ePointList
7294     Возвращает "PointList"
7295   Ветка PrimitiveTopology::eLineList
7295     Возвращает "LineList"
7296   Ветка PrimitiveTopology::eLineStrip
7296     Возвращает "LineStrip"
7297   Ветка PrimitiveTopology::eTriangleList
7297     Возвращает "TriangleList"
7298   Ветка PrimitiveTopology::eTriangleStrip
7298     Возвращает "TriangleStrip"
7299   Ветка PrimitiveTopology::eTriangleFan
7299     Возвращает "TriangleFan"
7300   Ветка PrimitiveTopology::eLineListWithAdjacency
7300     Возвращает "LineListWithAdjacency"
7301   Ветка PrimitiveTopology::eLineStripWithAdjacency
7301     Возвращает "LineStripWithAdjacency"
7302   Ветка PrimitiveTopology::eTriangleListWithAdjacency
7302     Возвращает "TriangleListWithAdjacency"
7303   Ветка PrimitiveTopology::eTriangleStripWithAdjacency
7303     Возвращает "TriangleStripWithAdjacency"
7304   Ветка PrimitiveTopology::ePatchList
7304     Возвращает "PatchList"
7305   Ветка default
7305     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981399"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7309 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(StencilOp value)
```

Границы Ctags · строки 7309–7323

```
7311 Выбор ветви — switch ( value )
7313   Ветка StencilOp::eKeep
7313     Возвращает "Keep"
7314   Ветка StencilOp::eZero
7314     Возвращает "Zero"
7315   Ветка StencilOp::eReplace
7315     Возвращает "Replace"
7316   Ветка StencilOp::eIncrementAndClamp
7316     Возвращает "IncrementAndClamp"
7317   Ветка StencilOp::eDecrementAndClamp
7317     Возвращает "DecrementAndClamp"
7318   Ветка StencilOp::eInvert
7318     Возвращает "Invert"
7319   Ветка StencilOp::eIncrementAndWrap
7319     Возвращает "IncrementAndWrap"
7320   Ветка StencilOp::eDecrementAndWrap
7320     Возвращает "DecrementAndWrap"
7321   Ветка default
7321     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981400"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7325 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VertexInputRate value)
```

Границы Ctags · строки 7325–7333

```
7327 Выбор ветви — switch ( value )
7329   Ветка VertexInputRate::eVertex
7329     Возвращает "Vertex"
7330   Ветка VertexInputRate::eInstance
7330     Возвращает "Instance"
7331   Ветка default
7331     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981401"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7335 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineColorBlendStateCreateFlagBits value)
```

Границы Ctags · строки 7335–7342

```
7337 Выбор ветви — switch ( value )
7339   Ветка PipelineColorBlendStateCreateFlagBits::eRasterizationOrderAttachmentAccessEXT
7339     Возвращает "RasterizationOrderAttachmentAccessEXT"
7340   Ветка default
7340     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981402"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7344 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineDepthStencilStateCreateFlagBits value)
```

Границы Ctags · строки 7344–7352

```
7346 Выбор ветви — switch ( value )
7348   Ветка PipelineDepthStencilStateCreateFlagBits::eRasterizationOrderAttachmentDepthAccessEXT
7348     Возвращает "RasterizationOrderAttachmentDepthAccessEXT"
7349   Ветка PipelineDepthStencilStateCreateFlagBits::eRasterizationOrderAttachmentStencilAccessEXT
7349     Возвращает "RasterizationOrderAttachmentStencilAccessEXT"
7350   Ветка default
7350     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981403"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7354 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineDynamicStateCreateFlagBits)
```

Границы Ctags · строки 7354–7357

```
7356 Возвращает "(void)"
```

<a id="sym-1981404"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7359 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineInputAssemblyStateCreateFlagBits)
```

Границы Ctags · строки 7359–7362

```
7361 Возвращает "(void)"
```

<a id="sym-1981405"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7364 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineMultisampleStateCreateFlagBits)
```

Границы Ctags · строки 7364–7367

```
7366 Возвращает "(void)"
```

<a id="sym-1981406"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7369 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationStateCreateFlagBits)
```

Границы Ctags · строки 7369–7372

```
7371 Возвращает "(void)"
```

<a id="sym-1981407"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7374 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineTessellationStateCreateFlagBits)
```

Границы Ctags · строки 7374–7377

```
7376 Возвращает "(void)"
```

<a id="sym-1981408"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7379 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineVertexInputStateCreateFlagBits)
```

Границы Ctags · строки 7379–7382

```
7381 Возвращает "(void)"
```

<a id="sym-1981409"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7384 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineViewportStateCreateFlagBits)
```

Границы Ctags · строки 7384–7387

```
7386 Возвращает "(void)"
```

<a id="sym-1981410"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7389 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AttachmentDescriptionFlagBits value)
```

Границы Ctags · строки 7389–7398

```
7391 Выбор ветви — switch ( value )
7393   Ветка AttachmentDescriptionFlagBits::eMayAlias
7393     Возвращает "MayAlias"
7394   Ветка AttachmentDescriptionFlagBits::eResolveSkipTransferFunctionKHR
7394     Возвращает "ResolveSkipTransferFunctionKHR"
7395   Ветка AttachmentDescriptionFlagBits::eResolveEnableTransferFunctionKHR
7395     Возвращает "ResolveEnableTransferFunctionKHR"
7396   Ветка default
7396     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981411"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7400 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AttachmentLoadOp value)
```

Границы Ctags · строки 7400–7410

```
7402 Выбор ветви — switch ( value )
7404   Ветка AttachmentLoadOp::eLoad
7404     Возвращает "Load"
7405   Ветка AttachmentLoadOp::eClear
7405     Возвращает "Clear"
7406   Ветка AttachmentLoadOp::eDontCare
7406     Возвращает "DontCare"
7407   Ветка AttachmentLoadOp::eNone
7407     Возвращает "None"
7408   Ветка default
7408     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981412"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7412 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AttachmentStoreOp value)
```

Границы Ctags · строки 7412–7421

```
7414 Выбор ветви — switch ( value )
7416   Ветка AttachmentStoreOp::eStore
7416     Возвращает "Store"
7417   Ветка AttachmentStoreOp::eDontCare
7417     Возвращает "DontCare"
7418   Ветка AttachmentStoreOp::eNone
7418     Возвращает "None"
7419   Ветка default
7419     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981413"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7423 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FramebufferCreateFlagBits value)
```

Границы Ctags · строки 7423–7430

```
7425 Выбор ветви — switch ( value )
7427   Ветка FramebufferCreateFlagBits::eImageless
7427     Возвращает "Imageless"
7428   Ветка default
7428     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981414"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7432 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RenderPassCreateFlagBits value)
```

Границы Ctags · строки 7432–7440

```
7434 Выбор ветви — switch ( value )
7436   Ветка RenderPassCreateFlagBits::eTransformQCOM
7436     Возвращает "TransformQCOM"
7437   Ветка RenderPassCreateFlagBits::ePerLayerFragmentDensityVALVE
7437     Возвращает "PerLayerFragmentDensityVALVE"
7438   Ветка default
7438     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981415"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7442 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SubpassDescriptionFlagBits value)
```

Границы Ctags · строки 7442–7457

```
7444 Выбор ветви — switch ( value )
7446   Ветка SubpassDescriptionFlagBits::ePerViewAttributesNVX
7446     Возвращает "PerViewAttributesNVX"
7447   Ветка SubpassDescriptionFlagBits::ePerViewPositionXOnlyNVX
7447     Возвращает "PerViewPositionXOnlyNVX"
7448   Ветка SubpassDescriptionFlagBits::eTileShadingApronQCOM
7448     Возвращает "TileShadingApronQCOM"
7449   Ветка SubpassDescriptionFlagBits::eRasterizationOrderAttachmentColorAccessEXT
7449     Возвращает "RasterizationOrderAttachmentColorAccessEXT"
7450   Ветка SubpassDescriptionFlagBits::eRasterizationOrderAttachmentDepthAccessEXT
7450     Возвращает "RasterizationOrderAttachmentDepthAccessEXT"
7451   Ветка SubpassDescriptionFlagBits::eRasterizationOrderAttachmentStencilAccessEXT
7451     Возвращает "RasterizationOrderAttachmentStencilAccessEXT"
7452   Ветка SubpassDescriptionFlagBits::eEnableLegacyDitheringEXT
7452     Возвращает "EnableLegacyDitheringEXT"
7453   Ветка SubpassDescriptionFlagBits::eFragmentRegionEXT
7453     Возвращает "FragmentRegionEXT"
7454   Ветка SubpassDescriptionFlagBits::eCustomResolveEXT
7454     Возвращает "CustomResolveEXT"
7455   Ветка default
7455     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981416"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7459 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(StencilFaceFlagBits value)
```

Границы Ctags · строки 7459–7468

```
7461 Выбор ветви — switch ( value )
7463   Ветка StencilFaceFlagBits::eFront
7463     Возвращает "Front"
7464   Ветка StencilFaceFlagBits::eBack
7464     Возвращает "Back"
7465   Ветка StencilFaceFlagBits::eFrontAndBack
7465     Возвращает "FrontAndBack"
7466   Ветка default
7466     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981417"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7470 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SubpassContents value)
```

Границы Ctags · строки 7470–7479

```
7472 Выбор ветви — switch ( value )
7474   Ветка SubpassContents::eInline
7474     Возвращает "Inline"
7475   Ветка SubpassContents::eSecondaryCommandBuffers
7475     Возвращает "SecondaryCommandBuffers"
7476   Ветка SubpassContents::eInlineAndSecondaryCommandBuffersKHR
7476     Возвращает "InlineAndSecondaryCommandBuffersKHR"
7477   Ветка default
7477     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981418"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7483 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PeerMemoryFeatureFlagBits value)
```

Границы Ctags · строки 7483–7493

```
7485 Выбор ветви — switch ( value )
7487   Ветка PeerMemoryFeatureFlagBits::eCopySrc
7487     Возвращает "CopySrc"
7488   Ветка PeerMemoryFeatureFlagBits::eCopyDst
7488     Возвращает "CopyDst"
7489   Ветка PeerMemoryFeatureFlagBits::eGenericSrc
7489     Возвращает "GenericSrc"
7490   Ветка PeerMemoryFeatureFlagBits::eGenericDst
7490     Возвращает "GenericDst"
7491   Ветка default
7491     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981419"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7495 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MemoryAllocateFlagBits value)
```

Границы Ctags · строки 7495–7505

```
7497 Выбор ветви — switch ( value )
7499   Ветка MemoryAllocateFlagBits::eDeviceMask
7499     Возвращает "DeviceMask"
7500   Ветка MemoryAllocateFlagBits::eDeviceAddress
7500     Возвращает "DeviceAddress"
7501   Ветка MemoryAllocateFlagBits::eDeviceAddressCaptureReplay
7501     Возвращает "DeviceAddressCaptureReplay"
7502   Ветка MemoryAllocateFlagBits::eZeroInitializeEXT
7502     Возвращает "ZeroInitializeEXT"
7503   Ветка default
7503     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981420"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7507 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CommandPoolTrimFlagBits)
```

Границы Ctags · строки 7507–7510

```
7509 Возвращает "(void)"
```

<a id="sym-1981421"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7512 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryHandleTypeFlagBits value)
```

Границы Ctags · строки 7512–7546

```
7514 Выбор ветви — switch ( value )
7516   Ветка ExternalMemoryHandleTypeFlagBits::eOpaqueFd
7516     Возвращает "OpaqueFd"
7517   Ветка ExternalMemoryHandleTypeFlagBits::eOpaqueWin32
7517     Возвращает "OpaqueWin32"
7518   Ветка ExternalMemoryHandleTypeFlagBits::eOpaqueWin32Kmt
7518     Возвращает "OpaqueWin32Kmt"
7519   Ветка ExternalMemoryHandleTypeFlagBits::eD3D11Texture
7519     Возвращает "D3D11Texture"
7520   Ветка ExternalMemoryHandleTypeFlagBits::eD3D11TextureKmt
7520     Возвращает "D3D11TextureKmt"
7521   Ветка ExternalMemoryHandleTypeFlagBits::eD3D12Heap
7521     Возвращает "D3D12Heap"
7522   Ветка ExternalMemoryHandleTypeFlagBits::eD3D12Resource
7522     Возвращает "D3D12Resource"
7523   Ветка ExternalMemoryHandleTypeFlagBits::eDmaBufEXT
7523     Возвращает "DmaBufEXT"
7524   Ветка препроцессора — #if defined( VK_USE_PLATFORM_ANDROID_KHR )
7525     Ветка ExternalMemoryHandleTypeFlagBits::eAndroidHardwareBufferANDROID
7525       Возвращает "AndroidHardwareBufferANDROID"
7527   Ветка ExternalMemoryHandleTypeFlagBits::eHostAllocationEXT
7527     Возвращает "HostAllocationEXT"
7528   Ветка ExternalMemoryHandleTypeFlagBits::eHostMappedForeignMemoryEXT
7528     Возвращает "HostMappedForeignMemoryEXT"
7529   Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
7530     Ветка ExternalMemoryHandleTypeFlagBits::eZirconVmoFUCHSIA
7530       Возвращает "ZirconVmoFUCHSIA"
7532   Ветка ExternalMemoryHandleTypeFlagBits::eRdmaAddressNV
7532     Возвращает "RdmaAddressNV"
7533   Ветка препроцессора — #if defined( VK_USE_PLATFORM_OHOS )
7534     Ветка ExternalMemoryHandleTypeFlagBits::eOhNativeBufferOHOS
7534       Возвращает "OhNativeBufferOHOS"
7536   Ветка препроцессора — #if defined( VK_USE_PLATFORM_SCREEN_QNX )
7537     Ветка ExternalMemoryHandleTypeFlagBits::eScreenBufferQNX
7537       Возвращает "ScreenBufferQNX"
7539   Ветка препроцессора — #if defined( VK_USE_PLATFORM_METAL_EXT )
7540     Ветка ExternalMemoryHandleTypeFlagBits::eMtlbufferEXT
7540       Возвращает "MtlbufferEXT"
7541     Ветка ExternalMemoryHandleTypeFlagBits::eMtltextureEXT
7541       Возвращает "MtltextureEXT"
7542     Ветка ExternalMemoryHandleTypeFlagBits::eMtlheapEXT
7542       Возвращает "MtlheapEXT"
7544   Ветка default
7544     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981422"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7548 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryFeatureFlagBits value)
```

Границы Ctags · строки 7548–7557

```
7550 Выбор ветви — switch ( value )
7552   Ветка ExternalMemoryFeatureFlagBits::eDedicatedOnly
7552     Возвращает "DedicatedOnly"
7553   Ветка ExternalMemoryFeatureFlagBits::eExportable
7553     Возвращает "Exportable"
7554   Ветка ExternalMemoryFeatureFlagBits::eImportable
7554     Возвращает "Importable"
7555   Ветка default
7555     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981423"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7559 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalFenceHandleTypeFlagBits value)
```

Границы Ctags · строки 7559–7569

```
7561 Выбор ветви — switch ( value )
7563   Ветка ExternalFenceHandleTypeFlagBits::eOpaqueFd
7563     Возвращает "OpaqueFd"
7564   Ветка ExternalFenceHandleTypeFlagBits::eOpaqueWin32
7564     Возвращает "OpaqueWin32"
7565   Ветка ExternalFenceHandleTypeFlagBits::eOpaqueWin32Kmt
7565     Возвращает "OpaqueWin32Kmt"
7566   Ветка ExternalFenceHandleTypeFlagBits::eSyncFd
7566     Возвращает "SyncFd"
7567   Ветка default
7567     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981424"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7571 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalFenceFeatureFlagBits value)
```

Границы Ctags · строки 7571–7579

```
7573 Выбор ветви — switch ( value )
7575   Ветка ExternalFenceFeatureFlagBits::eExportable
7575     Возвращает "Exportable"
7576   Ветка ExternalFenceFeatureFlagBits::eImportable
7576     Возвращает "Importable"
7577   Ветка default
7577     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981425"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7581 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FenceImportFlagBits value)
```

Границы Ctags · строки 7581–7588

```
7583 Выбор ветви — switch ( value )
7585   Ветка FenceImportFlagBits::eTemporary
7585     Возвращает "Temporary"
7586   Ветка default
7586     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981426"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7590 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SemaphoreImportFlagBits value)
```

Границы Ctags · строки 7590–7597

```
7592 Выбор ветви — switch ( value )
7594   Ветка SemaphoreImportFlagBits::eTemporary
7594     Возвращает "Temporary"
7595   Ветка default
7595     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981427"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7599 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalSemaphoreHandleTypeFlagBits value)
```

Границы Ctags · строки 7599–7613

```
7601 Выбор ветви — switch ( value )
7603   Ветка ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd
7603     Возвращает "OpaqueFd"
7604   Ветка ExternalSemaphoreHandleTypeFlagBits::eOpaqueWin32
7604     Возвращает "OpaqueWin32"
7605   Ветка ExternalSemaphoreHandleTypeFlagBits::eOpaqueWin32Kmt
7605     Возвращает "OpaqueWin32Kmt"
7606   Ветка ExternalSemaphoreHandleTypeFlagBits::eD3D12Fence
7606     Возвращает "D3D12Fence"
7607   Ветка ExternalSemaphoreHandleTypeFlagBits::eSyncFd
7607     Возвращает "SyncFd"
7608   Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
7609     Ветка ExternalSemaphoreHandleTypeFlagBits::eZirconEventFUCHSIA
7609       Возвращает "ZirconEventFUCHSIA"
7611   Ветка default
7611     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981428"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7615 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalSemaphoreFeatureFlagBits value)
```

Границы Ctags · строки 7615–7623

```
7617 Выбор ветви — switch ( value )
7619   Ветка ExternalSemaphoreFeatureFlagBits::eExportable
7619     Возвращает "Exportable"
7620   Ветка ExternalSemaphoreFeatureFlagBits::eImportable
7620     Возвращает "Importable"
7621   Ветка default
7621     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981429"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7625 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SubgroupFeatureFlagBits value)
```

Границы Ctags · строки 7625–7642

```
7627 Выбор ветви — switch ( value )
7629   Ветка SubgroupFeatureFlagBits::eBasic
7629     Возвращает "Basic"
7630   Ветка SubgroupFeatureFlagBits::eVote
7630     Возвращает "Vote"
7631   Ветка SubgroupFeatureFlagBits::eArithmetic
7631     Возвращает "Arithmetic"
7632   Ветка SubgroupFeatureFlagBits::eBallot
7632     Возвращает "Ballot"
7633   Ветка SubgroupFeatureFlagBits::eShuffle
7633     Возвращает "Shuffle"
7634   Ветка SubgroupFeatureFlagBits::eShuffleRelative
7634     Возвращает "ShuffleRelative"
7635   Ветка SubgroupFeatureFlagBits::eClustered
7635     Возвращает "Clustered"
7636   Ветка SubgroupFeatureFlagBits::eQuad
7636     Возвращает "Quad"
7637   Ветка SubgroupFeatureFlagBits::eRotate
7637     Возвращает "Rotate"
7638   Ветка SubgroupFeatureFlagBits::eRotateClustered
7638     Возвращает "RotateClustered"
7639   Ветка SubgroupFeatureFlagBits::ePartitionedEXT
7639     Возвращает "PartitionedEXT"
7640   Ветка default
7640     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981430"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7644 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorUpdateTemplateType value)
```

Границы Ctags · строки 7644–7652

```
7646 Выбор ветви — switch ( value )
7648   Ветка DescriptorUpdateTemplateType::eDescriptorSet
7648     Возвращает "DescriptorSet"
7649   Ветка DescriptorUpdateTemplateType::ePushDescriptors
7649     Возвращает "PushDescriptors"
7650   Ветка default
7650     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981431"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7654 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorUpdateTemplateCreateFlagBits)
```

Границы Ctags · строки 7654–7657

```
7656 Возвращает "(void)"
```

<a id="sym-1981432"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7659 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SamplerYcbcrModelConversion value)
```

Границы Ctags · строки 7659–7670

```
7661 Выбор ветви — switch ( value )
7663   Ветка SamplerYcbcrModelConversion::eRgbIdentity
7663     Возвращает "RgbIdentity"
7664   Ветка SamplerYcbcrModelConversion::eYcbcrIdentity
7664     Возвращает "YcbcrIdentity"
7665   Ветка SamplerYcbcrModelConversion::eYcbcr709
7665     Возвращает "Ycbcr709"
7666   Ветка SamplerYcbcrModelConversion::eYcbcr601
7666     Возвращает "Ycbcr601"
7667   Ветка SamplerYcbcrModelConversion::eYcbcr2020
7667     Возвращает "Ycbcr2020"
7668   Ветка default
7668     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981433"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7672 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SamplerYcbcrRange value)
```

Границы Ctags · строки 7672–7680

```
7674 Выбор ветви — switch ( value )
7676   Ветка SamplerYcbcrRange::eItuFull
7676     Возвращает "ItuFull"
7677   Ветка SamplerYcbcrRange::eItuNarrow
7677     Возвращает "ItuNarrow"
7678   Ветка default
7678     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981434"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7682 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ChromaLocation value)
```

Границы Ctags · строки 7682–7690

```
7684 Выбор ветви — switch ( value )
7686   Ветка ChromaLocation::eCositedEven
7686     Возвращает "CositedEven"
7687   Ветка ChromaLocation::eMidpoint
7687     Возвращает "Midpoint"
7688   Ветка default
7688     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981435"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7692 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PointClippingBehavior value)
```

Границы Ctags · строки 7692–7700

```
7694 Выбор ветви — switch ( value )
7696   Ветка PointClippingBehavior::eAllClipPlanes
7696     Возвращает "AllClipPlanes"
7697   Ветка PointClippingBehavior::eUserClipPlanesOnly
7697     Возвращает "UserClipPlanesOnly"
7698   Ветка default
7698     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981436"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7702 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(TessellationDomainOrigin value)
```

Границы Ctags · строки 7702–7710

```
7704 Выбор ветви — switch ( value )
7706   Ветка TessellationDomainOrigin::eUpperLeft
7706     Возвращает "UpperLeft"
7707   Ветка TessellationDomainOrigin::eLowerLeft
7707     Возвращает "LowerLeft"
7708   Ветка default
7708     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981437"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7714 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DriverId value)
```

Границы Ctags · строки 7714–7748

```
7716 Выбор ветви — switch ( value )
7718   Ветка DriverId::eAmdProprietary
7718     Возвращает "AmdProprietary"
7719   Ветка DriverId::eAmdOpenSource
7719     Возвращает "AmdOpenSource"
7720   Ветка DriverId::eMesaRadv
7720     Возвращает "MesaRadv"
7721   Ветка DriverId::eNvidiaProprietary
7721     Возвращает "NvidiaProprietary"
7722   Ветка DriverId::eIntelProprietaryWindows
7722     Возвращает "IntelProprietaryWindows"
7723   Ветка DriverId::eIntelOpenSourceMESA
7723     Возвращает "IntelOpenSourceMESA"
7724   Ветка DriverId::eImaginationProprietary
7724     Возвращает "ImaginationProprietary"
7725   Ветка DriverId::eQualcommProprietary
7725     Возвращает "QualcommProprietary"
7726   Ветка DriverId::eArmProprietary
7726     Возвращает "ArmProprietary"
7727   Ветка DriverId::eGoogleSwiftshader
7727     Возвращает "GoogleSwiftshader"
7728   Ветка DriverId::eGgpProprietary
7728     Возвращает "GgpProprietary"
7729   Ветка DriverId::eBroadcomProprietary
7729     Возвращает "BroadcomProprietary"
7730   Ветка DriverId::eMesaLlvmpipe
7730     Возвращает "MesaLlvmpipe"
7731   Ветка DriverId::eMoltenvk
7731     Возвращает "Moltenvk"
7732   Ветка DriverId::eCoreaviProprietary
7732     Возвращает "CoreaviProprietary"
7733   Ветка DriverId::eJuiceProprietary
7733     Возвращает "JuiceProprietary"
7734   Ветка DriverId::eVerisiliconProprietary
7734     Возвращает "VerisiliconProprietary"
7735   Ветка DriverId::eMesaTurnip
7735     Возвращает "MesaTurnip"
7736   Ветка DriverId::eMesaV3Dv
7736     Возвращает "MesaV3Dv"
7737   Ветка DriverId::eMesaPanvk
7737     Возвращает "MesaPanvk"
7738   Ветка DriverId::eSamsungProprietary
7738     Возвращает "SamsungProprietary"
7739   Ветка DriverId::eMesaVenus
7739     Возвращает "MesaVenus"
7740   Ветка DriverId::eMesaDozen
7740     Возвращает "MesaDozen"
7741   Ветка DriverId::eMesaNvk
7741     Возвращает "MesaNvk"
7742   Ветка DriverId::eImaginationOpenSourceMESA
7742     Возвращает "ImaginationOpenSourceMESA"
7743   Ветка DriverId::eMesaHoneykrisp
7743     Возвращает "MesaHoneykrisp"
7744   Ветка DriverId::eVulkanScEmulationOnVulkan
7744     Возвращает "VulkanScEmulationOnVulkan"
7745   Ветка DriverId::eMesaKosmickrisp
7745     Возвращает "MesaKosmickrisp"
7746   Ветка default
7746     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981438"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7750 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SemaphoreType value)
```

Границы Ctags · строки 7750–7758

```
7752 Выбор ветви — switch ( value )
7754   Ветка SemaphoreType::eBinary
7754     Возвращает "Binary"
7755   Ветка SemaphoreType::eTimeline
7755     Возвращает "Timeline"
7756   Ветка default
7756     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981439"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7760 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SemaphoreWaitFlagBits value)
```

Границы Ctags · строки 7760–7767

```
7762 Выбор ветви — switch ( value )
7764   Ветка SemaphoreWaitFlagBits::eAny
7764     Возвращает "Any"
7765   Ветка default
7765     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981440"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7769 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderFloatControlsIndependence value)
```

Границы Ctags · строки 7769–7778

```
7771 Выбор ветви — switch ( value )
7773   Ветка ShaderFloatControlsIndependence::e32BitOnly
7773     Возвращает "32BitOnly"
7774   Ветка ShaderFloatControlsIndependence::eAll
7774     Возвращает "All"
7775   Ветка ShaderFloatControlsIndependence::eNone
7775     Возвращает "None"
7776   Ветка default
7776     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981441"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7780 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorBindingFlagBits value)
```

Границы Ctags · строки 7780–7790

```
7782 Выбор ветви — switch ( value )
7784   Ветка DescriptorBindingFlagBits::eUpdateAfterBind
7784     Возвращает "UpdateAfterBind"
7785   Ветка DescriptorBindingFlagBits::eUpdateUnusedWhilePending
7785     Возвращает "UpdateUnusedWhilePending"
7786   Ветка DescriptorBindingFlagBits::ePartiallyBound
7786     Возвращает "PartiallyBound"
7787   Ветка DescriptorBindingFlagBits::eVariableDescriptorCount
7787     Возвращает "VariableDescriptorCount"
7788   Ветка default
7788     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981442"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7792 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SamplerReductionMode value)
```

Границы Ctags · строки 7792–7802

```
7794 Выбор ветви — switch ( value )
7796   Ветка SamplerReductionMode::eWeightedAverage
7796     Возвращает "WeightedAverage"
7797   Ветка SamplerReductionMode::eMin
7797     Возвращает "Min"
7798   Ветка SamplerReductionMode::eMax
7798     Возвращает "Max"
7799   Ветка SamplerReductionMode::eWeightedAverageRangeclampQCOM
7799     Возвращает "WeightedAverageRangeclampQCOM"
7800   Ветка default
7800     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981443"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7804 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ResolveModeFlagBits value)
```

Границы Ctags · строки 7804–7819

```
7806 Выбор ветви — switch ( value )
7808   Ветка ResolveModeFlagBits::eNone
7808     Возвращает "None"
7809   Ветка ResolveModeFlagBits::eSampleZero
7809     Возвращает "SampleZero"
7810   Ветка ResolveModeFlagBits::eAverage
7810     Возвращает "Average"
7811   Ветка ResolveModeFlagBits::eMin
7811     Возвращает "Min"
7812   Ветка ResolveModeFlagBits::eMax
7812     Возвращает "Max"
7813   Ветка препроцессора — #if defined( VK_USE_PLATFORM_ANDROID_KHR )
7814     Ветка ResolveModeFlagBits::eExternalFormatDownsampleANDROID
7814       Возвращает "ExternalFormatDownsampleANDROID"
7816   Ветка ResolveModeFlagBits::eCustomEXT
7816     Возвращает "CustomEXT"
7817   Ветка default
7817     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981444"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7823 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ToolPurposeFlagBits value)
```

Границы Ctags · строки 7823–7836

```
7825 Выбор ветви — switch ( value )
7827   Ветка ToolPurposeFlagBits::eValidation
7827     Возвращает "Validation"
7828   Ветка ToolPurposeFlagBits::eProfiling
7828     Возвращает "Profiling"
7829   Ветка ToolPurposeFlagBits::eTracing
7829     Возвращает "Tracing"
7830   Ветка ToolPurposeFlagBits::eAdditionalFeatures
7830     Возвращает "AdditionalFeatures"
7831   Ветка ToolPurposeFlagBits::eModifyingFeatures
7831     Возвращает "ModifyingFeatures"
7832   Ветка ToolPurposeFlagBits::eDebugReportingEXT
7832     Возвращает "DebugReportingEXT"
7833   Ветка ToolPurposeFlagBits::eDebugMarkersEXT
7833     Возвращает "DebugMarkersEXT"
7834   Ветка default
7834     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981445"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7838 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PrivateDataSlotCreateFlagBits)
```

Границы Ctags · строки 7838–7841

```
7840 Возвращает "(void)"
```

<a id="sym-1981446"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7843 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineStageFlagBits2 value)
```

Границы Ctags · строки 7843–7895

```
7845 Выбор ветви — switch ( value )
7847   Ветка PipelineStageFlagBits2::eNone
7847     Возвращает "None"
7848   Ветка PipelineStageFlagBits2::eTopOfPipe
7848     Возвращает "TopOfPipe"
7849   Ветка PipelineStageFlagBits2::eDrawIndirect
7849     Возвращает "DrawIndirect"
7850   Ветка PipelineStageFlagBits2::eVertexInput
7850     Возвращает "VertexInput"
7851   Ветка PipelineStageFlagBits2::eVertexShader
7851     Возвращает "VertexShader"
7852   Ветка PipelineStageFlagBits2::eTessellationControlShader
7852     Возвращает "TessellationControlShader"
7853   Ветка PipelineStageFlagBits2::eTessellationEvaluationShader
7853     Возвращает "TessellationEvaluationShader"
7854   Ветка PipelineStageFlagBits2::eGeometryShader
7854     Возвращает "GeometryShader"
7855   Ветка PipelineStageFlagBits2::eFragmentShader
7855     Возвращает "FragmentShader"
7856   Ветка PipelineStageFlagBits2::eEarlyFragmentTests
7856     Возвращает "EarlyFragmentTests"
7857   Ветка PipelineStageFlagBits2::eLateFragmentTests
7857     Возвращает "LateFragmentTests"
7858   Ветка PipelineStageFlagBits2::eColorAttachmentOutput
7858     Возвращает "ColorAttachmentOutput"
7859   Ветка PipelineStageFlagBits2::eComputeShader
7859     Возвращает "ComputeShader"
7860   Ветка PipelineStageFlagBits2::eAllTransfer
7860     Возвращает "AllTransfer"
7861   Ветка PipelineStageFlagBits2::eBottomOfPipe
7861     Возвращает "BottomOfPipe"
7862   Ветка PipelineStageFlagBits2::eHost
7862     Возвращает "Host"
7863   Ветка PipelineStageFlagBits2::eAllGraphics
7863     Возвращает "AllGraphics"
7864   Ветка PipelineStageFlagBits2::eAllCommands
7864     Возвращает "AllCommands"
7865   Ветка PipelineStageFlagBits2::eCopy
7865     Возвращает "Copy"
7866   Ветка PipelineStageFlagBits2::eResolve
7866     Возвращает "Resolve"
7867   Ветка PipelineStageFlagBits2::eBlit
7867     Возвращает "Blit"
7868   Ветка PipelineStageFlagBits2::eClear
7868     Возвращает "Clear"
7869   Ветка PipelineStageFlagBits2::eIndexInput
7869     Возвращает "IndexInput"
7870   Ветка PipelineStageFlagBits2::eVertexAttributeInput
7870     Возвращает "VertexAttributeInput"
7871   Ветка PipelineStageFlagBits2::ePreRasterizationShaders
7871     Возвращает "PreRasterizationShaders"
7872   Ветка PipelineStageFlagBits2::eVideoDecodeKHR
7872     Возвращает "VideoDecodeKHR"
7873   Ветка PipelineStageFlagBits2::eVideoEncodeKHR
7873     Возвращает "VideoEncodeKHR"
7874   Ветка PipelineStageFlagBits2::eTransformFeedbackEXT
7874     Возвращает "TransformFeedbackEXT"
7875   Ветка PipelineStageFlagBits2::eConditionalRenderingEXT
7875     Возвращает "ConditionalRenderingEXT"
7876   Ветка PipelineStageFlagBits2::eCommandPreprocessEXT
7876     Возвращает "CommandPreprocessEXT"
7877   Ветка PipelineStageFlagBits2::eFragmentShadingRateAttachmentKHR
7877     Возвращает "FragmentShadingRateAttachmentKHR"
7878   Ветка PipelineStageFlagBits2::eAccelerationStructureBuildKHR
7878     Возвращает "AccelerationStructureBuildKHR"
7879   Ветка PipelineStageFlagBits2::eRayTracingShaderKHR
7879     Возвращает "RayTracingShaderKHR"
7880   Ветка PipelineStageFlagBits2::eFragmentDensityProcessEXT
7880     Возвращает "FragmentDensityProcessEXT"
7881   Ветка PipelineStageFlagBits2::eTaskShaderEXT
7881     Возвращает "TaskShaderEXT"
7882   Ветка PipelineStageFlagBits2::eMeshShaderEXT
7882     Возвращает "MeshShaderEXT"
7883   Ветка PipelineStageFlagBits2::eSubpassShaderHUAWEI
7883     Возвращает "SubpassShaderHUAWEI"
7884   Ветка PipelineStageFlagBits2::eInvocationMaskHUAWEI
7884     Возвращает "InvocationMaskHUAWEI"
7885   Ветка PipelineStageFlagBits2::eAccelerationStructureCopyKHR
7885     Возвращает "AccelerationStructureCopyKHR"
7886   Ветка PipelineStageFlagBits2::eMicromapBuildEXT
7886     Возвращает "MicromapBuildEXT"
7887   Ветка PipelineStageFlagBits2::eClusterCullingShaderHUAWEI
7887     Возвращает "ClusterCullingShaderHUAWEI"
7888   Ветка PipelineStageFlagBits2::eOpticalFlowNV
7888     Возвращает "OpticalFlowNV"
7889   Ветка PipelineStageFlagBits2::eConvertCooperativeVectorMatrixNV
7889     Возвращает "ConvertCooperativeVectorMatrixNV"
7890   Ветка PipelineStageFlagBits2::eDataGraphARM
7890     Возвращает "DataGraphARM"
7891   Ветка PipelineStageFlagBits2::eCopyIndirectKHR
7891     Возвращает "CopyIndirectKHR"
7892   Ветка PipelineStageFlagBits2::eMemoryDecompressionEXT
7892     Возвращает "MemoryDecompressionEXT"
7893   Ветка default
7893     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981447"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7897 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccessFlagBits2 value)
```

Границы Ctags · строки 7897–7954

```
7899 Выбор ветви — switch ( value )
7901   Ветка AccessFlagBits2::eNone
7901     Возвращает "None"
7902   Ветка AccessFlagBits2::eIndirectCommandRead
7902     Возвращает "IndirectCommandRead"
7903   Ветка AccessFlagBits2::eIndexRead
7903     Возвращает "IndexRead"
7904   Ветка AccessFlagBits2::eVertexAttributeRead
7904     Возвращает "VertexAttributeRead"
7905   Ветка AccessFlagBits2::eUniformRead
7905     Возвращает "UniformRead"
7906   Ветка AccessFlagBits2::eInputAttachmentRead
7906     Возвращает "InputAttachmentRead"
7907   Ветка AccessFlagBits2::eShaderRead
7907     Возвращает "ShaderRead"
7908   Ветка AccessFlagBits2::eShaderWrite
7908     Возвращает "ShaderWrite"
7909   Ветка AccessFlagBits2::eColorAttachmentRead
7909     Возвращает "ColorAttachmentRead"
7910   Ветка AccessFlagBits2::eColorAttachmentWrite
7910     Возвращает "ColorAttachmentWrite"
7911   Ветка AccessFlagBits2::eDepthStencilAttachmentRead
7911     Возвращает "DepthStencilAttachmentRead"
7912   Ветка AccessFlagBits2::eDepthStencilAttachmentWrite
7912     Возвращает "DepthStencilAttachmentWrite"
7913   Ветка AccessFlagBits2::eTransferRead
7913     Возвращает "TransferRead"
7914   Ветка AccessFlagBits2::eTransferWrite
7914     Возвращает "TransferWrite"
7915   Ветка AccessFlagBits2::eHostRead
7915     Возвращает "HostRead"
7916   Ветка AccessFlagBits2::eHostWrite
7916     Возвращает "HostWrite"
7917   Ветка AccessFlagBits2::eMemoryRead
7917     Возвращает "MemoryRead"
7918   Ветка AccessFlagBits2::eMemoryWrite
7918     Возвращает "MemoryWrite"
7919   Ветка AccessFlagBits2::eShaderSampledRead
7919     Возвращает "ShaderSampledRead"
7920   Ветка AccessFlagBits2::eShaderStorageRead
7920     Возвращает "ShaderStorageRead"
7921   Ветка AccessFlagBits2::eShaderStorageWrite
7921     Возвращает "ShaderStorageWrite"
7922   Ветка AccessFlagBits2::eVideoDecodeReadKHR
7922     Возвращает "VideoDecodeReadKHR"
7923   Ветка AccessFlagBits2::eVideoDecodeWriteKHR
7923     Возвращает "VideoDecodeWriteKHR"
7924   Ветка AccessFlagBits2::eSamplerHeapReadEXT
7924     Возвращает "SamplerHeapReadEXT"
7925   Ветка AccessFlagBits2::eResourceHeapReadEXT
7925     Возвращает "ResourceHeapReadEXT"
7926   Ветка AccessFlagBits2::eVideoEncodeReadKHR
7926     Возвращает "VideoEncodeReadKHR"
7927   Ветка AccessFlagBits2::eVideoEncodeWriteKHR
7927     Возвращает "VideoEncodeWriteKHR"
7928   Ветка AccessFlagBits2::eShaderTileAttachmentReadQCOM
7928     Возвращает "ShaderTileAttachmentReadQCOM"
7929   Ветка AccessFlagBits2::eShaderTileAttachmentWriteQCOM
7929     Возвращает "ShaderTileAttachmentWriteQCOM"
7930   Ветка AccessFlagBits2::eTransformFeedbackWriteEXT
7930     Возвращает "TransformFeedbackWriteEXT"
7931   Ветка AccessFlagBits2::eTransformFeedbackCounterReadEXT
7931     Возвращает "TransformFeedbackCounterReadEXT"
7932   Ветка AccessFlagBits2::eTransformFeedbackCounterWriteEXT
7932     Возвращает "TransformFeedbackCounterWriteEXT"
7933   Ветка AccessFlagBits2::eConditionalRenderingReadEXT
7933     Возвращает "ConditionalRenderingReadEXT"
7934   Ветка AccessFlagBits2::eCommandPreprocessReadEXT
7934     Возвращает "CommandPreprocessReadEXT"
7935   Ветка AccessFlagBits2::eCommandPreprocessWriteEXT
7935     Возвращает "CommandPreprocessWriteEXT"
7936   Ветка AccessFlagBits2::eFragmentShadingRateAttachmentReadKHR
7936     Возвращает "FragmentShadingRateAttachmentReadKHR"
7937   Ветка AccessFlagBits2::eAccelerationStructureReadKHR
7937     Возвращает "AccelerationStructureReadKHR"
7938   Ветка AccessFlagBits2::eAccelerationStructureWriteKHR
7938     Возвращает "AccelerationStructureWriteKHR"
7939   Ветка AccessFlagBits2::eFragmentDensityMapReadEXT
7939     Возвращает "FragmentDensityMapReadEXT"
7940   Ветка AccessFlagBits2::eColorAttachmentReadNoncoherentEXT
7940     Возвращает "ColorAttachmentReadNoncoherentEXT"
7941   Ветка AccessFlagBits2::eDescriptorBufferReadEXT
7941     Возвращает "DescriptorBufferReadEXT"
7942   Ветка AccessFlagBits2::eInvocationMaskReadHUAWEI
7942     Возвращает "InvocationMaskReadHUAWEI"
7943   Ветка AccessFlagBits2::eShaderBindingTableReadKHR
7943     Возвращает "ShaderBindingTableReadKHR"
7944   Ветка AccessFlagBits2::eMicromapReadEXT
7944     Возвращает "MicromapReadEXT"
7945   Ветка AccessFlagBits2::eMicromapWriteEXT
7945     Возвращает "MicromapWriteEXT"
7946   Ветка AccessFlagBits2::eOpticalFlowReadNV
7946     Возвращает "OpticalFlowReadNV"
7947   Ветка AccessFlagBits2::eOpticalFlowWriteNV
7947     Возвращает "OpticalFlowWriteNV"
7948   Ветка AccessFlagBits2::eDataGraphReadARM
7948     Возвращает "DataGraphReadARM"
7949   Ветка AccessFlagBits2::eDataGraphWriteARM
7949     Возвращает "DataGraphWriteARM"
7950   Ветка AccessFlagBits2::eMemoryDecompressionReadEXT
7950     Возвращает "MemoryDecompressionReadEXT"
7951   Ветка AccessFlagBits2::eMemoryDecompressionWriteEXT
7951     Возвращает "MemoryDecompressionWriteEXT"
7952   Ветка default
7952     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981448"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7956 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SubmitFlagBits value)
```

Границы Ctags · строки 7956–7963

```
7958 Выбор ветви — switch ( value )
7960   Ветка SubmitFlagBits::eProtected
7960     Возвращает "Protected"
7961   Ветка default
7961     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981449"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 7965 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FormatFeatureFlagBits2 value)
```

Границы Ctags · строки 7965–8026

```
7967 Выбор ветви — switch ( value )
7969   Ветка FormatFeatureFlagBits2::eSampledImage
7969     Возвращает "SampledImage"
7970   Ветка FormatFeatureFlagBits2::eStorageImage
7970     Возвращает "StorageImage"
7971   Ветка FormatFeatureFlagBits2::eStorageImageAtomic
7971     Возвращает "StorageImageAtomic"
7972   Ветка FormatFeatureFlagBits2::eUniformTexelBuffer
7972     Возвращает "UniformTexelBuffer"
7973   Ветка FormatFeatureFlagBits2::eStorageTexelBuffer
7973     Возвращает "StorageTexelBuffer"
7974   Ветка FormatFeatureFlagBits2::eStorageTexelBufferAtomic
7974     Возвращает "StorageTexelBufferAtomic"
7975   Ветка FormatFeatureFlagBits2::eVertexBuffer
7975     Возвращает "VertexBuffer"
7976   Ветка FormatFeatureFlagBits2::eColorAttachment
7976     Возвращает "ColorAttachment"
7977   Ветка FormatFeatureFlagBits2::eColorAttachmentBlend
7977     Возвращает "ColorAttachmentBlend"
7978   Ветка FormatFeatureFlagBits2::eDepthStencilAttachment
7978     Возвращает "DepthStencilAttachment"
7979   Ветка FormatFeatureFlagBits2::eBlitSrc
7979     Возвращает "BlitSrc"
7980   Ветка FormatFeatureFlagBits2::eBlitDst
7980     Возвращает "BlitDst"
7981   Ветка FormatFeatureFlagBits2::eSampledImageFilterLinear
7981     Возвращает "SampledImageFilterLinear"
7982   Ветка FormatFeatureFlagBits2::eTransferSrc
7982     Возвращает "TransferSrc"
7983   Ветка FormatFeatureFlagBits2::eTransferDst
7983     Возвращает "TransferDst"
7984   Ветка FormatFeatureFlagBits2::eSampledImageFilterMinmax
7984     Возвращает "SampledImageFilterMinmax"
7985   Ветка FormatFeatureFlagBits2::eMidpointChromaSamples
7985     Возвращает "MidpointChromaSamples"
7986   Ветка FormatFeatureFlagBits2::eSampledImageYcbcrConversionLinearFilter
7986     Возвращает "SampledImageYcbcrConversionLinearFilter"
7987   Ветка FormatFeatureFlagBits2::eSampledImageYcbcrConversionSeparateReconstructionFilter
7987     Возвращает "SampledImageYcbcrConversionSeparateReconstructionFilter"
7988   Ветка FormatFeatureFlagBits2::eSampledImageYcbcrConversionChromaReconstructionExplicit
7988     Возвращает "SampledImageYcbcrConversionChromaReconstructionExplicit"
7989   Ветка FormatFeatureFlagBits2::eSampledImageYcbcrConversionChromaReconstructionExplicitForceable
7990     Возвращает "SampledImageYcbcrConversionChromaReconstructionExplicitForceable"
7991   Ветка FormatFeatureFlagBits2::eDisjoint
7991     Возвращает "Disjoint"
7992   Ветка FormatFeatureFlagBits2::eCositedChromaSamples
7992     Возвращает "CositedChromaSamples"
7993   Ветка FormatFeatureFlagBits2::eStorageReadWithoutFormat
7993     Возвращает "StorageReadWithoutFormat"
7994   Ветка FormatFeatureFlagBits2::eStorageWriteWithoutFormat
7994     Возвращает "StorageWriteWithoutFormat"
7995   Ветка FormatFeatureFlagBits2::eSampledImageDepthComparison
7995     Возвращает "SampledImageDepthComparison"
7996   Ветка FormatFeatureFlagBits2::eSampledImageFilterCubic
7996     Возвращает "SampledImageFilterCubic"
7997   Ветка FormatFeatureFlagBits2::eHostImageTransfer
7997     Возвращает "HostImageTransfer"
7998   Ветка FormatFeatureFlagBits2::eVideoDecodeOutputKHR
7998     Возвращает "VideoDecodeOutputKHR"
7999   Ветка FormatFeatureFlagBits2::eVideoDecodeDpbKHR
7999     Возвращает "VideoDecodeDpbKHR"
8000   Ветка FormatFeatureFlagBits2::eAccelerationStructureVertexBufferKHR
8000     Возвращает "AccelerationStructureVertexBufferKHR"
8001   Ветка FormatFeatureFlagBits2::eFragmentDensityMapEXT
8001     Возвращает "FragmentDensityMapEXT"
8002   Ветка FormatFeatureFlagBits2::eFragmentShadingRateAttachmentKHR
8002     Возвращает "FragmentShadingRateAttachmentKHR"
8003   Ветка FormatFeatureFlagBits2::eVideoEncodeInputKHR
8003     Возвращает "VideoEncodeInputKHR"
8004   Ветка FormatFeatureFlagBits2::eVideoEncodeDpbKHR
8004     Возвращает "VideoEncodeDpbKHR"
8005   Ветка FormatFeatureFlagBits2::eAccelerationStructureRadiusBufferNV
8005     Возвращает "AccelerationStructureRadiusBufferNV"
8006   Ветка FormatFeatureFlagBits2::eLinearColorAttachmentNV
8006     Возвращает "LinearColorAttachmentNV"
8007   Ветка FormatFeatureFlagBits2::eWeightImageQCOM
8007     Возвращает "WeightImageQCOM"
8008   Ветка FormatFeatureFlagBits2::eWeightSampledImageQCOM
8008     Возвращает "WeightSampledImageQCOM"
8009   Ветка FormatFeatureFlagBits2::eBlockMatchingQCOM
8009     Возвращает "BlockMatchingQCOM"
8010   Ветка FormatFeatureFlagBits2::eBoxFilterSampledQCOM
8010     Возвращает "BoxFilterSampledQCOM"
8011   Ветка FormatFeatureFlagBits2::eTensorShaderARM
8011     Возвращает "TensorShaderARM"
8012   Ветка FormatFeatureFlagBits2::eTensorImageAliasingARM
8012     Возвращает "TensorImageAliasingARM"
8013   Ветка FormatFeatureFlagBits2::eOpticalFlowImageNV
8013     Возвращает "OpticalFlowImageNV"
8014   Ветка FormatFeatureFlagBits2::eOpticalFlowVectorNV
8014     Возвращает "OpticalFlowVectorNV"
8015   Ветка FormatFeatureFlagBits2::eOpticalFlowCostNV
8015     Возвращает "OpticalFlowCostNV"
8016   Ветка FormatFeatureFlagBits2::eTensorDataGraphARM
8016     Возвращает "TensorDataGraphARM"
8017   Ветка FormatFeatureFlagBits2::eCopyImageIndirectDstKHR
8017     Возвращает "CopyImageIndirectDstKHR"
8018   Ветка FormatFeatureFlagBits2::eVideoEncodeQuantizationDeltaMapKHR
8018     Возвращает "VideoEncodeQuantizationDeltaMapKHR"
8019   Ветка FormatFeatureFlagBits2::eVideoEncodeEmphasisMapKHR
8019     Возвращает "VideoEncodeEmphasisMapKHR"
8020   Ветка FormatFeatureFlagBits2::eDepthCopyOnComputeQueueKHR
8020     Возвращает "DepthCopyOnComputeQueueKHR"
8021   Ветка FormatFeatureFlagBits2::eDepthCopyOnTransferQueueKHR
8021     Возвращает "DepthCopyOnTransferQueueKHR"
8022   Ветка FormatFeatureFlagBits2::eStencilCopyOnComputeQueueKHR
8022     Возвращает "StencilCopyOnComputeQueueKHR"
8023   Ветка FormatFeatureFlagBits2::eStencilCopyOnTransferQueueKHR
8023     Возвращает "StencilCopyOnTransferQueueKHR"
8024   Ветка default
8024     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981450"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8028 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCreationFeedbackFlagBits value)
```

Границы Ctags · строки 8028–8037

```
8030 Выбор ветви — switch ( value )
8032   Ветка PipelineCreationFeedbackFlagBits::eValid
8032     Возвращает "Valid"
8033   Ветка PipelineCreationFeedbackFlagBits::eApplicationPipelineCacheHit
8033     Возвращает "ApplicationPipelineCacheHit"
8034   Ветка PipelineCreationFeedbackFlagBits::eBasePipelineAcceleration
8034     Возвращает "BasePipelineAcceleration"
8035   Ветка default
8035     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981451"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8039 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RenderingFlagBits value)
```

Границы Ctags · строки 8039–8054

```
8041 Выбор ветви — switch ( value )
8043   Ветка RenderingFlagBits::eContentsSecondaryCommandBuffers
8043     Возвращает "ContentsSecondaryCommandBuffers"
8044   Ветка RenderingFlagBits::eSuspending
8044     Возвращает "Suspending"
8045   Ветка RenderingFlagBits::eResuming
8045     Возвращает "Resuming"
8046   Ветка RenderingFlagBits::eEnableLegacyDitheringEXT
8046     Возвращает "EnableLegacyDitheringEXT"
8047   Ветка RenderingFlagBits::eContentsInlineKHR
8047     Возвращает "ContentsInlineKHR"
8048   Ветка RenderingFlagBits::ePerLayerFragmentDensityVALVE
8048     Возвращает "PerLayerFragmentDensityVALVE"
8049   Ветка RenderingFlagBits::eFragmentRegionEXT
8049     Возвращает "FragmentRegionEXT"
8050   Ветка RenderingFlagBits::eCustomResolveEXT
8050     Возвращает "CustomResolveEXT"
8051   Ветка RenderingFlagBits::eLocalReadConcurrentAccessControlKHR
8051     Возвращает "LocalReadConcurrentAccessControlKHR"
8052   Ветка default
8052     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981452"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8058 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueueGlobalPriority value)
```

Границы Ctags · строки 8058–8068

```
8060 Выбор ветви — switch ( value )
8062   Ветка QueueGlobalPriority::eLow
8062     Возвращает "Low"
8063   Ветка QueueGlobalPriority::eMedium
8063     Возвращает "Medium"
8064   Ветка QueueGlobalPriority::eHigh
8064     Возвращает "High"
8065   Ветка QueueGlobalPriority::eRealtime
8065     Возвращает "Realtime"
8066   Ветка default
8066     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981453"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8070 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MemoryUnmapFlagBits value)
```

Границы Ctags · строки 8070–8077

```
8072 Выбор ветви — switch ( value )
8074   Ветка MemoryUnmapFlagBits::eReserveEXT
8074     Возвращает "ReserveEXT"
8075   Ветка default
8075     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981454"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8079 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BufferUsageFlagBits2 value)
```

Границы Ctags · строки 8079–8121

```
8081 Выбор ветви — switch ( value )
8083   Ветка BufferUsageFlagBits2::eTransferSrc
8083     Возвращает "TransferSrc"
8084   Ветка BufferUsageFlagBits2::eTransferDst
8084     Возвращает "TransferDst"
8085   Ветка BufferUsageFlagBits2::eUniformTexelBuffer
8085     Возвращает "UniformTexelBuffer"
8086   Ветка BufferUsageFlagBits2::eStorageTexelBuffer
8086     Возвращает "StorageTexelBuffer"
8087   Ветка BufferUsageFlagBits2::eUniformBuffer
8087     Возвращает "UniformBuffer"
8088   Ветка BufferUsageFlagBits2::eStorageBuffer
8088     Возвращает "StorageBuffer"
8089   Ветка BufferUsageFlagBits2::eIndexBuffer
8089     Возвращает "IndexBuffer"
8090   Ветка BufferUsageFlagBits2::eVertexBuffer
8090     Возвращает "VertexBuffer"
8091   Ветка BufferUsageFlagBits2::eIndirectBuffer
8091     Возвращает "IndirectBuffer"
8092   Ветка BufferUsageFlagBits2::eShaderDeviceAddress
8092     Возвращает "ShaderDeviceAddress"
8093   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
8094     Ветка BufferUsageFlagBits2::eExecutionGraphScratchAMDX
8094       Возвращает "ExecutionGraphScratchAMDX"
8096   Ветка BufferUsageFlagBits2::eDescriptorHeapEXT
8096     Возвращает "DescriptorHeapEXT"
8097   Ветка BufferUsageFlagBits2::eConditionalRenderingEXT
8097     Возвращает "ConditionalRenderingEXT"
8098   Ветка BufferUsageFlagBits2::eShaderBindingTableKHR
8098     Возвращает "ShaderBindingTableKHR"
8099   Ветка BufferUsageFlagBits2::eTransformFeedbackBufferEXT
8099     Возвращает "TransformFeedbackBufferEXT"
8100   Ветка BufferUsageFlagBits2::eTransformFeedbackCounterBufferEXT
8100     Возвращает "TransformFeedbackCounterBufferEXT"
8101   Ветка BufferUsageFlagBits2::eVideoDecodeSrcKHR
8101     Возвращает "VideoDecodeSrcKHR"
8102   Ветка BufferUsageFlagBits2::eVideoDecodeDstKHR
8102     Возвращает "VideoDecodeDstKHR"
8103   Ветка BufferUsageFlagBits2::eVideoEncodeDstKHR
8103     Возвращает "VideoEncodeDstKHR"
8104   Ветка BufferUsageFlagBits2::eVideoEncodeSrcKHR
8104     Возвращает "VideoEncodeSrcKHR"
8105   Ветка BufferUsageFlagBits2::eAccelerationStructureBuildInputReadOnlyKHR
8105     Возвращает "AccelerationStructureBuildInputReadOnlyKHR"
8106   Ветка BufferUsageFlagBits2::eAccelerationStructureStorageKHR
8106     Возвращает "AccelerationStructureStorageKHR"
8107   Ветка BufferUsageFlagBits2::eSamplerDescriptorBufferEXT
8107     Возвращает "SamplerDescriptorBufferEXT"
8108   Ветка BufferUsageFlagBits2::eResourceDescriptorBufferEXT
8108     Возвращает "ResourceDescriptorBufferEXT"
8109   Ветка BufferUsageFlagBits2::ePushDescriptorsDescriptorBufferEXT
8109     Возвращает "PushDescriptorsDescriptorBufferEXT"
8110   Ветка BufferUsageFlagBits2::eMicromapBuildInputReadOnlyEXT
8110     Возвращает "MicromapBuildInputReadOnlyEXT"
8111   Ветка BufferUsageFlagBits2::eMicromapStorageEXT
8111     Возвращает "MicromapStorageEXT"
8112   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
8113     Ветка BufferUsageFlagBits2::eCompressedDataDgf1AMDX
8113       Возвращает "CompressedDataDgf1AMDX"
8115   Ветка BufferUsageFlagBits2::eDataGraphForeignDescriptorARM
8115     Возвращает "DataGraphForeignDescriptorARM"
8116   Ветка BufferUsageFlagBits2::eTileMemoryQCOM
8116     Возвращает "TileMemoryQCOM"
8117   Ветка BufferUsageFlagBits2::eMemoryDecompressionEXT
8117     Возвращает "MemoryDecompressionEXT"
8118   Ветка BufferUsageFlagBits2::ePreprocessBufferEXT
8118     Возвращает "PreprocessBufferEXT"
8119   Ветка default
8119     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981455"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8123 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(HostImageCopyFlagBits value)
```

Границы Ctags · строки 8123–8130

```
8125 Выбор ветви — switch ( value )
8127   Ветка HostImageCopyFlagBits::eMemcpy
8127     Возвращает "Memcpy"
8128   Ветка default
8128     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981456"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8132 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCreateFlagBits2 value)
```

Границы Ctags · строки 8132–8180

```
8134 Выбор ветви — switch ( value )
8136   Ветка PipelineCreateFlagBits2::eDisableOptimization
8136     Возвращает "DisableOptimization"
8137   Ветка PipelineCreateFlagBits2::eAllowDerivatives
8137     Возвращает "AllowDerivatives"
8138   Ветка PipelineCreateFlagBits2::eDerivative
8138     Возвращает "Derivative"
8139   Ветка PipelineCreateFlagBits2::eViewIndexFromDeviceIndex
8139     Возвращает "ViewIndexFromDeviceIndex"
8140   Ветка PipelineCreateFlagBits2::eDispatchBase
8140     Возвращает "DispatchBase"
8141   Ветка PipelineCreateFlagBits2::eFailOnPipelineCompileRequired
8141     Возвращает "FailOnPipelineCompileRequired"
8142   Ветка PipelineCreateFlagBits2::eEarlyReturnOnFailure
8142     Возвращает "EarlyReturnOnFailure"
8143   Ветка PipelineCreateFlagBits2::eNoProtectedAccess
8143     Возвращает "NoProtectedAccess"
8144   Ветка PipelineCreateFlagBits2::eProtectedAccessOnly
8144     Возвращает "ProtectedAccessOnly"
8145   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
8146     Ветка PipelineCreateFlagBits2::eExecutionGraphAMDX
8146       Возвращает "ExecutionGraphAMDX"
8148   Ветка PipelineCreateFlagBits2::eDescriptorHeapEXT
8148     Возвращает "DescriptorHeapEXT"
8149   Ветка PipelineCreateFlagBits2::eRayTracingAllowSpheresAndLinearSweptSpheresNV
8149     Возвращает "RayTracingAllowSpheresAndLinearSweptSpheresNV"
8150   Ветка PipelineCreateFlagBits2::eEnableLegacyDitheringEXT
8150     Возвращает "EnableLegacyDitheringEXT"
8151   Ветка PipelineCreateFlagBits2::eDeferCompileNV
8151     Возвращает "DeferCompileNV"
8152   Ветка PipelineCreateFlagBits2::eCaptureStatisticsKHR
8152     Возвращает "CaptureStatisticsKHR"
8153   Ветка PipelineCreateFlagBits2::eCaptureInternalRepresentationsKHR
8153     Возвращает "CaptureInternalRepresentationsKHR"
8154   Ветка PipelineCreateFlagBits2::eLinkTimeOptimizationEXT
8154     Возвращает "LinkTimeOptimizationEXT"
8155   Ветка PipelineCreateFlagBits2::eRetainLinkTimeOptimizationInfoEXT
8155     Возвращает "RetainLinkTimeOptimizationInfoEXT"
8156   Ветка PipelineCreateFlagBits2::eLibraryKHR
8156     Возвращает "LibraryKHR"
8157   Ветка PipelineCreateFlagBits2::eRayTracingSkipTrianglesKHR
8157     Возвращает "RayTracingSkipTrianglesKHR"
8158   Ветка PipelineCreateFlagBits2::eRayTracingSkipAabbsKHR
8158     Возвращает "RayTracingSkipAabbsKHR"
8159   Ветка PipelineCreateFlagBits2::eRayTracingNoNullAnyHitShadersKHR
8159     Возвращает "RayTracingNoNullAnyHitShadersKHR"
8160   Ветка PipelineCreateFlagBits2::eRayTracingNoNullClosestHitShadersKHR
8160     Возвращает "RayTracingNoNullClosestHitShadersKHR"
8161   Ветка PipelineCreateFlagBits2::eRayTracingNoNullMissShadersKHR
8161     Возвращает "RayTracingNoNullMissShadersKHR"
8162   Ветка PipelineCreateFlagBits2::eRayTracingNoNullIntersectionShadersKHR
8162     Возвращает "RayTracingNoNullIntersectionShadersKHR"
8163   Ветка PipelineCreateFlagBits2::eRayTracingShaderGroupHandleCaptureReplayKHR
8163     Возвращает "RayTracingShaderGroupHandleCaptureReplayKHR"
8164   Ветка PipelineCreateFlagBits2::eIndirectBindableNV
8164     Возвращает "IndirectBindableNV"
8165   Ветка PipelineCreateFlagBits2::eRayTracingAllowMotionNV
8165     Возвращает "RayTracingAllowMotionNV"
8166   Ветка PipelineCreateFlagBits2::eRenderingFragmentShadingRateAttachmentKHR
8166     Возвращает "RenderingFragmentShadingRateAttachmentKHR"
8167   Ветка PipelineCreateFlagBits2::eRenderingFragmentDensityMapAttachmentEXT
8167     Возвращает "RenderingFragmentDensityMapAttachmentEXT"
8168   Ветка PipelineCreateFlagBits2::eRayTracingOpacityMicromapEXT
8168     Возвращает "RayTracingOpacityMicromapEXT"
8169   Ветка PipelineCreateFlagBits2::eColorAttachmentFeedbackLoopEXT
8169     Возвращает "ColorAttachmentFeedbackLoopEXT"
8170   Ветка PipelineCreateFlagBits2::eDepthStencilAttachmentFeedbackLoopEXT
8170     Возвращает "DepthStencilAttachmentFeedbackLoopEXT"
8171   Ветка PipelineCreateFlagBits2::eRayTracingDisplacementMicromapNV
8171     Возвращает "RayTracingDisplacementMicromapNV"
8172   Ветка PipelineCreateFlagBits2::eDescriptorBufferEXT
8172     Возвращает "DescriptorBufferEXT"
8173   Ветка PipelineCreateFlagBits2::eDisallowOpacityMicromapARM
8173     Возвращает "DisallowOpacityMicromapARM"
8174   Ветка PipelineCreateFlagBits2::eCaptureDataKHR
8174     Возвращает "CaptureDataKHR"
8175   Ветка PipelineCreateFlagBits2::eIndirectBindableEXT
8175     Возвращает "IndirectBindableEXT"
8176   Ветка PipelineCreateFlagBits2::ePerLayerFragmentDensityVALVE
8176     Возвращает "PerLayerFragmentDensityVALVE"
8177   Ветка PipelineCreateFlagBits2::e64BitIndexingEXT
8177     Возвращает "64BitIndexingEXT"
8178   Ветка default
8178     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981457"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8182 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRobustnessBufferBehavior value)
```

Границы Ctags · строки 8182–8192

```
8184 Выбор ветви — switch ( value )
8186   Ветка PipelineRobustnessBufferBehavior::eDeviceDefault
8186     Возвращает "DeviceDefault"
8187   Ветка PipelineRobustnessBufferBehavior::eDisabled
8187     Возвращает "Disabled"
8188   Ветка PipelineRobustnessBufferBehavior::eRobustBufferAccess
8188     Возвращает "RobustBufferAccess"
8189   Ветка PipelineRobustnessBufferBehavior::eRobustBufferAccess2
8189     Возвращает "RobustBufferAccess2"
8190   Ветка default
8190     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981458"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8194 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRobustnessImageBehavior value)
```

Границы Ctags · строки 8194–8204

```
8196 Выбор ветви — switch ( value )
8198   Ветка PipelineRobustnessImageBehavior::eDeviceDefault
8198     Возвращает "DeviceDefault"
8199   Ветка PipelineRobustnessImageBehavior::eDisabled
8199     Возвращает "Disabled"
8200   Ветка PipelineRobustnessImageBehavior::eRobustImageAccess
8200     Возвращает "RobustImageAccess"
8201   Ветка PipelineRobustnessImageBehavior::eRobustImageAccess2
8201     Возвращает "RobustImageAccess2"
8202   Ветка default
8202     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981459"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8206 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(LineRasterizationMode value)
```

Границы Ctags · строки 8206–8216

```
8208 Выбор ветви — switch ( value )
8210   Ветка LineRasterizationMode::eDefault
8210     Возвращает "Default"
8211   Ветка LineRasterizationMode::eRectangular
8211     Возвращает "Rectangular"
8212   Ветка LineRasterizationMode::eBresenham
8212     Возвращает "Bresenham"
8213   Ветка LineRasterizationMode::eRectangularSmooth
8213     Возвращает "RectangularSmooth"
8214   Ветка default
8214     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981460"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8220 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SurfaceTransformFlagBitsKHR value)
```

Границы Ctags · строки 8220–8235

```
8222 Выбор ветви — switch ( value )
8224   Ветка SurfaceTransformFlagBitsKHR::eIdentity
8224     Возвращает "Identity"
8225   Ветка SurfaceTransformFlagBitsKHR::eRotate90
8225     Возвращает "Rotate90"
8226   Ветка SurfaceTransformFlagBitsKHR::eRotate180
8226     Возвращает "Rotate180"
8227   Ветка SurfaceTransformFlagBitsKHR::eRotate270
8227     Возвращает "Rotate270"
8228   Ветка SurfaceTransformFlagBitsKHR::eHorizontalMirror
8228     Возвращает "HorizontalMirror"
8229   Ветка SurfaceTransformFlagBitsKHR::eHorizontalMirrorRotate90
8229     Возвращает "HorizontalMirrorRotate90"
8230   Ветка SurfaceTransformFlagBitsKHR::eHorizontalMirrorRotate180
8230     Возвращает "HorizontalMirrorRotate180"
8231   Ветка SurfaceTransformFlagBitsKHR::eHorizontalMirrorRotate270
8231     Возвращает "HorizontalMirrorRotate270"
8232   Ветка SurfaceTransformFlagBitsKHR::eInherit
8232     Возвращает "Inherit"
8233   Ветка default
8233     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981461"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8237 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PresentModeKHR value)
```

Границы Ctags · строки 8237–8250

```
8239 Выбор ветви — switch ( value )
8241   Ветка PresentModeKHR::eImmediate
8241     Возвращает "Immediate"
8242   Ветка PresentModeKHR::eMailbox
8242     Возвращает "Mailbox"
8243   Ветка PresentModeKHR::eFifo
8243     Возвращает "Fifo"
8244   Ветка PresentModeKHR::eFifoRelaxed
8244     Возвращает "FifoRelaxed"
8245   Ветка PresentModeKHR::eSharedDemandRefresh
8245     Возвращает "SharedDemandRefresh"
8246   Ветка PresentModeKHR::eSharedContinuousRefresh
8246     Возвращает "SharedContinuousRefresh"
8247   Ветка PresentModeKHR::eFifoLatestReady
8247     Возвращает "FifoLatestReady"
8248   Ветка default
8248     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981462"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8252 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ColorSpaceKHR value)
```

Границы Ctags · строки 8252–8274

```
8254 Выбор ветви — switch ( value )
8256   Ветка ColorSpaceKHR::eSrgbNonlinear
8256     Возвращает "SrgbNonlinear"
8257   Ветка ColorSpaceKHR::eDisplayP3NonlinearEXT
8257     Возвращает "DisplayP3NonlinearEXT"
8258   Ветка ColorSpaceKHR::eExtendedSrgbLinearEXT
8258     Возвращает "ExtendedSrgbLinearEXT"
8259   Ветка ColorSpaceKHR::eDisplayP3LinearEXT
8259     Возвращает "DisplayP3LinearEXT"
8260   Ветка ColorSpaceKHR::eDciP3NonlinearEXT
8260     Возвращает "DciP3NonlinearEXT"
8261   Ветка ColorSpaceKHR::eBt709LinearEXT
8261     Возвращает "Bt709LinearEXT"
8262   Ветка ColorSpaceKHR::eBt709NonlinearEXT
8262     Возвращает "Bt709NonlinearEXT"
8263   Ветка ColorSpaceKHR::eBt2020LinearEXT
8263     Возвращает "Bt2020LinearEXT"
8264   Ветка ColorSpaceKHR::eHdr10St2084EXT
8264     Возвращает "Hdr10St2084EXT"
8265   Ветка ColorSpaceKHR::eDolbyvisionEXT
8265     Возвращает "DolbyvisionEXT"
8266   Ветка ColorSpaceKHR::eHdr10HlgEXT
8266     Возвращает "Hdr10HlgEXT"
8267   Ветка ColorSpaceKHR::eAdobergbLinearEXT
8267     Возвращает "AdobergbLinearEXT"
8268   Ветка ColorSpaceKHR::eAdobergbNonlinearEXT
8268     Возвращает "AdobergbNonlinearEXT"
8269   Ветка ColorSpaceKHR::ePassThroughEXT
8269     Возвращает "PassThroughEXT"
8270   Ветка ColorSpaceKHR::eExtendedSrgbNonlinearEXT
8270     Возвращает "ExtendedSrgbNonlinearEXT"
8271   Ветка ColorSpaceKHR::eDisplayNativeAMD
8271     Возвращает "DisplayNativeAMD"
8272   Ветка default
8272     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981463"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8276 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CompositeAlphaFlagBitsKHR value)
```

Границы Ctags · строки 8276–8286

```
8278 Выбор ветви — switch ( value )
8280   Ветка CompositeAlphaFlagBitsKHR::eOpaque
8280     Возвращает "Opaque"
8281   Ветка CompositeAlphaFlagBitsKHR::ePreMultiplied
8281     Возвращает "PreMultiplied"
8282   Ветка CompositeAlphaFlagBitsKHR::ePostMultiplied
8282     Возвращает "PostMultiplied"
8283   Ветка CompositeAlphaFlagBitsKHR::eInherit
8283     Возвращает "Inherit"
8284   Ветка default
8284     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981464"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8290 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SwapchainCreateFlagBitsKHR value)
```

Границы Ctags · строки 8290–8303

```
8292 Выбор ветви — switch ( value )
8294   Ветка SwapchainCreateFlagBitsKHR::eSplitInstanceBindRegions
8294     Возвращает "SplitInstanceBindRegions"
8295   Ветка SwapchainCreateFlagBitsKHR::eProtected
8295     Возвращает "Protected"
8296   Ветка SwapchainCreateFlagBitsKHR::eMutableFormat
8296     Возвращает "MutableFormat"
8297   Ветка SwapchainCreateFlagBitsKHR::ePresentTimingEXT
8297     Возвращает "PresentTimingEXT"
8298   Ветка SwapchainCreateFlagBitsKHR::ePresentId2
8298     Возвращает "PresentId2"
8299   Ветка SwapchainCreateFlagBitsKHR::ePresentWait2
8299     Возвращает "PresentWait2"
8300   Ветка SwapchainCreateFlagBitsKHR::eDeferredMemoryAllocation
8300     Возвращает "DeferredMemoryAllocation"
8301   Ветка default
8301     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981465"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8305 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceGroupPresentModeFlagBitsKHR value)
```

Границы Ctags · строки 8305–8315

```
8307 Выбор ветви — switch ( value )
8309   Ветка DeviceGroupPresentModeFlagBitsKHR::eLocal
8309     Возвращает "Local"
8310   Ветка DeviceGroupPresentModeFlagBitsKHR::eRemote
8310     Возвращает "Remote"
8311   Ветка DeviceGroupPresentModeFlagBitsKHR::eSum
8311     Возвращает "Sum"
8312   Ветка DeviceGroupPresentModeFlagBitsKHR::eLocalMultiDevice
8312     Возвращает "LocalMultiDevice"
8313   Ветка default
8313     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981466"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8319 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplayPlaneAlphaFlagBitsKHR value)
```

Границы Ctags · строки 8319–8329

```
8321 Выбор ветви — switch ( value )
8323   Ветка DisplayPlaneAlphaFlagBitsKHR::eOpaque
8323     Возвращает "Opaque"
8324   Ветка DisplayPlaneAlphaFlagBitsKHR::eGlobal
8324     Возвращает "Global"
8325   Ветка DisplayPlaneAlphaFlagBitsKHR::ePerPixel
8325     Возвращает "PerPixel"
8326   Ветка DisplayPlaneAlphaFlagBitsKHR::ePerPixelPremultiplied
8326     Возвращает "PerPixelPremultiplied"
8327   Ветка default
8327     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981467"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8331 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplayModeCreateFlagBitsKHR)
```

Границы Ctags · строки 8331–8334

```
8333 Возвращает "(void)"
```

<a id="sym-1981468"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8336 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplaySurfaceCreateFlagBitsKHR)
```

Границы Ctags · строки 8336–8339

```
8338 Возвращает "(void)"
```

<a id="sym-1981469"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8344 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(XlibSurfaceCreateFlagBitsKHR)
```

Границы Ctags · строки 8344–8347

```
8346 Возвращает "(void)"
```

<a id="sym-1981470"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8353 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(XcbSurfaceCreateFlagBitsKHR)
```

Границы Ctags · строки 8353–8356

```
8355 Возвращает "(void)"
```

<a id="sym-1981471"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8362 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(WaylandSurfaceCreateFlagBitsKHR)
```

Границы Ctags · строки 8362–8365

```
8364 Возвращает "(void)"
```

<a id="sym-1981472"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8371 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AndroidSurfaceCreateFlagBitsKHR)
```

Границы Ctags · строки 8371–8374

```
8373 Возвращает "(void)"
```

<a id="sym-1981473"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8380 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(Win32SurfaceCreateFlagBitsKHR)
```

Границы Ctags · строки 8380–8383

```
8382 Возвращает "(void)"
```

<a id="sym-1981474"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8388 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugReportFlagBitsEXT value)
```

Границы Ctags · строки 8388–8399

```
8390 Выбор ветви — switch ( value )
8392   Ветка DebugReportFlagBitsEXT::eInformation
8392     Возвращает "Information"
8393   Ветка DebugReportFlagBitsEXT::eWarning
8393     Возвращает "Warning"
8394   Ветка DebugReportFlagBitsEXT::ePerformanceWarning
8394     Возвращает "PerformanceWarning"
8395   Ветка DebugReportFlagBitsEXT::eError
8395     Возвращает "Error"
8396   Ветка DebugReportFlagBitsEXT::eDebug
8396     Возвращает "Debug"
8397   Ветка default
8397     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981475"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8401 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugReportObjectTypeEXT value)
```

Границы Ctags · строки 8401–8452

```
8403 Выбор ветви — switch ( value )
8405   Ветка DebugReportObjectTypeEXT::eUnknown
8405     Возвращает "Unknown"
8406   Ветка DebugReportObjectTypeEXT::eInstance
8406     Возвращает "Instance"
8407   Ветка DebugReportObjectTypeEXT::ePhysicalDevice
8407     Возвращает "PhysicalDevice"
8408   Ветка DebugReportObjectTypeEXT::eDevice
8408     Возвращает "Device"
8409   Ветка DebugReportObjectTypeEXT::eQueue
8409     Возвращает "Queue"
8410   Ветка DebugReportObjectTypeEXT::eSemaphore
8410     Возвращает "Semaphore"
8411   Ветка DebugReportObjectTypeEXT::eCommandBuffer
8411     Возвращает "CommandBuffer"
8412   Ветка DebugReportObjectTypeEXT::eFence
8412     Возвращает "Fence"
8413   Ветка DebugReportObjectTypeEXT::eDeviceMemory
8413     Возвращает "DeviceMemory"
8414   Ветка DebugReportObjectTypeEXT::eBuffer
8414     Возвращает "Buffer"
8415   Ветка DebugReportObjectTypeEXT::eImage
8415     Возвращает "Image"
8416   Ветка DebugReportObjectTypeEXT::eEvent
8416     Возвращает "Event"
8417   Ветка DebugReportObjectTypeEXT::eQueryPool
8417     Возвращает "QueryPool"
8418   Ветка DebugReportObjectTypeEXT::eBufferView
8418     Возвращает "BufferView"
8419   Ветка DebugReportObjectTypeEXT::eImageView
8419     Возвращает "ImageView"
8420   Ветка DebugReportObjectTypeEXT::eShaderModule
8420     Возвращает "ShaderModule"
8421   Ветка DebugReportObjectTypeEXT::ePipelineCache
8421     Возвращает "PipelineCache"
8422   Ветка DebugReportObjectTypeEXT::ePipelineLayout
8422     Возвращает "PipelineLayout"
8423   Ветка DebugReportObjectTypeEXT::eRenderPass
8423     Возвращает "RenderPass"
8424   Ветка DebugReportObjectTypeEXT::ePipeline
8424     Возвращает "Pipeline"
8425   Ветка DebugReportObjectTypeEXT::eDescriptorSetLayout
8425     Возвращает "DescriptorSetLayout"
8426   Ветка DebugReportObjectTypeEXT::eSampler
8426     Возвращает "Sampler"
8427   Ветка DebugReportObjectTypeEXT::eDescriptorPool
8427     Возвращает "DescriptorPool"
8428   Ветка DebugReportObjectTypeEXT::eDescriptorSet
8428     Возвращает "DescriptorSet"
8429   Ветка DebugReportObjectTypeEXT::eFramebuffer
8429     Возвращает "Framebuffer"
8430   Ветка DebugReportObjectTypeEXT::eCommandPool
8430     Возвращает "CommandPool"
8431   Ветка DebugReportObjectTypeEXT::eSurfaceKHR
8431     Возвращает "SurfaceKHR"
8432   Ветка DebugReportObjectTypeEXT::eSwapchainKHR
8432     Возвращает "SwapchainKHR"
8433   Ветка DebugReportObjectTypeEXT::eDebugReportCallbackEXT
8433     Возвращает "DebugReportCallbackEXT"
8434   Ветка DebugReportObjectTypeEXT::eDisplayKHR
8434     Возвращает "DisplayKHR"
8435   Ветка DebugReportObjectTypeEXT::eDisplayModeKHR
8435     Возвращает "DisplayModeKHR"
8436   Ветка DebugReportObjectTypeEXT::eValidationCacheEXT
8436     Возвращает "ValidationCacheEXT"
8437   Ветка DebugReportObjectTypeEXT::eSamplerYcbcrConversion
8437     Возвращает "SamplerYcbcrConversion"
8438   Ветка DebugReportObjectTypeEXT::eDescriptorUpdateTemplate
8438     Возвращает "DescriptorUpdateTemplate"
8439   Ветка DebugReportObjectTypeEXT::eCuModuleNVX
8439     Возвращает "CuModuleNVX"
8440   Ветка DebugReportObjectTypeEXT::eCuFunctionNVX
8440     Возвращает "CuFunctionNVX"
8441   Ветка DebugReportObjectTypeEXT::eAccelerationStructureKHR
8441     Возвращает "AccelerationStructureKHR"
8442   Ветка DebugReportObjectTypeEXT::eAccelerationStructureNV
8442     Возвращает "AccelerationStructureNV"
8443   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
8444     Ветка DebugReportObjectTypeEXT::eCudaModuleNV
8444       Возвращает "CudaModuleNV"
8445     Ветка DebugReportObjectTypeEXT::eCudaFunctionNV
8445       Возвращает "CudaFunctionNV"
8447   Ветка препроцессора — #if defined( VK_USE_PLATFORM_FUCHSIA )
8448     Ветка DebugReportObjectTypeEXT::eBufferCollectionFUCHSIA
8448       Возвращает "BufferCollectionFUCHSIA"
8450   Ветка default
8450     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981476"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8456 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RasterizationOrderAMD value)
```

Границы Ctags · строки 8456–8464

```
8458 Выбор ветви — switch ( value )
8460   Ветка RasterizationOrderAMD::eStrict
8460     Возвращает "Strict"
8461   Ветка RasterizationOrderAMD::eRelaxed
8461     Возвращает "Relaxed"
8462   Ветка default
8462     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981477"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8468 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoCodecOperationFlagBitsKHR value)
```

Границы Ctags · строки 8468–8482

```
8470 Выбор ветви — switch ( value )
8472   Ветка VideoCodecOperationFlagBitsKHR::eNone
8472     Возвращает "None"
8473   Ветка VideoCodecOperationFlagBitsKHR::eEncodeH264
8473     Возвращает "EncodeH264"
8474   Ветка VideoCodecOperationFlagBitsKHR::eEncodeH265
8474     Возвращает "EncodeH265"
8475   Ветка VideoCodecOperationFlagBitsKHR::eDecodeH264
8475     Возвращает "DecodeH264"
8476   Ветка VideoCodecOperationFlagBitsKHR::eDecodeH265
8476     Возвращает "DecodeH265"
8477   Ветка VideoCodecOperationFlagBitsKHR::eDecodeAv1
8477     Возвращает "DecodeAv1"
8478   Ветка VideoCodecOperationFlagBitsKHR::eEncodeAv1
8478     Возвращает "EncodeAv1"
8479   Ветка VideoCodecOperationFlagBitsKHR::eDecodeVp9
8479     Возвращает "DecodeVp9"
8480   Ветка default
8480     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981478"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8484 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoChromaSubsamplingFlagBitsKHR value)
```

Границы Ctags · строки 8484–8495

```
8486 Выбор ветви — switch ( value )
8488   Ветка VideoChromaSubsamplingFlagBitsKHR::eInvalid
8488     Возвращает "Invalid"
8489   Ветка VideoChromaSubsamplingFlagBitsKHR::eMonochrome
8489     Возвращает "Monochrome"
8490   Ветка VideoChromaSubsamplingFlagBitsKHR::e420
8490     Возвращает "420"
8491   Ветка VideoChromaSubsamplingFlagBitsKHR::e422
8491     Возвращает "422"
8492   Ветка VideoChromaSubsamplingFlagBitsKHR::e444
8492     Возвращает "444"
8493   Ветка default
8493     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981479"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8497 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoComponentBitDepthFlagBitsKHR value)
```

Границы Ctags · строки 8497–8507

```
8499 Выбор ветви — switch ( value )
8501   Ветка VideoComponentBitDepthFlagBitsKHR::eInvalid
8501     Возвращает "Invalid"
8502   Ветка VideoComponentBitDepthFlagBitsKHR::e8
8502     Возвращает "8"
8503   Ветка VideoComponentBitDepthFlagBitsKHR::e10
8503     Возвращает "10"
8504   Ветка VideoComponentBitDepthFlagBitsKHR::e12
8504     Возвращает "12"
8505   Ветка default
8505     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981480"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8509 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoCapabilityFlagBitsKHR value)
```

Границы Ctags · строки 8509–8517

```
8511 Выбор ветви — switch ( value )
8513   Ветка VideoCapabilityFlagBitsKHR::eProtectedContent
8513     Возвращает "ProtectedContent"
8514   Ветка VideoCapabilityFlagBitsKHR::eSeparateReferenceImages
8514     Возвращает "SeparateReferenceImages"
8515   Ветка default
8515     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981481"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8519 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoSessionCreateFlagBitsKHR value)
```

Границы Ctags · строки 8519–8531

```
8521 Выбор ветви — switch ( value )
8523   Ветка VideoSessionCreateFlagBitsKHR::eProtectedContent
8523     Возвращает "ProtectedContent"
8524   Ветка VideoSessionCreateFlagBitsKHR::eAllowEncodeParameterOptimizations
8524     Возвращает "AllowEncodeParameterOptimizations"
8525   Ветка VideoSessionCreateFlagBitsKHR::eInlineQueries
8525     Возвращает "InlineQueries"
8526   Ветка VideoSessionCreateFlagBitsKHR::eAllowEncodeQuantizationDeltaMap
8526     Возвращает "AllowEncodeQuantizationDeltaMap"
8527   Ветка VideoSessionCreateFlagBitsKHR::eAllowEncodeEmphasisMap
8527     Возвращает "AllowEncodeEmphasisMap"
8528   Ветка VideoSessionCreateFlagBitsKHR::eInlineSessionParameters
8528     Возвращает "InlineSessionParameters"
8529   Ветка default
8529     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981482"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8533 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoCodingControlFlagBitsKHR value)
```

Границы Ctags · строки 8533–8542

```
8535 Выбор ветви — switch ( value )
8537   Ветка VideoCodingControlFlagBitsKHR::eReset
8537     Возвращает "Reset"
8538   Ветка VideoCodingControlFlagBitsKHR::eEncodeRateControl
8538     Возвращает "EncodeRateControl"
8539   Ветка VideoCodingControlFlagBitsKHR::eEncodeQualityLevel
8539     Возвращает "EncodeQualityLevel"
8540   Ветка default
8540     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981483"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8544 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueryResultStatusKHR value)
```

Границы Ctags · строки 8544–8554

```
8546 Выбор ветви — switch ( value )
8548   Ветка QueryResultStatusKHR::eError
8548     Возвращает "Error"
8549   Ветка QueryResultStatusKHR::eNotReady
8549     Возвращает "NotReady"
8550   Ветка QueryResultStatusKHR::eComplete
8550     Возвращает "Complete"
8551   Ветка QueryResultStatusKHR::eInsufficientBitstreamBufferRange
8551     Возвращает "InsufficientBitstreamBufferRange"
8552   Ветка default
8552     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981484"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8556 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoSessionParametersCreateFlagBitsKHR value)
```

Границы Ctags · строки 8556–8563

```
8558 Выбор ветви — switch ( value )
8560   Ветка VideoSessionParametersCreateFlagBitsKHR::eQuantizationMapCompatible
8560     Возвращает "QuantizationMapCompatible"
8561   Ветка default
8561     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981485"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8565 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoBeginCodingFlagBitsKHR)
```

Границы Ctags · строки 8565–8568

```
8567 Возвращает "(void)"
```

<a id="sym-1981486"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8570 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEndCodingFlagBitsKHR)
```

Границы Ctags · строки 8570–8573

```
8572 Возвращает "(void)"
```

<a id="sym-1981487"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8577 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeCapabilityFlagBitsKHR value)
```

Границы Ctags · строки 8577–8585

```
8579 Выбор ветви — switch ( value )
8581   Ветка VideoDecodeCapabilityFlagBitsKHR::eDpbAndOutputCoincide
8581     Возвращает "DpbAndOutputCoincide"
8582   Ветка VideoDecodeCapabilityFlagBitsKHR::eDpbAndOutputDistinct
8582     Возвращает "DpbAndOutputDistinct"
8583   Ветка default
8583     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981488"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8587 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeUsageFlagBitsKHR value)
```

Границы Ctags · строки 8587–8597

```
8589 Выбор ветви — switch ( value )
8591   Ветка VideoDecodeUsageFlagBitsKHR::eDefault
8591     Возвращает "Default"
8592   Ветка VideoDecodeUsageFlagBitsKHR::eTranscoding
8592     Возвращает "Transcoding"
8593   Ветка VideoDecodeUsageFlagBitsKHR::eOffline
8593     Возвращает "Offline"
8594   Ветка VideoDecodeUsageFlagBitsKHR::eStreaming
8594     Возвращает "Streaming"
8595   Ветка default
8595     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981489"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8599 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeFlagBitsKHR)
```

Границы Ctags · строки 8599–8602

```
8601 Возвращает "(void)"
```

<a id="sym-1981490"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8606 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationStateStreamCreateFlagBitsEXT)
```

Границы Ctags · строки 8606–8609

```
8608 Возвращает "(void)"
```

<a id="sym-1981491"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8613 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH264CapabilityFlagBitsKHR value)
```

Границы Ctags · строки 8613–8630

```
8615 Выбор ветви — switch ( value )
8617   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eHrdCompliance
8617     Возвращает "HrdCompliance"
8618   Ветка VideoEncodeH264CapabilityFlagBitsKHR::ePredictionWeightTableGenerated
8618     Возвращает "PredictionWeightTableGenerated"
8619   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eRowUnalignedSlice
8619     Возвращает "RowUnalignedSlice"
8620   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eDifferentSliceType
8620     Возвращает "DifferentSliceType"
8621   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eBFrameInL0List
8621     Возвращает "BFrameInL0List"
8622   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eBFrameInL1List
8622     Возвращает "BFrameInL1List"
8623   Ветка VideoEncodeH264CapabilityFlagBitsKHR::ePerPictureTypeMinMaxQp
8623     Возвращает "PerPictureTypeMinMaxQp"
8624   Ветка VideoEncodeH264CapabilityFlagBitsKHR::ePerSliceConstantQp
8624     Возвращает "PerSliceConstantQp"
8625   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eGeneratePrefixNalu
8625     Возвращает "GeneratePrefixNalu"
8626   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eBPictureIntraRefresh
8626     Возвращает "BPictureIntraRefresh"
8627   Ветка VideoEncodeH264CapabilityFlagBitsKHR::eMbQpDiffWraparound
8627     Возвращает "MbQpDiffWraparound"
8628   Ветка default
8628     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981492"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8632 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH264StdFlagBitsKHR value)
```

Границы Ctags · строки 8632–8658

```
8634 Выбор ветви — switch ( value )
8636   Ветка VideoEncodeH264StdFlagBitsKHR::eSeparateColorPlaneFlagSet
8636     Возвращает "SeparateColorPlaneFlagSet"
8637   Ветка VideoEncodeH264StdFlagBitsKHR::eQpprimeYZeroTransformBypassFlagSet
8637     Возвращает "QpprimeYZeroTransformBypassFlagSet"
8638   Ветка VideoEncodeH264StdFlagBitsKHR::eScalingMatrixPresentFlagSet
8638     Возвращает "ScalingMatrixPresentFlagSet"
8639   Ветка VideoEncodeH264StdFlagBitsKHR::eChromaQpIndexOffset
8639     Возвращает "ChromaQpIndexOffset"
8640   Ветка VideoEncodeH264StdFlagBitsKHR::eSecondChromaQpIndexOffset
8640     Возвращает "SecondChromaQpIndexOffset"
8641   Ветка VideoEncodeH264StdFlagBitsKHR::ePicInitQpMinus26
8641     Возвращает "PicInitQpMinus26"
8642   Ветка VideoEncodeH264StdFlagBitsKHR::eWeightedPredFlagSet
8642     Возвращает "WeightedPredFlagSet"
8643   Ветка VideoEncodeH264StdFlagBitsKHR::eWeightedBipredIdcExplicit
8643     Возвращает "WeightedBipredIdcExplicit"
8644   Ветка VideoEncodeH264StdFlagBitsKHR::eWeightedBipredIdcImplicit
8644     Возвращает "WeightedBipredIdcImplicit"
8645   Ветка VideoEncodeH264StdFlagBitsKHR::eTransform8X8ModeFlagSet
8645     Возвращает "Transform8X8ModeFlagSet"
8646   Ветка VideoEncodeH264StdFlagBitsKHR::eDirectSpatialMvPredFlagUnset
8646     Возвращает "DirectSpatialMvPredFlagUnset"
8647   Ветка VideoEncodeH264StdFlagBitsKHR::eEntropyCodingModeFlagUnset
8647     Возвращает "EntropyCodingModeFlagUnset"
8648   Ветка VideoEncodeH264StdFlagBitsKHR::eEntropyCodingModeFlagSet
8648     Возвращает "EntropyCodingModeFlagSet"
8649   Ветка VideoEncodeH264StdFlagBitsKHR::eDirect8X8InferenceFlagUnset
8649     Возвращает "Direct8X8InferenceFlagUnset"
8650   Ветка VideoEncodeH264StdFlagBitsKHR::eConstrainedIntraPredFlagSet
8650     Возвращает "ConstrainedIntraPredFlagSet"
8651   Ветка VideoEncodeH264StdFlagBitsKHR::eDeblockingFilterDisabled
8651     Возвращает "DeblockingFilterDisabled"
8652   Ветка VideoEncodeH264StdFlagBitsKHR::eDeblockingFilterEnabled
8652     Возвращает "DeblockingFilterEnabled"
8653   Ветка VideoEncodeH264StdFlagBitsKHR::eDeblockingFilterPartial
8653     Возвращает "DeblockingFilterPartial"
8654   Ветка VideoEncodeH264StdFlagBitsKHR::eSliceQpDelta
8654     Возвращает "SliceQpDelta"
8655   Ветка VideoEncodeH264StdFlagBitsKHR::eDifferentSliceQpDelta
8655     Возвращает "DifferentSliceQpDelta"
8656   Ветка default
8656     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981493"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8660 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH264RateControlFlagBitsKHR value)
```

Границы Ctags · строки 8660–8671

```
8662 Выбор ветви — switch ( value )
8664   Ветка VideoEncodeH264RateControlFlagBitsKHR::eAttemptHrdCompliance
8664     Возвращает "AttemptHrdCompliance"
8665   Ветка VideoEncodeH264RateControlFlagBitsKHR::eRegularGop
8665     Возвращает "RegularGop"
8666   Ветка VideoEncodeH264RateControlFlagBitsKHR::eReferencePatternFlat
8666     Возвращает "ReferencePatternFlat"
8667   Ветка VideoEncodeH264RateControlFlagBitsKHR::eReferencePatternDyadic
8667     Возвращает "ReferencePatternDyadic"
8668   Ветка VideoEncodeH264RateControlFlagBitsKHR::eTemporalLayerPatternDyadic
8668     Возвращает "TemporalLayerPatternDyadic"
8669   Ветка default
8669     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981494"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8675 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265CapabilityFlagBitsKHR value)
```

Границы Ctags · строки 8675–8693

```
8677 Выбор ветви — switch ( value )
8679   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eHrdCompliance
8679     Возвращает "HrdCompliance"
8680   Ветка VideoEncodeH265CapabilityFlagBitsKHR::ePredictionWeightTableGenerated
8680     Возвращает "PredictionWeightTableGenerated"
8681   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eRowUnalignedSliceSegment
8681     Возвращает "RowUnalignedSliceSegment"
8682   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eDifferentSliceSegmentType
8682     Возвращает "DifferentSliceSegmentType"
8683   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eBFrameInL0List
8683     Возвращает "BFrameInL0List"
8684   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eBFrameInL1List
8684     Возвращает "BFrameInL1List"
8685   Ветка VideoEncodeH265CapabilityFlagBitsKHR::ePerPictureTypeMinMaxQp
8685     Возвращает "PerPictureTypeMinMaxQp"
8686   Ветка VideoEncodeH265CapabilityFlagBitsKHR::ePerSliceSegmentConstantQp
8686     Возвращает "PerSliceSegmentConstantQp"
8687   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eMultipleTilesPerSliceSegment
8687     Возвращает "MultipleTilesPerSliceSegment"
8688   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eMultipleSliceSegmentsPerTile
8688     Возвращает "MultipleSliceSegmentsPerTile"
8689   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eBPictureIntraRefresh
8689     Возвращает "BPictureIntraRefresh"
8690   Ветка VideoEncodeH265CapabilityFlagBitsKHR::eCuQpDiffWraparound
8690     Возвращает "CuQpDiffWraparound"
8691   Ветка default
8691     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981495"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8695 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265StdFlagBitsKHR value)
```

Границы Ctags · строки 8695–8722

```
8697 Выбор ветви — switch ( value )
8699   Ветка VideoEncodeH265StdFlagBitsKHR::eSeparateColorPlaneFlagSet
8699     Возвращает "SeparateColorPlaneFlagSet"
8700   Ветка VideoEncodeH265StdFlagBitsKHR::eSampleAdaptiveOffsetEnabledFlagSet
8700     Возвращает "SampleAdaptiveOffsetEnabledFlagSet"
8701   Ветка VideoEncodeH265StdFlagBitsKHR::eScalingListDataPresentFlagSet
8701     Возвращает "ScalingListDataPresentFlagSet"
8702   Ветка VideoEncodeH265StdFlagBitsKHR::ePcmEnabledFlagSet
8702     Возвращает "PcmEnabledFlagSet"
8703   Ветка VideoEncodeH265StdFlagBitsKHR::eSpsTemporalMvpEnabledFlagSet
8703     Возвращает "SpsTemporalMvpEnabledFlagSet"
8704   Ветка VideoEncodeH265StdFlagBitsKHR::eInitQpMinus26
8704     Возвращает "InitQpMinus26"
8705   Ветка VideoEncodeH265StdFlagBitsKHR::eWeightedPredFlagSet
8705     Возвращает "WeightedPredFlagSet"
8706   Ветка VideoEncodeH265StdFlagBitsKHR::eWeightedBipredFlagSet
8706     Возвращает "WeightedBipredFlagSet"
8707   Ветка VideoEncodeH265StdFlagBitsKHR::eLog2ParallelMergeLevelMinus2
8707     Возвращает "Log2ParallelMergeLevelMinus2"
8708   Ветка VideoEncodeH265StdFlagBitsKHR::eSignDataHidingEnabledFlagSet
8708     Возвращает "SignDataHidingEnabledFlagSet"
8709   Ветка VideoEncodeH265StdFlagBitsKHR::eTransformSkipEnabledFlagSet
8709     Возвращает "TransformSkipEnabledFlagSet"
8710   Ветка VideoEncodeH265StdFlagBitsKHR::eTransformSkipEnabledFlagUnset
8710     Возвращает "TransformSkipEnabledFlagUnset"
8711   Ветка VideoEncodeH265StdFlagBitsKHR::ePpsSliceChromaQpOffsetsPresentFlagSet
8711     Возвращает "PpsSliceChromaQpOffsetsPresentFlagSet"
8712   Ветка VideoEncodeH265StdFlagBitsKHR::eTransquantBypassEnabledFlagSet
8712     Возвращает "TransquantBypassEnabledFlagSet"
8713   Ветка VideoEncodeH265StdFlagBitsKHR::eConstrainedIntraPredFlagSet
8713     Возвращает "ConstrainedIntraPredFlagSet"
8714   Ветка VideoEncodeH265StdFlagBitsKHR::eEntropyCodingSyncEnabledFlagSet
8714     Возвращает "EntropyCodingSyncEnabledFlagSet"
8715   Ветка VideoEncodeH265StdFlagBitsKHR::eDeblockingFilterOverrideEnabledFlagSet
8715     Возвращает "DeblockingFilterOverrideEnabledFlagSet"
8716   Ветка VideoEncodeH265StdFlagBitsKHR::eDependentSliceSegmentsEnabledFlagSet
8716     Возвращает "DependentSliceSegmentsEnabledFlagSet"
8717   Ветка VideoEncodeH265StdFlagBitsKHR::eDependentSliceSegmentFlagSet
8717     Возвращает "DependentSliceSegmentFlagSet"
8718   Ветка VideoEncodeH265StdFlagBitsKHR::eSliceQpDelta
8718     Возвращает "SliceQpDelta"
8719   Ветка VideoEncodeH265StdFlagBitsKHR::eDifferentSliceQpDelta
8719     Возвращает "DifferentSliceQpDelta"
8720   Ветка default
8720     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981496"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8724 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265CtbSizeFlagBitsKHR value)
```

Границы Ctags · строки 8724–8733

```
8726 Выбор ветви — switch ( value )
8728   Ветка VideoEncodeH265CtbSizeFlagBitsKHR::e16
8728     Возвращает "16"
8729   Ветка VideoEncodeH265CtbSizeFlagBitsKHR::e32
8729     Возвращает "32"
8730   Ветка VideoEncodeH265CtbSizeFlagBitsKHR::e64
8730     Возвращает "64"
8731   Ветка default
8731     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981497"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8735 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265TransformBlockSizeFlagBitsKHR value)
```

Границы Ctags · строки 8735–8745

```
8737 Выбор ветви — switch ( value )
8739   Ветка VideoEncodeH265TransformBlockSizeFlagBitsKHR::e4
8739     Возвращает "4"
8740   Ветка VideoEncodeH265TransformBlockSizeFlagBitsKHR::e8
8740     Возвращает "8"
8741   Ветка VideoEncodeH265TransformBlockSizeFlagBitsKHR::e16
8741     Возвращает "16"
8742   Ветка VideoEncodeH265TransformBlockSizeFlagBitsKHR::e32
8742     Возвращает "32"
8743   Ветка default
8743     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981498"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8747 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeH265RateControlFlagBitsKHR value)
```

Границы Ctags · строки 8747–8758

```
8749 Выбор ветви — switch ( value )
8751   Ветка VideoEncodeH265RateControlFlagBitsKHR::eAttemptHrdCompliance
8751     Возвращает "AttemptHrdCompliance"
8752   Ветка VideoEncodeH265RateControlFlagBitsKHR::eRegularGop
8752     Возвращает "RegularGop"
8753   Ветка VideoEncodeH265RateControlFlagBitsKHR::eReferencePatternFlat
8753     Возвращает "ReferencePatternFlat"
8754   Ветка VideoEncodeH265RateControlFlagBitsKHR::eReferencePatternDyadic
8754     Возвращает "ReferencePatternDyadic"
8755   Ветка VideoEncodeH265RateControlFlagBitsKHR::eTemporalSubLayerPatternDyadic
8755     Возвращает "TemporalSubLayerPatternDyadic"
8756   Ветка default
8756     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981499"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8762 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoDecodeH264PictureLayoutFlagBitsKHR value)
```

Границы Ctags · строки 8762–8771

```
8764 Выбор ветви — switch ( value )
8766   Ветка VideoDecodeH264PictureLayoutFlagBitsKHR::eProgressive
8766     Возвращает "Progressive"
8767   Ветка VideoDecodeH264PictureLayoutFlagBitsKHR::eInterlacedInterleavedLines
8767     Возвращает "InterlacedInterleavedLines"
8768   Ветка VideoDecodeH264PictureLayoutFlagBitsKHR::eInterlacedSeparatePlanes
8768     Возвращает "InterlacedSeparatePlanes"
8769   Ветка default
8769     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981500"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8775 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderInfoTypeAMD value)
```

Границы Ctags · строки 8775–8784

```
8777 Выбор ветви — switch ( value )
8779   Ветка ShaderInfoTypeAMD::eStatistics
8779     Возвращает "Statistics"
8780   Ветка ShaderInfoTypeAMD::eBinary
8780     Возвращает "Binary"
8781   Ветка ShaderInfoTypeAMD::eDisassembly
8781     Возвращает "Disassembly"
8782   Ветка default
8782     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981501"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8789 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(StreamDescriptorSurfaceCreateFlagBitsGGP)
```

Границы Ctags · строки 8789–8792

```
8791 Возвращает "(void)"
```

<a id="sym-1981502"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8797 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryHandleTypeFlagBitsNV value)
```

Границы Ctags · строки 8797–8807

```
8799 Выбор ветви — switch ( value )
8801   Ветка ExternalMemoryHandleTypeFlagBitsNV::eOpaqueWin32
8801     Возвращает "OpaqueWin32"
8802   Ветка ExternalMemoryHandleTypeFlagBitsNV::eOpaqueWin32Kmt
8802     Возвращает "OpaqueWin32Kmt"
8803   Ветка ExternalMemoryHandleTypeFlagBitsNV::eD3D11Image
8803     Возвращает "D3D11Image"
8804   Ветка ExternalMemoryHandleTypeFlagBitsNV::eD3D11ImageKmt
8804     Возвращает "D3D11ImageKmt"
8805   Ветка default
8805     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981503"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8809 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExternalMemoryFeatureFlagBitsNV value)
```

Границы Ctags · строки 8809–8818

```
8811 Выбор ветви — switch ( value )
8813   Ветка ExternalMemoryFeatureFlagBitsNV::eDedicatedOnly
8813     Возвращает "DedicatedOnly"
8814   Ветка ExternalMemoryFeatureFlagBitsNV::eExportable
8814     Возвращает "Exportable"
8815   Ветка ExternalMemoryFeatureFlagBitsNV::eImportable
8815     Возвращает "Importable"
8816   Ветка default
8816     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981504"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8822 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ValidationCheckEXT value)
```

Границы Ctags · строки 8822–8830

```
8824 Выбор ветви — switch ( value )
8826   Ветка ValidationCheckEXT::eAll
8826     Возвращает "All"
8827   Ветка ValidationCheckEXT::eShaders
8827     Возвращает "Shaders"
8828   Ветка default
8828     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981505"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8835 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ViSurfaceCreateFlagBitsNN)
```

Границы Ctags · строки 8835–8838

```
8837 Возвращает "(void)"
```

<a id="sym-1981506"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8843 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ConditionalRenderingFlagBitsEXT value)
```

Границы Ctags · строки 8843–8850

```
8845 Выбор ветви — switch ( value )
8847   Ветка ConditionalRenderingFlagBitsEXT::eInverted
8847     Возвращает "Inverted"
8848   Ветка default
8848     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981507"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8854 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SurfaceCounterFlagBitsEXT value)
```

Границы Ctags · строки 8854–8861

```
8856 Выбор ветви — switch ( value )
8858   Ветка SurfaceCounterFlagBitsEXT::eVblank
8858     Возвращает "Vblank"
8859   Ветка default
8859     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981508"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8865 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplayPowerStateEXT value)
```

Границы Ctags · строки 8865–8874

```
8867 Выбор ветви — switch ( value )
8869   Ветка DisplayPowerStateEXT::eOff
8869     Возвращает "Off"
8870   Ветка DisplayPowerStateEXT::eSuspend
8870     Возвращает "Suspend"
8871   Ветка DisplayPowerStateEXT::eOn
8871     Возвращает "On"
8872   Ветка default
8872     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981509"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8876 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceEventTypeEXT value)
```

Границы Ctags · строки 8876–8883

```
8878 Выбор ветви — switch ( value )
8880   Ветка DeviceEventTypeEXT::eDisplayHotplug
8880     Возвращает "DisplayHotplug"
8881   Ветка default
8881     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981510"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8885 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplayEventTypeEXT value)
```

Границы Ctags · строки 8885–8892

```
8887 Выбор ветви — switch ( value )
8889   Ветка DisplayEventTypeEXT::eFirstPixelOut
8889     Возвращает "FirstPixelOut"
8890   Ветка default
8890     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981511"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8896 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ViewportCoordinateSwizzleNV value)
```

Границы Ctags · строки 8896–8910

```
8898 Выбор ветви — switch ( value )
8900   Ветка ViewportCoordinateSwizzleNV::ePositiveX
8900     Возвращает "PositiveX"
8901   Ветка ViewportCoordinateSwizzleNV::eNegativeX
8901     Возвращает "NegativeX"
8902   Ветка ViewportCoordinateSwizzleNV::ePositiveY
8902     Возвращает "PositiveY"
8903   Ветка ViewportCoordinateSwizzleNV::eNegativeY
8903     Возвращает "NegativeY"
8904   Ветка ViewportCoordinateSwizzleNV::ePositiveZ
8904     Возвращает "PositiveZ"
8905   Ветка ViewportCoordinateSwizzleNV::eNegativeZ
8905     Возвращает "NegativeZ"
8906   Ветка ViewportCoordinateSwizzleNV::ePositiveW
8906     Возвращает "PositiveW"
8907   Ветка ViewportCoordinateSwizzleNV::eNegativeW
8907     Возвращает "NegativeW"
8908   Ветка default
8908     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981512"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8912 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineViewportSwizzleStateCreateFlagBitsNV)
```

Границы Ctags · строки 8912–8915

```
8914 Возвращает "(void)"
```

<a id="sym-1981513"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8919 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DiscardRectangleModeEXT value)
```

Границы Ctags · строки 8919–8927

```
8921 Выбор ветви — switch ( value )
8923   Ветка DiscardRectangleModeEXT::eInclusive
8923     Возвращает "Inclusive"
8924   Ветка DiscardRectangleModeEXT::eExclusive
8924     Возвращает "Exclusive"
8925   Ветка default
8925     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981514"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8929 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineDiscardRectangleStateCreateFlagBitsEXT)
```

Границы Ctags · строки 8929–8932

```
8931 Возвращает "(void)"
```

<a id="sym-1981515"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8936 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ConservativeRasterizationModeEXT value)
```

Границы Ctags · строки 8936–8945

```
8938 Выбор ветви — switch ( value )
8940   Ветка ConservativeRasterizationModeEXT::eDisabled
8940     Возвращает "Disabled"
8941   Ветка ConservativeRasterizationModeEXT::eOverestimate
8941     Возвращает "Overestimate"
8942   Ветка ConservativeRasterizationModeEXT::eUnderestimate
8942     Возвращает "Underestimate"
8943   Ветка default
8943     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981516"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8947 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationConservativeStateCreateFlagBitsEXT)
```

Границы Ctags · строки 8947–8950

```
8949 Возвращает "(void)"
```

<a id="sym-1981517"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8954 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineRasterizationDepthClipStateCreateFlagBitsEXT)
```

Границы Ctags · строки 8954–8957

```
8956 Возвращает "(void)"
```

<a id="sym-1981518"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8961 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceCounterDescriptionFlagBitsKHR value)
```

Границы Ctags · строки 8961–8969

```
8963 Выбор ветви — switch ( value )
8965   Ветка PerformanceCounterDescriptionFlagBitsKHR::ePerformanceImpacting
8965     Возвращает "PerformanceImpacting"
8966   Ветка PerformanceCounterDescriptionFlagBitsKHR::eConcurrentlyImpacted
8966     Возвращает "ConcurrentlyImpacted"
8967   Ветка default
8967     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981519"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8971 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceCounterScopeKHR value)
```

Границы Ctags · строки 8971–8980

```
8973 Выбор ветви — switch ( value )
8975   Ветка PerformanceCounterScopeKHR::eCommandBuffer
8975     Возвращает "CommandBuffer"
8976   Ветка PerformanceCounterScopeKHR::eRenderPass
8976     Возвращает "RenderPass"
8977   Ветка PerformanceCounterScopeKHR::eCommand
8977     Возвращает "Command"
8978   Ветка default
8978     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981520"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8982 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceCounterStorageKHR value)
```

Границы Ctags · строки 8982–8994

```
8984 Выбор ветви — switch ( value )
8986   Ветка PerformanceCounterStorageKHR::eInt32
8986     Возвращает "Int32"
8987   Ветка PerformanceCounterStorageKHR::eInt64
8987     Возвращает "Int64"
8988   Ветка PerformanceCounterStorageKHR::eUint32
8988     Возвращает "Uint32"
8989   Ветка PerformanceCounterStorageKHR::eUint64
8989     Возвращает "Uint64"
8990   Ветка PerformanceCounterStorageKHR::eFloat32
8990     Возвращает "Float32"
8991   Ветка PerformanceCounterStorageKHR::eFloat64
8991     Возвращает "Float64"
8992   Ветка default
8992     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981521"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 8996 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceCounterUnitKHR value)
```

Границы Ctags · строки 8996–9013

```
8998 Выбор ветви — switch ( value )
9000   Ветка PerformanceCounterUnitKHR::eGeneric
9000     Возвращает "Generic"
9001   Ветка PerformanceCounterUnitKHR::ePercentage
9001     Возвращает "Percentage"
9002   Ветка PerformanceCounterUnitKHR::eNanoseconds
9002     Возвращает "Nanoseconds"
9003   Ветка PerformanceCounterUnitKHR::eBytes
9003     Возвращает "Bytes"
9004   Ветка PerformanceCounterUnitKHR::eBytesPerSecond
9004     Возвращает "BytesPerSecond"
9005   Ветка PerformanceCounterUnitKHR::eKelvin
9005     Возвращает "Kelvin"
9006   Ветка PerformanceCounterUnitKHR::eWatts
9006     Возвращает "Watts"
9007   Ветка PerformanceCounterUnitKHR::eVolts
9007     Возвращает "Volts"
9008   Ветка PerformanceCounterUnitKHR::eAmps
9008     Возвращает "Amps"
9009   Ветка PerformanceCounterUnitKHR::eHertz
9009     Возвращает "Hertz"
9010   Ветка PerformanceCounterUnitKHR::eCycles
9010     Возвращает "Cycles"
9011   Ветка default
9011     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981522"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9015 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AcquireProfilingLockFlagBitsKHR)
```

Границы Ctags · строки 9015–9018

```
9017 Возвращает "(void)"
```

<a id="sym-1981523"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9023 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IOSSurfaceCreateFlagBitsMVK)
```

Границы Ctags · строки 9023–9026

```
9025 Возвращает "(void)"
```

<a id="sym-1981524"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9032 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MacOSSurfaceCreateFlagBitsMVK)
```

Границы Ctags · строки 9032–9035

```
9034 Возвращает "(void)"
```

<a id="sym-1981525"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9040 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessageSeverityFlagBitsEXT value)
```

Границы Ctags · строки 9040–9050

```
9042 Выбор ветви — switch ( value )
9044   Ветка DebugUtilsMessageSeverityFlagBitsEXT::eVerbose
9044     Возвращает "Verbose"
9045   Ветка DebugUtilsMessageSeverityFlagBitsEXT::eInfo
9045     Возвращает "Info"
9046   Ветка DebugUtilsMessageSeverityFlagBitsEXT::eWarning
9046     Возвращает "Warning"
9047   Ветка DebugUtilsMessageSeverityFlagBitsEXT::eError
9047     Возвращает "Error"
9048   Ветка default
9048     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981526"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9052 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessageTypeFlagBitsEXT value)
```

Границы Ctags · строки 9052–9062

```
9054 Выбор ветви — switch ( value )
9056   Ветка DebugUtilsMessageTypeFlagBitsEXT::eGeneral
9056     Возвращает "General"
9057   Ветка DebugUtilsMessageTypeFlagBitsEXT::eValidation
9057     Возвращает "Validation"
9058   Ветка DebugUtilsMessageTypeFlagBitsEXT::ePerformance
9058     Возвращает "Performance"
9059   Ветка DebugUtilsMessageTypeFlagBitsEXT::eDeviceAddressBinding
9059     Возвращает "DeviceAddressBinding"
9060   Ветка default
9060     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981527"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9064 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessengerCallbackDataFlagBitsEXT)
```

Границы Ctags · строки 9064–9067

```
9066 Возвращает "(void)"
```

<a id="sym-1981528"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9069 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DebugUtilsMessengerCreateFlagBitsEXT)
```

Границы Ctags · строки 9069–9072

```
9071 Возвращает "(void)"
```

<a id="sym-1981529"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9076 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DescriptorMappingSourceEXT value)
```

Границы Ctags · строки 9076–9093

```
9078 Выбор ветви — switch ( value )
9080   Ветка DescriptorMappingSourceEXT::eHeapWithConstantOffset
9080     Возвращает "HeapWithConstantOffset"
9081   Ветка DescriptorMappingSourceEXT::eHeapWithPushIndex
9081     Возвращает "HeapWithPushIndex"
9082   Ветка DescriptorMappingSourceEXT::eHeapWithIndirectIndex
9082     Возвращает "HeapWithIndirectIndex"
9083   Ветка DescriptorMappingSourceEXT::eHeapWithIndirectIndexArray
9083     Возвращает "HeapWithIndirectIndexArray"
9084   Ветка DescriptorMappingSourceEXT::eResourceHeapData
9084     Возвращает "ResourceHeapData"
9085   Ветка DescriptorMappingSourceEXT::ePushData
9085     Возвращает "PushData"
9086   Ветка DescriptorMappingSourceEXT::ePushAddress
9086     Возвращает "PushAddress"
9087   Ветка DescriptorMappingSourceEXT::eIndirectAddress
9087     Возвращает "IndirectAddress"
9088   Ветка DescriptorMappingSourceEXT::eHeapWithShaderRecordIndex
9088     Возвращает "HeapWithShaderRecordIndex"
9089   Ветка DescriptorMappingSourceEXT::eShaderRecordData
9089     Возвращает "ShaderRecordData"
9090   Ветка DescriptorMappingSourceEXT::eShaderRecordAddress
9090     Возвращает "ShaderRecordAddress"
9091   Ветка default
9091     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981530"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9095 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SpirvResourceTypeFlagBitsEXT value)
```

Границы Ctags · строки 9095–9112

```
9097 Выбор ветви — switch ( value )
9099   Ветка SpirvResourceTypeFlagBitsEXT::eAll
9099     Возвращает "All"
9100   Ветка SpirvResourceTypeFlagBitsEXT::eSampler
9100     Возвращает "Sampler"
9101   Ветка SpirvResourceTypeFlagBitsEXT::eSampledImage
9101     Возвращает "SampledImage"
9102   Ветка SpirvResourceTypeFlagBitsEXT::eReadOnlyImage
9102     Возвращает "ReadOnlyImage"
9103   Ветка SpirvResourceTypeFlagBitsEXT::eReadWriteImage
9103     Возвращает "ReadWriteImage"
9104   Ветка SpirvResourceTypeFlagBitsEXT::eCombinedSampledImage
9104     Возвращает "CombinedSampledImage"
9105   Ветка SpirvResourceTypeFlagBitsEXT::eUniformBuffer
9105     Возвращает "UniformBuffer"
9106   Ветка SpirvResourceTypeFlagBitsEXT::eReadOnlyStorageBuffer
9106     Возвращает "ReadOnlyStorageBuffer"
9107   Ветка SpirvResourceTypeFlagBitsEXT::eReadWriteStorageBuffer
9107     Возвращает "ReadWriteStorageBuffer"
9108   Ветка SpirvResourceTypeFlagBitsEXT::eAccelerationStructure
9108     Возвращает "AccelerationStructure"
9109   Ветка SpirvResourceTypeFlagBitsEXT::eTensorARM
9109     Возвращает "TensorARM"
9110   Ветка default
9110     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981531"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9114 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(TensorViewCreateFlagBitsARM value)
```

Границы Ctags · строки 9114–9121

```
9116 Выбор ветви — switch ( value )
9118   Ветка TensorViewCreateFlagBitsARM::eDescriptorBufferCaptureReplay
9118     Возвращает "DescriptorBufferCaptureReplay"
9119   Ветка default
9119     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981532"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9125 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BlendOverlapEXT value)
```

Границы Ctags · строки 9125–9134

```
9127 Выбор ветви — switch ( value )
9129   Ветка BlendOverlapEXT::eUncorrelated
9129     Возвращает "Uncorrelated"
9130   Ветка BlendOverlapEXT::eDisjoint
9130     Возвращает "Disjoint"
9131   Ветка BlendOverlapEXT::eConjoint
9131     Возвращает "Conjoint"
9132   Ветка default
9132     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981533"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9138 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCoverageToColorStateCreateFlagBitsNV)
```

Границы Ctags · строки 9138–9141

```
9140 Возвращает "(void)"
```

<a id="sym-1981534"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9145 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureTypeKHR value)
```

Границы Ctags · строки 9145–9154

```
9147 Выбор ветви — switch ( value )
9149   Ветка AccelerationStructureTypeKHR::eTopLevel
9149     Возвращает "TopLevel"
9150   Ветка AccelerationStructureTypeKHR::eBottomLevel
9150     Возвращает "BottomLevel"
9151   Ветка AccelerationStructureTypeKHR::eGeneric
9151     Возвращает "Generic"
9152   Ветка default
9152     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981535"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9156 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureBuildTypeKHR value)
```

Границы Ctags · строки 9156–9165

```
9158 Выбор ветви — switch ( value )
9160   Ветка AccelerationStructureBuildTypeKHR::eHost
9160     Возвращает "Host"
9161   Ветка AccelerationStructureBuildTypeKHR::eDevice
9161     Возвращает "Device"
9162   Ветка AccelerationStructureBuildTypeKHR::eHostOrDevice
9162     Возвращает "HostOrDevice"
9163   Ветка default
9163     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981536"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9167 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(GeometryFlagBitsKHR value)
```

Границы Ctags · строки 9167–9175

```
9169 Выбор ветви — switch ( value )
9171   Ветка GeometryFlagBitsKHR::eOpaque
9171     Возвращает "Opaque"
9172   Ветка GeometryFlagBitsKHR::eNoDuplicateAnyHitInvocation
9172     Возвращает "NoDuplicateAnyHitInvocation"
9173   Ветка default
9173     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981537"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9177 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(GeometryInstanceFlagBitsKHR value)
```

Границы Ctags · строки 9177–9189

```
9179 Выбор ветви — switch ( value )
9181   Ветка GeometryInstanceFlagBitsKHR::eTriangleFacingCullDisable
9181     Возвращает "TriangleFacingCullDisable"
9182   Ветка GeometryInstanceFlagBitsKHR::eTriangleFlipFacing
9182     Возвращает "TriangleFlipFacing"
9183   Ветка GeometryInstanceFlagBitsKHR::eForceOpaque
9183     Возвращает "ForceOpaque"
9184   Ветка GeometryInstanceFlagBitsKHR::eForceNoOpaque
9184     Возвращает "ForceNoOpaque"
9185   Ветка GeometryInstanceFlagBitsKHR::eForceOpacityMicromap2StateEXT
9185     Возвращает "ForceOpacityMicromap2StateEXT"
9186   Ветка GeometryInstanceFlagBitsKHR::eDisableOpacityMicromapsEXT
9186     Возвращает "DisableOpacityMicromapsEXT"
9187   Ветка default
9187     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981538"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9191 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BuildAccelerationStructureFlagBitsKHR value)
```

Границы Ctags · строки 9191–9211

```
9193 Выбор ветви — switch ( value )
9195   Ветка BuildAccelerationStructureFlagBitsKHR::eAllowUpdate
9195     Возвращает "AllowUpdate"
9196   Ветка BuildAccelerationStructureFlagBitsKHR::eAllowCompaction
9196     Возвращает "AllowCompaction"
9197   Ветка BuildAccelerationStructureFlagBitsKHR::ePreferFastTrace
9197     Возвращает "PreferFastTrace"
9198   Ветка BuildAccelerationStructureFlagBitsKHR::ePreferFastBuild
9198     Возвращает "PreferFastBuild"
9199   Ветка BuildAccelerationStructureFlagBitsKHR::eLowMemory
9199     Возвращает "LowMemory"
9200   Ветка BuildAccelerationStructureFlagBitsKHR::eMotionNV
9200     Возвращает "MotionNV"
9201   Ветка BuildAccelerationStructureFlagBitsKHR::eAllowOpacityMicromapUpdateEXT
9201     Возвращает "AllowOpacityMicromapUpdateEXT"
9202   Ветка BuildAccelerationStructureFlagBitsKHR::eAllowDisableOpacityMicromapsEXT
9202     Возвращает "AllowDisableOpacityMicromapsEXT"
9203   Ветка BuildAccelerationStructureFlagBitsKHR::eAllowOpacityMicromapDataUpdateEXT
9203     Возвращает "AllowOpacityMicromapDataUpdateEXT"
9204   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
9205     Ветка BuildAccelerationStructureFlagBitsKHR::eAllowDisplacementMicromapUpdateNV
9205       Возвращает "AllowDisplacementMicromapUpdateNV"
9207   Ветка BuildAccelerationStructureFlagBitsKHR::eAllowDataAccess
9207     Возвращает "AllowDataAccess"
9208   Ветка BuildAccelerationStructureFlagBitsKHR::eAllowClusterOpacityMicromapsNV
9208     Возвращает "AllowClusterOpacityMicromapsNV"
9209   Ветка default
9209     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981539"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9213 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CopyAccelerationStructureModeKHR value)
```

Границы Ctags · строки 9213–9223

```
9215 Выбор ветви — switch ( value )
9217   Ветка CopyAccelerationStructureModeKHR::eClone
9217     Возвращает "Clone"
9218   Ветка CopyAccelerationStructureModeKHR::eCompact
9218     Возвращает "Compact"
9219   Ветка CopyAccelerationStructureModeKHR::eSerialize
9219     Возвращает "Serialize"
9220   Ветка CopyAccelerationStructureModeKHR::eDeserialize
9220     Возвращает "Deserialize"
9221   Ветка default
9221     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981540"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9225 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(GeometryTypeKHR value)
```

Границы Ctags · строки 9225–9239

```
9227 Выбор ветви — switch ( value )
9229   Ветка GeometryTypeKHR::eTriangles
9229     Возвращает "Triangles"
9230   Ветка GeometryTypeKHR::eAabbs
9230     Возвращает "Aabbs"
9231   Ветка GeometryTypeKHR::eInstances
9231     Возвращает "Instances"
9232   Ветка GeometryTypeKHR::eSpheresNV
9232     Возвращает "SpheresNV"
9233   Ветка GeometryTypeKHR::eLinearSweptSpheresNV
9233     Возвращает "LinearSweptSpheresNV"
9234   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
9235     Ветка GeometryTypeKHR::eDenseGeometryFormatTrianglesAMDX
9235       Возвращает "DenseGeometryFormatTrianglesAMDX"
9237   Ветка default
9237     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981541"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9241 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureCompatibilityKHR value)
```

Границы Ctags · строки 9241–9249

```
9243 Выбор ветви — switch ( value )
9245   Ветка AccelerationStructureCompatibilityKHR::eCompatible
9245     Возвращает "Compatible"
9246   Ветка AccelerationStructureCompatibilityKHR::eIncompatible
9246     Возвращает "Incompatible"
9247   Ветка default
9247     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981542"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9251 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureCreateFlagBitsKHR value)
```

Границы Ctags · строки 9251–9260

```
9253 Выбор ветви — switch ( value )
9255   Ветка AccelerationStructureCreateFlagBitsKHR::eDeviceAddressCaptureReplay
9255     Возвращает "DeviceAddressCaptureReplay"
9256   Ветка AccelerationStructureCreateFlagBitsKHR::eDescriptorBufferCaptureReplayEXT
9256     Возвращает "DescriptorBufferCaptureReplayEXT"
9257   Ветка AccelerationStructureCreateFlagBitsKHR::eMotionNV
9257     Возвращает "MotionNV"
9258   Ветка default
9258     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981543"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9262 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BuildAccelerationStructureModeKHR value)
```

Границы Ctags · строки 9262–9270

```
9264 Выбор ветви — switch ( value )
9266   Ветка BuildAccelerationStructureModeKHR::eBuild
9266     Возвращает "Build"
9267   Ветка BuildAccelerationStructureModeKHR::eUpdate
9267     Возвращает "Update"
9268   Ветка default
9268     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981544"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9274 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RayTracingShaderGroupTypeKHR value)
```

Границы Ctags · строки 9274–9283

```
9276 Выбор ветви — switch ( value )
9278   Ветка RayTracingShaderGroupTypeKHR::eGeneral
9278     Возвращает "General"
9279   Ветка RayTracingShaderGroupTypeKHR::eTrianglesHitGroup
9279     Возвращает "TrianglesHitGroup"
9280   Ветка RayTracingShaderGroupTypeKHR::eProceduralHitGroup
9280     Возвращает "ProceduralHitGroup"
9281   Ветка default
9281     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981545"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9285 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderGroupShaderKHR value)
```

Границы Ctags · строки 9285–9295

```
9287 Выбор ветви — switch ( value )
9289   Ветка ShaderGroupShaderKHR::eGeneral
9289     Возвращает "General"
9290   Ветка ShaderGroupShaderKHR::eClosestHit
9290     Возвращает "ClosestHit"
9291   Ветка ShaderGroupShaderKHR::eAnyHit
9291     Возвращает "AnyHit"
9292   Ветка ShaderGroupShaderKHR::eIntersection
9292     Возвращает "Intersection"
9293   Ветка default
9293     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981546"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9299 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CoverageModulationModeNV value)
```

Границы Ctags · строки 9299–9309

```
9301 Выбор ветви — switch ( value )
9303   Ветка CoverageModulationModeNV::eNone
9303     Возвращает "None"
9304   Ветка CoverageModulationModeNV::eRgb
9304     Возвращает "Rgb"
9305   Ветка CoverageModulationModeNV::eAlpha
9305     Возвращает "Alpha"
9306   Ветка CoverageModulationModeNV::eRgba
9306     Возвращает "Rgba"
9307   Ветка default
9307     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981547"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9311 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCoverageModulationStateCreateFlagBitsNV)
```

Границы Ctags · строки 9311–9314

```
9313 Возвращает "(void)"
```

<a id="sym-1981548"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9318 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ValidationCacheHeaderVersionEXT value)
```

Границы Ctags · строки 9318–9325

```
9320 Выбор ветви — switch ( value )
9322   Ветка ValidationCacheHeaderVersionEXT::eOne
9322     Возвращает "One"
9323   Ветка default
9323     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981549"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9327 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ValidationCacheCreateFlagBitsEXT)
```

Границы Ctags · строки 9327–9330

```
9329 Возвращает "(void)"
```

<a id="sym-1981550"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9334 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShadingRatePaletteEntryNV value)
```

Границы Ctags · строки 9334–9352

```
9336 Выбор ветви — switch ( value )
9338   Ветка ShadingRatePaletteEntryNV::eNoInvocations
9338     Возвращает "NoInvocations"
9339   Ветка ShadingRatePaletteEntryNV::e16InvocationsPerPixel
9339     Возвращает "16InvocationsPerPixel"
9340   Ветка ShadingRatePaletteEntryNV::e8InvocationsPerPixel
9340     Возвращает "8InvocationsPerPixel"
9341   Ветка ShadingRatePaletteEntryNV::e4InvocationsPerPixel
9341     Возвращает "4InvocationsPerPixel"
9342   Ветка ShadingRatePaletteEntryNV::e2InvocationsPerPixel
9342     Возвращает "2InvocationsPerPixel"
9343   Ветка ShadingRatePaletteEntryNV::e1InvocationPerPixel
9343     Возвращает "1InvocationPerPixel"
9344   Ветка ShadingRatePaletteEntryNV::e1InvocationPer2X1Pixels
9344     Возвращает "1InvocationPer2X1Pixels"
9345   Ветка ShadingRatePaletteEntryNV::e1InvocationPer1X2Pixels
9345     Возвращает "1InvocationPer1X2Pixels"
9346   Ветка ShadingRatePaletteEntryNV::e1InvocationPer2X2Pixels
9346     Возвращает "1InvocationPer2X2Pixels"
9347   Ветка ShadingRatePaletteEntryNV::e1InvocationPer4X2Pixels
9347     Возвращает "1InvocationPer4X2Pixels"
9348   Ветка ShadingRatePaletteEntryNV::e1InvocationPer2X4Pixels
9348     Возвращает "1InvocationPer2X4Pixels"
9349   Ветка ShadingRatePaletteEntryNV::e1InvocationPer4X4Pixels
9349     Возвращает "1InvocationPer4X4Pixels"
9350   Ветка default
9350     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981551"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9354 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CoarseSampleOrderTypeNV value)
```

Границы Ctags · строки 9354–9364

```
9356 Выбор ветви — switch ( value )
9358   Ветка CoarseSampleOrderTypeNV::eDefault
9358     Возвращает "Default"
9359   Ветка CoarseSampleOrderTypeNV::eCustom
9359     Возвращает "Custom"
9360   Ветка CoarseSampleOrderTypeNV::ePixelMajor
9360     Возвращает "PixelMajor"
9361   Ветка CoarseSampleOrderTypeNV::eSampleMajor
9361     Возвращает "SampleMajor"
9362   Ветка default
9362     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981552"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9368 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureMemoryRequirementsTypeNV value)
```

Границы Ctags · строки 9368–9377

```
9370 Выбор ветви — switch ( value )
9372   Ветка AccelerationStructureMemoryRequirementsTypeNV::eObject
9372     Возвращает "Object"
9373   Ветка AccelerationStructureMemoryRequirementsTypeNV::eBuildScratch
9373     Возвращает "BuildScratch"
9374   Ветка AccelerationStructureMemoryRequirementsTypeNV::eUpdateScratch
9374     Возвращает "UpdateScratch"
9375   Ветка default
9375     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981553"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9381 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCompilerControlFlagBitsAMD)
```

Границы Ctags · строки 9381–9384

```
9383 Возвращает "(void)"
```

<a id="sym-1981554"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9388 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MemoryOverallocationBehaviorAMD value)
```

Границы Ctags · строки 9388–9397

```
9390 Выбор ветви — switch ( value )
9392   Ветка MemoryOverallocationBehaviorAMD::eDefault
9392     Возвращает "Default"
9393   Ветка MemoryOverallocationBehaviorAMD::eAllowed
9393     Возвращает "Allowed"
9394   Ветка MemoryOverallocationBehaviorAMD::eDisallowed
9394     Возвращает "Disallowed"
9395   Ветка default
9395     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981555"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9401 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PresentStageFlagBitsEXT value)
```

Границы Ctags · строки 9401–9411

```
9403 Выбор ветви — switch ( value )
9405   Ветка PresentStageFlagBitsEXT::eQueueOperationsEnd
9405     Возвращает "QueueOperationsEnd"
9406   Ветка PresentStageFlagBitsEXT::eRequestDequeued
9406     Возвращает "RequestDequeued"
9407   Ветка PresentStageFlagBitsEXT::eImageFirstPixelOut
9407     Возвращает "ImageFirstPixelOut"
9408   Ветка PresentStageFlagBitsEXT::eImageFirstPixelVisible
9408     Возвращает "ImageFirstPixelVisible"
9409   Ветка default
9409     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981556"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9413 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PresentTimingInfoFlagBitsEXT value)
```

Границы Ctags · строки 9413–9421

```
9415 Выбор ветви — switch ( value )
9417   Ветка PresentTimingInfoFlagBitsEXT::ePresentAtRelativeTime
9417     Возвращает "PresentAtRelativeTime"
9418   Ветка PresentTimingInfoFlagBitsEXT::ePresentAtNearestRefreshCycle
9418     Возвращает "PresentAtNearestRefreshCycle"
9419   Ветка default
9419     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981557"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9423 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PastPresentationTimingFlagBitsEXT value)
```

Границы Ctags · строки 9423–9431

```
9425 Выбор ветви — switch ( value )
9427   Ветка PastPresentationTimingFlagBitsEXT::eAllowPartialResults
9427     Возвращает "AllowPartialResults"
9428   Ветка PastPresentationTimingFlagBitsEXT::eAllowOutOfOrderResults
9428     Возвращает "AllowOutOfOrderResults"
9429   Ветка default
9429     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981558"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9435 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceConfigurationTypeINTEL value)
```

Границы Ctags · строки 9435–9442

```
9437 Выбор ветви — switch ( value )
9439   Ветка PerformanceConfigurationTypeINTEL::eCommandQueueMetricsDiscoveryActivated
9439     Возвращает "CommandQueueMetricsDiscoveryActivated"
9440   Ветка default
9440     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981559"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9444 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(QueryPoolSamplingModeINTEL value)
```

Границы Ctags · строки 9444–9451

```
9446 Выбор ветви — switch ( value )
9448   Ветка QueryPoolSamplingModeINTEL::eManual
9448     Возвращает "Manual"
9449   Ветка default
9449     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981560"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9453 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceOverrideTypeINTEL value)
```

Границы Ctags · строки 9453–9461

```
9455 Выбор ветви — switch ( value )
9457   Ветка PerformanceOverrideTypeINTEL::eNullHardware
9457     Возвращает "NullHardware"
9458   Ветка PerformanceOverrideTypeINTEL::eFlushGpuCaches
9458     Возвращает "FlushGpuCaches"
9459   Ветка default
9459     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981561"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9463 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceParameterTypeINTEL value)
```

Границы Ctags · строки 9463–9471

```
9465 Выбор ветви — switch ( value )
9467   Ветка PerformanceParameterTypeINTEL::eHwCountersSupported
9467     Возвращает "HwCountersSupported"
9468   Ветка PerformanceParameterTypeINTEL::eStreamMarkerValidBits
9468     Возвращает "StreamMarkerValidBits"
9469   Ветка default
9469     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981562"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9473 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceValueTypeINTEL value)
```

Границы Ctags · строки 9473–9484

```
9475 Выбор ветви — switch ( value )
9477   Ветка PerformanceValueTypeINTEL::eUint32
9477     Возвращает "Uint32"
9478   Ветка PerformanceValueTypeINTEL::eUint64
9478     Возвращает "Uint64"
9479   Ветка PerformanceValueTypeINTEL::eFloat
9479     Возвращает "Float"
9480   Ветка PerformanceValueTypeINTEL::eBool
9480     Возвращает "Bool"
9481   Ветка PerformanceValueTypeINTEL::eString
9481     Возвращает "String"
9482   Ветка default
9482     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981563"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9489 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImagePipeSurfaceCreateFlagBitsFUCHSIA)
```

Границы Ctags · строки 9489–9492

```
9491 Возвращает "(void)"
```

<a id="sym-1981564"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9498 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MetalSurfaceCreateFlagBitsEXT)
```

Границы Ctags · строки 9498–9501

```
9500 Возвращает "(void)"
```

<a id="sym-1981565"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9506 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FragmentShadingRateCombinerOpKHR value)
```

Границы Ctags · строки 9506–9517

```
9508 Выбор ветви — switch ( value )
9510   Ветка FragmentShadingRateCombinerOpKHR::eKeep
9510     Возвращает "Keep"
9511   Ветка FragmentShadingRateCombinerOpKHR::eReplace
9511     Возвращает "Replace"
9512   Ветка FragmentShadingRateCombinerOpKHR::eMin
9512     Возвращает "Min"
9513   Ветка FragmentShadingRateCombinerOpKHR::eMax
9513     Возвращает "Max"
9514   Ветка FragmentShadingRateCombinerOpKHR::eMul
9514     Возвращает "Mul"
9515   Ветка default
9515     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981566"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9521 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderCorePropertiesFlagBitsAMD)
```

Границы Ctags · строки 9521–9524

```
9523 Возвращает "(void)"
```

<a id="sym-1981567"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9528 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ValidationFeatureEnableEXT value)
```

Границы Ctags · строки 9528–9539

```
9530 Выбор ветви — switch ( value )
9532   Ветка ValidationFeatureEnableEXT::eGpuAssisted
9532     Возвращает "GpuAssisted"
9533   Ветка ValidationFeatureEnableEXT::eGpuAssistedReserveBindingSlot
9533     Возвращает "GpuAssistedReserveBindingSlot"
9534   Ветка ValidationFeatureEnableEXT::eBestPractices
9534     Возвращает "BestPractices"
9535   Ветка ValidationFeatureEnableEXT::eDebugPrintf
9535     Возвращает "DebugPrintf"
9536   Ветка ValidationFeatureEnableEXT::eSynchronizationValidation
9536     Возвращает "SynchronizationValidation"
9537   Ветка default
9537     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981568"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9541 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ValidationFeatureDisableEXT value)
```

Границы Ctags · строки 9541–9555

```
9543 Выбор ветви — switch ( value )
9545   Ветка ValidationFeatureDisableEXT::eAll
9545     Возвращает "All"
9546   Ветка ValidationFeatureDisableEXT::eShaders
9546     Возвращает "Shaders"
9547   Ветка ValidationFeatureDisableEXT::eThreadSafety
9547     Возвращает "ThreadSafety"
9548   Ветка ValidationFeatureDisableEXT::eApiParameters
9548     Возвращает "ApiParameters"
9549   Ветка ValidationFeatureDisableEXT::eObjectLifetimes
9549     Возвращает "ObjectLifetimes"
9550   Ветка ValidationFeatureDisableEXT::eCoreChecks
9550     Возвращает "CoreChecks"
9551   Ветка ValidationFeatureDisableEXT::eUniqueHandles
9551     Возвращает "UniqueHandles"
9552   Ветка ValidationFeatureDisableEXT::eShaderValidationCache
9552     Возвращает "ShaderValidationCache"
9553   Ветка default
9553     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981569"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9559 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CoverageReductionModeNV value)
```

Границы Ctags · строки 9559–9567

```
9561 Выбор ветви — switch ( value )
9563   Ветка CoverageReductionModeNV::eMerge
9563     Возвращает "Merge"
9564   Ветка CoverageReductionModeNV::eTruncate
9564     Возвращает "Truncate"
9565   Ветка default
9565     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981570"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9569 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineCoverageReductionStateCreateFlagBitsNV)
```

Границы Ctags · строки 9569–9572

```
9571 Возвращает "(void)"
```

<a id="sym-1981571"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9576 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ProvokingVertexModeEXT value)
```

Границы Ctags · строки 9576–9584

```
9578 Выбор ветви — switch ( value )
9580   Ветка ProvokingVertexModeEXT::eFirstVertex
9580     Возвращает "FirstVertex"
9581   Ветка ProvokingVertexModeEXT::eLastVertex
9581     Возвращает "LastVertex"
9582   Ветка default
9582     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981572"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9589 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FullScreenExclusiveEXT value)
```

Границы Ctags · строки 9589–9599

```
9591 Выбор ветви — switch ( value )
9593   Ветка FullScreenExclusiveEXT::eDefault
9593     Возвращает "Default"
9594   Ветка FullScreenExclusiveEXT::eAllowed
9594     Возвращает "Allowed"
9595   Ветка FullScreenExclusiveEXT::eDisallowed
9595     Возвращает "Disallowed"
9596   Ветка FullScreenExclusiveEXT::eApplicationControlled
9596     Возвращает "ApplicationControlled"
9597   Ветка default
9597     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981573"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9604 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(HeadlessSurfaceCreateFlagBitsEXT)
```

Границы Ctags · строки 9604–9607

```
9606 Возвращает "(void)"
```

<a id="sym-1981574"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9611 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PipelineExecutableStatisticFormatKHR value)
```

Границы Ctags · строки 9611–9621

```
9613 Выбор ветви — switch ( value )
9615   Ветка PipelineExecutableStatisticFormatKHR::eBool32
9615     Возвращает "Bool32"
9616   Ветка PipelineExecutableStatisticFormatKHR::eInt64
9616     Возвращает "Int64"
9617   Ветка PipelineExecutableStatisticFormatKHR::eUint64
9617     Возвращает "Uint64"
9618   Ветка PipelineExecutableStatisticFormatKHR::eFloat64
9618     Возвращает "Float64"
9619   Ветка default
9619     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981575"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9625 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndirectStateFlagBitsNV value)
```

Границы Ctags · строки 9625–9632

```
9627 Выбор ветви — switch ( value )
9629   Ветка IndirectStateFlagBitsNV::eFlagFrontface
9629     Возвращает "FlagFrontface"
9630   Ветка default
9630     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981576"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9634 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsTokenTypeNV value)
```

Границы Ctags · строки 9634–9652

```
9636 Выбор ветви — switch ( value )
9638   Ветка IndirectCommandsTokenTypeNV::eShaderGroup
9638     Возвращает "ShaderGroup"
9639   Ветка IndirectCommandsTokenTypeNV::eStateFlags
9639     Возвращает "StateFlags"
9640   Ветка IndirectCommandsTokenTypeNV::eIndexBuffer
9640     Возвращает "IndexBuffer"
9641   Ветка IndirectCommandsTokenTypeNV::eVertexBuffer
9641     Возвращает "VertexBuffer"
9642   Ветка IndirectCommandsTokenTypeNV::ePushConstant
9642     Возвращает "PushConstant"
9643   Ветка IndirectCommandsTokenTypeNV::eDrawIndexed
9643     Возвращает "DrawIndexed"
9644   Ветка IndirectCommandsTokenTypeNV::eDraw
9644     Возвращает "Draw"
9645   Ветка IndirectCommandsTokenTypeNV::eDrawTasks
9645     Возвращает "DrawTasks"
9646   Ветка IndirectCommandsTokenTypeNV::ePushData
9646     Возвращает "PushData"
9647   Ветка IndirectCommandsTokenTypeNV::eDrawMeshTasks
9647     Возвращает "DrawMeshTasks"
9648   Ветка IndirectCommandsTokenTypeNV::ePipeline
9648     Возвращает "Pipeline"
9649   Ветка IndirectCommandsTokenTypeNV::eDispatch
9649     Возвращает "Dispatch"
9650   Ветка default
9650     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981577"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9654 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsLayoutUsageFlagBitsNV value)
```

Границы Ctags · строки 9654–9663

```
9656 Выбор ветви — switch ( value )
9658   Ветка IndirectCommandsLayoutUsageFlagBitsNV::eExplicitPreprocess
9658     Возвращает "ExplicitPreprocess"
9659   Ветка IndirectCommandsLayoutUsageFlagBitsNV::eIndexedSequences
9659     Возвращает "IndexedSequences"
9660   Ветка IndirectCommandsLayoutUsageFlagBitsNV::eUnorderedSequences
9660     Возвращает "UnorderedSequences"
9661   Ветка default
9661     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981578"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9667 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DepthBiasRepresentationEXT value)
```

Границы Ctags · строки 9667–9676

```
9669 Выбор ветви — switch ( value )
9671   Ветка DepthBiasRepresentationEXT::eLeastRepresentableValueFormat
9671     Возвращает "LeastRepresentableValueFormat"
9672   Ветка DepthBiasRepresentationEXT::eLeastRepresentableValueForceUnorm
9672     Возвращает "LeastRepresentableValueForceUnorm"
9673   Ветка DepthBiasRepresentationEXT::eFloat
9673     Возвращает "Float"
9674   Ветка default
9674     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981579"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9680 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceMemoryReportEventTypeEXT value)
```

Границы Ctags · строки 9680–9691

```
9682 Выбор ветви — switch ( value )
9684   Ветка DeviceMemoryReportEventTypeEXT::eAllocate
9684     Возвращает "Allocate"
9685   Ветка DeviceMemoryReportEventTypeEXT::eFree
9685     Возвращает "Free"
9686   Ветка DeviceMemoryReportEventTypeEXT::eImport
9686     Возвращает "Import"
9687   Ветка DeviceMemoryReportEventTypeEXT::eUnimport
9687     Возвращает "Unimport"
9688   Ветка DeviceMemoryReportEventTypeEXT::eAllocationFailed
9688     Возвращает "AllocationFailed"
9689   Ветка default
9689     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981580"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9693 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceMemoryReportFlagBitsEXT)
```

Границы Ctags · строки 9693–9696

```
9695 Возвращает "(void)"
```

<a id="sym-1981581"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9700 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeCapabilityFlagBitsKHR value)
```

Границы Ctags · строки 9700–9710

```
9702 Выбор ветви — switch ( value )
9704   Ветка VideoEncodeCapabilityFlagBitsKHR::ePrecedingExternallyEncodedBytes
9704     Возвращает "PrecedingExternallyEncodedBytes"
9705   Ветка VideoEncodeCapabilityFlagBitsKHR::eInsufficientBitstreamBufferRangeDetection
9705     Возвращает "InsufficientBitstreamBufferRangeDetection"
9706   Ветка VideoEncodeCapabilityFlagBitsKHR::eQuantizationDeltaMap
9706     Возвращает "QuantizationDeltaMap"
9707   Ветка VideoEncodeCapabilityFlagBitsKHR::eEmphasisMap
9707     Возвращает "EmphasisMap"
9708   Ветка default
9708     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981582"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9712 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeFeedbackFlagBitsKHR value)
```

Границы Ctags · строки 9712–9721

```
9714 Выбор ветви — switch ( value )
9716   Ветка VideoEncodeFeedbackFlagBitsKHR::eBitstreamBufferOffset
9716     Возвращает "BitstreamBufferOffset"
9717   Ветка VideoEncodeFeedbackFlagBitsKHR::eBitstreamBytesWritten
9717     Возвращает "BitstreamBytesWritten"
9718   Ветка VideoEncodeFeedbackFlagBitsKHR::eBitstreamHasOverrides
9718     Возвращает "BitstreamHasOverrides"
9719   Ветка default
9719     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981583"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9723 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeUsageFlagBitsKHR value)
```

Границы Ctags · строки 9723–9734

```
9725 Выбор ветви — switch ( value )
9727   Ветка VideoEncodeUsageFlagBitsKHR::eDefault
9727     Возвращает "Default"
9728   Ветка VideoEncodeUsageFlagBitsKHR::eTranscoding
9728     Возвращает "Transcoding"
9729   Ветка VideoEncodeUsageFlagBitsKHR::eStreaming
9729     Возвращает "Streaming"
9730   Ветка VideoEncodeUsageFlagBitsKHR::eRecording
9730     Возвращает "Recording"
9731   Ветка VideoEncodeUsageFlagBitsKHR::eConferencing
9731     Возвращает "Conferencing"
9732   Ветка default
9732     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981584"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9736 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeContentFlagBitsKHR value)
```

Границы Ctags · строки 9736–9746

```
9738 Выбор ветви — switch ( value )
9740   Ветка VideoEncodeContentFlagBitsKHR::eDefault
9740     Возвращает "Default"
9741   Ветка VideoEncodeContentFlagBitsKHR::eCamera
9741     Возвращает "Camera"
9742   Ветка VideoEncodeContentFlagBitsKHR::eDesktop
9742     Возвращает "Desktop"
9743   Ветка VideoEncodeContentFlagBitsKHR::eRendered
9743     Возвращает "Rendered"
9744   Ветка default
9744     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981585"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9748 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeTuningModeKHR value)
```

Границы Ctags · строки 9748–9759

```
9750 Выбор ветви — switch ( value )
9752   Ветка VideoEncodeTuningModeKHR::eDefault
9752     Возвращает "Default"
9753   Ветка VideoEncodeTuningModeKHR::eHighQuality
9753     Возвращает "HighQuality"
9754   Ветка VideoEncodeTuningModeKHR::eLowLatency
9754     Возвращает "LowLatency"
9755   Ветка VideoEncodeTuningModeKHR::eUltraLowLatency
9755     Возвращает "UltraLowLatency"
9756   Ветка VideoEncodeTuningModeKHR::eLossless
9756     Возвращает "Lossless"
9757   Ветка default
9757     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981586"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9761 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRateControlModeFlagBitsKHR value)
```

Границы Ctags · строки 9761–9771

```
9763 Выбор ветви — switch ( value )
9765   Ветка VideoEncodeRateControlModeFlagBitsKHR::eDefault
9765     Возвращает "Default"
9766   Ветка VideoEncodeRateControlModeFlagBitsKHR::eDisabled
9766     Возвращает "Disabled"
9767   Ветка VideoEncodeRateControlModeFlagBitsKHR::eCbr
9767     Возвращает "Cbr"
9768   Ветка VideoEncodeRateControlModeFlagBitsKHR::eVbr
9768     Возвращает "Vbr"
9769   Ветка default
9769     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981587"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9773 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeFlagBitsKHR value)
```

Границы Ctags · строки 9773–9782

```
9775 Выбор ветви — switch ( value )
9777   Ветка VideoEncodeFlagBitsKHR::eIntraRefresh
9777     Возвращает "IntraRefresh"
9778   Ветка VideoEncodeFlagBitsKHR::eWithQuantizationDeltaMap
9778     Возвращает "WithQuantizationDeltaMap"
9779   Ветка VideoEncodeFlagBitsKHR::eWithEmphasisMap
9779     Возвращает "WithEmphasisMap"
9780   Ветка default
9780     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981588"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9784 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRateControlFlagBitsKHR)
```

Границы Ctags · строки 9784–9787

```
9786 Возвращает "(void)"
```

<a id="sym-1981589"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9791 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceDiagnosticsConfigFlagBitsNV value)
```

Границы Ctags · строки 9791–9801

```
9793 Выбор ветви — switch ( value )
9795   Ветка DeviceDiagnosticsConfigFlagBitsNV::eEnableShaderDebugInfo
9795     Возвращает "EnableShaderDebugInfo"
9796   Ветка DeviceDiagnosticsConfigFlagBitsNV::eEnableResourceTracking
9796     Возвращает "EnableResourceTracking"
9797   Ветка DeviceDiagnosticsConfigFlagBitsNV::eEnableAutomaticCheckpoints
9797     Возвращает "EnableAutomaticCheckpoints"
9798   Ветка DeviceDiagnosticsConfigFlagBitsNV::eEnableShaderErrorReporting
9798     Возвращает "EnableShaderErrorReporting"
9799   Ветка default
9799     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981590"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9805 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(TileShadingRenderPassFlagBitsQCOM value)
```

Границы Ctags · строки 9805–9813

```
9807 Выбор ветви — switch ( value )
9809   Ветка TileShadingRenderPassFlagBitsQCOM::eEnable
9809     Возвращает "Enable"
9810   Ветка TileShadingRenderPassFlagBitsQCOM::ePerTileExecution
9810     Возвращает "PerTileExecution"
9811   Ветка default
9811     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981591"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9818 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ExportMetalObjectTypeFlagBitsEXT value)
```

Границы Ctags · строки 9818–9830

```
9820 Выбор ветви — switch ( value )
9822   Ветка ExportMetalObjectTypeFlagBitsEXT::eMetalDevice
9822     Возвращает "MetalDevice"
9823   Ветка ExportMetalObjectTypeFlagBitsEXT::eMetalCommandQueue
9823     Возвращает "MetalCommandQueue"
9824   Ветка ExportMetalObjectTypeFlagBitsEXT::eMetalBuffer
9824     Возвращает "MetalBuffer"
9825   Ветка ExportMetalObjectTypeFlagBitsEXT::eMetalTexture
9825     Возвращает "MetalTexture"
9826   Ветка ExportMetalObjectTypeFlagBitsEXT::eMetalIosurface
9826     Возвращает "MetalIosurface"
9827   Ветка ExportMetalObjectTypeFlagBitsEXT::eMetalSharedEvent
9827     Возвращает "MetalSharedEvent"
9828   Ветка default
9828     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981592"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9835 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(GraphicsPipelineLibraryFlagBitsEXT value)
```

Границы Ctags · строки 9835–9845

```
9837 Выбор ветви — switch ( value )
9839   Ветка GraphicsPipelineLibraryFlagBitsEXT::eVertexInputInterface
9839     Возвращает "VertexInputInterface"
9840   Ветка GraphicsPipelineLibraryFlagBitsEXT::ePreRasterizationShaders
9840     Возвращает "PreRasterizationShaders"
9841   Ветка GraphicsPipelineLibraryFlagBitsEXT::eFragmentShader
9841     Возвращает "FragmentShader"
9842   Ветка GraphicsPipelineLibraryFlagBitsEXT::eFragmentOutputInterface
9842     Возвращает "FragmentOutputInterface"
9843   Ветка default
9843     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981593"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9849 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FragmentShadingRateNV value)
```

Границы Ctags · строки 9849–9867

```
9851 Выбор ветви — switch ( value )
9853   Ветка FragmentShadingRateNV::e1InvocationPerPixel
9853     Возвращает "1InvocationPerPixel"
9854   Ветка FragmentShadingRateNV::e1InvocationPer1X2Pixels
9854     Возвращает "1InvocationPer1X2Pixels"
9855   Ветка FragmentShadingRateNV::e1InvocationPer2X1Pixels
9855     Возвращает "1InvocationPer2X1Pixels"
9856   Ветка FragmentShadingRateNV::e1InvocationPer2X2Pixels
9856     Возвращает "1InvocationPer2X2Pixels"
9857   Ветка FragmentShadingRateNV::e1InvocationPer2X4Pixels
9857     Возвращает "1InvocationPer2X4Pixels"
9858   Ветка FragmentShadingRateNV::e1InvocationPer4X2Pixels
9858     Возвращает "1InvocationPer4X2Pixels"
9859   Ветка FragmentShadingRateNV::e1InvocationPer4X4Pixels
9859     Возвращает "1InvocationPer4X4Pixels"
9860   Ветка FragmentShadingRateNV::e2InvocationsPerPixel
9860     Возвращает "2InvocationsPerPixel"
9861   Ветка FragmentShadingRateNV::e4InvocationsPerPixel
9861     Возвращает "4InvocationsPerPixel"
9862   Ветка FragmentShadingRateNV::e8InvocationsPerPixel
9862     Возвращает "8InvocationsPerPixel"
9863   Ветка FragmentShadingRateNV::e16InvocationsPerPixel
9863     Возвращает "16InvocationsPerPixel"
9864   Ветка FragmentShadingRateNV::eNoInvocations
9864     Возвращает "NoInvocations"
9865   Ветка default
9865     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981594"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9869 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FragmentShadingRateTypeNV value)
```

Границы Ctags · строки 9869–9877

```
9871 Выбор ветви — switch ( value )
9873   Ветка FragmentShadingRateTypeNV::eFragmentSize
9873     Возвращает "FragmentSize"
9874   Ветка FragmentShadingRateTypeNV::eEnums
9874     Возвращает "Enums"
9875   Ветка default
9875     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981595"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9881 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureMotionInstanceTypeNV value)
```

Границы Ctags · строки 9881–9890

```
9883 Выбор ветви — switch ( value )
9885   Ветка AccelerationStructureMotionInstanceTypeNV::eStatic
9885     Возвращает "Static"
9886   Ветка AccelerationStructureMotionInstanceTypeNV::eMatrixMotion
9886     Возвращает "MatrixMotion"
9887   Ветка AccelerationStructureMotionInstanceTypeNV::eSrtMotion
9887     Возвращает "SrtMotion"
9888   Ветка default
9888     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981596"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9892 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureMotionInfoFlagBitsNV)
```

Границы Ctags · строки 9892–9895

```
9894 Возвращает "(void)"
```

<a id="sym-1981597"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9897 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccelerationStructureMotionInstanceFlagBitsNV)
```

Границы Ctags · строки 9897–9900

```
9899 Возвращает "(void)"
```

<a id="sym-1981598"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9904 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageCompressionFlagBitsEXT value)
```

Границы Ctags · строки 9904–9914

```
9906 Выбор ветви — switch ( value )
9908   Ветка ImageCompressionFlagBitsEXT::eDefault
9908     Возвращает "Default"
9909   Ветка ImageCompressionFlagBitsEXT::eFixedRateDefault
9909     Возвращает "FixedRateDefault"
9910   Ветка ImageCompressionFlagBitsEXT::eFixedRateExplicit
9910     Возвращает "FixedRateExplicit"
9911   Ветка ImageCompressionFlagBitsEXT::eDisabled
9911     Возвращает "Disabled"
9912   Ветка default
9912     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981599"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9916 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageCompressionFixedRateFlagBitsEXT value)
```

Границы Ctags · строки 9916–9947

```
9918 Выбор ветви — switch ( value )
9920   Ветка ImageCompressionFixedRateFlagBitsEXT::eNone
9920     Возвращает "None"
9921   Ветка ImageCompressionFixedRateFlagBitsEXT::e1Bpc
9921     Возвращает "1Bpc"
9922   Ветка ImageCompressionFixedRateFlagBitsEXT::e2Bpc
9922     Возвращает "2Bpc"
9923   Ветка ImageCompressionFixedRateFlagBitsEXT::e3Bpc
9923     Возвращает "3Bpc"
9924   Ветка ImageCompressionFixedRateFlagBitsEXT::e4Bpc
9924     Возвращает "4Bpc"
9925   Ветка ImageCompressionFixedRateFlagBitsEXT::e5Bpc
9925     Возвращает "5Bpc"
9926   Ветка ImageCompressionFixedRateFlagBitsEXT::e6Bpc
9926     Возвращает "6Bpc"
9927   Ветка ImageCompressionFixedRateFlagBitsEXT::e7Bpc
9927     Возвращает "7Bpc"
9928   Ветка ImageCompressionFixedRateFlagBitsEXT::e8Bpc
9928     Возвращает "8Bpc"
9929   Ветка ImageCompressionFixedRateFlagBitsEXT::e9Bpc
9929     Возвращает "9Bpc"
9930   Ветка ImageCompressionFixedRateFlagBitsEXT::e10Bpc
9930     Возвращает "10Bpc"
9931   Ветка ImageCompressionFixedRateFlagBitsEXT::e11Bpc
9931     Возвращает "11Bpc"
9932   Ветка ImageCompressionFixedRateFlagBitsEXT::e12Bpc
9932     Возвращает "12Bpc"
9933   Ветка ImageCompressionFixedRateFlagBitsEXT::e13Bpc
9933     Возвращает "13Bpc"
9934   Ветка ImageCompressionFixedRateFlagBitsEXT::e14Bpc
9934     Возвращает "14Bpc"
9935   Ветка ImageCompressionFixedRateFlagBitsEXT::e15Bpc
9935     Возвращает "15Bpc"
9936   Ветка ImageCompressionFixedRateFlagBitsEXT::e16Bpc
9936     Возвращает "16Bpc"
9937   Ветка ImageCompressionFixedRateFlagBitsEXT::e17Bpc
9937     Возвращает "17Bpc"
9938   Ветка ImageCompressionFixedRateFlagBitsEXT::e18Bpc
9938     Возвращает "18Bpc"
9939   Ветка ImageCompressionFixedRateFlagBitsEXT::e19Bpc
9939     Возвращает "19Bpc"
9940   Ветка ImageCompressionFixedRateFlagBitsEXT::e20Bpc
9940     Возвращает "20Bpc"
9941   Ветка ImageCompressionFixedRateFlagBitsEXT::e21Bpc
9941     Возвращает "21Bpc"
9942   Ветка ImageCompressionFixedRateFlagBitsEXT::e22Bpc
9942     Возвращает "22Bpc"
9943   Ветка ImageCompressionFixedRateFlagBitsEXT::e23Bpc
9943     Возвращает "23Bpc"
9944   Ветка ImageCompressionFixedRateFlagBitsEXT::e24Bpc
9944     Возвращает "24Bpc"
9945   Ветка default
9945     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981600"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9951 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceFaultAddressTypeEXT value)
```

Границы Ctags · строки 9951–9964

```
9953 Выбор ветви — switch ( value )
9955   Ветка DeviceFaultAddressTypeEXT::eNone
9955     Возвращает "None"
9956   Ветка DeviceFaultAddressTypeEXT::eReadInvalid
9956     Возвращает "ReadInvalid"
9957   Ветка DeviceFaultAddressTypeEXT::eWriteInvalid
9957     Возвращает "WriteInvalid"
9958   Ветка DeviceFaultAddressTypeEXT::eExecuteInvalid
9958     Возвращает "ExecuteInvalid"
9959   Ветка DeviceFaultAddressTypeEXT::eInstructionPointerUnknown
9959     Возвращает "InstructionPointerUnknown"
9960   Ветка DeviceFaultAddressTypeEXT::eInstructionPointerInvalid
9960     Возвращает "InstructionPointerInvalid"
9961   Ветка DeviceFaultAddressTypeEXT::eInstructionPointerFault
9961     Возвращает "InstructionPointerFault"
9962   Ветка default
9962     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981601"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9966 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceFaultVendorBinaryHeaderVersionEXT value)
```

Границы Ctags · строки 9966–9973

```
9968 Выбор ветви — switch ( value )
9970   Ветка DeviceFaultVendorBinaryHeaderVersionEXT::eOne
9970     Возвращает "One"
9971   Ветка default
9971     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981602"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9978 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DirectFBSurfaceCreateFlagBitsEXT)
```

Границы Ctags · строки 9978–9981

```
9980 Возвращает "(void)"
```

<a id="sym-1981603"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9986 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceAddressBindingFlagBitsEXT value)
```

Границы Ctags · строки 9986–9993

```
9988 Выбор ветви — switch ( value )
9990   Ветка DeviceAddressBindingFlagBitsEXT::eInternalObject
9990     Возвращает "InternalObject"
9991   Ветка default
9991     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981604"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 9995 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DeviceAddressBindingTypeEXT value)
```

Границы Ctags · строки 9995–10003

```
9997 Выбор ветви — switch ( value )
9999   Ветка DeviceAddressBindingTypeEXT::eBind
9999     Возвращает "Bind"
10000   Ветка DeviceAddressBindingTypeEXT::eUnbind
10000     Возвращает "Unbind"
10001   Ветка default
10001     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981605"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10008 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageConstraintsInfoFlagBitsFUCHSIA value)
```

Границы Ctags · строки 10008–10019

```
10010 Выбор ветви — switch ( value )
10012   Ветка ImageConstraintsInfoFlagBitsFUCHSIA::eCpuReadRarely
10012     Возвращает "CpuReadRarely"
10013   Ветка ImageConstraintsInfoFlagBitsFUCHSIA::eCpuReadOften
10013     Возвращает "CpuReadOften"
10014   Ветка ImageConstraintsInfoFlagBitsFUCHSIA::eCpuWriteRarely
10014     Возвращает "CpuWriteRarely"
10015   Ветка ImageConstraintsInfoFlagBitsFUCHSIA::eCpuWriteOften
10015     Возвращает "CpuWriteOften"
10016   Ветка ImageConstraintsInfoFlagBitsFUCHSIA::eProtectedOptional
10016     Возвращает "ProtectedOptional"
10017   Ветка default
10017     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981606"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10021 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ImageFormatConstraintsFlagBitsFUCHSIA)
```

Границы Ctags · строки 10021–10024

```
10023 Возвращает "(void)"
```

<a id="sym-1981607"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10029 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(FrameBoundaryFlagBitsEXT value)
```

Границы Ctags · строки 10029–10036

```
10031 Выбор ветви — switch ( value )
10033   Ветка FrameBoundaryFlagBitsEXT::eFrameEnd
10033     Возвращает "FrameEnd"
10034   Ветка default
10034     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981608"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10041 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ScreenSurfaceCreateFlagBitsQNX)
```

Границы Ctags · строки 10041–10044

```
10043 Возвращает "(void)"
```

<a id="sym-1981609"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10049 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRgbModelConversionFlagBitsVALVE value)
```

Границы Ctags · строки 10049–10060

```
10051 Выбор ветви — switch ( value )
10053   Ветка VideoEncodeRgbModelConversionFlagBitsVALVE::eRgbIdentity
10053     Возвращает "RgbIdentity"
10054   Ветка VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcrIdentity
10054     Возвращает "YcbcrIdentity"
10055   Ветка VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcr709
10055     Возвращает "Ycbcr709"
10056   Ветка VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcr601
10056     Возвращает "Ycbcr601"
10057   Ветка VideoEncodeRgbModelConversionFlagBitsVALVE::eYcbcr2020
10057     Возвращает "Ycbcr2020"
10058   Ветка default
10058     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981610"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10062 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRgbRangeCompressionFlagBitsVALVE value)
```

Границы Ctags · строки 10062–10070

```
10064 Выбор ветви — switch ( value )
10066   Ветка VideoEncodeRgbRangeCompressionFlagBitsVALVE::eFullRange
10066     Возвращает "FullRange"
10067   Ветка VideoEncodeRgbRangeCompressionFlagBitsVALVE::eNarrowRange
10067     Возвращает "NarrowRange"
10068   Ветка default
10068     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981611"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10072 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeRgbChromaOffsetFlagBitsVALVE value)
```

Границы Ctags · строки 10072–10080

```
10074 Выбор ветви — switch ( value )
10076   Ветка VideoEncodeRgbChromaOffsetFlagBitsVALVE::eCositedEven
10076     Возвращает "CositedEven"
10077   Ветка VideoEncodeRgbChromaOffsetFlagBitsVALVE::eMidpoint
10077     Возвращает "Midpoint"
10078   Ветка default
10078     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981612"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10084 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MicromapTypeEXT value)
```

Границы Ctags · строки 10084–10094

```
10086 Выбор ветви — switch ( value )
10088   Ветка MicromapTypeEXT::eOpacityMicromap
10088     Возвращает "OpacityMicromap"
10089   Ветка препроцессора — #if defined( VK_ENABLE_BETA_EXTENSIONS )
10090     Ветка MicromapTypeEXT::eDisplacementMicromapNV
10090       Возвращает "DisplacementMicromapNV"
10092   Ветка default
10092     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981613"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10096 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BuildMicromapFlagBitsEXT value)
```

Границы Ctags · строки 10096–10105

```
10098 Выбор ветви — switch ( value )
10100   Ветка BuildMicromapFlagBitsEXT::ePreferFastTrace
10100     Возвращает "PreferFastTrace"
10101   Ветка BuildMicromapFlagBitsEXT::ePreferFastBuild
10101     Возвращает "PreferFastBuild"
10102   Ветка BuildMicromapFlagBitsEXT::eAllowCompaction
10102     Возвращает "AllowCompaction"
10103   Ветка default
10103     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981614"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10107 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CopyMicromapModeEXT value)
```

Границы Ctags · строки 10107–10117

```
10109 Выбор ветви — switch ( value )
10111   Ветка CopyMicromapModeEXT::eClone
10111     Возвращает "Clone"
10112   Ветка CopyMicromapModeEXT::eSerialize
10112     Возвращает "Serialize"
10113   Ветка CopyMicromapModeEXT::eDeserialize
10113     Возвращает "Deserialize"
10114   Ветка CopyMicromapModeEXT::eCompact
10114     Возвращает "Compact"
10115   Ветка default
10115     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981615"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10119 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MicromapCreateFlagBitsEXT value)
```

Границы Ctags · строки 10119–10126

```
10121 Выбор ветви — switch ( value )
10123   Ветка MicromapCreateFlagBitsEXT::eDeviceAddressCaptureReplay
10123     Возвращает "DeviceAddressCaptureReplay"
10124   Ветка default
10124     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981616"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10128 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BuildMicromapModeEXT value)
```

Границы Ctags · строки 10128–10135

```
10130 Выбор ветви — switch ( value )
10132   Ветка BuildMicromapModeEXT::eBuild
10132     Возвращает "Build"
10133   Ветка default
10133     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981617"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10137 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpacityMicromapFormatEXT value)
```

Границы Ctags · строки 10137–10145

```
10139 Выбор ветви — switch ( value )
10141   Ветка OpacityMicromapFormatEXT::e2State
10141     Возвращает "2State"
10142   Ветка OpacityMicromapFormatEXT::e4State
10142     Возвращает "4State"
10143   Ветка default
10143     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981618"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10147 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpacityMicromapSpecialIndexEXT value)
```

Границы Ctags · строки 10147–10158

```
10149 Выбор ветви — switch ( value )
10151   Ветка OpacityMicromapSpecialIndexEXT::eFullyTransparent
10151     Возвращает "FullyTransparent"
10152   Ветка OpacityMicromapSpecialIndexEXT::eFullyOpaque
10152     Возвращает "FullyOpaque"
10153   Ветка OpacityMicromapSpecialIndexEXT::eFullyUnknownTransparent
10153     Возвращает "FullyUnknownTransparent"
10154   Ветка OpacityMicromapSpecialIndexEXT::eFullyUnknownOpaque
10154     Возвращает "FullyUnknownOpaque"
10155   Ветка OpacityMicromapSpecialIndexEXT::eClusterGeometryDisableOpacityMicromapNV
10155     Возвращает "ClusterGeometryDisableOpacityMicromapNV"
10156   Ветка default
10156     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981619"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10163 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplacementMicromapFormatNV value)
```

Границы Ctags · строки 10163–10172

```
10165 Выбор ветви — switch ( value )
10167   Ветка DisplacementMicromapFormatNV::e64Triangles64Bytes
10167     Возвращает "64Triangles64Bytes"
10168   Ветка DisplacementMicromapFormatNV::e256Triangles128Bytes
10168     Возвращает "256Triangles128Bytes"
10169   Ветка DisplacementMicromapFormatNV::e1024Triangles128Bytes
10169     Возвращает "1024Triangles128Bytes"
10170   Ветка default
10170     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981620"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10177 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PhysicalDeviceSchedulingControlsFlagBitsARM value)
```

Границы Ctags · строки 10177–10184

```
10179 Выбор ветви — switch ( value )
10181   Ветка PhysicalDeviceSchedulingControlsFlagBitsARM::eShaderCoreCount
10181     Возвращает "ShaderCoreCount"
10182   Ветка default
10182     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981621"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10188 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RayTracingLssIndexingModeNV value)
```

Границы Ctags · строки 10188–10196

```
10190 Выбор ветви — switch ( value )
10192   Ветка RayTracingLssIndexingModeNV::eList
10192     Возвращает "List"
10193   Ветка RayTracingLssIndexingModeNV::eSuccessive
10193     Возвращает "Successive"
10194   Ветка default
10194     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981622"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10198 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RayTracingLssPrimitiveEndCapsModeNV value)
```

Границы Ctags · строки 10198–10206

```
10200 Выбор ветви — switch ( value )
10202   Ветка RayTracingLssPrimitiveEndCapsModeNV::eNone
10202     Возвращает "None"
10203   Ветка RayTracingLssPrimitiveEndCapsModeNV::eChained
10203     Возвращает "Chained"
10204   Ветка default
10204     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981623"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10210 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SubpassMergeStatusEXT value)
```

Границы Ctags · строки 10210–10230

```
10212 Выбор ветви — switch ( value )
10214   Ветка SubpassMergeStatusEXT::eMerged
10214     Возвращает "Merged"
10215   Ветка SubpassMergeStatusEXT::eDisallowed
10215     Возвращает "Disallowed"
10216   Ветка SubpassMergeStatusEXT::eNotMergedSideEffects
10216     Возвращает "NotMergedSideEffects"
10217   Ветка SubpassMergeStatusEXT::eNotMergedSamplesMismatch
10217     Возвращает "NotMergedSamplesMismatch"
10218   Ветка SubpassMergeStatusEXT::eNotMergedViewsMismatch
10218     Возвращает "NotMergedViewsMismatch"
10219   Ветка SubpassMergeStatusEXT::eNotMergedAliasing
10219     Возвращает "NotMergedAliasing"
10220   Ветка SubpassMergeStatusEXT::eNotMergedDependencies
10220     Возвращает "NotMergedDependencies"
10221   Ветка SubpassMergeStatusEXT::eNotMergedIncompatibleInputAttachment
10221     Возвращает "NotMergedIncompatibleInputAttachment"
10222   Ветка SubpassMergeStatusEXT::eNotMergedTooManyAttachments
10222     Возвращает "NotMergedTooManyAttachments"
10223   Ветка SubpassMergeStatusEXT::eNotMergedInsufficientStorage
10223     Возвращает "NotMergedInsufficientStorage"
10224   Ветка SubpassMergeStatusEXT::eNotMergedDepthStencilCount
10224     Возвращает "NotMergedDepthStencilCount"
10225   Ветка SubpassMergeStatusEXT::eNotMergedResolveAttachmentReuse
10225     Возвращает "NotMergedResolveAttachmentReuse"
10226   Ветка SubpassMergeStatusEXT::eNotMergedSingleSubpass
10226     Возвращает "NotMergedSingleSubpass"
10227   Ветка SubpassMergeStatusEXT::eNotMergedUnspecified
10227     Возвращает "NotMergedUnspecified"
10228   Ветка default
10228     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981624"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10234 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DirectDriverLoadingModeLUNARG value)
```

Границы Ctags · строки 10234–10242

```
10236 Выбор ветви — switch ( value )
10238   Ветка DirectDriverLoadingModeLUNARG::eExclusive
10238     Возвращает "Exclusive"
10239   Ветка DirectDriverLoadingModeLUNARG::eInclusive
10239     Возвращает "Inclusive"
10240   Ветка default
10240     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981625"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10244 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DirectDriverLoadingFlagBitsLUNARG)
```

Границы Ctags · строки 10244–10247

```
10246 Возвращает "(void)"
```

<a id="sym-1981626"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10251 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(TensorCreateFlagBitsARM value)
```

Границы Ctags · строки 10251–10261

```
10253 Выбор ветви — switch ( value )
10255   Ветка TensorCreateFlagBitsARM::eMutableFormat
10255     Возвращает "MutableFormat"
10256   Ветка TensorCreateFlagBitsARM::eProtected
10256     Возвращает "Protected"
10257   Ветка TensorCreateFlagBitsARM::eDescriptorHeapCaptureReplay
10257     Возвращает "DescriptorHeapCaptureReplay"
10258   Ветка TensorCreateFlagBitsARM::eDescriptorBufferCaptureReplay
10258     Возвращает "DescriptorBufferCaptureReplay"
10259   Ветка default
10259     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981627"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10263 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(TensorUsageFlagBitsARM value)
```

Границы Ctags · строки 10263–10274

```
10265 Выбор ветви — switch ( value )
10267   Ветка TensorUsageFlagBitsARM::eShader
10267     Возвращает "Shader"
10268   Ветка TensorUsageFlagBitsARM::eTransferSrc
10268     Возвращает "TransferSrc"
10269   Ветка TensorUsageFlagBitsARM::eTransferDst
10269     Возвращает "TransferDst"
10270   Ветка TensorUsageFlagBitsARM::eImageAliasing
10270     Возвращает "ImageAliasing"
10271   Ветка TensorUsageFlagBitsARM::eDataGraph
10271     Возвращает "DataGraph"
10272   Ветка default
10272     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981628"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10276 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(TensorTilingARM value)
```

Границы Ctags · строки 10276–10284

```
10278 Выбор ветви — switch ( value )
10280   Ветка TensorTilingARM::eOptimal
10280     Возвращает "Optimal"
10281   Ветка TensorTilingARM::eLinear
10281     Возвращает "Linear"
10282   Ветка default
10282     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981629"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10288 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowUsageFlagBitsNV value)
```

Границы Ctags · строки 10288–10300

```
10290 Выбор ветви — switch ( value )
10292   Ветка OpticalFlowUsageFlagBitsNV::eUnknown
10292     Возвращает "Unknown"
10293   Ветка OpticalFlowUsageFlagBitsNV::eInput
10293     Возвращает "Input"
10294   Ветка OpticalFlowUsageFlagBitsNV::eOutput
10294     Возвращает "Output"
10295   Ветка OpticalFlowUsageFlagBitsNV::eHint
10295     Возвращает "Hint"
10296   Ветка OpticalFlowUsageFlagBitsNV::eCost
10296     Возвращает "Cost"
10297   Ветка OpticalFlowUsageFlagBitsNV::eGlobalFlow
10297     Возвращает "GlobalFlow"
10298   Ветка default
10298     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981630"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10302 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowGridSizeFlagBitsNV value)
```

Границы Ctags · строки 10302–10313

```
10304 Выбор ветви — switch ( value )
10306   Ветка OpticalFlowGridSizeFlagBitsNV::eUnknown
10306     Возвращает "Unknown"
10307   Ветка OpticalFlowGridSizeFlagBitsNV::e1X1
10307     Возвращает "1X1"
10308   Ветка OpticalFlowGridSizeFlagBitsNV::e2X2
10308     Возвращает "2X2"
10309   Ветка OpticalFlowGridSizeFlagBitsNV::e4X4
10309     Возвращает "4X4"
10310   Ветка OpticalFlowGridSizeFlagBitsNV::e8X8
10310     Возвращает "8X8"
10311   Ветка default
10311     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981631"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10315 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowPerformanceLevelNV value)
```

Границы Ctags · строки 10315–10325

```
10317 Выбор ветви — switch ( value )
10319   Ветка OpticalFlowPerformanceLevelNV::eUnknown
10319     Возвращает "Unknown"
10320   Ветка OpticalFlowPerformanceLevelNV::eSlow
10320     Возвращает "Slow"
10321   Ветка OpticalFlowPerformanceLevelNV::eMedium
10321     Возвращает "Medium"
10322   Ветка OpticalFlowPerformanceLevelNV::eFast
10322     Возвращает "Fast"
10323   Ветка default
10323     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981632"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10327 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowSessionBindingPointNV value)
```

Границы Ctags · строки 10327–10342

```
10329 Выбор ветви — switch ( value )
10331   Ветка OpticalFlowSessionBindingPointNV::eUnknown
10331     Возвращает "Unknown"
10332   Ветка OpticalFlowSessionBindingPointNV::eInput
10332     Возвращает "Input"
10333   Ветка OpticalFlowSessionBindingPointNV::eReference
10333     Возвращает "Reference"
10334   Ветка OpticalFlowSessionBindingPointNV::eHint
10334     Возвращает "Hint"
10335   Ветка OpticalFlowSessionBindingPointNV::eFlowVector
10335     Возвращает "FlowVector"
10336   Ветка OpticalFlowSessionBindingPointNV::eBackwardFlowVector
10336     Возвращает "BackwardFlowVector"
10337   Ветка OpticalFlowSessionBindingPointNV::eCost
10337     Возвращает "Cost"
10338   Ветка OpticalFlowSessionBindingPointNV::eBackwardCost
10338     Возвращает "BackwardCost"
10339   Ветка OpticalFlowSessionBindingPointNV::eGlobalFlow
10339     Возвращает "GlobalFlow"
10340   Ветка default
10340     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981633"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10344 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowSessionCreateFlagBitsNV value)
```

Границы Ctags · строки 10344–10355

```
10346 Выбор ветви — switch ( value )
10348   Ветка OpticalFlowSessionCreateFlagBitsNV::eEnableHint
10348     Возвращает "EnableHint"
10349   Ветка OpticalFlowSessionCreateFlagBitsNV::eEnableCost
10349     Возвращает "EnableCost"
10350   Ветка OpticalFlowSessionCreateFlagBitsNV::eEnableGlobalFlow
10350     Возвращает "EnableGlobalFlow"
10351   Ветка OpticalFlowSessionCreateFlagBitsNV::eAllowRegions
10351     Возвращает "AllowRegions"
10352   Ветка OpticalFlowSessionCreateFlagBitsNV::eBothDirections
10352     Возвращает "BothDirections"
10353   Ветка default
10353     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981634"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10357 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OpticalFlowExecuteFlagBitsNV value)
```

Границы Ctags · строки 10357–10364

```
10359 Выбор ветви — switch ( value )
10361   Ветка OpticalFlowExecuteFlagBitsNV::eDisableTemporalHints
10361     Возвращает "DisableTemporalHints"
10362   Ветка default
10362     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981635"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10368 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AntiLagModeAMD value)
```

Границы Ctags · строки 10368–10377

```
10370 Выбор ветви — switch ( value )
10372   Ветка AntiLagModeAMD::eDriverControl
10372     Возвращает "DriverControl"
10373   Ветка AntiLagModeAMD::eOn
10373     Возвращает "On"
10374   Ветка AntiLagModeAMD::eOff
10374     Возвращает "Off"
10375   Ветка default
10375     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981636"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10379 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AntiLagStageAMD value)
```

Границы Ctags · строки 10379–10387

```
10381 Выбор ветви — switch ( value )
10383   Ветка AntiLagStageAMD::eInput
10383     Возвращает "Input"
10384   Ветка AntiLagStageAMD::ePresent
10384     Возвращает "Present"
10385   Ветка default
10385     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981637"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10392 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CompressedTriangleFormatAMDX value)
```

Границы Ctags · строки 10392–10399

```
10394 Выбор ветви — switch ( value )
10396   Ветка CompressedTriangleFormatAMDX::eDgf1
10396     Возвращает "Dgf1"
10397   Ветка default
10397     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981638"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10404 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderCreateFlagBitsEXT value)
```

Границы Ctags · строки 10404–10420

```
10406 Выбор ветви — switch ( value )
10408   Ветка ShaderCreateFlagBitsEXT::eLinkStage
10408     Возвращает "LinkStage"
10409   Ветка ShaderCreateFlagBitsEXT::eDescriptorHeap
10409     Возвращает "DescriptorHeap"
10410   Ветка ShaderCreateFlagBitsEXT::eAllowVaryingSubgroupSize
10410     Возвращает "AllowVaryingSubgroupSize"
10411   Ветка ShaderCreateFlagBitsEXT::eRequireFullSubgroups
10411     Возвращает "RequireFullSubgroups"
10412   Ветка ShaderCreateFlagBitsEXT::eNoTaskShader
10412     Возвращает "NoTaskShader"
10413   Ветка ShaderCreateFlagBitsEXT::eDispatchBase
10413     Возвращает "DispatchBase"
10414   Ветка ShaderCreateFlagBitsEXT::eFragmentShadingRateAttachment
10414     Возвращает "FragmentShadingRateAttachment"
10415   Ветка ShaderCreateFlagBitsEXT::eFragmentDensityMapAttachment
10415     Возвращает "FragmentDensityMapAttachment"
10416   Ветка ShaderCreateFlagBitsEXT::eIndirectBindable
10416     Возвращает "IndirectBindable"
10417   Ветка ShaderCreateFlagBitsEXT::e64BitIndexing
10417     Возвращает "64BitIndexing"
10418   Ветка default
10418     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981639"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10422 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ShaderCodeTypeEXT value)
```

Границы Ctags · строки 10422–10430

```
10424 Выбор ветви — switch ( value )
10426   Ветка ShaderCodeTypeEXT::eBinary
10426     Возвращает "Binary"
10427   Ветка ShaderCodeTypeEXT::eSpirv
10427     Возвращает "Spirv"
10428   Ветка default
10428     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981640"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10434 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PresentScalingFlagBitsKHR value)
```

Границы Ctags · строки 10434–10443

```
10436 Выбор ветви — switch ( value )
10438   Ветка PresentScalingFlagBitsKHR::eOneToOne
10438     Возвращает "OneToOne"
10439   Ветка PresentScalingFlagBitsKHR::eAspectRatioStretch
10439     Возвращает "AspectRatioStretch"
10440   Ветка PresentScalingFlagBitsKHR::eStretch
10440     Возвращает "Stretch"
10441   Ветка default
10441     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981641"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10445 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PresentGravityFlagBitsKHR value)
```

Границы Ctags · строки 10445–10454

```
10447 Выбор ветви — switch ( value )
10449   Ветка PresentGravityFlagBitsKHR::eMin
10449     Возвращает "Min"
10450   Ветка PresentGravityFlagBitsKHR::eMax
10450     Возвращает "Max"
10451   Ветка PresentGravityFlagBitsKHR::eCentered
10451     Возвращает "Centered"
10452   Ветка default
10452     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981642"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10458 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CooperativeVectorMatrixLayoutNV value)
```

Границы Ctags · строки 10458–10468

```
10460 Выбор ветви — switch ( value )
10462   Ветка CooperativeVectorMatrixLayoutNV::eRowMajor
10462     Возвращает "RowMajor"
10463   Ветка CooperativeVectorMatrixLayoutNV::eColumnMajor
10463     Возвращает "ColumnMajor"
10464   Ветка CooperativeVectorMatrixLayoutNV::eInferencingOptimal
10464     Возвращает "InferencingOptimal"
10465   Ветка CooperativeVectorMatrixLayoutNV::eTrainingOptimal
10465     Возвращает "TrainingOptimal"
10466   Ветка default
10466     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981643"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10470 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ComponentTypeKHR value)
```

Границы Ctags · строки 10470–10492

```
10472 Выбор ветви — switch ( value )
10474   Ветка ComponentTypeKHR::eFloat16
10474     Возвращает "Float16"
10475   Ветка ComponentTypeKHR::eFloat32
10475     Возвращает "Float32"
10476   Ветка ComponentTypeKHR::eFloat64
10476     Возвращает "Float64"
10477   Ветка ComponentTypeKHR::eSint8
10477     Возвращает "Sint8"
10478   Ветка ComponentTypeKHR::eSint16
10478     Возвращает "Sint16"
10479   Ветка ComponentTypeKHR::eSint32
10479     Возвращает "Sint32"
10480   Ветка ComponentTypeKHR::eSint64
10480     Возвращает "Sint64"
10481   Ветка ComponentTypeKHR::eUint8
10481     Возвращает "Uint8"
10482   Ветка ComponentTypeKHR::eUint16
10482     Возвращает "Uint16"
10483   Ветка ComponentTypeKHR::eUint32
10483     Возвращает "Uint32"
10484   Ветка ComponentTypeKHR::eUint64
10484     Возвращает "Uint64"
10485   Ветка ComponentTypeKHR::eBfloat16
10485     Возвращает "Bfloat16"
10486   Ветка ComponentTypeKHR::eSint8PackedNV
10486     Возвращает "Sint8PackedNV"
10487   Ветка ComponentTypeKHR::eUint8PackedNV
10487     Возвращает "Uint8PackedNV"
10488   Ветка ComponentTypeKHR::eFloat8E4M3EXT
10488     Возвращает "Float8E4M3EXT"
10489   Ветка ComponentTypeKHR::eFloat8E5M2EXT
10489     Возвращает "Float8E5M2EXT"
10490   Ветка default
10490     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981644"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10496 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(LayerSettingTypeEXT value)
```

Границы Ctags · строки 10496–10510

```
10498 Выбор ветви — switch ( value )
10500   Ветка LayerSettingTypeEXT::eBool32
10500     Возвращает "Bool32"
10501   Ветка LayerSettingTypeEXT::eInt32
10501     Возвращает "Int32"
10502   Ветка LayerSettingTypeEXT::eInt64
10502     Возвращает "Int64"
10503   Ветка LayerSettingTypeEXT::eUint32
10503     Возвращает "Uint32"
10504   Ветка LayerSettingTypeEXT::eUint64
10504     Возвращает "Uint64"
10505   Ветка LayerSettingTypeEXT::eFloat32
10505     Возвращает "Float32"
10506   Ветка LayerSettingTypeEXT::eFloat64
10506     Возвращает "Float64"
10507   Ветка LayerSettingTypeEXT::eString
10507     Возвращает "String"
10508   Ветка default
10508     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981645"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10514 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(LatencyMarkerNV value)
```

Границы Ctags · строки 10514–10532

```
10516 Выбор ветви — switch ( value )
10518   Ветка LatencyMarkerNV::eSimulationStart
10518     Возвращает "SimulationStart"
10519   Ветка LatencyMarkerNV::eSimulationEnd
10519     Возвращает "SimulationEnd"
10520   Ветка LatencyMarkerNV::eRendersubmitStart
10520     Возвращает "RendersubmitStart"
10521   Ветка LatencyMarkerNV::eRendersubmitEnd
10521     Возвращает "RendersubmitEnd"
10522   Ветка LatencyMarkerNV::ePresentStart
10522     Возвращает "PresentStart"
10523   Ветка LatencyMarkerNV::ePresentEnd
10523     Возвращает "PresentEnd"
10524   Ветка LatencyMarkerNV::eInputSample
10524     Возвращает "InputSample"
10525   Ветка LatencyMarkerNV::eTriggerFlash
10525     Возвращает "TriggerFlash"
10526   Ветка LatencyMarkerNV::eOutOfBandRendersubmitStart
10526     Возвращает "OutOfBandRendersubmitStart"
10527   Ветка LatencyMarkerNV::eOutOfBandRendersubmitEnd
10527     Возвращает "OutOfBandRendersubmitEnd"
10528   Ветка LatencyMarkerNV::eOutOfBandPresentStart
10528     Возвращает "OutOfBandPresentStart"
10529   Ветка LatencyMarkerNV::eOutOfBandPresentEnd
10529     Возвращает "OutOfBandPresentEnd"
10530   Ветка default
10530     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981646"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10534 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(OutOfBandQueueTypeNV value)
```

Границы Ctags · строки 10534–10542

```
10536 Выбор ветви — switch ( value )
10538   Ветка OutOfBandQueueTypeNV::eRender
10538     Возвращает "Render"
10539   Ветка OutOfBandQueueTypeNV::ePresent
10539     Возвращает "Present"
10540   Ветка default
10540     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981647"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10546 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ScopeKHR value)
```

Границы Ctags · строки 10546–10556

```
10548 Выбор ветви — switch ( value )
10550   Ветка ScopeKHR::eDevice
10550     Возвращает "Device"
10551   Ветка ScopeKHR::eWorkgroup
10551     Возвращает "Workgroup"
10552   Ветка ScopeKHR::eSubgroup
10552     Возвращает "Subgroup"
10553   Ветка ScopeKHR::eQueueFamily
10553     Возвращает "QueueFamily"
10554   Ветка default
10554     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981648"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10560 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphPipelineSessionBindPointARM value)
```

Границы Ctags · строки 10560–10567

```
10562 Выбор ветви — switch ( value )
10564   Ветка DataGraphPipelineSessionBindPointARM::eTransient
10564     Возвращает "Transient"
10565   Ветка default
10565     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981649"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10569 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphPipelineSessionBindPointTypeARM value)
```

Границы Ctags · строки 10569–10576

```
10571 Выбор ветви — switch ( value )
10573   Ветка DataGraphPipelineSessionBindPointTypeARM::eMemory
10573     Возвращает "Memory"
10574   Ветка default
10574     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981650"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10578 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphPipelineSessionCreateFlagBitsARM value)
```

Границы Ctags · строки 10578–10585

```
10580 Выбор ветви — switch ( value )
10582   Ветка DataGraphPipelineSessionCreateFlagBitsARM::eProtected
10582     Возвращает "Protected"
10583   Ветка default
10583     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981651"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10587 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphPipelinePropertyARM value)
```

Границы Ctags · строки 10587–10595

```
10589 Выбор ветви — switch ( value )
10591   Ветка DataGraphPipelinePropertyARM::eCreationLog
10591     Возвращает "CreationLog"
10592   Ветка DataGraphPipelinePropertyARM::eIdentifier
10592     Возвращает "Identifier"
10593   Ветка default
10593     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981652"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10597 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphPipelineDispatchFlagBitsARM)
```

Границы Ctags · строки 10597–10600

```
10599 Возвращает "(void)"
```

<a id="sym-1981653"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10602 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PhysicalDeviceDataGraphProcessingEngineTypeARM value)
```

Границы Ctags · строки 10602–10611

```
10604 Выбор ветви — switch ( value )
10606   Ветка PhysicalDeviceDataGraphProcessingEngineTypeARM::eDefault
10606     Возвращает "Default"
10607   Ветка PhysicalDeviceDataGraphProcessingEngineTypeARM::eNeuralQCOM
10607     Возвращает "NeuralQCOM"
10608   Ветка PhysicalDeviceDataGraphProcessingEngineTypeARM::eComputeQCOM
10608     Возвращает "ComputeQCOM"
10609   Ветка default
10609     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981654"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10613 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PhysicalDeviceDataGraphOperationTypeARM value)
```

Границы Ctags · строки 10613–10622

```
10615 Выбор ветви — switch ( value )
10617   Ветка PhysicalDeviceDataGraphOperationTypeARM::eSpirvExtendedInstructionSet
10617     Возвращает "SpirvExtendedInstructionSet"
10618   Ветка PhysicalDeviceDataGraphOperationTypeARM::eNeuralModelQCOM
10618     Возвращает "NeuralModelQCOM"
10619   Ветка PhysicalDeviceDataGraphOperationTypeARM::eBuiltinModelQCOM
10619     Возвращает "BuiltinModelQCOM"
10620   Ветка default
10620     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981655"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10626 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1PredictionModeKHR value)
```

Границы Ctags · строки 10626–10636

```
10628 Выбор ветви — switch ( value )
10630   Ветка VideoEncodeAV1PredictionModeKHR::eIntraOnly
10630     Возвращает "IntraOnly"
10631   Ветка VideoEncodeAV1PredictionModeKHR::eSingleReference
10631     Возвращает "SingleReference"
10632   Ветка VideoEncodeAV1PredictionModeKHR::eUnidirectionalCompound
10632     Возвращает "UnidirectionalCompound"
10633   Ветка VideoEncodeAV1PredictionModeKHR::eBidirectionalCompound
10633     Возвращает "BidirectionalCompound"
10634   Ветка default
10634     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981656"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10638 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1RateControlGroupKHR value)
```

Границы Ctags · строки 10638–10647

```
10640 Выбор ветви — switch ( value )
10642   Ветка VideoEncodeAV1RateControlGroupKHR::eIntra
10642     Возвращает "Intra"
10643   Ветка VideoEncodeAV1RateControlGroupKHR::ePredictive
10643     Возвращает "Predictive"
10644   Ветка VideoEncodeAV1RateControlGroupKHR::eBipredictive
10644     Возвращает "Bipredictive"
10645   Ветка default
10645     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981657"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10649 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1CapabilityFlagBitsKHR value)
```

Границы Ctags · строки 10649–10661

```
10651 Выбор ветви — switch ( value )
10653   Ветка VideoEncodeAV1CapabilityFlagBitsKHR::ePerRateControlGroupMinMaxQIndex
10653     Возвращает "PerRateControlGroupMinMaxQIndex"
10654   Ветка VideoEncodeAV1CapabilityFlagBitsKHR::eGenerateObuExtensionHeader
10654     Возвращает "GenerateObuExtensionHeader"
10655   Ветка VideoEncodeAV1CapabilityFlagBitsKHR::ePrimaryReferenceCdfOnly
10655     Возвращает "PrimaryReferenceCdfOnly"
10656   Ветка VideoEncodeAV1CapabilityFlagBitsKHR::eFrameSizeOverride
10656     Возвращает "FrameSizeOverride"
10657   Ветка VideoEncodeAV1CapabilityFlagBitsKHR::eMotionVectorScaling
10657     Возвращает "MotionVectorScaling"
10658   Ветка VideoEncodeAV1CapabilityFlagBitsKHR::eCompoundPredictionIntraRefresh
10658     Возвращает "CompoundPredictionIntraRefresh"
10659   Ветка default
10659     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981658"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10663 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1StdFlagBitsKHR value)
```

Границы Ctags · строки 10663–10673

```
10665 Выбор ветви — switch ( value )
10667   Ветка VideoEncodeAV1StdFlagBitsKHR::eUniformTileSpacingFlagSet
10667     Возвращает "UniformTileSpacingFlagSet"
10668   Ветка VideoEncodeAV1StdFlagBitsKHR::eSkipModePresentUnset
10668     Возвращает "SkipModePresentUnset"
10669   Ветка VideoEncodeAV1StdFlagBitsKHR::ePrimaryRefFrame
10669     Возвращает "PrimaryRefFrame"
10670   Ветка VideoEncodeAV1StdFlagBitsKHR::eDeltaQ
10670     Возвращает "DeltaQ"
10671   Ветка default
10671     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981659"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10675 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1SuperblockSizeFlagBitsKHR value)
```

Границы Ctags · строки 10675–10683

```
10677 Выбор ветви — switch ( value )
10679   Ветка VideoEncodeAV1SuperblockSizeFlagBitsKHR::e64
10679     Возвращает "64"
10680   Ветка VideoEncodeAV1SuperblockSizeFlagBitsKHR::e128
10680     Возвращает "128"
10681   Ветка default
10681     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981660"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10685 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeAV1RateControlFlagBitsKHR value)
```

Границы Ctags · строки 10685–10695

```
10687 Выбор ветви — switch ( value )
10689   Ветка VideoEncodeAV1RateControlFlagBitsKHR::eRegularGop
10689     Возвращает "RegularGop"
10690   Ветка VideoEncodeAV1RateControlFlagBitsKHR::eTemporalLayerPatternDyadic
10690     Возвращает "TemporalLayerPatternDyadic"
10691   Ветка VideoEncodeAV1RateControlFlagBitsKHR::eReferencePatternFlat
10691     Возвращает "ReferencePatternFlat"
10692   Ветка VideoEncodeAV1RateControlFlagBitsKHR::eReferencePatternDyadic
10692     Возвращает "ReferencePatternDyadic"
10693   Ветка default
10693     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981661"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10699 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(BlockMatchWindowCompareModeQCOM value)
```

Границы Ctags · строки 10699–10707

```
10701 Выбор ветви — switch ( value )
10703   Ветка BlockMatchWindowCompareModeQCOM::eMin
10703     Возвращает "Min"
10704   Ветка BlockMatchWindowCompareModeQCOM::eMax
10704     Возвращает "Max"
10705   Ветка default
10705     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981662"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10711 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(CubicFilterWeightsQCOM value)
```

Границы Ctags · строки 10711–10721

```
10713 Выбор ветви — switch ( value )
10715   Ветка CubicFilterWeightsQCOM::eCatmullRom
10715     Возвращает "CatmullRom"
10716   Ветка CubicFilterWeightsQCOM::eZeroTangentCardinal
10716     Возвращает "ZeroTangentCardinal"
10717   Ветка CubicFilterWeightsQCOM::eBSpline
10717     Возвращает "BSpline"
10718   Ветка CubicFilterWeightsQCOM::eMitchellNetravali
10718     Возвращает "MitchellNetravali"
10719   Ветка default
10719     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981663"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10725 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(LayeredDriverUnderlyingApiMSFT value)
```

Границы Ctags · строки 10725–10733

```
10727 Выбор ветви — switch ( value )
10729   Ветка LayeredDriverUnderlyingApiMSFT::eNone
10729     Возвращает "None"
10730   Ветка LayeredDriverUnderlyingApiMSFT::eD3D12
10730     Возвращает "D3D12"
10731   Ветка default
10731     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981664"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10737 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(TimeDomainKHR value)
```

Границы Ctags · строки 10737–10749

```
10739 Выбор ветви — switch ( value )
10741   Ветка TimeDomainKHR::eDevice
10741     Возвращает "Device"
10742   Ветка TimeDomainKHR::eClockMonotonic
10742     Возвращает "ClockMonotonic"
10743   Ветка TimeDomainKHR::eClockMonotonicRaw
10743     Возвращает "ClockMonotonicRaw"
10744   Ветка TimeDomainKHR::eQueryPerformanceCounter
10744     Возвращает "QueryPerformanceCounter"
10745   Ветка TimeDomainKHR::ePresentStageLocalEXT
10745     Возвращает "PresentStageLocalEXT"
10746   Ветка TimeDomainKHR::eSwapchainLocalEXT
10746     Возвращает "SwapchainLocalEXT"
10747   Ветка default
10747     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981665"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10753 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AddressCopyFlagBitsKHR value)
```

Границы Ctags · строки 10753–10762

```
10755 Выбор ветви — switch ( value )
10757   Ветка AddressCopyFlagBitsKHR::eDeviceLocal
10757     Возвращает "DeviceLocal"
10758   Ветка AddressCopyFlagBitsKHR::eSparse
10758     Возвращает "Sparse"
10759   Ветка AddressCopyFlagBitsKHR::eProtected
10759     Возвращает "Protected"
10760   Ветка default
10760     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981666"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10766 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(MemoryDecompressionMethodFlagBitsEXT value)
```

Границы Ctags · строки 10766–10773

```
10768 Выбор ветви — switch ( value )
10770   Ветка MemoryDecompressionMethodFlagBitsEXT::eGdeflate10
10770     Возвращает "Gdeflate10"
10771   Ветка default
10771     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981667"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10777 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DisplaySurfaceStereoTypeNV value)
```

Границы Ctags · строки 10777–10787

```
10779 Выбор ветви — switch ( value )
10781   Ветка DisplaySurfaceStereoTypeNV::eNone
10781     Возвращает "None"
10782   Ветка DisplaySurfaceStereoTypeNV::eOnboardDin
10782     Возвращает "OnboardDin"
10783   Ветка DisplaySurfaceStereoTypeNV::eHdmi3D
10783     Возвращает "Hdmi3D"
10784   Ветка DisplaySurfaceStereoTypeNV::eInbandDisplayport
10784     Возвращает "InbandDisplayport"
10785   Ветка default
10785     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981668"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10791 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(VideoEncodeIntraRefreshModeFlagBitsKHR value)
```

Границы Ctags · строки 10791–10802

```
10793 Выбор ветви — switch ( value )
10795   Ветка VideoEncodeIntraRefreshModeFlagBitsKHR::eNone
10795     Возвращает "None"
10796   Ветка VideoEncodeIntraRefreshModeFlagBitsKHR::ePerPicturePartition
10796     Возвращает "PerPicturePartition"
10797   Ветка VideoEncodeIntraRefreshModeFlagBitsKHR::eBlockBased
10797     Возвращает "BlockBased"
10798   Ветка VideoEncodeIntraRefreshModeFlagBitsKHR::eBlockRowBased
10798     Возвращает "BlockRowBased"
10799   Ветка VideoEncodeIntraRefreshModeFlagBitsKHR::eBlockColumnBased
10799     Возвращает "BlockColumnBased"
10800   Ветка default
10800     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981669"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10806 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PhysicalDeviceLayeredApiKHR value)
```

Границы Ctags · строки 10806–10817

```
10808 Выбор ветви — switch ( value )
10810   Ветка PhysicalDeviceLayeredApiKHR::eVulkan
10810     Возвращает "Vulkan"
10811   Ветка PhysicalDeviceLayeredApiKHR::eD3D12
10811     Возвращает "D3D12"
10812   Ветка PhysicalDeviceLayeredApiKHR::eMetal
10812     Возвращает "Metal"
10813   Ветка PhysicalDeviceLayeredApiKHR::eOpengl
10813     Возвращает "Opengl"
10814   Ветка PhysicalDeviceLayeredApiKHR::eOpengles
10814     Возвращает "Opengles"
10815   Ветка default
10815     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981670"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10821 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureClusterFlagBitsNV value)
```

Границы Ctags · строки 10821–10828

```
10823 Выбор ветви — switch ( value )
10825   Ветка ClusterAccelerationStructureClusterFlagBitsNV::eAllowDisableOpacityMicromaps
10825     Возвращает "AllowDisableOpacityMicromaps"
10826   Ветка default
10826     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981671"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10830 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureGeometryFlagBitsNV value)
```

Границы Ctags · строки 10830–10839

```
10832 Выбор ветви — switch ( value )
10834   Ветка ClusterAccelerationStructureGeometryFlagBitsNV::eCullDisable
10834     Возвращает "CullDisable"
10835   Ветка ClusterAccelerationStructureGeometryFlagBitsNV::eNoDuplicateAnyhitInvocation
10835     Возвращает "NoDuplicateAnyhitInvocation"
10836   Ветка ClusterAccelerationStructureGeometryFlagBitsNV::eOpaque
10836     Возвращает "Opaque"
10837   Ветка default
10837     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981672"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10841 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureAddressResolutionFlagBitsNV value)
```

Границы Ctags · строки 10841–10854

```
10843 Выбор ветви — switch ( value )
10845   Ветка ClusterAccelerationStructureAddressResolutionFlagBitsNV::eNone
10845     Возвращает "None"
10846   Ветка ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedDstImplicitData
10846     Возвращает "IndirectedDstImplicitData"
10847   Ветка ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedScratchData
10847     Возвращает "IndirectedScratchData"
10848   Ветка ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedDstAddressArray
10848     Возвращает "IndirectedDstAddressArray"
10849   Ветка ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedDstSizesArray
10849     Возвращает "IndirectedDstSizesArray"
10850   Ветка ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedSrcInfosArray
10850     Возвращает "IndirectedSrcInfosArray"
10851   Ветка ClusterAccelerationStructureAddressResolutionFlagBitsNV::eIndirectedSrcInfosCount
10851     Возвращает "IndirectedSrcInfosCount"
10852   Ветка default
10852     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981673"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10856 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureIndexFormatFlagBitsNV value)
```

Границы Ctags · строки 10856–10865

```
10858 Выбор ветви — switch ( value )
10860   Ветка ClusterAccelerationStructureIndexFormatFlagBitsNV::e8
10860     Возвращает "8"
10861   Ветка ClusterAccelerationStructureIndexFormatFlagBitsNV::e16
10861     Возвращает "16"
10862   Ветка ClusterAccelerationStructureIndexFormatFlagBitsNV::e32
10862     Возвращает "32"
10863   Ветка default
10863     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981674"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10867 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureTypeNV value)
```

Границы Ctags · строки 10867–10876

```
10869 Выбор ветви — switch ( value )
10871   Ветка ClusterAccelerationStructureTypeNV::eClustersBottomLevel
10871     Возвращает "ClustersBottomLevel"
10872   Ветка ClusterAccelerationStructureTypeNV::eTriangleCluster
10872     Возвращает "TriangleCluster"
10873   Ветка ClusterAccelerationStructureTypeNV::eTriangleClusterTemplate
10873     Возвращает "TriangleClusterTemplate"
10874   Ветка default
10874     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981675"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10878 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureOpTypeNV value)
```

Границы Ctags · строки 10878–10890

```
10880 Выбор ветви — switch ( value )
10882   Ветка ClusterAccelerationStructureOpTypeNV::eMoveObjects
10882     Возвращает "MoveObjects"
10883   Ветка ClusterAccelerationStructureOpTypeNV::eBuildClustersBottomLevel
10883     Возвращает "BuildClustersBottomLevel"
10884   Ветка ClusterAccelerationStructureOpTypeNV::eBuildTriangleCluster
10884     Возвращает "BuildTriangleCluster"
10885   Ветка ClusterAccelerationStructureOpTypeNV::eBuildTriangleClusterTemplate
10885     Возвращает "BuildTriangleClusterTemplate"
10886   Ветка ClusterAccelerationStructureOpTypeNV::eInstantiateTriangleCluster
10886     Возвращает "InstantiateTriangleCluster"
10887   Ветка ClusterAccelerationStructureOpTypeNV::eGetClusterTemplateIndices
10887     Возвращает "GetClusterTemplateIndices"
10888   Ветка default
10888     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981676"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10892 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ClusterAccelerationStructureOpModeNV value)
```

Границы Ctags · строки 10892–10901

```
10894 Выбор ветви — switch ( value )
10896   Ветка ClusterAccelerationStructureOpModeNV::eImplicitDestinations
10896     Возвращает "ImplicitDestinations"
10897   Ветка ClusterAccelerationStructureOpModeNV::eExplicitDestinations
10897     Возвращает "ExplicitDestinations"
10898   Ветка ClusterAccelerationStructureOpModeNV::eComputeSizes
10898     Возвращает "ComputeSizes"
10899   Ветка default
10899     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981677"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10905 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PartitionedAccelerationStructureOpTypeNV value)
```

Границы Ctags · строки 10905–10914

```
10907 Выбор ветви — switch ( value )
10909   Ветка PartitionedAccelerationStructureOpTypeNV::eWriteInstance
10909     Возвращает "WriteInstance"
10910   Ветка PartitionedAccelerationStructureOpTypeNV::eUpdateInstance
10910     Возвращает "UpdateInstance"
10911   Ветка PartitionedAccelerationStructureOpTypeNV::eWritePartitionTranslation
10911     Возвращает "WritePartitionTranslation"
10912   Ветка default
10912     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981678"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10916 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PartitionedAccelerationStructureInstanceFlagBitsNV value)
```

Границы Ctags · строки 10916–10927

```
10918 Выбор ветви — switch ( value )
10920   Ветка PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagTriangleFacingCullDisable
10920     Возвращает "FlagTriangleFacingCullDisable"
10921   Ветка PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagTriangleFlipFacing
10921     Возвращает "FlagTriangleFlipFacing"
10922   Ветка PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagForceOpaque
10922     Возвращает "FlagForceOpaque"
10923   Ветка PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagForceNoOpaque
10923     Возвращает "FlagForceNoOpaque"
10924   Ветка PartitionedAccelerationStructureInstanceFlagBitsNV::eFlagEnableExplicitBoundingBox
10924     Возвращает "FlagEnableExplicitBoundingBox"
10925   Ветка default
10925     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981679"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10931 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsTokenTypeEXT value)
```

Границы Ctags · строки 10931–10954

```
10933 Выбор ветви — switch ( value )
10935   Ветка IndirectCommandsTokenTypeEXT::eExecutionSet
10935     Возвращает "ExecutionSet"
10936   Ветка IndirectCommandsTokenTypeEXT::ePushConstant
10936     Возвращает "PushConstant"
10937   Ветка IndirectCommandsTokenTypeEXT::eSequenceIndex
10937     Возвращает "SequenceIndex"
10938   Ветка IndirectCommandsTokenTypeEXT::eIndexBuffer
10938     Возвращает "IndexBuffer"
10939   Ветка IndirectCommandsTokenTypeEXT::eVertexBuffer
10939     Возвращает "VertexBuffer"
10940   Ветка IndirectCommandsTokenTypeEXT::eDrawIndexed
10940     Возвращает "DrawIndexed"
10941   Ветка IndirectCommandsTokenTypeEXT::eDraw
10941     Возвращает "Draw"
10942   Ветка IndirectCommandsTokenTypeEXT::eDrawIndexedCount
10942     Возвращает "DrawIndexedCount"
10943   Ветка IndirectCommandsTokenTypeEXT::eDrawCount
10943     Возвращает "DrawCount"
10944   Ветка IndirectCommandsTokenTypeEXT::eDispatch
10944     Возвращает "Dispatch"
10945   Ветка IndirectCommandsTokenTypeEXT::ePushData
10945     Возвращает "PushData"
10946   Ветка IndirectCommandsTokenTypeEXT::ePushDataSequenceIndex
10946     Возвращает "PushDataSequenceIndex"
10947   Ветка IndirectCommandsTokenTypeEXT::eDrawMeshTasksNV
10947     Возвращает "DrawMeshTasksNV"
10948   Ветка IndirectCommandsTokenTypeEXT::eDrawMeshTasksCountNV
10948     Возвращает "DrawMeshTasksCountNV"
10949   Ветка IndirectCommandsTokenTypeEXT::eDrawMeshTasks
10949     Возвращает "DrawMeshTasks"
10950   Ветка IndirectCommandsTokenTypeEXT::eDrawMeshTasksCount
10950     Возвращает "DrawMeshTasksCount"
10951   Ветка IndirectCommandsTokenTypeEXT::eTraceRays2
10951     Возвращает "TraceRays2"
10952   Ветка default
10952     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981680"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10956 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndirectExecutionSetInfoTypeEXT value)
```

Границы Ctags · строки 10956–10964

```
10958 Выбор ветви — switch ( value )
10960   Ветка IndirectExecutionSetInfoTypeEXT::ePipelines
10960     Возвращает "Pipelines"
10961   Ветка IndirectExecutionSetInfoTypeEXT::eShaderObjects
10961     Возвращает "ShaderObjects"
10962   Ветка default
10962     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981681"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10966 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsLayoutUsageFlagBitsEXT value)
```

Границы Ctags · строки 10966–10974

```
10968 Выбор ветви — switch ( value )
10970   Ветка IndirectCommandsLayoutUsageFlagBitsEXT::eExplicitPreprocess
10970     Возвращает "ExplicitPreprocess"
10971   Ветка IndirectCommandsLayoutUsageFlagBitsEXT::eUnorderedSequences
10971     Возвращает "UnorderedSequences"
10972   Ветка default
10972     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981682"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10976 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(IndirectCommandsInputModeFlagBitsEXT value)
```

Границы Ctags · строки 10976–10984

```
10978 Выбор ветви — switch ( value )
10980   Ветка IndirectCommandsInputModeFlagBitsEXT::eVulkanIndexBuffer
10980     Возвращает "VulkanIndexBuffer"
10981   Ветка IndirectCommandsInputModeFlagBitsEXT::eDxgiIndexBuffer
10981     Возвращает "DxgiIndexBuffer"
10982   Ветка default
10982     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981683"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10988 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(AccessFlagBits3KHR value)
```

Границы Ctags · строки 10988–10995

```
10990 Выбор ветви — switch ( value )
10992   Ветка AccessFlagBits3KHR::eNone
10992     Возвращает "None"
10993   Ветка default
10993     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981684"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 10999 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RayTracingInvocationReorderModeEXT value)
```

Границы Ctags · строки 10999–11007

```
11001 Выбор ветви — switch ( value )
11003   Ветка RayTracingInvocationReorderModeEXT::eNone
11003     Возвращает "None"
11004   Ветка RayTracingInvocationReorderModeEXT::eReorder
11004     Возвращает "Reorder"
11005   Ветка default
11005     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981685"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 11011 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DepthClampModeEXT value)
```

Границы Ctags · строки 11011–11019

```
11013 Выбор ветви — switch ( value )
11015   Ветка DepthClampModeEXT::eViewportRange
11015     Возвращает "ViewportRange"
11016   Ветка DepthClampModeEXT::eUserDefinedRange
11016     Возвращает "UserDefinedRange"
11017   Ветка default
11017     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981686"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 11023 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DefaultVertexAttributeValueKHR value)
```

Границы Ctags · строки 11023–11031

```
11025 Выбор ветви — switch ( value )
11027   Ветка DefaultVertexAttributeValueKHR::eZeroZeroZeroZero
11027     Возвращает "ZeroZeroZeroZero"
11028   Ветка DefaultVertexAttributeValueKHR::eZeroZeroZeroOne
11028     Возвращает "ZeroZeroZeroOne"
11029   Ветка default
11029     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981687"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 11036 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(SurfaceCreateFlagBitsOHOS)
```

Границы Ctags · строки 11036–11039

```
11038 Возвращает "(void)"
```

<a id="sym-1981688"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 11044 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(PerformanceCounterDescriptionFlagBitsARM)
```

Границы Ctags · строки 11044–11047

```
11046 Возвращает "(void)"
```

<a id="sym-1981689"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 11051 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(DataGraphModelCacheTypeQCOM value)
```

Границы Ctags · строки 11051–11058

```
11053 Выбор ветви — switch ( value )
11055   Ветка DataGraphModelCacheTypeQCOM::eGenericBinary
11055     Возвращает "GenericBinary"
11056   Ветка default
11056     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981690"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 11062 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(RenderingAttachmentFlagBitsKHR value)
```

Границы Ctags · строки 11062–11071

```
11064 Выбор ветви — switch ( value )
11066   Ветка RenderingAttachmentFlagBitsKHR::eInputAttachmentFeedback
11066     Возвращает "InputAttachmentFeedback"
11067   Ветка RenderingAttachmentFlagBitsKHR::eResolveSkipTransferFunction
11067     Возвращает "ResolveSkipTransferFunction"
11068   Ветка RenderingAttachmentFlagBitsKHR::eResolveEnableTransferFunction
11068     Возвращает "ResolveEnableTransferFunction"
11069   Ветка default
11069     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981691"></a>

## VULKAN_HPP_NAMESPACE::to_string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_to_string.hpp, строка 11073 · function

```
VULKAN_HPP_INLINE VULKAN_HPP_CONSTEXPR_20 std::string VULKAN_HPP_NAMESPACE::to_string(ResolveImageFlagBitsKHR value)
```

Границы Ctags · строки 11073–11081

```
11075 Выбор ветви — switch ( value )
11077   Ветка ResolveImageFlagBitsKHR::eSkipTransferFunction
11077     Возвращает "SkipTransferFunction"
11078   Ветка ResolveImageFlagBitsKHR::eEnableTransferFunction
11078     Возвращает "EnableTransferFunction"
11079   Ветка default
11079     Возвращает "invalid ( " + toHexString( static_cast<uint32_t>( value ) ) + " )"
```

<a id="sym-1981692"></a>

## vkCreateViSurfaceNN

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_vi.h, строка 38 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkCreateViSurfaceNN(VkInstance instance,const VkViSurfaceCreateInfoNN * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1981693"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 647 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags const&() const
```

Границы Ctags · строки 647–650

```
649 Возвращает *reinterpret_cast<const StdVideoH264SpsVuiFlags *>( this )
```

<a id="sym-1981694"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 652 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags&()
```

Границы Ctags · строки 652–655

```
654 Возвращает *reinterpret_cast<StdVideoH264SpsVuiFlags *>( this )
```

<a id="sym-1981695"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 657 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags const*() const
```

Границы Ctags · строки 657–660

```
659 Возвращает reinterpret_cast<const StdVideoH264SpsVuiFlags *>( this )
```

<a id="sym-1981696"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 662 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator StdVideoH264SpsVuiFlags*()
```

Границы Ctags · строки 662–665

```
664 Возвращает reinterpret_cast<StdVideoH264SpsVuiFlags *>( this )
```

<a id="sym-1981697"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 667 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator ==(H264SpsVuiFlags const & rhs) const
```

AST · строки 667–676

```
669 Возвращает ( aspect_ratio_info_present_flag == rhs.aspect_ratio_info_present_flag ) && ( overscan_info_present_flag == rhs.overscan_info_present_flag ) && ( overscan_appropriate_flag == rhs.overscan_appropriate_flag ) && ( video_signal_type_present_flag == rhs.video_signal_type_present_flag ) && ( video_full_range_flag == rhs.video_full_range_flag ) && ( color_description_present_flag == rhs.color_description_present_flag ) && ( chroma_loc_info_present_flag == rhs.chroma_loc_info_present_flag ) && ( timing_info_present_flag == rhs.timing_info_present_flag ) && ( fixed_frame_rate_flag == rhs.fixed_frame_rate_flag ) && ( bitstream_restriction_flag == rhs.bitstream_restriction_flag ) && ( nal_hrd_parameters_present_flag == rhs.nal_hrd_parameters_present_flag ) && ( vcl_hrd_parameters_present_flag == rhs.vcl_hrd_parameters_present_flag )
```

<a id="sym-1981698"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 678 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsVuiFlags::operator !=(H264SpsVuiFlags const & rhs) const
```

AST · строки 678–681

```
680 Возвращает !operator==( rhs )
```

<a id="sym-1981699"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 702 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters const&() const
```

Границы Ctags · строки 702–705

```
704 Возвращает *reinterpret_cast<const StdVideoH264HrdParameters *>( this )
```

<a id="sym-1981700"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 707 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters&()
```

Границы Ctags · строки 707–710

```
709 Возвращает *reinterpret_cast<StdVideoH264HrdParameters *>( this )
```

<a id="sym-1981701"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 712 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters const*() const
```

Границы Ctags · строки 712–715

```
714 Возвращает reinterpret_cast<const StdVideoH264HrdParameters *>( this )
```

<a id="sym-1981702"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 717 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator StdVideoH264HrdParameters*()
```

Границы Ctags · строки 717–720

```
719 Возвращает reinterpret_cast<StdVideoH264HrdParameters *>( this )
```

<a id="sym-1981703"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 722 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator ==(H264HrdParameters const & rhs) const
```

AST · строки 722–730

```
724 Возвращает ( cpb_cnt_minus1 == rhs.cpb_cnt_minus1 ) && ( bit_rate_scale == rhs.bit_rate_scale ) && ( cpb_size_scale == rhs.cpb_size_scale ) && ( reserved1 == rhs.reserved1 ) && ( bit_rate_value_minus1 == rhs.bit_rate_value_minus1 ) && ( cpb_size_value_minus1 == rhs.cpb_size_value_minus1 ) && ( cbr_flag == rhs.cbr_flag ) && ( initial_cpb_removal_delay_length_minus1 == rhs.initial_cpb_removal_delay_length_minus1 ) && ( cpb_removal_delay_length_minus1 == rhs.cpb_removal_delay_length_minus1 ) && ( dpb_output_delay_length_minus1 == rhs.dpb_output_delay_length_minus1 ) && ( time_offset_length == rhs.time_offset_length )
```

<a id="sym-1981704"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 732 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264HrdParameters::operator !=(H264HrdParameters const & rhs) const
```

AST · строки 732–735

```
734 Возвращает !operator==( rhs )
```

<a id="sym-1981705"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 755 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui const&() const
```

Границы Ctags · строки 755–758

```
757 Возвращает *reinterpret_cast<const StdVideoH264SequenceParameterSetVui *>( this )
```

<a id="sym-1981706"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 760 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui&()
```

Границы Ctags · строки 760–763

```
762 Возвращает *reinterpret_cast<StdVideoH264SequenceParameterSetVui *>( this )
```

<a id="sym-1981707"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 765 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui const*() const
```

Границы Ctags · строки 765–768

```
767 Возвращает reinterpret_cast<const StdVideoH264SequenceParameterSetVui *>( this )
```

<a id="sym-1981708"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 770 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator StdVideoH264SequenceParameterSetVui*()
```

Границы Ctags · строки 770–773

```
772 Возвращает reinterpret_cast<StdVideoH264SequenceParameterSetVui *>( this )
```

<a id="sym-1981709"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 775 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator ==(H264SequenceParameterSetVui const & rhs) const
```

AST · строки 775–784

```
777 Возвращает ( flags == rhs.flags ) && ( aspect_ratio_idc == rhs.aspect_ratio_idc ) && ( sar_width == rhs.sar_width ) && ( sar_height == rhs.sar_height ) && ( video_format == rhs.video_format ) && ( colour_primaries == rhs.colour_primaries ) && ( transfer_characteristics == rhs.transfer_characteristics ) && ( matrix_coefficients == rhs.matrix_coefficients ) && ( num_units_in_tick == rhs.num_units_in_tick ) && ( time_scale == rhs.time_scale ) && ( max_num_reorder_frames == rhs.max_num_reorder_frames ) && ( max_dec_frame_buffering == rhs.max_dec_frame_buffering ) && ( chroma_sample_loc_type_top_field == rhs.chroma_sample_loc_type_top_field ) && ( chroma_sample_loc_type_bottom_field == rhs.chroma_sample_loc_type_bottom_field ) && ( reserved1 == rhs.reserved1 ) && ( pHrdParameters == rhs.pHrdParameters )
```

<a id="sym-1981710"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 786 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSetVui::operator !=(H264SequenceParameterSetVui const & rhs) const
```

AST · строки 786–789

```
788 Возвращает !operator==( rhs )
```

<a id="sym-1981711"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 815 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags const&() const
```

Границы Ctags · строки 815–818

```
817 Возвращает *reinterpret_cast<const StdVideoH264SpsFlags *>( this )
```

<a id="sym-1981712"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 820 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags&()
```

Границы Ctags · строки 820–823

```
822 Возвращает *reinterpret_cast<StdVideoH264SpsFlags *>( this )
```

<a id="sym-1981713"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 825 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags const*() const
```

Границы Ctags · строки 825–828

```
827 Возвращает reinterpret_cast<const StdVideoH264SpsFlags *>( this )
```

<a id="sym-1981714"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 830 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator StdVideoH264SpsFlags*()
```

Границы Ctags · строки 830–833

```
832 Возвращает reinterpret_cast<StdVideoH264SpsFlags *>( this )
```

<a id="sym-1981715"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 835 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator ==(H264SpsFlags const & rhs) const
```

AST · строки 835–846

```
837 Возвращает ( constraint_set0_flag == rhs.constraint_set0_flag ) && ( constraint_set1_flag == rhs.constraint_set1_flag ) && ( constraint_set2_flag == rhs.constraint_set2_flag ) && ( constraint_set3_flag == rhs.constraint_set3_flag ) && ( constraint_set4_flag == rhs.constraint_set4_flag ) && ( constraint_set5_flag == rhs.constraint_set5_flag ) && ( direct_8x8_inference_flag == rhs.direct_8x8_inference_flag ) && ( mb_adaptive_frame_field_flag == rhs.mb_adaptive_frame_field_flag ) && ( frame_mbs_only_flag == rhs.frame_mbs_only_flag ) && ( delta_pic_order_always_zero_flag == rhs.delta_pic_order_always_zero_flag ) && ( separate_colour_plane_flag == rhs.separate_colour_plane_flag ) && ( gaps_in_frame_num_value_allowed_flag == rhs.gaps_in_frame_num_value_allowed_flag ) && ( qpprime_y_zero_transform_bypass_flag == rhs.qpprime_y_zero_transform_bypass_flag ) && ( frame_cropping_flag == rhs.frame_cropping_flag ) && ( seq_scaling_matrix_present_flag == rhs.seq_scaling_matrix_present_flag ) && ( vui_parameters_present_flag == rhs.vui_parameters_present_flag )
```

<a id="sym-1981716"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 848 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SpsFlags::operator !=(H264SpsFlags const & rhs) const
```

AST · строки 848–851

```
850 Возвращает !operator==( rhs )
```

<a id="sym-1981717"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 876 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists const&() const
```

Границы Ctags · строки 876–879

```
878 Возвращает *reinterpret_cast<const StdVideoH264ScalingLists *>( this )
```

<a id="sym-1981718"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 881 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists&()
```

Границы Ctags · строки 881–884

```
883 Возвращает *reinterpret_cast<StdVideoH264ScalingLists *>( this )
```

<a id="sym-1981719"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 886 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists const*() const
```

Границы Ctags · строки 886–889

```
888 Возвращает reinterpret_cast<const StdVideoH264ScalingLists *>( this )
```

<a id="sym-1981720"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 891 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator StdVideoH264ScalingLists*()
```

Границы Ctags · строки 891–894

```
893 Возвращает reinterpret_cast<StdVideoH264ScalingLists *>( this )
```

<a id="sym-1981721"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 896 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator ==(H264ScalingLists const & rhs) const
```

AST · строки 896–900

```
898 Возвращает ( scaling_list_present_mask == rhs.scaling_list_present_mask ) && ( use_default_scaling_matrix_mask == rhs.use_default_scaling_matrix_mask ) && ( ScalingList4x4 == rhs.ScalingList4x4 ) && ( ScalingList8x8 == rhs.ScalingList8x8 )
```

<a id="sym-1981722"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 902 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264ScalingLists::operator !=(H264ScalingLists const & rhs) const
```

AST · строки 902–905

```
904 Возвращает !operator==( rhs )
```

<a id="sym-1981723"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 918 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet const&() const
```

Границы Ctags · строки 918–921

```
920 Возвращает *reinterpret_cast<const StdVideoH264SequenceParameterSet *>( this )
```

<a id="sym-1981724"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 923 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet&()
```

Границы Ctags · строки 923–926

```
925 Возвращает *reinterpret_cast<StdVideoH264SequenceParameterSet *>( this )
```

<a id="sym-1981725"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 928 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet const*() const
```

Границы Ctags · строки 928–931

```
930 Возвращает reinterpret_cast<const StdVideoH264SequenceParameterSet *>( this )
```

<a id="sym-1981726"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 933 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator StdVideoH264SequenceParameterSet*()
```

Границы Ctags · строки 933–936

```
935 Возвращает reinterpret_cast<StdVideoH264SequenceParameterSet *>( this )
```

<a id="sym-1981727"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 938 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator ==(H264SequenceParameterSet const & rhs) const
```

Границы Ctags · строки 938–953

```
940 Возвращает ( flags == rhs.flags ) && ( profile_idc == rhs.profile_idc ) && ( level_idc == rhs.level_idc ) && ( chroma_format_idc == rhs.chroma_format_idc ) && ( seq_parameter_set_id == rhs.seq_parameter_set_id ) && ( bit_depth_luma_minus8 == rhs.bit_depth_luma_minus8 ) && ( bit_depth_chroma_minus8 == rhs.bit_depth_chroma_minus8 ) && ( log2_max_frame_num_minus4 == rhs.log2_max_frame_num_minus4 ) && ( pic_order_cnt_type == rhs.pic_order_cnt_type ) && ( offset_for_non_ref_pic == rhs.offset_for_non_ref_pic ) && ( offset_for_top_to_bottom_field == rhs.offset_for_top_to_bottom_field ) && ( log2_max_pic_order_cnt_lsb_minus4 == rhs.log2_max_pic_order_cnt_lsb_minus4 ) && ( num_ref_frames_in_pic_order_cnt_cycle == rhs.num_ref_frames_in_pic_order_cnt_cycle ) && ( max_num_ref_frames == rhs.max_num_ref_frames ) && ( reserved1 == rhs.reserved1 ) && ( pic_width_in_mbs_minus1 == rhs.pic_width_in_mbs_minus1 ) && ( pic_height_in_map_units_minus1 == rhs.pic_height_in_map_units_minus1 ) && ( frame_crop_left_offset == rhs.frame_crop_left_offset ) && ( frame_crop_right_offset == rhs.frame_crop_right_offset ) && ( frame_crop_top_offset == rhs.frame_crop_top_offset ) && ( frame_crop_bottom_offset == rhs.frame_crop_bottom_offset ) && ( reserved2 == rhs.reserved2 ) && ( pOffsetForRefFrame == rhs.pOffsetForRefFrame ) && ( pScalingLists == rhs.pScalingLists ) && ( pSequenceParameterSetVui == rhs.pSequenceParameterSetVui )
```

<a id="sym-1981728"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 955 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264SequenceParameterSet::operator !=(H264SequenceParameterSet const & rhs) const
```

AST · строки 955–958

```
957 Возвращает !operator==( rhs )
```

<a id="sym-1981729"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 994 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags const&() const
```

Границы Ctags · строки 994–997

```
996 Возвращает *reinterpret_cast<const StdVideoH264PpsFlags *>( this )
```

<a id="sym-1981730"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 999 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags&()
```

Границы Ctags · строки 999–1002

```
1001 Возвращает *reinterpret_cast<StdVideoH264PpsFlags *>( this )
```

<a id="sym-1981731"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1004 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags const*() const
```

Границы Ctags · строки 1004–1007

```
1006 Возвращает reinterpret_cast<const StdVideoH264PpsFlags *>( this )
```

<a id="sym-1981732"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1009 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator StdVideoH264PpsFlags*()
```

Границы Ctags · строки 1009–1012

```
1011 Возвращает reinterpret_cast<StdVideoH264PpsFlags *>( this )
```

<a id="sym-1981733"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1014 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator ==(H264PpsFlags const & rhs) const
```

AST · строки 1014–1021

```
1016 Возвращает ( transform_8x8_mode_flag == rhs.transform_8x8_mode_flag ) && ( redundant_pic_cnt_present_flag == rhs.redundant_pic_cnt_present_flag ) && ( constrained_intra_pred_flag == rhs.constrained_intra_pred_flag ) && ( deblocking_filter_control_present_flag == rhs.deblocking_filter_control_present_flag ) && ( weighted_pred_flag == rhs.weighted_pred_flag ) && ( bottom_field_pic_order_in_frame_present_flag == rhs.bottom_field_pic_order_in_frame_present_flag ) && ( entropy_coding_mode_flag == rhs.entropy_coding_mode_flag ) && ( pic_scaling_matrix_present_flag == rhs.pic_scaling_matrix_present_flag )
```

<a id="sym-1981734"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1023 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PpsFlags::operator !=(H264PpsFlags const & rhs) const
```

AST · строки 1023–1026

```
1025 Возвращает !operator==( rhs )
```

<a id="sym-1981735"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1043 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet const&() const
```

Границы Ctags · строки 1043–1046

```
1045 Возвращает *reinterpret_cast<const StdVideoH264PictureParameterSet *>( this )
```

<a id="sym-1981736"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1048 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet&()
```

Границы Ctags · строки 1048–1051

```
1050 Возвращает *reinterpret_cast<StdVideoH264PictureParameterSet *>( this )
```

<a id="sym-1981737"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1053 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet const*() const
```

Границы Ctags · строки 1053–1056

```
1055 Возвращает reinterpret_cast<const StdVideoH264PictureParameterSet *>( this )
```

<a id="sym-1981738"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1058 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator StdVideoH264PictureParameterSet*()
```

Границы Ctags · строки 1058–1061

```
1060 Возвращает reinterpret_cast<StdVideoH264PictureParameterSet *>( this )
```

<a id="sym-1981739"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1063 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator ==(H264PictureParameterSet const & rhs) const
```

AST · строки 1063–1071

```
1065 Возвращает ( flags == rhs.flags ) && ( seq_parameter_set_id == rhs.seq_parameter_set_id ) && ( pic_parameter_set_id == rhs.pic_parameter_set_id ) && ( num_ref_idx_l0_default_active_minus1 == rhs.num_ref_idx_l0_default_active_minus1 ) && ( num_ref_idx_l1_default_active_minus1 == rhs.num_ref_idx_l1_default_active_minus1 ) && ( weighted_bipred_idc == rhs.weighted_bipred_idc ) && ( pic_init_qp_minus26 == rhs.pic_init_qp_minus26 ) && ( pic_init_qs_minus26 == rhs.pic_init_qs_minus26 ) && ( chroma_qp_index_offset == rhs.chroma_qp_index_offset ) && ( second_chroma_qp_index_offset == rhs.second_chroma_qp_index_offset ) && ( pScalingLists == rhs.pScalingLists )
```

<a id="sym-1981740"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1073 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H264PictureParameterSet::operator !=(H264PictureParameterSet const & rhs) const
```

AST · строки 1073–1076

```
1075 Возвращает !operator==( rhs )
```

<a id="sym-1981741"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1101 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags const&() const
```

Границы Ctags · строки 1101–1104

```
1103 Возвращает *reinterpret_cast<const StdVideoDecodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981742"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1106 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags&()
```

Границы Ctags · строки 1106–1109

```
1108 Возвращает *reinterpret_cast<StdVideoDecodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981743"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1111 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags const*() const
```

Границы Ctags · строки 1111–1114

```
1113 Возвращает reinterpret_cast<const StdVideoDecodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981744"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1116 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator StdVideoDecodeH264PictureInfoFlags*()
```

Границы Ctags · строки 1116–1119

```
1118 Возвращает reinterpret_cast<StdVideoDecodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981745"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1121 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator ==(DecodeH264PictureInfoFlags const & rhs) const
```

AST · строки 1121–1126

```
1123 Возвращает ( field_pic_flag == rhs.field_pic_flag ) && ( is_intra == rhs.is_intra ) && ( IdrPicFlag == rhs.IdrPicFlag ) && ( bottom_field_flag == rhs.bottom_field_flag ) && ( is_reference == rhs.is_reference ) && ( complementary_field_pair == rhs.complementary_field_pair )
```

<a id="sym-1981746"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1128 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfoFlags::operator !=(DecodeH264PictureInfoFlags const & rhs) const
```

AST · строки 1128–1131

```
1130 Возвращает !operator==( rhs )
```

<a id="sym-1981747"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1146 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo const&() const
```

Границы Ctags · строки 1146–1149

```
1148 Возвращает *reinterpret_cast<const StdVideoDecodeH264PictureInfo *>( this )
```

<a id="sym-1981748"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1151 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo&()
```

Границы Ctags · строки 1151–1154

```
1153 Возвращает *reinterpret_cast<StdVideoDecodeH264PictureInfo *>( this )
```

<a id="sym-1981749"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1156 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo const*() const
```

Границы Ctags · строки 1156–1159

```
1158 Возвращает reinterpret_cast<const StdVideoDecodeH264PictureInfo *>( this )
```

<a id="sym-1981750"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1161 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator StdVideoDecodeH264PictureInfo*()
```

Границы Ctags · строки 1161–1164

```
1163 Возвращает reinterpret_cast<StdVideoDecodeH264PictureInfo *>( this )
```

<a id="sym-1981751"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1166 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator ==(DecodeH264PictureInfo const & rhs) const
```

AST · строки 1166–1171

```
1168 Возвращает ( flags == rhs.flags ) && ( seq_parameter_set_id == rhs.seq_parameter_set_id ) && ( pic_parameter_set_id == rhs.pic_parameter_set_id ) && ( reserved1 == rhs.reserved1 ) && ( reserved2 == rhs.reserved2 ) && ( frame_num == rhs.frame_num ) && ( idr_pic_id == rhs.idr_pic_id ) && ( PicOrderCnt == rhs.PicOrderCnt )
```

<a id="sym-1981752"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1173 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264PictureInfo::operator !=(DecodeH264PictureInfo const & rhs) const
```

AST · строки 1173–1176

```
1175 Возвращает !operator==( rhs )
```

<a id="sym-1981753"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1193 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags const&() const
```

Границы Ctags · строки 1193–1196

```
1195 Возвращает *reinterpret_cast<const StdVideoDecodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981754"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1198 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags&()
```

Границы Ctags · строки 1198–1201

```
1200 Возвращает *reinterpret_cast<StdVideoDecodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981755"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1203 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags const*() const
```

Границы Ctags · строки 1203–1206

```
1205 Возвращает reinterpret_cast<const StdVideoDecodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981756"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1208 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator StdVideoDecodeH264ReferenceInfoFlags*()
```

Границы Ctags · строки 1208–1211

```
1210 Возвращает reinterpret_cast<StdVideoDecodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981757"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1213 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator ==(DecodeH264ReferenceInfoFlags const & rhs) const
```

AST · строки 1213–1217

```
1215 Возвращает ( top_field_flag == rhs.top_field_flag ) && ( bottom_field_flag == rhs.bottom_field_flag ) && ( used_for_long_term_reference == rhs.used_for_long_term_reference ) && ( is_non_existing == rhs.is_non_existing )
```

<a id="sym-1981758"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1219 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfoFlags::operator !=(DecodeH264ReferenceInfoFlags const & rhs) const
```

AST · строки 1219–1222

```
1221 Возвращает !operator==( rhs )
```

<a id="sym-1981759"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1235 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo const&() const
```

Границы Ctags · строки 1235–1238

```
1237 Возвращает *reinterpret_cast<const StdVideoDecodeH264ReferenceInfo *>( this )
```

<a id="sym-1981760"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1240 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo&()
```

Границы Ctags · строки 1240–1243

```
1242 Возвращает *reinterpret_cast<StdVideoDecodeH264ReferenceInfo *>( this )
```

<a id="sym-1981761"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1245 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo const*() const
```

Границы Ctags · строки 1245–1248

```
1247 Возвращает reinterpret_cast<const StdVideoDecodeH264ReferenceInfo *>( this )
```

<a id="sym-1981762"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1250 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator StdVideoDecodeH264ReferenceInfo*()
```

Границы Ctags · строки 1250–1253

```
1252 Возвращает reinterpret_cast<StdVideoDecodeH264ReferenceInfo *>( this )
```

<a id="sym-1981763"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1255 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator ==(DecodeH264ReferenceInfo const & rhs) const
```

AST · строки 1255–1258

```
1257 Возвращает ( flags == rhs.flags ) && ( FrameNum == rhs.FrameNum ) && ( reserved == rhs.reserved ) && ( PicOrderCnt == rhs.PicOrderCnt )
```

<a id="sym-1981764"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1260 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH264ReferenceInfo::operator !=(DecodeH264ReferenceInfo const & rhs) const
```

AST · строки 1260–1263

```
1262 Возвращает !operator==( rhs )
```

<a id="sym-1981765"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1280 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags const&() const
```

Границы Ctags · строки 1280–1283

```
1282 Возвращает *reinterpret_cast<const StdVideoEncodeH264WeightTableFlags *>( this )
```

<a id="sym-1981766"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1285 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags&()
```

Границы Ctags · строки 1285–1288

```
1287 Возвращает *reinterpret_cast<StdVideoEncodeH264WeightTableFlags *>( this )
```

<a id="sym-1981767"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1290 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags const*() const
```

Границы Ctags · строки 1290–1293

```
1292 Возвращает reinterpret_cast<const StdVideoEncodeH264WeightTableFlags *>( this )
```

<a id="sym-1981768"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1295 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator StdVideoEncodeH264WeightTableFlags*()
```

Границы Ctags · строки 1295–1298

```
1297 Возвращает reinterpret_cast<StdVideoEncodeH264WeightTableFlags *>( this )
```

<a id="sym-1981769"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1300 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator ==(EncodeH264WeightTableFlags const & rhs) const
```

AST · строки 1300–1304

```
1302 Возвращает ( luma_weight_l0_flag == rhs.luma_weight_l0_flag ) && ( chroma_weight_l0_flag == rhs.chroma_weight_l0_flag ) && ( luma_weight_l1_flag == rhs.luma_weight_l1_flag ) && ( chroma_weight_l1_flag == rhs.chroma_weight_l1_flag )
```

<a id="sym-1981770"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1306 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTableFlags::operator !=(EncodeH264WeightTableFlags const & rhs) const
```

AST · строки 1306–1309

```
1308 Возвращает !operator==( rhs )
```

<a id="sym-1981771"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1322 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable const&() const
```

Границы Ctags · строки 1322–1325

```
1324 Возвращает *reinterpret_cast<const StdVideoEncodeH264WeightTable *>( this )
```

<a id="sym-1981772"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1327 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable&()
```

Границы Ctags · строки 1327–1330

```
1329 Возвращает *reinterpret_cast<StdVideoEncodeH264WeightTable *>( this )
```

<a id="sym-1981773"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1332 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable const*() const
```

Границы Ctags · строки 1332–1335

```
1334 Возвращает reinterpret_cast<const StdVideoEncodeH264WeightTable *>( this )
```

<a id="sym-1981774"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1337 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator StdVideoEncodeH264WeightTable*()
```

Границы Ctags · строки 1337–1340

```
1339 Возвращает reinterpret_cast<StdVideoEncodeH264WeightTable *>( this )
```

<a id="sym-1981775"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1342 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator ==(EncodeH264WeightTable const & rhs) const
```

AST · строки 1342–1349

```
1344 Возвращает ( flags == rhs.flags ) && ( luma_log2_weight_denom == rhs.luma_log2_weight_denom ) && ( chroma_log2_weight_denom == rhs.chroma_log2_weight_denom ) && ( luma_weight_l0 == rhs.luma_weight_l0 ) && ( luma_offset_l0 == rhs.luma_offset_l0 ) && ( chroma_weight_l0 == rhs.chroma_weight_l0 ) && ( chroma_offset_l0 == rhs.chroma_offset_l0 ) && ( luma_weight_l1 == rhs.luma_weight_l1 ) && ( luma_offset_l1 == rhs.luma_offset_l1 ) && ( chroma_weight_l1 == rhs.chroma_weight_l1 ) && ( chroma_offset_l1 == rhs.chroma_offset_l1 )
```

<a id="sym-1981776"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1351 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264WeightTable::operator !=(EncodeH264WeightTable const & rhs) const
```

AST · строки 1351–1354

```
1353 Возвращает !operator==( rhs )
```

<a id="sym-1981777"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1374 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags const&() const
```

Границы Ctags · строки 1374–1377

```
1376 Возвращает *reinterpret_cast<const StdVideoEncodeH264SliceHeaderFlags *>( this )
```

<a id="sym-1981778"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1379 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags&()
```

Границы Ctags · строки 1379–1382

```
1381 Возвращает *reinterpret_cast<StdVideoEncodeH264SliceHeaderFlags *>( this )
```

<a id="sym-1981779"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1384 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags const*() const
```

Границы Ctags · строки 1384–1387

```
1386 Возвращает reinterpret_cast<const StdVideoEncodeH264SliceHeaderFlags *>( this )
```

<a id="sym-1981780"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1389 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator StdVideoEncodeH264SliceHeaderFlags*()
```

Границы Ctags · строки 1389–1392

```
1391 Возвращает reinterpret_cast<StdVideoEncodeH264SliceHeaderFlags *>( this )
```

<a id="sym-1981781"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1394 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator ==(EncodeH264SliceHeaderFlags const & rhs) const
```

AST · строки 1394–1398

```
1396 Возвращает ( direct_spatial_mv_pred_flag == rhs.direct_spatial_mv_pred_flag ) && ( num_ref_idx_active_override_flag == rhs.num_ref_idx_active_override_flag ) && ( reserved == rhs.reserved )
```

<a id="sym-1981782"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1400 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeaderFlags::operator !=(EncodeH264SliceHeaderFlags const & rhs) const
```

AST · строки 1400–1403

```
1402 Возвращает !operator==( rhs )
```

<a id="sym-1981783"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1415 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags const&() const
```

Границы Ctags · строки 1415–1418

```
1417 Возвращает *reinterpret_cast<const StdVideoEncodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981784"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1420 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags&()
```

Границы Ctags · строки 1420–1423

```
1422 Возвращает *reinterpret_cast<StdVideoEncodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981785"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1425 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags const*() const
```

Границы Ctags · строки 1425–1428

```
1427 Возвращает reinterpret_cast<const StdVideoEncodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981786"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1430 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator StdVideoEncodeH264PictureInfoFlags*()
```

Границы Ctags · строки 1430–1433

```
1432 Возвращает reinterpret_cast<StdVideoEncodeH264PictureInfoFlags *>( this )
```

<a id="sym-1981787"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1435 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator ==(EncodeH264PictureInfoFlags const & rhs) const
```

AST · строки 1435–1440

```
1437 Возвращает ( IdrPicFlag == rhs.IdrPicFlag ) && ( is_reference == rhs.is_reference ) && ( no_output_of_prior_pics_flag == rhs.no_output_of_prior_pics_flag ) && ( long_term_reference_flag == rhs.long_term_reference_flag ) && ( adaptive_ref_pic_marking_mode_flag == rhs.adaptive_ref_pic_marking_mode_flag ) && ( reserved == rhs.reserved )
```

<a id="sym-1981788"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1442 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfoFlags::operator !=(EncodeH264PictureInfoFlags const & rhs) const
```

AST · строки 1442–1445

```
1444 Возвращает !operator==( rhs )
```

<a id="sym-1981789"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1460 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags const&() const
```

Границы Ctags · строки 1460–1463

```
1462 Возвращает *reinterpret_cast<const StdVideoEncodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981790"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1465 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags&()
```

Границы Ctags · строки 1465–1468

```
1467 Возвращает *reinterpret_cast<StdVideoEncodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981791"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1470 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags const*() const
```

Границы Ctags · строки 1470–1473

```
1472 Возвращает reinterpret_cast<const StdVideoEncodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981792"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1475 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator StdVideoEncodeH264ReferenceInfoFlags*()
```

Границы Ctags · строки 1475–1478

```
1477 Возвращает reinterpret_cast<StdVideoEncodeH264ReferenceInfoFlags *>( this )
```

<a id="sym-1981793"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1480 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator ==(EncodeH264ReferenceInfoFlags const & rhs) const
```

AST · строки 1480–1483

```
1482 Возвращает ( used_for_long_term_reference == rhs.used_for_long_term_reference ) && ( reserved == rhs.reserved )
```

<a id="sym-1981794"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1485 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfoFlags::operator !=(EncodeH264ReferenceInfoFlags const & rhs) const
```

AST · строки 1485–1488

```
1487 Возвращает !operator==( rhs )
```

<a id="sym-1981795"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1499 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags const&() const
```

Границы Ctags · строки 1499–1502

```
1501 Возвращает *reinterpret_cast<const StdVideoEncodeH264ReferenceListsInfoFlags *>( this )
```

<a id="sym-1981796"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1504 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags&()
```

Границы Ctags · строки 1504–1507

```
1506 Возвращает *reinterpret_cast<StdVideoEncodeH264ReferenceListsInfoFlags *>( this )
```

<a id="sym-1981797"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1509 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags const*() const
```

Границы Ctags · строки 1509–1512

```
1511 Возвращает reinterpret_cast<const StdVideoEncodeH264ReferenceListsInfoFlags *>( this )
```

<a id="sym-1981798"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1514 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator StdVideoEncodeH264ReferenceListsInfoFlags*()
```

Границы Ctags · строки 1514–1517

```
1516 Возвращает reinterpret_cast<StdVideoEncodeH264ReferenceListsInfoFlags *>( this )
```

<a id="sym-1981799"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1519 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator ==(EncodeH264ReferenceListsInfoFlags const & rhs) const
```

AST · строки 1519–1523

```
1521 Возвращает ( ref_pic_list_modification_flag_l0 == rhs.ref_pic_list_modification_flag_l0 ) && ( ref_pic_list_modification_flag_l1 == rhs.ref_pic_list_modification_flag_l1 ) && ( reserved == rhs.reserved )
```

<a id="sym-1981800"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1525 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfoFlags::operator !=(EncodeH264ReferenceListsInfoFlags const & rhs) const
```

AST · строки 1525–1528

```
1527 Возвращает !operator==( rhs )
```

<a id="sym-1981801"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1540 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry const&() const
```

Границы Ctags · строки 1540–1543

```
1542 Возвращает *reinterpret_cast<const StdVideoEncodeH264RefListModEntry *>( this )
```

<a id="sym-1981802"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1545 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry&()
```

Границы Ctags · строки 1545–1548

```
1547 Возвращает *reinterpret_cast<StdVideoEncodeH264RefListModEntry *>( this )
```

<a id="sym-1981803"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1550 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry const*() const
```

Границы Ctags · строки 1550–1553

```
1552 Возвращает reinterpret_cast<const StdVideoEncodeH264RefListModEntry *>( this )
```

<a id="sym-1981804"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1555 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator StdVideoEncodeH264RefListModEntry*()
```

Границы Ctags · строки 1555–1558

```
1557 Возвращает reinterpret_cast<StdVideoEncodeH264RefListModEntry *>( this )
```

<a id="sym-1981805"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1560 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator ==(EncodeH264RefListModEntry const & rhs) const
```

AST · строки 1560–1564

```
1562 Возвращает ( modification_of_pic_nums_idc == rhs.modification_of_pic_nums_idc ) && ( abs_diff_pic_num_minus1 == rhs.abs_diff_pic_num_minus1 ) && ( long_term_pic_num == rhs.long_term_pic_num )
```

<a id="sym-1981806"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1566 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefListModEntry::operator !=(EncodeH264RefListModEntry const & rhs) const
```

AST · строки 1566–1569

```
1568 Возвращает !operator==( rhs )
```

<a id="sym-1981807"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1582 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry const&() const
```

Границы Ctags · строки 1582–1585

```
1584 Возвращает *reinterpret_cast<const StdVideoEncodeH264RefPicMarkingEntry *>( this )
```

<a id="sym-1981808"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1587 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry&()
```

Границы Ctags · строки 1587–1590

```
1589 Возвращает *reinterpret_cast<StdVideoEncodeH264RefPicMarkingEntry *>( this )
```

<a id="sym-1981809"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1592 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry const*() const
```

Границы Ctags · строки 1592–1595

```
1594 Возвращает reinterpret_cast<const StdVideoEncodeH264RefPicMarkingEntry *>( this )
```

<a id="sym-1981810"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1597 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator StdVideoEncodeH264RefPicMarkingEntry*()
```

Границы Ctags · строки 1597–1600

```
1599 Возвращает reinterpret_cast<StdVideoEncodeH264RefPicMarkingEntry *>( this )
```

<a id="sym-1981811"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1602 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator ==(EncodeH264RefPicMarkingEntry const & rhs) const
```

AST · строки 1602–1607

```
1604 Возвращает ( memory_management_control_operation == rhs.memory_management_control_operation ) && ( difference_of_pic_nums_minus1 == rhs.difference_of_pic_nums_minus1 ) && ( long_term_pic_num == rhs.long_term_pic_num ) && ( long_term_frame_idx == rhs.long_term_frame_idx ) && ( max_long_term_frame_idx_plus1 == rhs.max_long_term_frame_idx_plus1 )
```

<a id="sym-1981812"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1609 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264RefPicMarkingEntry::operator !=(EncodeH264RefPicMarkingEntry const & rhs) const
```

AST · строки 1609–1612

```
1611 Возвращает !operator==( rhs )
```

<a id="sym-1981813"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1627 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo const&() const
```

Границы Ctags · строки 1627–1630

```
1629 Возвращает *reinterpret_cast<const StdVideoEncodeH264ReferenceListsInfo *>( this )
```

<a id="sym-1981814"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1632 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo&()
```

Границы Ctags · строки 1632–1635

```
1634 Возвращает *reinterpret_cast<StdVideoEncodeH264ReferenceListsInfo *>( this )
```

<a id="sym-1981815"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1637 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo const*() const
```

Границы Ctags · строки 1637–1640

```
1639 Возвращает reinterpret_cast<const StdVideoEncodeH264ReferenceListsInfo *>( this )
```

<a id="sym-1981816"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1642 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator StdVideoEncodeH264ReferenceListsInfo*()
```

Границы Ctags · строки 1642–1645

```
1644 Возвращает reinterpret_cast<StdVideoEncodeH264ReferenceListsInfo *>( this )
```

<a id="sym-1981817"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1647 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator ==(EncodeH264ReferenceListsInfo const & rhs) const
```

AST · строки 1647–1655

```
1649 Возвращает ( flags == rhs.flags ) && ( num_ref_idx_l0_active_minus1 == rhs.num_ref_idx_l0_active_minus1 ) && ( num_ref_idx_l1_active_minus1 == rhs.num_ref_idx_l1_active_minus1 ) && ( RefPicList0 == rhs.RefPicList0 ) && ( RefPicList1 == rhs.RefPicList1 ) && ( refList0ModOpCount == rhs.refList0ModOpCount ) && ( refList1ModOpCount == rhs.refList1ModOpCount ) && ( refPicMarkingOpCount == rhs.refPicMarkingOpCount ) && ( reserved1 == rhs.reserved1 ) && ( pRefList0ModOperations == rhs.pRefList0ModOperations ) && ( pRefList1ModOperations == rhs.pRefList1ModOperations ) && ( pRefPicMarkingOperations == rhs.pRefPicMarkingOperations )
```

<a id="sym-1981818"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1657 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceListsInfo::operator !=(EncodeH264ReferenceListsInfo const & rhs) const
```

AST · строки 1657–1660

```
1659 Возвращает !operator==( rhs )
```

<a id="sym-1981819"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1681 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo const&() const
```

Границы Ctags · строки 1681–1684

```
1683 Возвращает *reinterpret_cast<const StdVideoEncodeH264PictureInfo *>( this )
```

<a id="sym-1981820"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1686 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo&()
```

Границы Ctags · строки 1686–1689

```
1688 Возвращает *reinterpret_cast<StdVideoEncodeH264PictureInfo *>( this )
```

<a id="sym-1981821"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1691 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo const*() const
```

Границы Ctags · строки 1691–1694

```
1693 Возвращает reinterpret_cast<const StdVideoEncodeH264PictureInfo *>( this )
```

<a id="sym-1981822"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1696 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator StdVideoEncodeH264PictureInfo*()
```

Границы Ctags · строки 1696–1699

```
1698 Возвращает reinterpret_cast<StdVideoEncodeH264PictureInfo *>( this )
```

<a id="sym-1981823"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1701 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator ==(EncodeH264PictureInfo const & rhs) const
```

AST · строки 1701–1706

```
1703 Возвращает ( flags == rhs.flags ) && ( seq_parameter_set_id == rhs.seq_parameter_set_id ) && ( pic_parameter_set_id == rhs.pic_parameter_set_id ) && ( idr_pic_id == rhs.idr_pic_id ) && ( primary_pic_type == rhs.primary_pic_type ) && ( frame_num == rhs.frame_num ) && ( PicOrderCnt == rhs.PicOrderCnt ) && ( temporal_id == rhs.temporal_id ) && ( reserved1 == rhs.reserved1 ) && ( pRefLists == rhs.pRefLists )
```

<a id="sym-1981824"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1708 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264PictureInfo::operator !=(EncodeH264PictureInfo const & rhs) const
```

AST · строки 1708–1711

```
1710 Возвращает !operator==( rhs )
```

<a id="sym-1981825"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1731 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo const&() const
```

Границы Ctags · строки 1731–1734

```
1733 Возвращает *reinterpret_cast<const StdVideoEncodeH264ReferenceInfo *>( this )
```

<a id="sym-1981826"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1736 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo&()
```

Границы Ctags · строки 1736–1739

```
1738 Возвращает *reinterpret_cast<StdVideoEncodeH264ReferenceInfo *>( this )
```

<a id="sym-1981827"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1741 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo const*() const
```

Границы Ctags · строки 1741–1744

```
1743 Возвращает reinterpret_cast<const StdVideoEncodeH264ReferenceInfo *>( this )
```

<a id="sym-1981828"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1746 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator StdVideoEncodeH264ReferenceInfo*()
```

Границы Ctags · строки 1746–1749

```
1748 Возвращает reinterpret_cast<StdVideoEncodeH264ReferenceInfo *>( this )
```

<a id="sym-1981829"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1751 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator ==(EncodeH264ReferenceInfo const & rhs) const
```

AST · строки 1751–1755

```
1753 Возвращает ( flags == rhs.flags ) && ( primary_pic_type == rhs.primary_pic_type ) && ( FrameNum == rhs.FrameNum ) && ( PicOrderCnt == rhs.PicOrderCnt ) && ( long_term_pic_num == rhs.long_term_pic_num ) && ( long_term_frame_idx == rhs.long_term_frame_idx ) && ( temporal_id == rhs.temporal_id )
```

<a id="sym-1981830"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1757 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264ReferenceInfo::operator !=(EncodeH264ReferenceInfo const & rhs) const
```

AST · строки 1757–1760

```
1759 Возвращает !operator==( rhs )
```

<a id="sym-1981831"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1777 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader const&() const
```

Границы Ctags · строки 1777–1780

```
1779 Возвращает *reinterpret_cast<const StdVideoEncodeH264SliceHeader *>( this )
```

<a id="sym-1981832"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1782 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader&()
```

Границы Ctags · строки 1782–1785

```
1784 Возвращает *reinterpret_cast<StdVideoEncodeH264SliceHeader *>( this )
```

<a id="sym-1981833"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1787 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader const*() const
```

Границы Ctags · строки 1787–1790

```
1789 Возвращает reinterpret_cast<const StdVideoEncodeH264SliceHeader *>( this )
```

<a id="sym-1981834"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1792 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator StdVideoEncodeH264SliceHeader*()
```

Границы Ctags · строки 1792–1795

```
1794 Возвращает reinterpret_cast<StdVideoEncodeH264SliceHeader *>( this )
```

<a id="sym-1981835"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1797 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator ==(EncodeH264SliceHeader const & rhs) const
```

AST · строки 1797–1803

```
1799 Возвращает ( flags == rhs.flags ) && ( first_mb_in_slice == rhs.first_mb_in_slice ) && ( slice_type == rhs.slice_type ) && ( slice_alpha_c0_offset_div2 == rhs.slice_alpha_c0_offset_div2 ) && ( slice_beta_offset_div2 == rhs.slice_beta_offset_div2 ) && ( slice_qp_delta == rhs.slice_qp_delta ) && ( reserved1 == rhs.reserved1 ) && ( cabac_init_idc == rhs.cabac_init_idc ) && ( disable_deblocking_filter_idc == rhs.disable_deblocking_filter_idc ) && ( pWeightTable == rhs.pWeightTable )
```

<a id="sym-1981836"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1805 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH264SliceHeader::operator !=(EncodeH264SliceHeader const & rhs) const
```

AST · строки 1805–1808

```
1807 Возвращает !operator==( rhs )
```

<a id="sym-1981837"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1833 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr const&() const
```

Границы Ctags · строки 1833–1836

```
1835 Возвращает *reinterpret_cast<const StdVideoH265DecPicBufMgr *>( this )
```

<a id="sym-1981838"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1838 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr&()
```

Границы Ctags · строки 1838–1841

```
1840 Возвращает *reinterpret_cast<StdVideoH265DecPicBufMgr *>( this )
```

<a id="sym-1981839"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1843 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr const*() const
```

Границы Ctags · строки 1843–1846

```
1845 Возвращает reinterpret_cast<const StdVideoH265DecPicBufMgr *>( this )
```

<a id="sym-1981840"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1848 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator StdVideoH265DecPicBufMgr*()
```

Границы Ctags · строки 1848–1851

```
1850 Возвращает reinterpret_cast<StdVideoH265DecPicBufMgr *>( this )
```

<a id="sym-1981841"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1853 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator ==(H265DecPicBufMgr const & rhs) const
```

AST · строки 1853–1857

```
1855 Возвращает ( max_latency_increase_plus1 == rhs.max_latency_increase_plus1 ) && ( max_dec_pic_buffering_minus1 == rhs.max_dec_pic_buffering_minus1 ) && ( max_num_reorder_pics == rhs.max_num_reorder_pics )
```

<a id="sym-1981842"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1859 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265DecPicBufMgr::operator !=(H265DecPicBufMgr const & rhs) const
```

AST · строки 1859–1862

```
1861 Возвращает !operator==( rhs )
```

<a id="sym-1981843"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1874 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters const&() const
```

Границы Ctags · строки 1874–1877

```
1876 Возвращает *reinterpret_cast<const StdVideoH265SubLayerHrdParameters *>( this )
```

<a id="sym-1981844"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1879 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters&()
```

Границы Ctags · строки 1879–1882

```
1881 Возвращает *reinterpret_cast<StdVideoH265SubLayerHrdParameters *>( this )
```

<a id="sym-1981845"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1884 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters const*() const
```

Границы Ctags · строки 1884–1887

```
1886 Возвращает reinterpret_cast<const StdVideoH265SubLayerHrdParameters *>( this )
```

<a id="sym-1981846"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1889 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator StdVideoH265SubLayerHrdParameters*()
```

Границы Ctags · строки 1889–1892

```
1891 Возвращает reinterpret_cast<StdVideoH265SubLayerHrdParameters *>( this )
```

<a id="sym-1981847"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1894 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator ==(H265SubLayerHrdParameters const & rhs) const
```

AST · строки 1894–1899

```
1896 Возвращает ( bit_rate_value_minus1 == rhs.bit_rate_value_minus1 ) && ( cpb_size_value_minus1 == rhs.cpb_size_value_minus1 ) && ( cpb_size_du_value_minus1 == rhs.cpb_size_du_value_minus1 ) && ( bit_rate_du_value_minus1 == rhs.bit_rate_du_value_minus1 ) && ( cbr_flag == rhs.cbr_flag )
```

<a id="sym-1981848"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1901 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SubLayerHrdParameters::operator !=(H265SubLayerHrdParameters const & rhs) const
```

AST · строки 1901–1904

```
1903 Возвращает !operator==( rhs )
```

<a id="sym-1981849"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1918 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags const&() const
```

Границы Ctags · строки 1918–1921

```
1920 Возвращает *reinterpret_cast<const StdVideoH265HrdFlags *>( this )
```

<a id="sym-1981850"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1923 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags&()
```

Границы Ctags · строки 1923–1926

```
1925 Возвращает *reinterpret_cast<StdVideoH265HrdFlags *>( this )
```

<a id="sym-1981851"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1928 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags const*() const
```

Границы Ctags · строки 1928–1931

```
1930 Возвращает reinterpret_cast<const StdVideoH265HrdFlags *>( this )
```

<a id="sym-1981852"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1933 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator StdVideoH265HrdFlags*()
```

Границы Ctags · строки 1933–1936

```
1935 Возвращает reinterpret_cast<StdVideoH265HrdFlags *>( this )
```

<a id="sym-1981853"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1938 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator ==(H265HrdFlags const & rhs) const
```

AST · строки 1938–1946

```
1940 Возвращает ( nal_hrd_parameters_present_flag == rhs.nal_hrd_parameters_present_flag ) && ( vcl_hrd_parameters_present_flag == rhs.vcl_hrd_parameters_present_flag ) && ( sub_pic_hrd_params_present_flag == rhs.sub_pic_hrd_params_present_flag ) && ( sub_pic_cpb_params_in_pic_timing_sei_flag == rhs.sub_pic_cpb_params_in_pic_timing_sei_flag ) && ( fixed_pic_rate_general_flag == rhs.fixed_pic_rate_general_flag ) && ( fixed_pic_rate_within_cvs_flag == rhs.fixed_pic_rate_within_cvs_flag ) && ( low_delay_hrd_flag == rhs.low_delay_hrd_flag )
```

<a id="sym-1981854"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1948 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdFlags::operator !=(H265HrdFlags const & rhs) const
```

AST · строки 1948–1951

```
1950 Возвращает !operator==( rhs )
```

<a id="sym-1981855"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1967 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters const&() const
```

Границы Ctags · строки 1967–1970

```
1969 Возвращает *reinterpret_cast<const StdVideoH265HrdParameters *>( this )
```

<a id="sym-1981856"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1972 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters&()
```

Границы Ctags · строки 1972–1975

```
1974 Возвращает *reinterpret_cast<StdVideoH265HrdParameters *>( this )
```

<a id="sym-1981857"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1977 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters const*() const
```

Границы Ctags · строки 1977–1980

```
1979 Возвращает reinterpret_cast<const StdVideoH265HrdParameters *>( this )
```

<a id="sym-1981858"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1982 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator StdVideoH265HrdParameters*()
```

Границы Ctags · строки 1982–1985

```
1984 Возвращает reinterpret_cast<StdVideoH265HrdParameters *>( this )
```

<a id="sym-1981859"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 1987 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator ==(H265HrdParameters const & rhs) const
```

AST · строки 1987–1998

```
1989 Возвращает ( flags == rhs.flags ) && ( tick_divisor_minus2 == rhs.tick_divisor_minus2 ) && ( du_cpb_removal_delay_increment_length_minus1 == rhs.du_cpb_removal_delay_increment_length_minus1 ) && ( dpb_output_delay_du_length_minus1 == rhs.dpb_output_delay_du_length_minus1 ) && ( bit_rate_scale == rhs.bit_rate_scale ) && ( cpb_size_scale == rhs.cpb_size_scale ) && ( cpb_size_du_scale == rhs.cpb_size_du_scale ) && ( initial_cpb_removal_delay_length_minus1 == rhs.initial_cpb_removal_delay_length_minus1 ) && ( au_cpb_removal_delay_length_minus1 == rhs.au_cpb_removal_delay_length_minus1 ) && ( dpb_output_delay_length_minus1 == rhs.dpb_output_delay_length_minus1 ) && ( cpb_cnt_minus1 == rhs.cpb_cnt_minus1 ) && ( elemental_duration_in_tc_minus1 == rhs.elemental_duration_in_tc_minus1 ) && ( reserved == rhs.reserved ) && ( pSubLayerHrdParametersNal == rhs.pSubLayerHrdParametersNal ) && ( pSubLayerHrdParametersVcl == rhs.pSubLayerHrdParametersVcl )
```

<a id="sym-1981860"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2000 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265HrdParameters::operator !=(H265HrdParameters const & rhs) const
```

AST · строки 2000–2003

```
2002 Возвращает !operator==( rhs )
```

<a id="sym-1981861"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2027 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags const&() const
```

Границы Ctags · строки 2027–2030

```
2029 Возвращает *reinterpret_cast<const StdVideoH265VpsFlags *>( this )
```

<a id="sym-1981862"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2032 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags&()
```

Границы Ctags · строки 2032–2035

```
2034 Возвращает *reinterpret_cast<StdVideoH265VpsFlags *>( this )
```

<a id="sym-1981863"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2037 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags const*() const
```

Границы Ctags · строки 2037–2040

```
2039 Возвращает reinterpret_cast<const StdVideoH265VpsFlags *>( this )
```

<a id="sym-1981864"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2042 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator StdVideoH265VpsFlags*()
```

Границы Ctags · строки 2042–2045

```
2044 Возвращает reinterpret_cast<StdVideoH265VpsFlags *>( this )
```

<a id="sym-1981865"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2047 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator ==(H265VpsFlags const & rhs) const
```

AST · строки 2047–2053

```
2049 Возвращает ( vps_temporal_id_nesting_flag == rhs.vps_temporal_id_nesting_flag ) && ( vps_sub_layer_ordering_info_present_flag == rhs.vps_sub_layer_ordering_info_present_flag ) && ( vps_timing_info_present_flag == rhs.vps_timing_info_present_flag ) && ( vps_poc_proportional_to_timing_flag == rhs.vps_poc_proportional_to_timing_flag )
```

<a id="sym-1981866"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2055 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VpsFlags::operator !=(H265VpsFlags const & rhs) const
```

AST · строки 2055–2058

```
2057 Возвращает !operator==( rhs )
```

<a id="sym-1981867"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2071 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags const&() const
```

Границы Ctags · строки 2071–2074

```
2073 Возвращает *reinterpret_cast<const StdVideoH265ProfileTierLevelFlags *>( this )
```

<a id="sym-1981868"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2076 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags&()
```

Границы Ctags · строки 2076–2079

```
2078 Возвращает *reinterpret_cast<StdVideoH265ProfileTierLevelFlags *>( this )
```

<a id="sym-1981869"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2081 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags const*() const
```

Границы Ctags · строки 2081–2084

```
2083 Возвращает reinterpret_cast<const StdVideoH265ProfileTierLevelFlags *>( this )
```

<a id="sym-1981870"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2086 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator StdVideoH265ProfileTierLevelFlags*()
```

Границы Ctags · строки 2086–2089

```
2088 Возвращает reinterpret_cast<StdVideoH265ProfileTierLevelFlags *>( this )
```

<a id="sym-1981871"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2091 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator ==(H265ProfileTierLevelFlags const & rhs) const
```

AST · строки 2091–2097

```
2093 Возвращает ( general_tier_flag == rhs.general_tier_flag ) && ( general_progressive_source_flag == rhs.general_progressive_source_flag ) && ( general_interlaced_source_flag == rhs.general_interlaced_source_flag ) && ( general_non_packed_constraint_flag == rhs.general_non_packed_constraint_flag ) && ( general_frame_only_constraint_flag == rhs.general_frame_only_constraint_flag )
```

<a id="sym-1981872"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2099 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevelFlags::operator !=(H265ProfileTierLevelFlags const & rhs) const
```

AST · строки 2099–2102

```
2101 Возвращает !operator==( rhs )
```

<a id="sym-1981873"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2116 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel const&() const
```

Границы Ctags · строки 2116–2119

```
2118 Возвращает *reinterpret_cast<const StdVideoH265ProfileTierLevel *>( this )
```

<a id="sym-1981874"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2121 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel&()
```

Границы Ctags · строки 2121–2124

```
2123 Возвращает *reinterpret_cast<StdVideoH265ProfileTierLevel *>( this )
```

<a id="sym-1981875"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2126 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel const*() const
```

Границы Ctags · строки 2126–2129

```
2128 Возвращает reinterpret_cast<const StdVideoH265ProfileTierLevel *>( this )
```

<a id="sym-1981876"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2131 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator StdVideoH265ProfileTierLevel*()
```

Границы Ctags · строки 2131–2134

```
2133 Возвращает reinterpret_cast<StdVideoH265ProfileTierLevel *>( this )
```

<a id="sym-1981877"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2136 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator ==(H265ProfileTierLevel const & rhs) const
```

AST · строки 2136–2139

```
2138 Возвращает ( flags == rhs.flags ) && ( general_profile_idc == rhs.general_profile_idc ) && ( general_level_idc == rhs.general_level_idc )
```

<a id="sym-1981878"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2141 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ProfileTierLevel::operator !=(H265ProfileTierLevel const & rhs) const
```

AST · строки 2141–2144

```
2143 Возвращает !operator==( rhs )
```

<a id="sym-1981879"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2157 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet const&() const
```

Границы Ctags · строки 2157–2160

```
2159 Возвращает *reinterpret_cast<const StdVideoH265VideoParameterSet *>( this )
```

<a id="sym-1981880"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2162 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet&()
```

Границы Ctags · строки 2162–2165

```
2164 Возвращает *reinterpret_cast<StdVideoH265VideoParameterSet *>( this )
```

<a id="sym-1981881"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2167 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet const*() const
```

Границы Ctags · строки 2167–2170

```
2169 Возвращает reinterpret_cast<const StdVideoH265VideoParameterSet *>( this )
```

<a id="sym-1981882"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2172 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator StdVideoH265VideoParameterSet*()
```

Границы Ctags · строки 2172–2175

```
2174 Возвращает reinterpret_cast<StdVideoH265VideoParameterSet *>( this )
```

<a id="sym-1981883"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2177 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator ==(H265VideoParameterSet const & rhs) const
```

AST · строки 2177–2184

```
2179 Возвращает ( flags == rhs.flags ) && ( vps_video_parameter_set_id == rhs.vps_video_parameter_set_id ) && ( vps_max_sub_layers_minus1 == rhs.vps_max_sub_layers_minus1 ) && ( reserved1 == rhs.reserved1 ) && ( reserved2 == rhs.reserved2 ) && ( vps_num_units_in_tick == rhs.vps_num_units_in_tick ) && ( vps_time_scale == rhs.vps_time_scale ) && ( vps_num_ticks_poc_diff_one_minus1 == rhs.vps_num_ticks_poc_diff_one_minus1 ) && ( reserved3 == rhs.reserved3 ) && ( pDecPicBufMgr == rhs.pDecPicBufMgr ) && ( pHrdParameters == rhs.pHrdParameters ) && ( pProfileTierLevel == rhs.pProfileTierLevel )
```

<a id="sym-1981884"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2186 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265VideoParameterSet::operator !=(H265VideoParameterSet const & rhs) const
```

AST · строки 2186–2189

```
2188 Возвращает !operator==( rhs )
```

<a id="sym-1981885"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2210 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists const&() const
```

Границы Ctags · строки 2210–2213

```
2212 Возвращает *reinterpret_cast<const StdVideoH265ScalingLists *>( this )
```

<a id="sym-1981886"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2215 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists&()
```

Границы Ctags · строки 2215–2218

```
2217 Возвращает *reinterpret_cast<StdVideoH265ScalingLists *>( this )
```

<a id="sym-1981887"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2220 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists const*() const
```

Границы Ctags · строки 2220–2223

```
2222 Возвращает reinterpret_cast<const StdVideoH265ScalingLists *>( this )
```

<a id="sym-1981888"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2225 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator StdVideoH265ScalingLists*()
```

Границы Ctags · строки 2225–2228

```
2227 Возвращает reinterpret_cast<StdVideoH265ScalingLists *>( this )
```

<a id="sym-1981889"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2230 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator ==(H265ScalingLists const & rhs) const
```

AST · строки 2230–2235

```
2232 Возвращает ( ScalingList4x4 == rhs.ScalingList4x4 ) && ( ScalingList8x8 == rhs.ScalingList8x8 ) && ( ScalingList16x16 == rhs.ScalingList16x16 ) && ( ScalingList32x32 == rhs.ScalingList32x32 ) && ( ScalingListDCCoef16x16 == rhs.ScalingListDCCoef16x16 ) && ( ScalingListDCCoef32x32 == rhs.ScalingListDCCoef32x32 )
```

<a id="sym-1981890"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2237 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ScalingLists::operator !=(H265ScalingLists const & rhs) const
```

AST · строки 2237–2240

```
2239 Возвращает !operator==( rhs )
```

<a id="sym-1981891"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2255 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags const&() const
```

Границы Ctags · строки 2255–2258

```
2257 Возвращает *reinterpret_cast<const StdVideoH265SpsVuiFlags *>( this )
```

<a id="sym-1981892"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2260 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags&()
```

Границы Ctags · строки 2260–2263

```
2262 Возвращает *reinterpret_cast<StdVideoH265SpsVuiFlags *>( this )
```

<a id="sym-1981893"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2265 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags const*() const
```

Границы Ctags · строки 2265–2268

```
2267 Возвращает reinterpret_cast<const StdVideoH265SpsVuiFlags *>( this )
```

<a id="sym-1981894"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2270 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator StdVideoH265SpsVuiFlags*()
```

Границы Ctags · строки 2270–2273

```
2272 Возвращает reinterpret_cast<StdVideoH265SpsVuiFlags *>( this )
```

<a id="sym-1981895"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2275 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator ==(H265SpsVuiFlags const & rhs) const
```

Границы Ctags · строки 2275–2289

```
2277 Возвращает ( aspect_ratio_info_present_flag == rhs.aspect_ratio_info_present_flag ) && ( overscan_info_present_flag == rhs.overscan_info_present_flag ) && ( overscan_appropriate_flag == rhs.overscan_appropriate_flag ) && ( video_signal_type_present_flag == rhs.video_signal_type_present_flag ) && ( video_full_range_flag == rhs.video_full_range_flag ) && ( colour_description_present_flag == rhs.colour_description_present_flag ) && ( chroma_loc_info_present_flag == rhs.chroma_loc_info_present_flag ) && ( neutral_chroma_indication_flag == rhs.neutral_chroma_indication_flag ) && ( field_seq_flag == rhs.field_seq_flag ) && ( frame_field_info_present_flag == rhs.frame_field_info_present_flag ) && ( default_display_window_flag == rhs.default_display_window_flag ) && ( vui_timing_info_present_flag == rhs.vui_timing_info_present_flag ) && ( vui_poc_proportional_to_timing_flag == rhs.vui_poc_proportional_to_timing_flag ) && ( vui_hrd_parameters_present_flag == rhs.vui_hrd_parameters_present_flag ) && ( bitstream_restriction_flag == rhs.bitstream_restriction_flag ) && ( tiles_fixed_structure_flag == rhs.tiles_fixed_structure_flag ) && ( motion_vectors_over_pic_boundaries_flag == rhs.motion_vectors_over_pic_boundaries_flag ) && ( restricted_ref_pic_lists_flag == rhs.restricted_ref_pic_lists_flag )
```

<a id="sym-1981896"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2291 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsVuiFlags::operator !=(H265SpsVuiFlags const & rhs) const
```

AST · строки 2291–2294

```
2293 Возвращает !operator==( rhs )
```

<a id="sym-1981897"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2321 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui const&() const
```

Границы Ctags · строки 2321–2324

```
2323 Возвращает *reinterpret_cast<const StdVideoH265SequenceParameterSetVui *>( this )
```

<a id="sym-1981898"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2326 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui&()
```

Границы Ctags · строки 2326–2329

```
2328 Возвращает *reinterpret_cast<StdVideoH265SequenceParameterSetVui *>( this )
```

<a id="sym-1981899"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2331 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui const*() const
```

Границы Ctags · строки 2331–2334

```
2333 Возвращает reinterpret_cast<const StdVideoH265SequenceParameterSetVui *>( this )
```

<a id="sym-1981900"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2336 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator StdVideoH265SequenceParameterSetVui*()
```

Границы Ctags · строки 2336–2339

```
2338 Возвращает reinterpret_cast<StdVideoH265SequenceParameterSetVui *>( this )
```

<a id="sym-1981901"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2341 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator ==(H265SequenceParameterSetVui const & rhs) const
```

Границы Ctags · строки 2341–2356

```
2343 Возвращает ( flags == rhs.flags ) && ( aspect_ratio_idc == rhs.aspect_ratio_idc ) && ( sar_width == rhs.sar_width ) && ( sar_height == rhs.sar_height ) && ( video_format == rhs.video_format ) && ( colour_primaries == rhs.colour_primaries ) && ( transfer_characteristics == rhs.transfer_characteristics ) && ( matrix_coeffs == rhs.matrix_coeffs ) && ( chroma_sample_loc_type_top_field == rhs.chroma_sample_loc_type_top_field ) && ( chroma_sample_loc_type_bottom_field == rhs.chroma_sample_loc_type_bottom_field ) && ( reserved1 == rhs.reserved1 ) && ( reserved2 == rhs.reserved2 ) && ( def_disp_win_left_offset == rhs.def_disp_win_left_offset ) && ( def_disp_win_right_offset == rhs.def_disp_win_right_offset ) && ( def_disp_win_top_offset == rhs.def_disp_win_top_offset ) && ( def_disp_win_bottom_offset == rhs.def_disp_win_bottom_offset ) && ( vui_num_units_in_tick == rhs.vui_num_units_in_tick ) && ( vui_time_scale == rhs.vui_time_scale ) && ( vui_num_ticks_poc_diff_one_minus1 == rhs.vui_num_ticks_poc_diff_one_minus1 ) && ( min_spatial_segmentation_idc == rhs.min_spatial_segmentation_idc ) && ( reserved3 == rhs.reserved3 ) && ( max_bytes_per_pic_denom == rhs.max_bytes_per_pic_denom ) && ( max_bits_per_min_cu_denom == rhs.max_bits_per_min_cu_denom ) && ( log2_max_mv_length_horizontal == rhs.log2_max_mv_length_horizontal ) && ( log2_max_mv_length_vertical == rhs.log2_max_mv_length_vertical ) && ( pHrdParameters == rhs.pHrdParameters )
```

<a id="sym-1981902"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2358 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSetVui::operator !=(H265SequenceParameterSetVui const & rhs) const
```

AST · строки 2358–2361

```
2360 Возвращает !operator==( rhs )
```

<a id="sym-1981903"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2397 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries const&() const
```

Границы Ctags · строки 2397–2400

```
2399 Возвращает *reinterpret_cast<const StdVideoH265PredictorPaletteEntries *>( this )
```

<a id="sym-1981904"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2402 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries&()
```

Границы Ctags · строки 2402–2405

```
2404 Возвращает *reinterpret_cast<StdVideoH265PredictorPaletteEntries *>( this )
```

<a id="sym-1981905"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2407 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries const*() const
```

Границы Ctags · строки 2407–2410

```
2409 Возвращает reinterpret_cast<const StdVideoH265PredictorPaletteEntries *>( this )
```

<a id="sym-1981906"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2412 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator StdVideoH265PredictorPaletteEntries*()
```

Границы Ctags · строки 2412–2415

```
2414 Возвращает reinterpret_cast<StdVideoH265PredictorPaletteEntries *>( this )
```

<a id="sym-1981907"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2417 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator ==(H265PredictorPaletteEntries const & rhs) const
```

AST · строки 2417–2420

```
2419 Возвращает ( PredictorPaletteEntries == rhs.PredictorPaletteEntries )
```

<a id="sym-1981908"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2422 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PredictorPaletteEntries::operator !=(H265PredictorPaletteEntries const & rhs) const
```

AST · строки 2422–2425

```
2424 Возвращает !operator==( rhs )
```

<a id="sym-1981909"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2436 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags const&() const
```

Границы Ctags · строки 2436–2439

```
2438 Возвращает *reinterpret_cast<const StdVideoH265SpsFlags *>( this )
```

<a id="sym-1981910"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2441 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags&()
```

Границы Ctags · строки 2441–2444

```
2443 Возвращает *reinterpret_cast<StdVideoH265SpsFlags *>( this )
```

<a id="sym-1981911"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2446 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags const*() const
```

Границы Ctags · строки 2446–2449

```
2448 Возвращает reinterpret_cast<const StdVideoH265SpsFlags *>( this )
```

<a id="sym-1981912"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2451 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator StdVideoH265SpsFlags*()
```

Границы Ctags · строки 2451–2454

```
2453 Возвращает reinterpret_cast<StdVideoH265SpsFlags *>( this )
```

<a id="sym-1981913"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2456 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator ==(H265SpsFlags const & rhs) const
```

Границы Ctags · строки 2456–2481

```
2458 Возвращает ( sps_temporal_id_nesting_flag == rhs.sps_temporal_id_nesting_flag ) && ( separate_colour_plane_flag == rhs.separate_colour_plane_flag ) && ( conformance_window_flag == rhs.conformance_window_flag ) && ( sps_sub_layer_ordering_info_present_flag == rhs.sps_sub_layer_ordering_info_present_flag ) && ( scaling_list_enabled_flag == rhs.scaling_list_enabled_flag ) && ( sps_scaling_list_data_present_flag == rhs.sps_scaling_list_data_present_flag ) && ( amp_enabled_flag == rhs.amp_enabled_flag ) && ( sample_adaptive_offset_enabled_flag == rhs.sample_adaptive_offset_enabled_flag ) && ( pcm_enabled_flag == rhs.pcm_enabled_flag ) && ( pcm_loop_filter_disabled_flag == rhs.pcm_loop_filter_disabled_flag ) && ( long_term_ref_pics_present_flag == rhs.long_term_ref_pics_present_flag ) && ( sps_temporal_mvp_enabled_flag == rhs.sps_temporal_mvp_enabled_flag ) && ( strong_intra_smoothing_enabled_flag == rhs.strong_intra_smoothing_enabled_flag ) && ( vui_parameters_present_flag == rhs.vui_parameters_present_flag ) && ( sps_extension_present_flag == rhs.sps_extension_present_flag ) && ( sps_range_extension_flag == rhs.sps_range_extension_flag ) && ( transform_skip_rotation_enabled_flag == rhs.transform_skip_rotation_enabled_flag ) && ( transform_skip_context_enabled_flag == rhs.transform_skip_context_enabled_flag ) && ( implicit_rdpcm_enabled_flag == rhs.implicit_rdpcm_enabled_flag ) && ( explicit_rdpcm_enabled_flag == rhs.explicit_rdpcm_enabled_flag ) && ( extended_precision_processing_flag == rhs.extended_precision_processing_flag ) && ( intra_smoothing_disabled_flag == rhs.intra_smoothing_disabled_flag ) && ( high_precision_offsets_enabled_flag == rhs.high_precision_offsets_enabled_flag ) && ( persistent_rice_adaptation_enabled_flag == rhs.persistent_rice_adaptation_enabled_flag ) && ( cabac_bypass_alignment_enabled_flag == rhs.cabac_bypass_alignment_enabled_flag ) && ( sps_scc_extension_flag == rhs.sps_scc_extension_flag ) && ( sps_curr_pic_ref_enabled_flag == rhs.sps_curr_pic_ref_enabled_flag ) && ( palette_mode_enabled_flag == rhs.palette_mode_enabled_flag ) && ( sps_palette_predictor_initializers_present_flag == rhs.sps_palette_predictor_initializers_present_flag ) && ( intra_boundary_filtering_disabled_flag == rhs.intra_boundary_filtering_disabled_flag )
```

<a id="sym-1981914"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2483 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SpsFlags::operator !=(H265SpsFlags const & rhs) const
```

AST · строки 2483–2486

```
2485 Возвращает !operator==( rhs )
```

<a id="sym-1981915"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2525 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags const&() const
```

Границы Ctags · строки 2525–2528

```
2527 Возвращает *reinterpret_cast<const StdVideoH265ShortTermRefPicSetFlags *>( this )
```

<a id="sym-1981916"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2530 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags&()
```

Границы Ctags · строки 2530–2533

```
2532 Возвращает *reinterpret_cast<StdVideoH265ShortTermRefPicSetFlags *>( this )
```

<a id="sym-1981917"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2535 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags const*() const
```

Границы Ctags · строки 2535–2538

```
2537 Возвращает reinterpret_cast<const StdVideoH265ShortTermRefPicSetFlags *>( this )
```

<a id="sym-1981918"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2540 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator StdVideoH265ShortTermRefPicSetFlags*()
```

Границы Ctags · строки 2540–2543

```
2542 Возвращает reinterpret_cast<StdVideoH265ShortTermRefPicSetFlags *>( this )
```

<a id="sym-1981919"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2545 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator ==(H265ShortTermRefPicSetFlags const & rhs) const
```

AST · строки 2545–2548

```
2547 Возвращает ( inter_ref_pic_set_prediction_flag == rhs.inter_ref_pic_set_prediction_flag ) && ( delta_rps_sign == rhs.delta_rps_sign )
```

<a id="sym-1981920"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2550 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSetFlags::operator !=(H265ShortTermRefPicSetFlags const & rhs) const
```

AST · строки 2550–2553

```
2552 Возвращает !operator==( rhs )
```

<a id="sym-1981921"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2564 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet const&() const
```

Границы Ctags · строки 2564–2567

```
2566 Возвращает *reinterpret_cast<const StdVideoH265ShortTermRefPicSet *>( this )
```

<a id="sym-1981922"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2569 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet&()
```

Границы Ctags · строки 2569–2572

```
2571 Возвращает *reinterpret_cast<StdVideoH265ShortTermRefPicSet *>( this )
```

<a id="sym-1981923"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2574 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet const*() const
```

Границы Ctags · строки 2574–2577

```
2576 Возвращает reinterpret_cast<const StdVideoH265ShortTermRefPicSet *>( this )
```

<a id="sym-1981924"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2579 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator StdVideoH265ShortTermRefPicSet*()
```

Границы Ctags · строки 2579–2582

```
2581 Возвращает reinterpret_cast<StdVideoH265ShortTermRefPicSet *>( this )
```

<a id="sym-1981925"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2584 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator ==(H265ShortTermRefPicSet const & rhs) const
```

AST · строки 2584–2592

```
2586 Возвращает ( flags == rhs.flags ) && ( delta_idx_minus1 == rhs.delta_idx_minus1 ) && ( use_delta_flag == rhs.use_delta_flag ) && ( abs_delta_rps_minus1 == rhs.abs_delta_rps_minus1 ) && ( used_by_curr_pic_flag == rhs.used_by_curr_pic_flag ) && ( used_by_curr_pic_s0_flag == rhs.used_by_curr_pic_s0_flag ) && ( used_by_curr_pic_s1_flag == rhs.used_by_curr_pic_s1_flag ) && ( reserved1 == rhs.reserved1 ) && ( reserved2 == rhs.reserved2 ) && ( reserved3 == rhs.reserved3 ) && ( num_negative_pics == rhs.num_negative_pics ) && ( num_positive_pics == rhs.num_positive_pics ) && ( delta_poc_s0_minus1 == rhs.delta_poc_s0_minus1 ) && ( delta_poc_s1_minus1 == rhs.delta_poc_s1_minus1 )
```

<a id="sym-1981926"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2594 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265ShortTermRefPicSet::operator !=(H265ShortTermRefPicSet const & rhs) const
```

AST · строки 2594–2597

```
2596 Возвращает !operator==( rhs )
```

<a id="sym-1981927"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2620 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps const&() const
```

Границы Ctags · строки 2620–2623

```
2622 Возвращает *reinterpret_cast<const StdVideoH265LongTermRefPicsSps *>( this )
```

<a id="sym-1981928"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2625 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps&()
```

Границы Ctags · строки 2625–2628

```
2627 Возвращает *reinterpret_cast<StdVideoH265LongTermRefPicsSps *>( this )
```

<a id="sym-1981929"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2630 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps const*() const
```

Границы Ctags · строки 2630–2633

```
2632 Возвращает reinterpret_cast<const StdVideoH265LongTermRefPicsSps *>( this )
```

<a id="sym-1981930"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2635 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator StdVideoH265LongTermRefPicsSps*()
```

Границы Ctags · строки 2635–2638

```
2637 Возвращает reinterpret_cast<StdVideoH265LongTermRefPicsSps *>( this )
```

<a id="sym-1981931"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2640 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator ==(H265LongTermRefPicsSps const & rhs) const
```

AST · строки 2640–2643

```
2642 Возвращает ( used_by_curr_pic_lt_sps_flag == rhs.used_by_curr_pic_lt_sps_flag ) && ( lt_ref_pic_poc_lsb_sps == rhs.lt_ref_pic_poc_lsb_sps )
```

<a id="sym-1981932"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2645 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265LongTermRefPicsSps::operator !=(H265LongTermRefPicsSps const & rhs) const
```

AST · строки 2645–2648

```
2647 Возвращает !operator==( rhs )
```

<a id="sym-1981933"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2659 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet const&() const
```

Границы Ctags · строки 2659–2662

```
2661 Возвращает *reinterpret_cast<const StdVideoH265SequenceParameterSet *>( this )
```

<a id="sym-1981934"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2664 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet&()
```

Границы Ctags · строки 2664–2667

```
2666 Возвращает *reinterpret_cast<StdVideoH265SequenceParameterSet *>( this )
```

<a id="sym-1981935"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2669 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet const*() const
```

Границы Ctags · строки 2669–2672

```
2671 Возвращает reinterpret_cast<const StdVideoH265SequenceParameterSet *>( this )
```

<a id="sym-1981936"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2674 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator StdVideoH265SequenceParameterSet*()
```

Границы Ctags · строки 2674–2677

```
2676 Возвращает reinterpret_cast<StdVideoH265SequenceParameterSet *>( this )
```

<a id="sym-1981937"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2679 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator ==(H265SequenceParameterSet const & rhs) const
```

Границы Ctags · строки 2679–2706

```
2681 Возвращает ( flags == rhs.flags ) && ( chroma_format_idc == rhs.chroma_format_idc ) && ( pic_width_in_luma_samples == rhs.pic_width_in_luma_samples ) && ( pic_height_in_luma_samples == rhs.pic_height_in_luma_samples ) && ( sps_video_parameter_set_id == rhs.sps_video_parameter_set_id ) && ( sps_max_sub_layers_minus1 == rhs.sps_max_sub_layers_minus1 ) && ( sps_seq_parameter_set_id == rhs.sps_seq_parameter_set_id ) && ( bit_depth_luma_minus8 == rhs.bit_depth_luma_minus8 ) && ( bit_depth_chroma_minus8 == rhs.bit_depth_chroma_minus8 ) && ( log2_max_pic_order_cnt_lsb_minus4 == rhs.log2_max_pic_order_cnt_lsb_minus4 ) && ( log2_min_luma_coding_block_size_minus3 == rhs.log2_min_luma_coding_block_size_minus3 ) && ( log2_diff_max_min_luma_coding_block_size == rhs.log2_diff_max_min_luma_coding_block_size ) && ( log2_min_luma_transform_block_size_minus2 == rhs.log2_min_luma_transform_block_size_minus2 ) && ( log2_diff_max_min_luma_transform_block_size == rhs.log2_diff_max_min_luma_transform_block_size ) && ( max_transform_hierarchy_depth_inter == rhs.max_transform_hierarchy_depth_inter ) && ( max_transform_hierarchy_depth_intra == rhs.max_transform_hierarchy_depth_intra ) && ( num_short_term_ref_pic_sets == rhs.num_short_term_ref_pic_sets ) && ( num_long_term_ref_pics_sps == rhs.num_long_term_ref_pics_sps ) && ( pcm_sample_bit_depth_luma_minus1 == rhs.pcm_sample_bit_depth_luma_minus1 ) && ( pcm_sample_bit_depth_chroma_minus1 == rhs.pcm_sample_bit_depth_chroma_minus1 ) && ( log2_min_pcm_luma_coding_block_size_minus3 == rhs.log2_min_pcm_luma_coding_block_size_minus3 ) && ( log2_diff_max_min_pcm_luma_coding_block_size == rhs.log2_diff_max_min_pcm_luma_coding_block_size ) && ( reserved1 == rhs.reserved1 ) && ( reserved2 == rhs.reserved2 ) && ( palette_max_size == rhs.palette_max_size ) && ( delta_palette_max_predictor_size == rhs.delta_palette_max_predictor_size ) && ( motion_vector_resolution_control_idc == rhs.motion_vector_resolution_control_idc ) && ( sps_num_palette_predictor_initializers_minus1 == rhs.sps_num_palette_predictor_initializers_minus1 ) && ( conf_win_left_offset == rhs.conf_win_left_offset ) && ( conf_win_right_offset == rhs.conf_win_right_offset ) && ( conf_win_top_offset == rhs.conf_win_top_offset ) && ( conf_win_bottom_offset == rhs.conf_win_bottom_offset ) && ( pProfileTierLevel == rhs.pProfileTierLevel ) && ( pDecPicBufMgr == rhs.pDecPicBufMgr ) && ( pScalingLists == rhs.pScalingLists ) && ( pShortTermRefPicSet == rhs.pShortTermRefPicSet ) && ( pLongTermRefPicsSps == rhs.pLongTermRefPicsSps ) && ( pSequenceParameterSetVui == rhs.pSequenceParameterSetVui ) && ( pPredictorPaletteEntries == rhs.pPredictorPaletteEntries )
```

<a id="sym-1981938"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2708 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265SequenceParameterSet::operator !=(H265SequenceParameterSet const & rhs) const
```

AST · строки 2708–2711

```
2710 Возвращает !operator==( rhs )
```

<a id="sym-1981939"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2760 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags const&() const
```

Границы Ctags · строки 2760–2763

```
2762 Возвращает *reinterpret_cast<const StdVideoH265PpsFlags *>( this )
```

<a id="sym-1981940"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2765 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags&()
```

Границы Ctags · строки 2765–2768

```
2767 Возвращает *reinterpret_cast<StdVideoH265PpsFlags *>( this )
```

<a id="sym-1981941"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2770 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags const*() const
```

Границы Ctags · строки 2770–2773

```
2772 Возвращает reinterpret_cast<const StdVideoH265PpsFlags *>( this )
```

<a id="sym-1981942"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2775 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator StdVideoH265PpsFlags*()
```

Границы Ctags · строки 2775–2778

```
2777 Возвращает reinterpret_cast<StdVideoH265PpsFlags *>( this )
```

<a id="sym-1981943"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2780 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator ==(H265PpsFlags const & rhs) const
```

Границы Ctags · строки 2780–2806

```
2782 Возвращает ( dependent_slice_segments_enabled_flag == rhs.dependent_slice_segments_enabled_flag ) && ( output_flag_present_flag == rhs.output_flag_present_flag ) && ( sign_data_hiding_enabled_flag == rhs.sign_data_hiding_enabled_flag ) && ( cabac_init_present_flag == rhs.cabac_init_present_flag ) && ( constrained_intra_pred_flag == rhs.constrained_intra_pred_flag ) && ( transform_skip_enabled_flag == rhs.transform_skip_enabled_flag ) && ( cu_qp_delta_enabled_flag == rhs.cu_qp_delta_enabled_flag ) && ( pps_slice_chroma_qp_offsets_present_flag == rhs.pps_slice_chroma_qp_offsets_present_flag ) && ( weighted_pred_flag == rhs.weighted_pred_flag ) && ( weighted_bipred_flag == rhs.weighted_bipred_flag ) && ( transquant_bypass_enabled_flag == rhs.transquant_bypass_enabled_flag ) && ( tiles_enabled_flag == rhs.tiles_enabled_flag ) && ( entropy_coding_sync_enabled_flag == rhs.entropy_coding_sync_enabled_flag ) && ( uniform_spacing_flag == rhs.uniform_spacing_flag ) && ( loop_filter_across_tiles_enabled_flag == rhs.loop_filter_across_tiles_enabled_flag ) && ( pps_loop_filter_across_slices_enabled_flag == rhs.pps_loop_filter_across_slices_enabled_flag ) && ( deblocking_filter_control_present_flag == rhs.deblocking_filter_control_present_flag ) && ( deblocking_filter_override_enabled_flag == rhs.deblocking_filter_override_enabled_flag ) && ( pps_deblocking_filter_disabled_flag == rhs.pps_deblocking_filter_disabled_flag ) && ( pps_scaling_list_data_present_flag == rhs.pps_scaling_list_data_present_flag ) && ( lists_modification_present_flag == rhs.lists_modification_present_flag ) && ( slice_segment_header_extension_present_flag == rhs.slice_segment_header_extension_present_flag ) && ( pps_extension_present_flag == rhs.pps_extension_present_flag ) && ( cross_component_prediction_enabled_flag == rhs.cross_component_prediction_enabled_flag ) && ( chroma_qp_offset_list_enabled_flag == rhs.chroma_qp_offset_list_enabled_flag ) && ( pps_curr_pic_ref_enabled_flag == rhs.pps_curr_pic_ref_enabled_flag ) && ( residual_adaptive_colour_transform_enabled_flag == rhs.residual_adaptive_colour_transform_enabled_flag ) && ( pps_slice_act_qp_offsets_present_flag == rhs.pps_slice_act_qp_offsets_present_flag ) && ( pps_palette_predictor_initializers_present_flag == rhs.pps_palette_predictor_initializers_present_flag ) && ( monochrome_palette_flag == rhs.monochrome_palette_flag ) && ( pps_range_extension_flag == rhs.pps_range_extension_flag )
```

<a id="sym-1981944"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2808 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PpsFlags::operator !=(H265PpsFlags const & rhs) const
```

AST · строки 2808–2811

```
2810 Возвращает !operator==( rhs )
```

<a id="sym-1981945"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2851 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet const&() const
```

Границы Ctags · строки 2851–2854

```
2853 Возвращает *reinterpret_cast<const StdVideoH265PictureParameterSet *>( this )
```

<a id="sym-1981946"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2856 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet&()
```

Границы Ctags · строки 2856–2859

```
2858 Возвращает *reinterpret_cast<StdVideoH265PictureParameterSet *>( this )
```

<a id="sym-1981947"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2861 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet const*() const
```

Границы Ctags · строки 2861–2864

```
2863 Возвращает reinterpret_cast<const StdVideoH265PictureParameterSet *>( this )
```

<a id="sym-1981948"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2866 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator StdVideoH265PictureParameterSet*()
```

Границы Ctags · строки 2866–2869

```
2868 Возвращает reinterpret_cast<StdVideoH265PictureParameterSet *>( this )
```

<a id="sym-1981949"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2871 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator ==(H265PictureParameterSet const & rhs) const
```

Границы Ctags · строки 2871–2893

```
2873 Возвращает ( flags == rhs.flags ) && ( pps_pic_parameter_set_id == rhs.pps_pic_parameter_set_id ) && ( pps_seq_parameter_set_id == rhs.pps_seq_parameter_set_id ) && ( sps_video_parameter_set_id == rhs.sps_video_parameter_set_id ) && ( num_extra_slice_header_bits == rhs.num_extra_slice_header_bits ) && ( num_ref_idx_l0_default_active_minus1 == rhs.num_ref_idx_l0_default_active_minus1 ) && ( num_ref_idx_l1_default_active_minus1 == rhs.num_ref_idx_l1_default_active_minus1 ) && ( init_qp_minus26 == rhs.init_qp_minus26 ) && ( diff_cu_qp_delta_depth == rhs.diff_cu_qp_delta_depth ) && ( pps_cb_qp_offset == rhs.pps_cb_qp_offset ) && ( pps_cr_qp_offset == rhs.pps_cr_qp_offset ) && ( pps_beta_offset_div2 == rhs.pps_beta_offset_div2 ) && ( pps_tc_offset_div2 == rhs.pps_tc_offset_div2 ) && ( log2_parallel_merge_level_minus2 == rhs.log2_parallel_merge_level_minus2 ) && ( log2_max_transform_skip_block_size_minus2 == rhs.log2_max_transform_skip_block_size_minus2 ) && ( diff_cu_chroma_qp_offset_depth == rhs.diff_cu_chroma_qp_offset_depth ) && ( chroma_qp_offset_list_len_minus1 == rhs.chroma_qp_offset_list_len_minus1 ) && ( cb_qp_offset_list == rhs.cb_qp_offset_list ) && ( cr_qp_offset_list == rhs.cr_qp_offset_list ) && ( log2_sao_offset_scale_luma == rhs.log2_sao_offset_scale_luma ) && ( log2_sao_offset_scale_chroma == rhs.log2_sao_offset_scale_chroma ) && ( pps_act_y_qp_offset_plus5 == rhs.pps_act_y_qp_offset_plus5 ) && ( pps_act_cb_qp_offset_plus5 == rhs.pps_act_cb_qp_offset_plus5 ) && ( pps_act_cr_qp_offset_plus3 == rhs.pps_act_cr_qp_offset_plus3 ) && ( pps_num_palette_predictor_initializers == rhs.pps_num_palette_predictor_initializers ) && ( luma_bit_depth_entry_minus8 == rhs.luma_bit_depth_entry_minus8 ) && ( chroma_bit_depth_entry_minus8 == rhs.chroma_bit_depth_entry_minus8 ) && ( num_tile_columns_minus1 == rhs.num_tile_columns_minus1 ) && ( num_tile_rows_minus1 == rhs.num_tile_rows_minus1 ) && ( reserved1 == rhs.reserved1 ) && ( reserved2 == rhs.reserved2 ) && ( column_width_minus1 == rhs.column_width_minus1 ) && ( row_height_minus1 == rhs.row_height_minus1 ) && ( reserved3 == rhs.reserved3 ) && ( pScalingLists == rhs.pScalingLists ) && ( pPredictorPaletteEntries == rhs.pPredictorPaletteEntries )
```

<a id="sym-1981950"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2895 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::H265PictureParameterSet::operator !=(H265PictureParameterSet const & rhs) const
```

AST · строки 2895–2898

```
2897 Возвращает !operator==( rhs )
```

<a id="sym-1981951"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2947 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags const&() const
```

Границы Ctags · строки 2947–2950

```
2949 Возвращает *reinterpret_cast<const StdVideoDecodeH265PictureInfoFlags *>( this )
```

<a id="sym-1981952"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2952 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags&()
```

Границы Ctags · строки 2952–2955

```
2954 Возвращает *reinterpret_cast<StdVideoDecodeH265PictureInfoFlags *>( this )
```

<a id="sym-1981953"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2957 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags const*() const
```

Границы Ctags · строки 2957–2960

```
2959 Возвращает reinterpret_cast<const StdVideoDecodeH265PictureInfoFlags *>( this )
```

<a id="sym-1981954"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2962 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator StdVideoDecodeH265PictureInfoFlags*()
```

Границы Ctags · строки 2962–2965

```
2964 Возвращает reinterpret_cast<StdVideoDecodeH265PictureInfoFlags *>( this )
```

<a id="sym-1981955"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2967 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator ==(DecodeH265PictureInfoFlags const & rhs) const
```

AST · строки 2967–2971

```
2969 Возвращает ( IrapPicFlag == rhs.IrapPicFlag ) && ( IdrPicFlag == rhs.IdrPicFlag ) && ( IsReference == rhs.IsReference ) && ( short_term_ref_pic_set_sps_flag == rhs.short_term_ref_pic_set_sps_flag )
```

<a id="sym-1981956"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2973 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfoFlags::operator !=(DecodeH265PictureInfoFlags const & rhs) const
```

AST · строки 2973–2976

```
2975 Возвращает !operator==( rhs )
```

<a id="sym-1981957"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2989 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo const&() const
```

Границы Ctags · строки 2989–2992

```
2991 Возвращает *reinterpret_cast<const StdVideoDecodeH265PictureInfo *>( this )
```

<a id="sym-1981958"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2994 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo&()
```

Границы Ctags · строки 2994–2997

```
2996 Возвращает *reinterpret_cast<StdVideoDecodeH265PictureInfo *>( this )
```

<a id="sym-1981959"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 2999 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo const*() const
```

Границы Ctags · строки 2999–3002

```
3001 Возвращает reinterpret_cast<const StdVideoDecodeH265PictureInfo *>( this )
```

<a id="sym-1981960"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3004 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator StdVideoDecodeH265PictureInfo*()
```

Границы Ctags · строки 3004–3007

```
3006 Возвращает reinterpret_cast<StdVideoDecodeH265PictureInfo *>( this )
```

<a id="sym-1981961"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3009 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator ==(DecodeH265PictureInfo const & rhs) const
```

AST · строки 3009–3017

```
3011 Возвращает ( flags == rhs.flags ) && ( sps_video_parameter_set_id == rhs.sps_video_parameter_set_id ) && ( pps_seq_parameter_set_id == rhs.pps_seq_parameter_set_id ) && ( pps_pic_parameter_set_id == rhs.pps_pic_parameter_set_id ) && ( NumDeltaPocsOfRefRpsIdx == rhs.NumDeltaPocsOfRefRpsIdx ) && ( PicOrderCntVal == rhs.PicOrderCntVal ) && ( NumBitsForSTRefPicSetInSlice == rhs.NumBitsForSTRefPicSetInSlice ) && ( reserved == rhs.reserved ) && ( RefPicSetStCurrBefore == rhs.RefPicSetStCurrBefore ) && ( RefPicSetStCurrAfter == rhs.RefPicSetStCurrAfter ) && ( RefPicSetLtCurr == rhs.RefPicSetLtCurr )
```

<a id="sym-1981962"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3019 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265PictureInfo::operator !=(DecodeH265PictureInfo const & rhs) const
```

AST · строки 3019–3022

```
3021 Возвращает !operator==( rhs )
```

<a id="sym-1981963"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3042 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags const&() const
```

Границы Ctags · строки 3042–3045

```
3044 Возвращает *reinterpret_cast<const StdVideoDecodeH265ReferenceInfoFlags *>( this )
```

<a id="sym-1981964"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3047 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags&()
```

Границы Ctags · строки 3047–3050

```
3049 Возвращает *reinterpret_cast<StdVideoDecodeH265ReferenceInfoFlags *>( this )
```

<a id="sym-1981965"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3052 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags const*() const
```

Границы Ctags · строки 3052–3055

```
3054 Возвращает reinterpret_cast<const StdVideoDecodeH265ReferenceInfoFlags *>( this )
```

<a id="sym-1981966"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3057 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator StdVideoDecodeH265ReferenceInfoFlags*()
```

Границы Ctags · строки 3057–3060

```
3059 Возвращает reinterpret_cast<StdVideoDecodeH265ReferenceInfoFlags *>( this )
```

<a id="sym-1981967"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3062 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator ==(DecodeH265ReferenceInfoFlags const & rhs) const
```

AST · строки 3062–3065

```
3064 Возвращает ( used_for_long_term_reference == rhs.used_for_long_term_reference ) && ( unused_for_reference == rhs.unused_for_reference )
```

<a id="sym-1981968"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3067 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfoFlags::operator !=(DecodeH265ReferenceInfoFlags const & rhs) const
```

AST · строки 3067–3070

```
3069 Возвращает !operator==( rhs )
```

<a id="sym-1981969"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3081 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo const&() const
```

Границы Ctags · строки 3081–3084

```
3083 Возвращает *reinterpret_cast<const StdVideoDecodeH265ReferenceInfo *>( this )
```

<a id="sym-1981970"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3086 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo&()
```

Границы Ctags · строки 3086–3089

```
3088 Возвращает *reinterpret_cast<StdVideoDecodeH265ReferenceInfo *>( this )
```

<a id="sym-1981971"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3091 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo const*() const
```

Границы Ctags · строки 3091–3094

```
3093 Возвращает reinterpret_cast<const StdVideoDecodeH265ReferenceInfo *>( this )
```

<a id="sym-1981972"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3096 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator StdVideoDecodeH265ReferenceInfo*()
```

Границы Ctags · строки 3096–3099

```
3098 Возвращает reinterpret_cast<StdVideoDecodeH265ReferenceInfo *>( this )
```

<a id="sym-1981973"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3101 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator ==(DecodeH265ReferenceInfo const & rhs) const
```

AST · строки 3101–3104

```
3103 Возвращает ( flags == rhs.flags ) && ( PicOrderCntVal == rhs.PicOrderCntVal )
```

<a id="sym-1981974"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3106 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::DecodeH265ReferenceInfo::operator !=(DecodeH265ReferenceInfo const & rhs) const
```

AST · строки 3106–3109

```
3108 Возвращает !operator==( rhs )
```

<a id="sym-1981975"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3124 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags const&() const
```

Границы Ctags · строки 3124–3127

```
3126 Возвращает *reinterpret_cast<const StdVideoEncodeH265WeightTableFlags *>( this )
```

<a id="sym-1981976"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3129 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags&()
```

Границы Ctags · строки 3129–3132

```
3131 Возвращает *reinterpret_cast<StdVideoEncodeH265WeightTableFlags *>( this )
```

<a id="sym-1981977"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3134 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags const*() const
```

Границы Ctags · строки 3134–3137

```
3136 Возвращает reinterpret_cast<const StdVideoEncodeH265WeightTableFlags *>( this )
```

<a id="sym-1981978"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3139 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator StdVideoEncodeH265WeightTableFlags*()
```

Границы Ctags · строки 3139–3142

```
3141 Возвращает reinterpret_cast<StdVideoEncodeH265WeightTableFlags *>( this )
```

<a id="sym-1981979"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3144 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator ==(EncodeH265WeightTableFlags const & rhs) const
```

AST · строки 3144–3148

```
3146 Возвращает ( luma_weight_l0_flag == rhs.luma_weight_l0_flag ) && ( chroma_weight_l0_flag == rhs.chroma_weight_l0_flag ) && ( luma_weight_l1_flag == rhs.luma_weight_l1_flag ) && ( chroma_weight_l1_flag == rhs.chroma_weight_l1_flag )
```

<a id="sym-1981980"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3150 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTableFlags::operator !=(EncodeH265WeightTableFlags const & rhs) const
```

AST · строки 3150–3153

```
3152 Возвращает !operator==( rhs )
```

<a id="sym-1981981"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3166 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable const&() const
```

Границы Ctags · строки 3166–3169

```
3168 Возвращает *reinterpret_cast<const StdVideoEncodeH265WeightTable *>( this )
```

<a id="sym-1981982"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3171 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable&()
```

Границы Ctags · строки 3171–3174

```
3173 Возвращает *reinterpret_cast<StdVideoEncodeH265WeightTable *>( this )
```

<a id="sym-1981983"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3176 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable const*() const
```

Границы Ctags · строки 3176–3179

```
3178 Возвращает reinterpret_cast<const StdVideoEncodeH265WeightTable *>( this )
```

<a id="sym-1981984"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3181 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator StdVideoEncodeH265WeightTable*()
```

Границы Ctags · строки 3181–3184

```
3183 Возвращает reinterpret_cast<StdVideoEncodeH265WeightTable *>( this )
```

<a id="sym-1981985"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3186 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator ==(EncodeH265WeightTable const & rhs) const
```

AST · строки 3186–3194

```
3188 Возвращает ( flags == rhs.flags ) && ( luma_log2_weight_denom == rhs.luma_log2_weight_denom ) && ( delta_chroma_log2_weight_denom == rhs.delta_chroma_log2_weight_denom ) && ( delta_luma_weight_l0 == rhs.delta_luma_weight_l0 ) && ( luma_offset_l0 == rhs.luma_offset_l0 ) && ( delta_chroma_weight_l0 == rhs.delta_chroma_weight_l0 ) && ( delta_chroma_offset_l0 == rhs.delta_chroma_offset_l0 ) && ( delta_luma_weight_l1 == rhs.delta_luma_weight_l1 ) && ( luma_offset_l1 == rhs.luma_offset_l1 ) && ( delta_chroma_weight_l1 == rhs.delta_chroma_weight_l1 ) && ( delta_chroma_offset_l1 == rhs.delta_chroma_offset_l1 )
```

<a id="sym-1981986"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3196 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265WeightTable::operator !=(EncodeH265WeightTable const & rhs) const
```

AST · строки 3196–3199

```
3198 Возвращает !operator==( rhs )
```

<a id="sym-1981987"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3219 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags const&() const
```

Границы Ctags · строки 3219–3222

```
3221 Возвращает *reinterpret_cast<const StdVideoEncodeH265SliceSegmentHeaderFlags *>( this )
```

<a id="sym-1981988"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3224 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags&()
```

Границы Ctags · строки 3224–3227

```
3226 Возвращает *reinterpret_cast<StdVideoEncodeH265SliceSegmentHeaderFlags *>( this )
```

<a id="sym-1981989"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3229 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags const*() const
```

Границы Ctags · строки 3229–3232

```
3231 Возвращает reinterpret_cast<const StdVideoEncodeH265SliceSegmentHeaderFlags *>( this )
```

<a id="sym-1981990"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3234 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator StdVideoEncodeH265SliceSegmentHeaderFlags*()
```

Границы Ctags · строки 3234–3237

```
3236 Возвращает reinterpret_cast<StdVideoEncodeH265SliceSegmentHeaderFlags *>( this )
```

<a id="sym-1981991"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3239 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator ==(EncodeH265SliceSegmentHeaderFlags const & rhs) const
```

AST · строки 3239–3250

```
3241 Возвращает ( first_slice_segment_in_pic_flag == rhs.first_slice_segment_in_pic_flag ) && ( dependent_slice_segment_flag == rhs.dependent_slice_segment_flag ) && ( slice_sao_luma_flag == rhs.slice_sao_luma_flag ) && ( slice_sao_chroma_flag == rhs.slice_sao_chroma_flag ) && ( num_ref_idx_active_override_flag == rhs.num_ref_idx_active_override_flag ) && ( mvd_l1_zero_flag == rhs.mvd_l1_zero_flag ) && ( cabac_init_flag == rhs.cabac_init_flag ) && ( cu_chroma_qp_offset_enabled_flag == rhs.cu_chroma_qp_offset_enabled_flag ) && ( deblocking_filter_override_flag == rhs.deblocking_filter_override_flag ) && ( slice_deblocking_filter_disabled_flag == rhs.slice_deblocking_filter_disabled_flag ) && ( collocated_from_l0_flag == rhs.collocated_from_l0_flag ) && ( slice_loop_filter_across_slices_enabled_flag == rhs.slice_loop_filter_across_slices_enabled_flag ) && ( reserved == rhs.reserved )
```

<a id="sym-1981992"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3252 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeaderFlags::operator !=(EncodeH265SliceSegmentHeaderFlags const & rhs) const
```

AST · строки 3252–3255

```
3254 Возвращает !operator==( rhs )
```

<a id="sym-1981993"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3277 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader const&() const
```

Границы Ctags · строки 3277–3280

```
3279 Возвращает *reinterpret_cast<const StdVideoEncodeH265SliceSegmentHeader *>( this )
```

<a id="sym-1981994"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3282 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader&()
```

Границы Ctags · строки 3282–3285

```
3284 Возвращает *reinterpret_cast<StdVideoEncodeH265SliceSegmentHeader *>( this )
```

<a id="sym-1981995"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3287 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader const*() const
```

Границы Ctags · строки 3287–3290

```
3289 Возвращает reinterpret_cast<const StdVideoEncodeH265SliceSegmentHeader *>( this )
```

<a id="sym-1981996"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3292 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator StdVideoEncodeH265SliceSegmentHeader*()
```

Границы Ctags · строки 3292–3295

```
3294 Возвращает reinterpret_cast<StdVideoEncodeH265SliceSegmentHeader *>( this )
```

<a id="sym-1981997"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3297 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator ==(EncodeH265SliceSegmentHeader const & rhs) const
```

AST · строки 3297–3306

```
3299 Возвращает ( flags == rhs.flags ) && ( slice_type == rhs.slice_type ) && ( slice_segment_address == rhs.slice_segment_address ) && ( collocated_ref_idx == rhs.collocated_ref_idx ) && ( MaxNumMergeCand == rhs.MaxNumMergeCand ) && ( slice_cb_qp_offset == rhs.slice_cb_qp_offset ) && ( slice_cr_qp_offset == rhs.slice_cr_qp_offset ) && ( slice_beta_offset_div2 == rhs.slice_beta_offset_div2 ) && ( slice_tc_offset_div2 == rhs.slice_tc_offset_div2 ) && ( slice_act_y_qp_offset == rhs.slice_act_y_qp_offset ) && ( slice_act_cb_qp_offset == rhs.slice_act_cb_qp_offset ) && ( slice_act_cr_qp_offset == rhs.slice_act_cr_qp_offset ) && ( slice_qp_delta == rhs.slice_qp_delta ) && ( reserved1 == rhs.reserved1 ) && ( pWeightTable == rhs.pWeightTable )
```

<a id="sym-1981998"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3308 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265SliceSegmentHeader::operator !=(EncodeH265SliceSegmentHeader const & rhs) const
```

AST · строки 3308–3311

```
3310 Возвращает !operator==( rhs )
```

<a id="sym-1981999"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265ReferenceListsInfoFlags::operator StdVideoEncodeH265ReferenceListsInfoFlags const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3335 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265ReferenceListsInfoFlags::operator StdVideoEncodeH265ReferenceListsInfoFlags const&() const
```

Границы Ctags · строки 3335–3338

```
3337 Возвращает *reinterpret_cast<const StdVideoEncodeH265ReferenceListsInfoFlags *>( this )
```

<a id="sym-1982000"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265ReferenceListsInfoFlags::operator StdVideoEncodeH265ReferenceListsInfoFlags&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_video.hpp, строка 3340 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_VIDEO_NAMESPACE::EncodeH265ReferenceListsInfoFlags::operator StdVideoEncodeH265ReferenceListsInfoFlags&()
```

Границы Ctags · строки 3340–3343

```
3342 Возвращает *reinterpret_cast<StdVideoEncodeH265ReferenceListsInfoFlags *>( this )
```

