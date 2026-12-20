# Записи 1965001–1966000

[По модулям](README.md) · [Предыдущий том](symbols-1965.md) · [Следующий том](symbols-1967.md)

<a id="sym-1965001"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::setIoSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78729 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalIOSurfaceInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::setIoSurface(IOSurfaceRef ioSurface_)
```

Границы Ctags · строки 78729–78733

```
78731 Записывает в ioSurface значение ioSurface_
78732 Возвращает *this
```

<a id="sym-1965002"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::setIoSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78735 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalIOSurfaceInfoEXT && VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::setIoSurface(IOSurfaceRef ioSurface_)
```

Границы Ctags · строки 78735–78739

```
78737 Записывает в ioSurface значение ioSurface_
78738 Возвращает std::move( *this )
```

<a id="sym-1965003"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78742 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT const&() const
```

Границы Ctags · строки 78742–78745

```
78744 Возвращает *reinterpret_cast<const VkImportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1965004"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78747 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT&()
```

Границы Ctags · строки 78747–78750

```
78749 Возвращает *reinterpret_cast<VkImportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1965005"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78752 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT const*() const
```

Границы Ctags · строки 78752–78755

```
78754 Возвращает reinterpret_cast<const VkImportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1965006"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78757 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator VkImportMetalIOSurfaceInfoEXT*()
```

Границы Ctags · строки 78757–78760

```
78759 Возвращает reinterpret_cast<VkImportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1965007"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78763 · function

```
std::tuple<StructureType const &,const void * const &,IOSurfaceRef const &> VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, ioSurface . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78763–78766

```
78765 Возвращает std::tie( sType, pNext, ioSurface )
```

<a id="sym-1965008"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78770 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator <=>(ImportMetalIOSurfaceInfoEXT const &) const
```

Явное объявление · строки 78770–78770

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965009"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78772 · function

```
bool VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator ==(ImportMetalIOSurfaceInfoEXT const & rhs) const
```

AST · строки 78772–78779

```
78774 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
78775   Возвращает this->reflect() == rhs.reflect()
78776   Ветка препроцессора — # else
78777     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ioSurface == rhs.ioSurface )
```

<a id="sym-1965010"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78781 · function

```
bool VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT::operator !=(ImportMetalIOSurfaceInfoEXT const & rhs) const
```

AST · строки 78781–78784

```
78783 Возвращает !operator==( rhs )
```

<a id="sym-1965011"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::ImportMetalSharedEventInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78819 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::ImportMetalSharedEventInfoEXT(MTLSharedEvent_id mtlSharedEvent_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 78819–78823

```
78822 Пустое тело функции.
```

<a id="sym-1965012"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::ImportMetalSharedEventInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78825 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::ImportMetalSharedEventInfoEXT(ImportMetalSharedEventInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965013"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::ImportMetalSharedEventInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78827 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::ImportMetalSharedEventInfoEXT(VkImportMetalSharedEventInfoEXT const & rhs)
```

AST · строки 78827–78830

```
78828 Инициализирует — : ImportMetalSharedEventInfoEXT( *reinterpret_cast<ImportMetalSharedEventInfoEXT const *>( &rhs ) )
78829 Пустое тело функции.
```

<a id="sym-1965014"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78832 · prototype

```
ImportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator =(ImportMetalSharedEventInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965015"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78835 · function

```
ImportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator =(VkImportMetalSharedEventInfoEXT const & rhs)
```

Границы Ctags · строки 78835–78839

```
78837 Записывает в *this значение *reinterpret_cast<ImportMetalSharedEventInfoEXT const *>( &rhs )
78838 Возвращает *this
```

<a id="sym-1965016"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78842 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 78842–78846

```
78844 Записывает в pNext значение pNext_
78845 Возвращает *this
```

<a id="sym-1965017"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78848 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalSharedEventInfoEXT && VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 78848–78852

```
78850 Записывает в pNext значение pNext_
78851 Возвращает std::move( *this )
```

<a id="sym-1965018"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setMtlSharedEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78854 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setMtlSharedEvent(MTLSharedEvent_id mtlSharedEvent_)
```

Границы Ctags · строки 78854–78858

```
78856 Записывает в mtlSharedEvent значение mtlSharedEvent_
78857 Возвращает *this
```

<a id="sym-1965019"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setMtlSharedEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78860 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalSharedEventInfoEXT && VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::setMtlSharedEvent(MTLSharedEvent_id mtlSharedEvent_)
```

Границы Ctags · строки 78860–78864

```
78862 Записывает в mtlSharedEvent значение mtlSharedEvent_
78863 Возвращает std::move( *this )
```

<a id="sym-1965020"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78867 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT const&() const
```

Границы Ctags · строки 78867–78870

```
78869 Возвращает *reinterpret_cast<const VkImportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1965021"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78872 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT&()
```

Границы Ctags · строки 78872–78875

```
78874 Возвращает *reinterpret_cast<VkImportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1965022"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78877 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT const*() const
```

Границы Ctags · строки 78877–78880

```
78879 Возвращает reinterpret_cast<const VkImportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1965023"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78882 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator VkImportMetalSharedEventInfoEXT*()
```

Границы Ctags · строки 78882–78885

```
78884 Возвращает reinterpret_cast<VkImportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1965024"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78888 · function

```
std::tuple<StructureType const &,const void * const &,MTLSharedEvent_id const &> VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, mtlSharedEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78888–78891

```
78890 Возвращает std::tie( sType, pNext, mtlSharedEvent )
```

<a id="sym-1965025"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78895 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator <=>(ImportMetalSharedEventInfoEXT const &) const
```

Явное объявление · строки 78895–78895

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965026"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78897 · function

```
bool VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator ==(ImportMetalSharedEventInfoEXT const & rhs) const
```

AST · строки 78897–78904

```
78899 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
78900   Возвращает this->reflect() == rhs.reflect()
78901   Ветка препроцессора — # else
78902     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( mtlSharedEvent == rhs.mtlSharedEvent )
```

<a id="sym-1965027"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78906 · function

```
bool VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT::operator !=(ImportMetalSharedEventInfoEXT const & rhs) const
```

AST · строки 78906–78909

```
78908 Возвращает !operator==( rhs )
```

<a id="sym-1965028"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::ImportMetalTextureInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78943 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::ImportMetalTextureInfoEXT(ImageAspectFlagBits plane_=ImageAspectFlagBits::eColor,MTLTexture_id mtlTexture_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 78943–78950

```
78949 Пустое тело функции.
```

<a id="sym-1965029"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::ImportMetalTextureInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78952 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::ImportMetalTextureInfoEXT(ImportMetalTextureInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965030"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::ImportMetalTextureInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78954 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::ImportMetalTextureInfoEXT(VkImportMetalTextureInfoEXT const & rhs)
```

AST · строки 78954–78957

```
78955 Инициализирует — : ImportMetalTextureInfoEXT( *reinterpret_cast<ImportMetalTextureInfoEXT const *>( &rhs ) )
78956 Пустое тело функции.
```

<a id="sym-1965031"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78959 · prototype

```
ImportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator =(ImportMetalTextureInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965032"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78962 · function

```
ImportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator =(VkImportMetalTextureInfoEXT const & rhs)
```

Границы Ctags · строки 78962–78966

```
78964 Записывает в *this значение *reinterpret_cast<ImportMetalTextureInfoEXT const *>( &rhs )
78965 Возвращает *this
```

<a id="sym-1965033"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78969 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 78969–78973

```
78971 Записывает в pNext значение pNext_
78972 Возвращает *this
```

<a id="sym-1965034"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78975 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 78975–78979

```
78977 Записывает в pNext значение pNext_
78978 Возвращает std::move( *this )
```

<a id="sym-1965035"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPlane

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78981 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPlane(ImageAspectFlagBits plane_)
```

Границы Ctags · строки 78981–78985

```
78983 Записывает в plane значение plane_
78984 Возвращает *this
```

<a id="sym-1965036"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPlane

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78987 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setPlane(ImageAspectFlagBits plane_)
```

Границы Ctags · строки 78987–78991

```
78989 Записывает в plane значение plane_
78990 Возвращает std::move( *this )
```

<a id="sym-1965037"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setMtlTexture

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78993 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setMtlTexture(MTLTexture_id mtlTexture_)
```

Границы Ctags · строки 78993–78997

```
78995 Записывает в mtlTexture значение mtlTexture_
78996 Возвращает *this
```

<a id="sym-1965038"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setMtlTexture

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 78999 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::setMtlTexture(MTLTexture_id mtlTexture_)
```

Границы Ctags · строки 78999–79003

```
79001 Записывает в mtlTexture значение mtlTexture_
79002 Возвращает std::move( *this )
```

<a id="sym-1965039"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79006 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT const&() const
```

Границы Ctags · строки 79006–79009

```
79008 Возвращает *reinterpret_cast<const VkImportMetalTextureInfoEXT *>( this )
```

<a id="sym-1965040"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79011 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT&()
```

Границы Ctags · строки 79011–79014

```
79013 Возвращает *reinterpret_cast<VkImportMetalTextureInfoEXT *>( this )
```

<a id="sym-1965041"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79016 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT const*() const
```

Границы Ctags · строки 79016–79019

```
79018 Возвращает reinterpret_cast<const VkImportMetalTextureInfoEXT *>( this )
```

<a id="sym-1965042"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79021 · function

```
VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator VkImportMetalTextureInfoEXT*()
```

Границы Ctags · строки 79021–79024

```
79023 Возвращает reinterpret_cast<VkImportMetalTextureInfoEXT *>( this )
```

<a id="sym-1965043"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79027 · function

```
std::tuple<StructureType const &,const void * const &,ImageAspectFlagBits const &,MTLTexture_id const &> VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, plane, mtlTexture . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79027–79030

```
79029 Возвращает std::tie( sType, pNext, plane, mtlTexture )
```

<a id="sym-1965044"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79034 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator <=>(ImportMetalTextureInfoEXT const &) const
```

Явное объявление · строки 79034–79034

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965045"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79036 · function

```
bool VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator ==(ImportMetalTextureInfoEXT const & rhs) const
```

AST · строки 79036–79043

```
79038 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
79039   Возвращает this->reflect() == rhs.reflect()
79040   Ветка препроцессора — # else
79041     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( plane == rhs.plane ) && ( mtlTexture == rhs.mtlTexture )
```

<a id="sym-1965046"></a>

## VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79045 · function

```
bool VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT::operator !=(ImportMetalTextureInfoEXT const & rhs) const
```

AST · строки 79045–79048

```
79047 Возвращает !operator==( rhs )
```

<a id="sym-1965047"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::ImportNativeBufferInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79083 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::ImportNativeBufferInfoOHOS(struct OH_NativeBuffer * buffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 79083–79087

```
79086 Пустое тело функции.
```

<a id="sym-1965048"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::ImportNativeBufferInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79089 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::ImportNativeBufferInfoOHOS(ImportNativeBufferInfoOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965049"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::ImportNativeBufferInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79091 · function

```
VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::ImportNativeBufferInfoOHOS(VkImportNativeBufferInfoOHOS const & rhs)
```

AST · строки 79091–79094

```
79092 Инициализирует — : ImportNativeBufferInfoOHOS( *reinterpret_cast<ImportNativeBufferInfoOHOS const *>( &rhs ) )
79093 Пустое тело функции.
```

<a id="sym-1965050"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79096 · prototype

```
ImportNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator =(ImportNativeBufferInfoOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965051"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79099 · function

```
ImportNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator =(VkImportNativeBufferInfoOHOS const & rhs)
```

Границы Ctags · строки 79099–79103

```
79101 Записывает в *this значение *reinterpret_cast<ImportNativeBufferInfoOHOS const *>( &rhs )
79102 Возвращает *this
```

<a id="sym-1965052"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79106 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setPNext(const void * pNext_)
```

Границы Ctags · строки 79106–79110

```
79108 Записывает в pNext значение pNext_
79109 Возвращает *this
```

<a id="sym-1965053"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79112 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportNativeBufferInfoOHOS && VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setPNext(const void * pNext_)
```

Границы Ctags · строки 79112–79116

```
79114 Записывает в pNext значение pNext_
79115 Возвращает std::move( *this )
```

<a id="sym-1965054"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79118 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setBuffer(struct OH_NativeBuffer * buffer_)
```

Границы Ctags · строки 79118–79122

```
79120 Записывает в buffer значение buffer_
79121 Возвращает *this
```

<a id="sym-1965055"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79124 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportNativeBufferInfoOHOS && VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::setBuffer(struct OH_NativeBuffer * buffer_)
```

Границы Ctags · строки 79124–79128

```
79126 Записывает в buffer значение buffer_
79127 Возвращает std::move( *this )
```

<a id="sym-1965056"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79131 · function

```
VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS const&() const
```

Границы Ctags · строки 79131–79134

```
79133 Возвращает *reinterpret_cast<const VkImportNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965057"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79136 · function

```
VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS&()
```

Границы Ctags · строки 79136–79139

```
79138 Возвращает *reinterpret_cast<VkImportNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965058"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79141 · function

```
VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS const*() const
```

Границы Ctags · строки 79141–79144

```
79143 Возвращает reinterpret_cast<const VkImportNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965059"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79146 · function

```
VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator VkImportNativeBufferInfoOHOS*()
```

Границы Ctags · строки 79146–79149

```
79148 Возвращает reinterpret_cast<VkImportNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965060"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79152 · function

```
std::tuple<StructureType const &,const void * const &,struct OH_NativeBuffer * const &> VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79152–79155

```
79154 Возвращает std::tie( sType, pNext, buffer )
```

<a id="sym-1965061"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79159 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator <=>(ImportNativeBufferInfoOHOS const &) const
```

Явное объявление · строки 79159–79159

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965062"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79161 · function

```
bool VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator ==(ImportNativeBufferInfoOHOS const & rhs) const
```

AST · строки 79161–79168

```
79163 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
79164   Возвращает this->reflect() == rhs.reflect()
79165   Ветка препроцессора — # else
79166     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( buffer == rhs.buffer )
```

<a id="sym-1965063"></a>

## VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79170 · function

```
bool VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS::operator !=(ImportNativeBufferInfoOHOS const & rhs) const
```

AST · строки 79170–79173

```
79172 Возвращает !operator==( rhs )
```

<a id="sym-1965064"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::ImportScreenBufferInfoQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79207 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::ImportScreenBufferInfoQNX(struct _screen_buffer * buffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 79207–79211

```
79210 Пустое тело функции.
```

<a id="sym-1965065"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::ImportScreenBufferInfoQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79213 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::ImportScreenBufferInfoQNX(ImportScreenBufferInfoQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965066"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::ImportScreenBufferInfoQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79215 · function

```
VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::ImportScreenBufferInfoQNX(VkImportScreenBufferInfoQNX const & rhs)
```

AST · строки 79215–79218

```
79216 Инициализирует — : ImportScreenBufferInfoQNX( *reinterpret_cast<ImportScreenBufferInfoQNX const *>( &rhs ) )
79217 Пустое тело функции.
```

<a id="sym-1965067"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79220 · prototype

```
ImportScreenBufferInfoQNX & VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator =(ImportScreenBufferInfoQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965068"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79223 · function

```
ImportScreenBufferInfoQNX & VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator =(VkImportScreenBufferInfoQNX const & rhs)
```

Границы Ctags · строки 79223–79227

```
79225 Записывает в *this значение *reinterpret_cast<ImportScreenBufferInfoQNX const *>( &rhs )
79226 Возвращает *this
```

<a id="sym-1965069"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79230 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportScreenBufferInfoQNX & VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setPNext(const void * pNext_)
```

Границы Ctags · строки 79230–79234

```
79232 Записывает в pNext значение pNext_
79233 Возвращает *this
```

<a id="sym-1965070"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79236 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportScreenBufferInfoQNX && VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setPNext(const void * pNext_)
```

Границы Ctags · строки 79236–79240

```
79238 Записывает в pNext значение pNext_
79239 Возвращает std::move( *this )
```

<a id="sym-1965071"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79242 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportScreenBufferInfoQNX & VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setBuffer(struct _screen_buffer * buffer_)
```

Границы Ctags · строки 79242–79246

```
79244 Записывает в buffer значение buffer_
79245 Возвращает *this
```

<a id="sym-1965072"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79248 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportScreenBufferInfoQNX && VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::setBuffer(struct _screen_buffer * buffer_)
```

Границы Ctags · строки 79248–79252

```
79250 Записывает в buffer значение buffer_
79251 Возвращает std::move( *this )
```

<a id="sym-1965073"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79255 · function

```
VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX const&() const
```

Границы Ctags · строки 79255–79258

```
79257 Возвращает *reinterpret_cast<const VkImportScreenBufferInfoQNX *>( this )
```

<a id="sym-1965074"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79260 · function

```
VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX&()
```

Границы Ctags · строки 79260–79263

```
79262 Возвращает *reinterpret_cast<VkImportScreenBufferInfoQNX *>( this )
```

<a id="sym-1965075"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79265 · function

```
VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX const*() const
```

Границы Ctags · строки 79265–79268

```
79267 Возвращает reinterpret_cast<const VkImportScreenBufferInfoQNX *>( this )
```

<a id="sym-1965076"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79270 · function

```
VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator VkImportScreenBufferInfoQNX*()
```

Границы Ctags · строки 79270–79273

```
79272 Возвращает reinterpret_cast<VkImportScreenBufferInfoQNX *>( this )
```

<a id="sym-1965077"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79276 · function

```
std::tuple<StructureType const &,const void * const &,struct _screen_buffer * const &> VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79276–79279

```
79278 Возвращает std::tie( sType, pNext, buffer )
```

<a id="sym-1965078"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79283 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator <=>(ImportScreenBufferInfoQNX const &) const
```

Явное объявление · строки 79283–79283

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965079"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79285 · function

```
bool VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator ==(ImportScreenBufferInfoQNX const & rhs) const
```

AST · строки 79285–79292

```
79287 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
79288   Возвращает this->reflect() == rhs.reflect()
79289   Ветка препроцессора — # else
79290     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( buffer == rhs.buffer )
```

<a id="sym-1965080"></a>

## VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79294 · function

```
bool VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX::operator !=(ImportScreenBufferInfoQNX const & rhs) const
```

AST · строки 79294–79297

```
79296 Возвращает !operator==( rhs )
```

<a id="sym-1965081"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::ImportSemaphoreFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79330 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::ImportSemaphoreFdInfoKHR(Semaphore semaphore_={},SemaphoreImportFlags flags_={},ExternalSemaphoreHandleTypeFlagBits handleType_=ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd,int fd_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 79330–79341

```
79340 Пустое тело функции.
```

<a id="sym-1965082"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::ImportSemaphoreFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79343 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::ImportSemaphoreFdInfoKHR(ImportSemaphoreFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965083"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::ImportSemaphoreFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79345 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::ImportSemaphoreFdInfoKHR(VkImportSemaphoreFdInfoKHR const & rhs)
```

AST · строки 79345–79348

```
79346 Инициализирует — : ImportSemaphoreFdInfoKHR( *reinterpret_cast<ImportSemaphoreFdInfoKHR const *>( &rhs ) )
79347 Пустое тело функции.
```

<a id="sym-1965084"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79350 · prototype

```
ImportSemaphoreFdInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator =(ImportSemaphoreFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965085"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79353 · function

```
ImportSemaphoreFdInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator =(VkImportSemaphoreFdInfoKHR const & rhs)
```

Границы Ctags · строки 79353–79357

```
79355 Записывает в *this значение *reinterpret_cast<ImportSemaphoreFdInfoKHR const *>( &rhs )
79356 Возвращает *this
```

<a id="sym-1965086"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79360 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 79360–79364

```
79362 Записывает в pNext значение pNext_
79363 Возвращает *this
```

<a id="sym-1965087"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79366 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 79366–79370

```
79368 Записывает в pNext значение pNext_
79369 Возвращает std::move( *this )
```

<a id="sym-1965088"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79372 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 79372–79376

```
79374 Записывает в semaphore значение semaphore_
79375 Возвращает *this
```

<a id="sym-1965089"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79378 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 79378–79382

```
79380 Записывает в semaphore значение semaphore_
79381 Возвращает std::move( *this )
```

<a id="sym-1965090"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79384 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFlags(SemaphoreImportFlags flags_)
```

Границы Ctags · строки 79384–79388

```
79386 Записывает в flags значение flags_
79387 Возвращает *this
```

<a id="sym-1965091"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79390 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFlags(SemaphoreImportFlags flags_)
```

Границы Ctags · строки 79390–79394

```
79392 Записывает в flags значение flags_
79393 Возвращает std::move( *this )
```

<a id="sym-1965092"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79396 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 79396–79400

```
79398 Записывает в handleType значение handleType_
79399 Возвращает *this
```

<a id="sym-1965093"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79402 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 79402–79406

```
79404 Записывает в handleType значение handleType_
79405 Возвращает std::move( *this )
```

<a id="sym-1965094"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFd

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79408 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFd(int fd_)
```

Границы Ctags · строки 79408–79412

```
79410 Записывает в fd значение fd_
79411 Возвращает *this
```

<a id="sym-1965095"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFd

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79414 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreFdInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::setFd(int fd_)
```

Границы Ctags · строки 79414–79418

```
79416 Записывает в fd значение fd_
79417 Возвращает std::move( *this )
```

<a id="sym-1965096"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79421 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR const&() const
```

Границы Ctags · строки 79421–79424

```
79423 Возвращает *reinterpret_cast<const VkImportSemaphoreFdInfoKHR *>( this )
```

<a id="sym-1965097"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79426 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR&()
```

Границы Ctags · строки 79426–79429

```
79428 Возвращает *reinterpret_cast<VkImportSemaphoreFdInfoKHR *>( this )
```

<a id="sym-1965098"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79431 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR const*() const
```

Границы Ctags · строки 79431–79434

```
79433 Возвращает reinterpret_cast<const VkImportSemaphoreFdInfoKHR *>( this )
```

<a id="sym-1965099"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79436 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator VkImportSemaphoreFdInfoKHR*()
```

Границы Ctags · строки 79436–79439

```
79438 Возвращает reinterpret_cast<VkImportSemaphoreFdInfoKHR *>( this )
```

<a id="sym-1965100"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79448 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,SemaphoreImportFlags const &,ExternalSemaphoreHandleTypeFlagBits const &,int const &> VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, flags, handleType, fd . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79448–79451

```
79450 Возвращает std::tie( sType, pNext, semaphore, flags, handleType, fd )
```

<a id="sym-1965101"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79455 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator <=>(ImportSemaphoreFdInfoKHR const &) const
```

Явное объявление · строки 79455–79455

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965102"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79457 · function

```
bool VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator ==(ImportSemaphoreFdInfoKHR const & rhs) const
```

AST · строки 79457–79465

```
79459 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
79460   Возвращает this->reflect() == rhs.reflect()
79461   Ветка препроцессора — # else
79462     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( flags == rhs.flags ) && ( handleType == rhs.handleType ) && ( fd == rhs.fd )
```

<a id="sym-1965103"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79467 · function

```
bool VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR::operator !=(ImportSemaphoreFdInfoKHR const & rhs) const
```

AST · строки 79467–79470

```
79469 Возвращает !operator==( rhs )
```

<a id="sym-1965104"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::ImportSemaphoreWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79507 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::ImportSemaphoreWin32HandleInfoKHR(Semaphore semaphore_={},SemaphoreImportFlags flags_={},ExternalSemaphoreHandleTypeFlagBits handleType_=ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd,HANDLE handle_={},LPCWSTR name_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 79507–79520

```
79519 Пустое тело функции.
```

<a id="sym-1965105"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::ImportSemaphoreWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79522 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::ImportSemaphoreWin32HandleInfoKHR(ImportSemaphoreWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965106"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::ImportSemaphoreWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79524 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::ImportSemaphoreWin32HandleInfoKHR(VkImportSemaphoreWin32HandleInfoKHR const & rhs)
```

AST · строки 79524–79527

```
79525 Инициализирует — : ImportSemaphoreWin32HandleInfoKHR( *reinterpret_cast<ImportSemaphoreWin32HandleInfoKHR const *>( &rhs ) )
79526 Пустое тело функции.
```

<a id="sym-1965107"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79529 · prototype

```
ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator =(ImportSemaphoreWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965108"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79532 · function

```
ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator =(VkImportSemaphoreWin32HandleInfoKHR const & rhs)
```

Границы Ctags · строки 79532–79536

```
79534 Записывает в *this значение *reinterpret_cast<ImportSemaphoreWin32HandleInfoKHR const *>( &rhs )
79535 Возвращает *this
```

<a id="sym-1965109"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79539 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 79539–79543

```
79541 Записывает в pNext значение pNext_
79542 Возвращает *this
```

<a id="sym-1965110"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79545 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 79545–79549

```
79547 Записывает в pNext значение pNext_
79548 Возвращает std::move( *this )
```

<a id="sym-1965111"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79551 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 79551–79555

```
79553 Записывает в semaphore значение semaphore_
79554 Возвращает *this
```

<a id="sym-1965112"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79557 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 79557–79561

```
79559 Записывает в semaphore значение semaphore_
79560 Возвращает std::move( *this )
```

<a id="sym-1965113"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79563 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setFlags(SemaphoreImportFlags flags_)
```

Границы Ctags · строки 79563–79567

```
79565 Записывает в flags значение flags_
79566 Возвращает *this
```

<a id="sym-1965114"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79569 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setFlags(SemaphoreImportFlags flags_)
```

Границы Ctags · строки 79569–79573

```
79571 Записывает в flags значение flags_
79572 Возвращает std::move( *this )
```

<a id="sym-1965115"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79575 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 79575–79579

```
79577 Записывает в handleType значение handleType_
79578 Возвращает *this
```

<a id="sym-1965116"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79581 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 79581–79585

```
79583 Записывает в handleType значение handleType_
79584 Возвращает std::move( *this )
```

<a id="sym-1965117"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79587 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandle(HANDLE handle_)
```

Границы Ctags · строки 79587–79591

```
79589 Записывает в handle значение handle_
79590 Возвращает *this
```

<a id="sym-1965118"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79593 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setHandle(HANDLE handle_)
```

Границы Ctags · строки 79593–79597

```
79595 Записывает в handle значение handle_
79596 Возвращает std::move( *this )
```

<a id="sym-1965119"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79599 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 79599–79603

```
79601 Записывает в name значение name_
79602 Возвращает *this
```

<a id="sym-1965120"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79605 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 79605–79609

```
79607 Записывает в name значение name_
79608 Возвращает std::move( *this )
```

<a id="sym-1965121"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79612 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR const&() const
```

Границы Ctags · строки 79612–79615

```
79614 Возвращает *reinterpret_cast<const VkImportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1965122"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79617 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR&()
```

Границы Ctags · строки 79617–79620

```
79619 Возвращает *reinterpret_cast<VkImportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1965123"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79622 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR const*() const
```

Границы Ctags · строки 79622–79625

```
79624 Возвращает reinterpret_cast<const VkImportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1965124"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79627 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator VkImportSemaphoreWin32HandleInfoKHR*()
```

Границы Ctags · строки 79627–79630

```
79629 Возвращает reinterpret_cast<VkImportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1965125"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79640 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, flags, handleType, handle, name . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79640–79643

```
79642 Возвращает std::tie( sType, pNext, semaphore, flags, handleType, handle, name )
```

<a id="sym-1965126"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79647 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator <=>(ImportSemaphoreWin32HandleInfoKHR const &) const
```

Явное объявление · строки 79647–79647

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965127"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79649 · function

```
bool VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator ==(ImportSemaphoreWin32HandleInfoKHR const & rhs) const
```

AST · строки 79649–79657

```
79651 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
79652   Возвращает this->reflect() == rhs.reflect()
79653   Ветка препроцессора — # else
79654     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( flags == rhs.flags ) && ( handleType == rhs.handleType ) && ( handle == rhs.handle ) && ( name == rhs.name )
```

<a id="sym-1965128"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79659 · function

```
bool VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR::operator !=(ImportSemaphoreWin32HandleInfoKHR const & rhs) const
```

AST · строки 79659–79662

```
79661 Возвращает !operator==( rhs )
```

<a id="sym-1965129"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::ImportSemaphoreZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79702 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::ImportSemaphoreZirconHandleInfoFUCHSIA(Semaphore semaphore_={},SemaphoreImportFlags flags_={},ExternalSemaphoreHandleTypeFlagBits handleType_=ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd,zx_handle_t zirconHandle_={},const void * pNext_=nullptr)
```

AST · строки 79702–79713

```
79707 Инициализирует — : pNext{ pNext_ } , semaphore{ semaphore_ } , flags{ flags_ } , handleType{ handleType_ } , zirconHandle{ zirconHandle_ }
79712 Пустое тело функции.
```

<a id="sym-1965130"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::ImportSemaphoreZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79715 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::ImportSemaphoreZirconHandleInfoFUCHSIA(ImportSemaphoreZirconHandleInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965131"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::ImportSemaphoreZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79717 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::ImportSemaphoreZirconHandleInfoFUCHSIA(VkImportSemaphoreZirconHandleInfoFUCHSIA const & rhs)
```

AST · строки 79717–79720

```
79718 Инициализирует — : ImportSemaphoreZirconHandleInfoFUCHSIA( *reinterpret_cast<ImportSemaphoreZirconHandleInfoFUCHSIA const *>( &rhs ) )
79719 Пустое тело функции.
```

<a id="sym-1965132"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79722 · prototype

```
ImportSemaphoreZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator =(ImportSemaphoreZirconHandleInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965133"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79725 · function

```
ImportSemaphoreZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator =(VkImportSemaphoreZirconHandleInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 79725–79729

```
79727 Записывает в *this значение *reinterpret_cast<ImportSemaphoreZirconHandleInfoFUCHSIA const *>( &rhs )
79728 Возвращает *this
```

<a id="sym-1965134"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79732 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 79732–79736

```
79734 Записывает в pNext значение pNext_
79735 Возвращает *this
```

<a id="sym-1965135"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79738 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 79738–79742

```
79740 Записывает в pNext значение pNext_
79741 Возвращает std::move( *this )
```

<a id="sym-1965136"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79744 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 79744–79748

```
79746 Записывает в semaphore значение semaphore_
79747 Возвращает *this
```

<a id="sym-1965137"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79750 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 79750–79754

```
79752 Записывает в semaphore значение semaphore_
79753 Возвращает std::move( *this )
```

<a id="sym-1965138"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79756 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setFlags(SemaphoreImportFlags flags_)
```

Границы Ctags · строки 79756–79760

```
79758 Записывает в flags значение flags_
79759 Возвращает *this
```

<a id="sym-1965139"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79762 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setFlags(SemaphoreImportFlags flags_)
```

Границы Ctags · строки 79762–79766

```
79764 Записывает в flags значение flags_
79765 Возвращает std::move( *this )
```

<a id="sym-1965140"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79768 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 79768–79772

```
79770 Записывает в handleType значение handleType_
79771 Возвращает *this
```

<a id="sym-1965141"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79774 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 79774–79778

```
79776 Записывает в handleType значение handleType_
79777 Возвращает std::move( *this )
```

<a id="sym-1965142"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setZirconHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79780 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setZirconHandle(zx_handle_t zirconHandle_)
```

Границы Ctags · строки 79780–79784

```
79782 Записывает в zirconHandle значение zirconHandle_
79783 Возвращает *this
```

<a id="sym-1965143"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setZirconHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79786 · function

```
VULKAN_HPP_CONSTEXPR_14 ImportSemaphoreZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::setZirconHandle(zx_handle_t zirconHandle_)
```

Границы Ctags · строки 79786–79790

```
79788 Записывает в zirconHandle значение zirconHandle_
79789 Возвращает std::move( *this )
```

<a id="sym-1965144"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79793 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA const&() const
```

Границы Ctags · строки 79793–79796

```
79795 Возвращает *reinterpret_cast<const VkImportSemaphoreZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1965145"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79798 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA&()
```

Границы Ctags · строки 79798–79801

```
79800 Возвращает *reinterpret_cast<VkImportSemaphoreZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1965146"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79803 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA const*() const
```

Границы Ctags · строки 79803–79806

```
79805 Возвращает reinterpret_cast<const VkImportSemaphoreZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1965147"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79808 · function

```
VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator VkImportSemaphoreZirconHandleInfoFUCHSIA*()
```

Границы Ctags · строки 79808–79811

```
79810 Возвращает reinterpret_cast<VkImportSemaphoreZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1965148"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79820 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,SemaphoreImportFlags const &,ExternalSemaphoreHandleTypeFlagBits const &,zx_handle_t const &> VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, flags, handleType, zirconHandle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79820–79823

```
79822 Возвращает std::tie( sType, pNext, semaphore, flags, handleType, zirconHandle )
```

<a id="sym-1965149"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79827 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator <=>(ImportSemaphoreZirconHandleInfoFUCHSIA const & rhs) const
```

AST · строки 79827–79843

```
79829 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
79830   Возвращает cmp
79831 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
79832   Возвращает cmp
79833 Если ( auto cmp = semaphore <=> rhs.semaphore; cmp != 0 )
79834   Возвращает cmp
79835 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
79836   Возвращает cmp
79837 Если ( auto cmp = handleType <=> rhs.handleType; cmp != 0 )
79838   Возвращает cmp
79839 Если ( auto cmp = memcmp( &zirconHandle, &rhs.zirconHandle, sizeof( zx_handle_t ) ); cmp != 0 )
79840   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
79842 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1965150"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79846 · function

```
bool VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator ==(ImportSemaphoreZirconHandleInfoFUCHSIA const & rhs) const
```

AST · строки 79846–79850

```
79848 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( flags == rhs.flags ) && ( handleType == rhs.handleType ) && ( memcmp( &zirconHandle, &rhs.zirconHandle, sizeof( zx_handle_t ) ) == 0 )
```

<a id="sym-1965151"></a>

## VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79852 · function

```
bool VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA::operator !=(ImportSemaphoreZirconHandleInfoFUCHSIA const & rhs) const
```

AST · строки 79852–79855

```
79854 Возвращает !operator==( rhs )
```

<a id="sym-1965152"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::IndirectCommandsExecutionSetTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79888 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::IndirectCommandsExecutionSetTokenEXT(IndirectExecutionSetInfoTypeEXT type_=IndirectExecutionSetInfoTypeEXT::ePipelines,ShaderStageFlags shaderStages_={} )
```

Границы Ctags · строки 79888–79893

```
79892 Пустое тело функции.
```

<a id="sym-1965153"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::IndirectCommandsExecutionSetTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79895 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::IndirectCommandsExecutionSetTokenEXT(IndirectCommandsExecutionSetTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965154"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::IndirectCommandsExecutionSetTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79897 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::IndirectCommandsExecutionSetTokenEXT(VkIndirectCommandsExecutionSetTokenEXT const & rhs)
```

AST · строки 79897–79900

```
79898 Инициализирует — : IndirectCommandsExecutionSetTokenEXT( *reinterpret_cast<IndirectCommandsExecutionSetTokenEXT const *>( &rhs ) )
79899 Пустое тело функции.
```

<a id="sym-1965155"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79902 · prototype

```
IndirectCommandsExecutionSetTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator =(IndirectCommandsExecutionSetTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965156"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79905 · function

```
IndirectCommandsExecutionSetTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator =(VkIndirectCommandsExecutionSetTokenEXT const & rhs)
```

Границы Ctags · строки 79905–79909

```
79907 Записывает в *this значение *reinterpret_cast<IndirectCommandsExecutionSetTokenEXT const *>( &rhs )
79908 Возвращает *this
```

<a id="sym-1965157"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79912 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsExecutionSetTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setType(IndirectExecutionSetInfoTypeEXT type_)
```

Границы Ctags · строки 79912–79916

```
79914 Записывает в type значение type_
79915 Возвращает *this
```

<a id="sym-1965158"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79918 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsExecutionSetTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setType(IndirectExecutionSetInfoTypeEXT type_)
```

Границы Ctags · строки 79918–79922

```
79920 Записывает в type значение type_
79921 Возвращает std::move( *this )
```

<a id="sym-1965159"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setShaderStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79924 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsExecutionSetTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setShaderStages(ShaderStageFlags shaderStages_)
```

Границы Ctags · строки 79924–79928

```
79926 Записывает в shaderStages значение shaderStages_
79927 Возвращает *this
```

<a id="sym-1965160"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setShaderStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79930 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsExecutionSetTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::setShaderStages(ShaderStageFlags shaderStages_)
```

Границы Ctags · строки 79930–79934

```
79932 Записывает в shaderStages значение shaderStages_
79933 Возвращает std::move( *this )
```

<a id="sym-1965161"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79937 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT const&() const
```

Границы Ctags · строки 79937–79940

```
79939 Возвращает *reinterpret_cast<const VkIndirectCommandsExecutionSetTokenEXT *>( this )
```

<a id="sym-1965162"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79942 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT&()
```

Границы Ctags · строки 79942–79945

```
79944 Возвращает *reinterpret_cast<VkIndirectCommandsExecutionSetTokenEXT *>( this )
```

<a id="sym-1965163"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79947 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT const*() const
```

Границы Ctags · строки 79947–79950

```
79949 Возвращает reinterpret_cast<const VkIndirectCommandsExecutionSetTokenEXT *>( this )
```

<a id="sym-1965164"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79952 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator VkIndirectCommandsExecutionSetTokenEXT*()
```

Границы Ctags · строки 79952–79955

```
79954 Возвращает reinterpret_cast<VkIndirectCommandsExecutionSetTokenEXT *>( this )
```

<a id="sym-1965165"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79958 · function

```
std::tuple<IndirectExecutionSetInfoTypeEXT const &,ShaderStageFlags const &> VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::reflect() const
```

Возвращает результат std::tie с аргументами  type, shaderStages . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79958–79961

```
79960 Возвращает std::tie( type, shaderStages )
```

<a id="sym-1965166"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79965 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator <=>(IndirectCommandsExecutionSetTokenEXT const &) const
```

Явное объявление · строки 79965–79965

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965167"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79967 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator ==(IndirectCommandsExecutionSetTokenEXT const & rhs) const
```

AST · строки 79967–79974

```
79969 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
79970   Возвращает this->reflect() == rhs.reflect()
79971   Ветка препроцессора — # else
79972     Возвращает ( type == rhs.type ) && ( shaderStages == rhs.shaderStages )
```

<a id="sym-1965168"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 79976 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT::operator !=(IndirectCommandsExecutionSetTokenEXT const & rhs) const
```

AST · строки 79976–79979

```
79978 Возвращает !operator==( rhs )
```

<a id="sym-1965169"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::IndirectCommandsIndexBufferTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80002 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::IndirectCommandsIndexBufferTokenEXT(IndirectCommandsInputModeFlagBitsEXT mode_=IndirectCommandsInputModeFlagBitsEXT::eVulkanIndexBuffer)
```

Границы Ctags · строки 80002–80005

```
80004 Пустое тело функции.
```

<a id="sym-1965170"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::IndirectCommandsIndexBufferTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80007 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::IndirectCommandsIndexBufferTokenEXT(IndirectCommandsIndexBufferTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965171"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::IndirectCommandsIndexBufferTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80009 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::IndirectCommandsIndexBufferTokenEXT(VkIndirectCommandsIndexBufferTokenEXT const & rhs)
```

AST · строки 80009–80012

```
80010 Инициализирует — : IndirectCommandsIndexBufferTokenEXT( *reinterpret_cast<IndirectCommandsIndexBufferTokenEXT const *>( &rhs ) )
80011 Пустое тело функции.
```

<a id="sym-1965172"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80014 · prototype

```
IndirectCommandsIndexBufferTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator =(IndirectCommandsIndexBufferTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965173"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80017 · function

```
IndirectCommandsIndexBufferTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator =(VkIndirectCommandsIndexBufferTokenEXT const & rhs)
```

Границы Ctags · строки 80017–80021

```
80019 Записывает в *this значение *reinterpret_cast<IndirectCommandsIndexBufferTokenEXT const *>( &rhs )
80020 Возвращает *this
```

<a id="sym-1965174"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80024 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsIndexBufferTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::setMode(IndirectCommandsInputModeFlagBitsEXT mode_)
```

Границы Ctags · строки 80024–80028

```
80026 Записывает в mode значение mode_
80027 Возвращает *this
```

<a id="sym-1965175"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80030 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsIndexBufferTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::setMode(IndirectCommandsInputModeFlagBitsEXT mode_)
```

Границы Ctags · строки 80030–80034

```
80032 Записывает в mode значение mode_
80033 Возвращает std::move( *this )
```

<a id="sym-1965176"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80037 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT const&() const
```

Границы Ctags · строки 80037–80040

```
80039 Возвращает *reinterpret_cast<const VkIndirectCommandsIndexBufferTokenEXT *>( this )
```

<a id="sym-1965177"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80042 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT&()
```

Границы Ctags · строки 80042–80045

```
80044 Возвращает *reinterpret_cast<VkIndirectCommandsIndexBufferTokenEXT *>( this )
```

<a id="sym-1965178"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80047 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT const*() const
```

Границы Ctags · строки 80047–80050

```
80049 Возвращает reinterpret_cast<const VkIndirectCommandsIndexBufferTokenEXT *>( this )
```

<a id="sym-1965179"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80052 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator VkIndirectCommandsIndexBufferTokenEXT*()
```

Границы Ctags · строки 80052–80055

```
80054 Возвращает reinterpret_cast<VkIndirectCommandsIndexBufferTokenEXT *>( this )
```

<a id="sym-1965180"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80058 · function

```
std::tuple<IndirectCommandsInputModeFlagBitsEXT const &> VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::reflect() const
```

Возвращает результат std::tie с аргументами  mode . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80058–80061

```
80060 Возвращает std::tie( mode )
```

<a id="sym-1965181"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80065 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator <=>(IndirectCommandsIndexBufferTokenEXT const &) const
```

Явное объявление · строки 80065–80065

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965182"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80067 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator ==(IndirectCommandsIndexBufferTokenEXT const & rhs) const
```

AST · строки 80067–80074

```
80069 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
80070   Возвращает this->reflect() == rhs.reflect()
80071   Ветка препроцессора — # else
80072     Возвращает ( mode == rhs.mode )
```

<a id="sym-1965183"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80076 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT::operator !=(IndirectCommandsIndexBufferTokenEXT const & rhs) const
```

AST · строки 80076–80079

```
80078 Возвращает !operator==( rhs )
```

<a id="sym-1965184"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::PushConstantRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80100 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushConstantRange::PushConstantRange(ShaderStageFlags stageFlags_={},uint32_t offset_={},uint32_t size_={} )
```

Границы Ctags · строки 80100–80105

```
80104 Пустое тело функции.
```

<a id="sym-1965185"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::PushConstantRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80107 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushConstantRange::PushConstantRange(PushConstantRange const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965186"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::PushConstantRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80109 · function

```
VULKAN_HPP_NAMESPACE::PushConstantRange::PushConstantRange(VkPushConstantRange const & rhs)
```

AST · строки 80109–80109

```
80109 Инициализирует — : PushConstantRange( *reinterpret_cast<PushConstantRange const *>( &rhs ) )
80109 Пустое тело функции.
```

<a id="sym-1965187"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80111 · prototype

```
PushConstantRange & VULKAN_HPP_NAMESPACE::PushConstantRange::operator =(PushConstantRange const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965188"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80114 · function

```
PushConstantRange & VULKAN_HPP_NAMESPACE::PushConstantRange::operator =(VkPushConstantRange const & rhs)
```

Границы Ctags · строки 80114–80118

```
80116 Записывает в *this значение *reinterpret_cast<PushConstantRange const *>( &rhs )
80117 Возвращает *this
```

<a id="sym-1965189"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80121 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantRange & VULKAN_HPP_NAMESPACE::PushConstantRange::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 80121–80125

```
80123 Записывает в stageFlags значение stageFlags_
80124 Возвращает *this
```

<a id="sym-1965190"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80127 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantRange && VULKAN_HPP_NAMESPACE::PushConstantRange::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 80127–80131

```
80129 Записывает в stageFlags значение stageFlags_
80130 Возвращает std::move( *this )
```

<a id="sym-1965191"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80133 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantRange & VULKAN_HPP_NAMESPACE::PushConstantRange::setOffset(uint32_t offset_)
```

Границы Ctags · строки 80133–80137

```
80135 Записывает в offset значение offset_
80136 Возвращает *this
```

<a id="sym-1965192"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80139 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantRange && VULKAN_HPP_NAMESPACE::PushConstantRange::setOffset(uint32_t offset_)
```

Границы Ctags · строки 80139–80143

```
80141 Записывает в offset значение offset_
80142 Возвращает std::move( *this )
```

<a id="sym-1965193"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80145 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantRange & VULKAN_HPP_NAMESPACE::PushConstantRange::setSize(uint32_t size_)
```

Границы Ctags · строки 80145–80149

```
80147 Записывает в size значение size_
80148 Возвращает *this
```

<a id="sym-1965194"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80151 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantRange && VULKAN_HPP_NAMESPACE::PushConstantRange::setSize(uint32_t size_)
```

Границы Ctags · строки 80151–80155

```
80153 Записывает в size значение size_
80154 Возвращает std::move( *this )
```

<a id="sym-1965195"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80158 · function

```
VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange const&() const
```

Границы Ctags · строки 80158–80161

```
80160 Возвращает *reinterpret_cast<const VkPushConstantRange *>( this )
```

<a id="sym-1965196"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80163 · function

```
VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange&()
```

Границы Ctags · строки 80163–80166

```
80165 Возвращает *reinterpret_cast<VkPushConstantRange *>( this )
```

<a id="sym-1965197"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80168 · function

```
VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange const*() const
```

Границы Ctags · строки 80168–80171

```
80170 Возвращает reinterpret_cast<const VkPushConstantRange *>( this )
```

<a id="sym-1965198"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80173 · function

```
VULKAN_HPP_NAMESPACE::PushConstantRange::operator VkPushConstantRange*()
```

Границы Ctags · строки 80173–80176

```
80175 Возвращает reinterpret_cast<VkPushConstantRange *>( this )
```

<a id="sym-1965199"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80179 · function

```
std::tuple<ShaderStageFlags const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PushConstantRange::reflect() const
```

Возвращает результат std::tie с аргументами  stageFlags, offset, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80179–80182

```
80181 Возвращает std::tie( stageFlags, offset, size )
```

<a id="sym-1965200"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80186 · prototype

```
auto VULKAN_HPP_NAMESPACE::PushConstantRange::operator <=>(PushConstantRange const &) const
```

Явное объявление · строки 80186–80186

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965201"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80188 · function

```
bool VULKAN_HPP_NAMESPACE::PushConstantRange::operator ==(PushConstantRange const & rhs) const
```

AST · строки 80188–80195

```
80190 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
80191   Возвращает this->reflect() == rhs.reflect()
80192   Ветка препроцессора — # else
80193     Возвращает ( stageFlags == rhs.stageFlags ) && ( offset == rhs.offset ) && ( size == rhs.size )
```

<a id="sym-1965202"></a>

## VULKAN_HPP_NAMESPACE::PushConstantRange::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80197 · function

```
bool VULKAN_HPP_NAMESPACE::PushConstantRange::operator !=(PushConstantRange const & rhs) const
```

AST · строки 80197–80200

```
80199 Возвращает !operator==( rhs )
```

<a id="sym-1965203"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::IndirectCommandsPushConstantTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80224 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::IndirectCommandsPushConstantTokenEXT(PushConstantRange updateRange_={} )
```

Границы Ctags · строки 80224–80224

```
80224 Пустое тело функции.
```

<a id="sym-1965204"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::IndirectCommandsPushConstantTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80226 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::IndirectCommandsPushConstantTokenEXT(IndirectCommandsPushConstantTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965205"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::IndirectCommandsPushConstantTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80228 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::IndirectCommandsPushConstantTokenEXT(VkIndirectCommandsPushConstantTokenEXT const & rhs)
```

AST · строки 80228–80231

```
80229 Инициализирует — : IndirectCommandsPushConstantTokenEXT( *reinterpret_cast<IndirectCommandsPushConstantTokenEXT const *>( &rhs ) )
80230 Пустое тело функции.
```

<a id="sym-1965206"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80233 · prototype

```
IndirectCommandsPushConstantTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator =(IndirectCommandsPushConstantTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965207"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80236 · function

```
IndirectCommandsPushConstantTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator =(VkIndirectCommandsPushConstantTokenEXT const & rhs)
```

Границы Ctags · строки 80236–80240

```
80238 Записывает в *this значение *reinterpret_cast<IndirectCommandsPushConstantTokenEXT const *>( &rhs )
80239 Возвращает *this
```

<a id="sym-1965208"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::setUpdateRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80243 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsPushConstantTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::setUpdateRange(PushConstantRange const & updateRange_)
```

Границы Ctags · строки 80243–80247

```
80245 Записывает в updateRange значение updateRange_
80246 Возвращает *this
```

<a id="sym-1965209"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::setUpdateRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80249 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsPushConstantTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::setUpdateRange(PushConstantRange const & updateRange_)
```

Границы Ctags · строки 80249–80253

```
80251 Записывает в updateRange значение updateRange_
80252 Возвращает std::move( *this )
```

<a id="sym-1965210"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80256 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT const&() const
```

Границы Ctags · строки 80256–80259

```
80258 Возвращает *reinterpret_cast<const VkIndirectCommandsPushConstantTokenEXT *>( this )
```

<a id="sym-1965211"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80261 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT&()
```

Границы Ctags · строки 80261–80264

```
80263 Возвращает *reinterpret_cast<VkIndirectCommandsPushConstantTokenEXT *>( this )
```

<a id="sym-1965212"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80266 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT const*() const
```

Границы Ctags · строки 80266–80269

```
80268 Возвращает reinterpret_cast<const VkIndirectCommandsPushConstantTokenEXT *>( this )
```

<a id="sym-1965213"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80271 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator VkIndirectCommandsPushConstantTokenEXT*()
```

Границы Ctags · строки 80271–80274

```
80273 Возвращает reinterpret_cast<VkIndirectCommandsPushConstantTokenEXT *>( this )
```

<a id="sym-1965214"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80277 · function

```
std::tuple<PushConstantRange const &> VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::reflect() const
```

Возвращает результат std::tie с аргументами  updateRange . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80277–80280

```
80279 Возвращает std::tie( updateRange )
```

<a id="sym-1965215"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80284 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator <=>(IndirectCommandsPushConstantTokenEXT const &) const
```

Явное объявление · строки 80284–80284

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965216"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80286 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator ==(IndirectCommandsPushConstantTokenEXT const & rhs) const
```

AST · строки 80286–80293

```
80288 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
80289   Возвращает this->reflect() == rhs.reflect()
80290   Ветка препроцессора — # else
80291     Возвращает ( updateRange == rhs.updateRange )
```

<a id="sym-1965217"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80295 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT::operator !=(IndirectCommandsPushConstantTokenEXT const & rhs) const
```

AST · строки 80295–80298

```
80297 Возвращает !operator==( rhs )
```

<a id="sym-1965218"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::IndirectCommandsVertexBufferTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80320 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::IndirectCommandsVertexBufferTokenEXT(uint32_t vertexBindingUnit_={} )
```

Границы Ctags · строки 80320–80322

```
80321 Пустое тело функции.
```

<a id="sym-1965219"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::IndirectCommandsVertexBufferTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80324 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::IndirectCommandsVertexBufferTokenEXT(IndirectCommandsVertexBufferTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965220"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::IndirectCommandsVertexBufferTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80326 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::IndirectCommandsVertexBufferTokenEXT(VkIndirectCommandsVertexBufferTokenEXT const & rhs)
```

AST · строки 80326–80329

```
80327 Инициализирует — : IndirectCommandsVertexBufferTokenEXT( *reinterpret_cast<IndirectCommandsVertexBufferTokenEXT const *>( &rhs ) )
80328 Пустое тело функции.
```

<a id="sym-1965221"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80331 · prototype

```
IndirectCommandsVertexBufferTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator =(IndirectCommandsVertexBufferTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965222"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80334 · function

```
IndirectCommandsVertexBufferTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator =(VkIndirectCommandsVertexBufferTokenEXT const & rhs)
```

Границы Ctags · строки 80334–80338

```
80336 Записывает в *this значение *reinterpret_cast<IndirectCommandsVertexBufferTokenEXT const *>( &rhs )
80337 Возвращает *this
```

<a id="sym-1965223"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::setVertexBindingUnit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80341 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsVertexBufferTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::setVertexBindingUnit(uint32_t vertexBindingUnit_)
```

Границы Ctags · строки 80341–80345

```
80343 Записывает в vertexBindingUnit значение vertexBindingUnit_
80344 Возвращает *this
```

<a id="sym-1965224"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::setVertexBindingUnit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80347 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsVertexBufferTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::setVertexBindingUnit(uint32_t vertexBindingUnit_)
```

Границы Ctags · строки 80347–80351

```
80349 Записывает в vertexBindingUnit значение vertexBindingUnit_
80350 Возвращает std::move( *this )
```

<a id="sym-1965225"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80354 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT const&() const
```

Границы Ctags · строки 80354–80357

```
80356 Возвращает *reinterpret_cast<const VkIndirectCommandsVertexBufferTokenEXT *>( this )
```

<a id="sym-1965226"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80359 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT&()
```

Границы Ctags · строки 80359–80362

```
80361 Возвращает *reinterpret_cast<VkIndirectCommandsVertexBufferTokenEXT *>( this )
```

<a id="sym-1965227"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80364 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT const*() const
```

Границы Ctags · строки 80364–80367

```
80366 Возвращает reinterpret_cast<const VkIndirectCommandsVertexBufferTokenEXT *>( this )
```

<a id="sym-1965228"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80369 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator VkIndirectCommandsVertexBufferTokenEXT*()
```

Границы Ctags · строки 80369–80372

```
80371 Возвращает reinterpret_cast<VkIndirectCommandsVertexBufferTokenEXT *>( this )
```

<a id="sym-1965229"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80375 · function

```
std::tuple<uint32_t const &> VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::reflect() const
```

Возвращает результат std::tie с аргументами  vertexBindingUnit . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80375–80378

```
80377 Возвращает std::tie( vertexBindingUnit )
```

<a id="sym-1965230"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80382 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator <=>(IndirectCommandsVertexBufferTokenEXT const &) const
```

Явное объявление · строки 80382–80382

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965231"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80384 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator ==(IndirectCommandsVertexBufferTokenEXT const & rhs) const
```

AST · строки 80384–80391

```
80386 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
80387   Возвращает this->reflect() == rhs.reflect()
80388   Ветка препроцессора — # else
80389     Возвращает ( vertexBindingUnit == rhs.vertexBindingUnit )
```

<a id="sym-1965232"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80393 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT::operator !=(IndirectCommandsVertexBufferTokenEXT const & rhs) const
```

AST · строки 80393–80396

```
80395 Возвращает !operator==( rhs )
```

<a id="sym-1965233"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80416 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT(const IndirectCommandsPushConstantTokenEXT * pPushConstant_={} )
```

Границы Ctags · строки 80416–80418

```
80417 Пустое тело функции.
```

<a id="sym-1965234"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80420 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT(const IndirectCommandsVertexBufferTokenEXT * pVertexBuffer_)
```

Границы Ctags · строки 80420–80420

```
80420 Пустое тело функции.
```

<a id="sym-1965235"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80422 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT(const IndirectCommandsIndexBufferTokenEXT * pIndexBuffer_)
```

Границы Ctags · строки 80422–80422

```
80422 Пустое тело функции.
```

<a id="sym-1965236"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80424 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::IndirectCommandsTokenDataEXT(const IndirectCommandsExecutionSetTokenEXT * pExecutionSet_)
```

Границы Ctags · строки 80424–80424

```
80424 Пустое тело функции.
```

<a id="sym-1965237"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPPushConstant

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80428 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPPushConstant(const IndirectCommandsPushConstantTokenEXT * pPushConstant_)
```

Границы Ctags · строки 80428–80432

```
80430 Записывает в pPushConstant значение pPushConstant_
80431 Возвращает *this
```

<a id="sym-1965238"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPPushConstant

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80434 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPPushConstant(const IndirectCommandsPushConstantTokenEXT * pPushConstant_)
```

Границы Ctags · строки 80434–80439

```
80437 Записывает в pPushConstant значение pPushConstant_
80438 Возвращает std::move( *this )
```

<a id="sym-1965239"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80441 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPVertexBuffer(const IndirectCommandsVertexBufferTokenEXT * pVertexBuffer_)
```

Границы Ctags · строки 80441–80445

```
80443 Записывает в pVertexBuffer значение pVertexBuffer_
80444 Возвращает *this
```

<a id="sym-1965240"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80447 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPVertexBuffer(const IndirectCommandsVertexBufferTokenEXT * pVertexBuffer_)
```

Границы Ctags · строки 80447–80452

```
80450 Записывает в pVertexBuffer значение pVertexBuffer_
80451 Возвращает std::move( *this )
```

<a id="sym-1965241"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80454 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPIndexBuffer(const IndirectCommandsIndexBufferTokenEXT * pIndexBuffer_)
```

Границы Ctags · строки 80454–80458

```
80456 Записывает в pIndexBuffer значение pIndexBuffer_
80457 Возвращает *this
```

<a id="sym-1965242"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80460 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPIndexBuffer(const IndirectCommandsIndexBufferTokenEXT * pIndexBuffer_)
```

Границы Ctags · строки 80460–80464

```
80462 Записывает в pIndexBuffer значение pIndexBuffer_
80463 Возвращает std::move( *this )
```

<a id="sym-1965243"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPExecutionSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80466 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPExecutionSet(const IndirectCommandsExecutionSetTokenEXT * pExecutionSet_)
```

Границы Ctags · строки 80466–80470

```
80468 Записывает в pExecutionSet значение pExecutionSet_
80469 Возвращает *this
```

<a id="sym-1965244"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPExecutionSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80472 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsTokenDataEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::setPExecutionSet(const IndirectCommandsExecutionSetTokenEXT * pExecutionSet_)
```

Границы Ctags · строки 80472–80477

```
80475 Записывает в pExecutionSet значение pExecutionSet_
80476 Возвращает std::move( *this )
```

<a id="sym-1965245"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::operator VkIndirectCommandsTokenDataEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80480 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::operator VkIndirectCommandsTokenDataEXT const&() const
```

Границы Ctags · строки 80480–80483

```
80482 Возвращает *reinterpret_cast<const VkIndirectCommandsTokenDataEXT *>( this )
```

<a id="sym-1965246"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::operator VkIndirectCommandsTokenDataEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80485 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsTokenDataEXT::operator VkIndirectCommandsTokenDataEXT&()
```

Границы Ctags · строки 80485–80488

```
80487 Возвращает *reinterpret_cast<VkIndirectCommandsTokenDataEXT *>( this )
```

<a id="sym-1965247"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::IndirectCommandsLayoutTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80521 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::IndirectCommandsLayoutTokenEXT(IndirectCommandsTokenTypeEXT type_=IndirectCommandsTokenTypeEXT::eExecutionSet,IndirectCommandsTokenDataEXT data_={},uint32_t offset_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 80521–80530

```
80529 Пустое тело функции.
```

<a id="sym-1965248"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::IndirectCommandsLayoutTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80532 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::IndirectCommandsLayoutTokenEXT(IndirectCommandsLayoutTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965249"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::IndirectCommandsLayoutTokenEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80534 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::IndirectCommandsLayoutTokenEXT(VkIndirectCommandsLayoutTokenEXT const & rhs)
```

AST · строки 80534–80537

```
80535 Инициализирует — : IndirectCommandsLayoutTokenEXT( *reinterpret_cast<IndirectCommandsLayoutTokenEXT const *>( &rhs ) )
80536 Пустое тело функции.
```

<a id="sym-1965250"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80539 · prototype

```
IndirectCommandsLayoutTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator =(IndirectCommandsLayoutTokenEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965251"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80542 · function

```
IndirectCommandsLayoutTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator =(VkIndirectCommandsLayoutTokenEXT const & rhs)
```

Границы Ctags · строки 80542–80546

```
80544 Записывает в *this значение *reinterpret_cast<IndirectCommandsLayoutTokenEXT const *>( &rhs )
80545 Возвращает *this
```

<a id="sym-1965252"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80549 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 80549–80553

```
80551 Записывает в pNext значение pNext_
80552 Возвращает *this
```

<a id="sym-1965253"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80555 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 80555–80559

```
80557 Записывает в pNext значение pNext_
80558 Возвращает std::move( *this )
```

<a id="sym-1965254"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80561 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setType(IndirectCommandsTokenTypeEXT type_)
```

Границы Ctags · строки 80561–80565

```
80563 Записывает в type значение type_
80564 Возвращает *this
```

<a id="sym-1965255"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80567 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setType(IndirectCommandsTokenTypeEXT type_)
```

Границы Ctags · строки 80567–80571

```
80569 Записывает в type значение type_
80570 Возвращает std::move( *this )
```

<a id="sym-1965256"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80573 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setData(IndirectCommandsTokenDataEXT const & data_)
```

Границы Ctags · строки 80573–80577

```
80575 Записывает в data значение data_
80576 Возвращает *this
```

<a id="sym-1965257"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80579 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setData(IndirectCommandsTokenDataEXT const & data_)
```

Границы Ctags · строки 80579–80583

```
80581 Записывает в data значение data_
80582 Возвращает std::move( *this )
```

<a id="sym-1965258"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80585 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setOffset(uint32_t offset_)
```

Границы Ctags · строки 80585–80589

```
80587 Записывает в offset значение offset_
80588 Возвращает *this
```

<a id="sym-1965259"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80591 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::setOffset(uint32_t offset_)
```

Границы Ctags · строки 80591–80595

```
80593 Записывает в offset значение offset_
80594 Возвращает std::move( *this )
```

<a id="sym-1965260"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80598 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT const&() const
```

Границы Ctags · строки 80598–80601

```
80600 Возвращает *reinterpret_cast<const VkIndirectCommandsLayoutTokenEXT *>( this )
```

<a id="sym-1965261"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80603 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT&()
```

Границы Ctags · строки 80603–80606

```
80605 Возвращает *reinterpret_cast<VkIndirectCommandsLayoutTokenEXT *>( this )
```

<a id="sym-1965262"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80608 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT const*() const
```

Границы Ctags · строки 80608–80611

```
80610 Возвращает reinterpret_cast<const VkIndirectCommandsLayoutTokenEXT *>( this )
```

<a id="sym-1965263"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80613 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::operator VkIndirectCommandsLayoutTokenEXT*()
```

Границы Ctags · строки 80613–80616

```
80615 Возвращает reinterpret_cast<VkIndirectCommandsLayoutTokenEXT *>( this )
```

<a id="sym-1965264"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80620 · function

```
std::tuple<StructureType const &,const void * const &,IndirectCommandsTokenTypeEXT const &,IndirectCommandsTokenDataEXT const &,uint32_t const &> VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, data, offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80620–80623

```
80622 Возвращает std::tie( sType, pNext, type, data, offset )
```

<a id="sym-1965265"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80658 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT(IndirectCommandsLayoutUsageFlagsEXT flags_={},ShaderStageFlags shaderStages_={},uint32_t indirectStride_={},PipelineLayout pipelineLayout_={},uint32_t tokenCount_={},const IndirectCommandsLayoutTokenEXT * pTokens_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 80658–80673

```
80672 Пустое тело функции.
```

<a id="sym-1965266"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80675 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT(IndirectCommandsLayoutCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965267"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80677 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT(VkIndirectCommandsLayoutCreateInfoEXT const & rhs)
```

AST · строки 80677–80680

```
80678 Инициализирует — : IndirectCommandsLayoutCreateInfoEXT( *reinterpret_cast<IndirectCommandsLayoutCreateInfoEXT const *>( &rhs ) )
80679 Пустое тело функции.
```

<a id="sym-1965268"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80683 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::IndirectCommandsLayoutCreateInfoEXT(IndirectCommandsLayoutUsageFlagsEXT flags_,ShaderStageFlags shaderStages_,uint32_t indirectStride_,PipelineLayout pipelineLayout_,ArrayProxyNoTemporaries<const IndirectCommandsLayoutTokenEXT> const & tokens_,const void * pNext_=nullptr)
```

AST · строки 80683–80697

```
80689 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , shaderStages( shaderStages_ ) , indirectStride( indirectStride_ ) , pipelineLayout( pipelineLayout_ ) , tokenCount( static_cast<uint32_t>( tokens_.size() ) ) , pTokens( tokens_.data() )
80696 Пустое тело функции.
```

<a id="sym-1965269"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80700 · prototype

```
IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator =(IndirectCommandsLayoutCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965270"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80703 · function

```
IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator =(VkIndirectCommandsLayoutCreateInfoEXT const & rhs)
```

Границы Ctags · строки 80703–80707

```
80705 Записывает в *this значение *reinterpret_cast<IndirectCommandsLayoutCreateInfoEXT const *>( &rhs )
80706 Возвращает *this
```

<a id="sym-1965271"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80710 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 80710–80714

```
80712 Записывает в pNext значение pNext_
80713 Возвращает *this
```

<a id="sym-1965272"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80716 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 80716–80720

```
80718 Записывает в pNext значение pNext_
80719 Возвращает std::move( *this )
```

<a id="sym-1965273"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80722 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setFlags(IndirectCommandsLayoutUsageFlagsEXT flags_)
```

Границы Ctags · строки 80722–80726

```
80724 Записывает в flags значение flags_
80725 Возвращает *this
```

<a id="sym-1965274"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80728 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setFlags(IndirectCommandsLayoutUsageFlagsEXT flags_)
```

Границы Ctags · строки 80728–80732

```
80730 Записывает в flags значение flags_
80731 Возвращает std::move( *this )
```

<a id="sym-1965275"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setShaderStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80734 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setShaderStages(ShaderStageFlags shaderStages_)
```

Границы Ctags · строки 80734–80738

```
80736 Записывает в shaderStages значение shaderStages_
80737 Возвращает *this
```

<a id="sym-1965276"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setShaderStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80740 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setShaderStages(ShaderStageFlags shaderStages_)
```

Границы Ctags · строки 80740–80744

```
80742 Записывает в shaderStages значение shaderStages_
80743 Возвращает std::move( *this )
```

<a id="sym-1965277"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setIndirectStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80746 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setIndirectStride(uint32_t indirectStride_)
```

Границы Ctags · строки 80746–80750

```
80748 Записывает в indirectStride значение indirectStride_
80749 Возвращает *this
```

<a id="sym-1965278"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setIndirectStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80752 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setIndirectStride(uint32_t indirectStride_)
```

Границы Ctags · строки 80752–80756

```
80754 Записывает в indirectStride значение indirectStride_
80755 Возвращает std::move( *this )
```

<a id="sym-1965279"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80758 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPipelineLayout(PipelineLayout pipelineLayout_)
```

Границы Ctags · строки 80758–80762

```
80760 Записывает в pipelineLayout значение pipelineLayout_
80761 Возвращает *this
```

<a id="sym-1965280"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80764 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPipelineLayout(PipelineLayout pipelineLayout_)
```

Границы Ctags · строки 80764–80768

```
80766 Записывает в pipelineLayout значение pipelineLayout_
80767 Возвращает std::move( *this )
```

<a id="sym-1965281"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setTokenCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80770 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setTokenCount(uint32_t tokenCount_)
```

Границы Ctags · строки 80770–80774

```
80772 Записывает в tokenCount значение tokenCount_
80773 Возвращает *this
```

<a id="sym-1965282"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setTokenCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80776 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setTokenCount(uint32_t tokenCount_)
```

Границы Ctags · строки 80776–80780

```
80778 Записывает в tokenCount значение tokenCount_
80779 Возвращает std::move( *this )
```

<a id="sym-1965283"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPTokens

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80782 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPTokens(const IndirectCommandsLayoutTokenEXT * pTokens_)
```

Границы Ctags · строки 80782–80786

```
80784 Записывает в pTokens значение pTokens_
80785 Возвращает *this
```

<a id="sym-1965284"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPTokens

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80788 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setPTokens(const IndirectCommandsLayoutTokenEXT * pTokens_)
```

Границы Ctags · строки 80788–80792

```
80790 Записывает в pTokens значение pTokens_
80791 Возвращает std::move( *this )
```

<a id="sym-1965285"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setTokens

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80795 · function

```
IndirectCommandsLayoutCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::setTokens(ArrayProxyNoTemporaries<const IndirectCommandsLayoutTokenEXT> const & tokens_)
```

Границы Ctags · строки 80795–80800

```
80797 Записывает в tokenCount значение static_cast<uint32_t>( tokens_.size() )
80798 Записывает в pTokens значение tokens_.data()
80799 Возвращает *this
```

<a id="sym-1965286"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80804 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT const&() const
```

Границы Ctags · строки 80804–80807

```
80806 Возвращает *reinterpret_cast<const VkIndirectCommandsLayoutCreateInfoEXT *>( this )
```

<a id="sym-1965287"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80809 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT&()
```

Границы Ctags · строки 80809–80812

```
80811 Возвращает *reinterpret_cast<VkIndirectCommandsLayoutCreateInfoEXT *>( this )
```

<a id="sym-1965288"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80814 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT const*() const
```

Границы Ctags · строки 80814–80817

```
80816 Возвращает reinterpret_cast<const VkIndirectCommandsLayoutCreateInfoEXT *>( this )
```

<a id="sym-1965289"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80819 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator VkIndirectCommandsLayoutCreateInfoEXT*()
```

Границы Ctags · строки 80819–80822

```
80821 Возвращает reinterpret_cast<VkIndirectCommandsLayoutCreateInfoEXT *>( this )
```

<a id="sym-1965290"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80833 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, shaderStages, indirectStride, pipelineLayout, tokenCount, pTokens . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80833–80836

```
80835 Возвращает std::tie( sType, pNext, flags, shaderStages, indirectStride, pipelineLayout, tokenCount, pTokens )
```

<a id="sym-1965291"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80840 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator <=>(IndirectCommandsLayoutCreateInfoEXT const &) const
```

Явное объявление · строки 80840–80840

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965292"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80842 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator ==(IndirectCommandsLayoutCreateInfoEXT const & rhs) const
```

AST · строки 80842–80851

```
80844 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
80845   Возвращает this->reflect() == rhs.reflect()
80846   Ветка препроцессора — # else
80847     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( shaderStages == rhs.shaderStages ) && ( indirectStride == rhs.indirectStride ) && ( pipelineLayout == rhs.pipelineLayout ) && ( tokenCount == rhs.tokenCount ) && ( pTokens == rhs.pTokens )
```

<a id="sym-1965293"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80853 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT::operator !=(IndirectCommandsLayoutCreateInfoEXT const & rhs) const
```

AST · строки 80853–80856

```
80855 Возвращает !operator==( rhs )
```

<a id="sym-1965294"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80894 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV(IndirectCommandsTokenTypeNV tokenType_=IndirectCommandsTokenTypeNV::eShaderGroup,uint32_t stream_={},uint32_t offset_={},uint32_t vertexBindingUnit_={},Bool32 vertexDynamicStride_={},PipelineLayout pushconstantPipelineLayout_={},ShaderStageFlags pushconstantShaderStageFlags_={},uint32_t pushconstantOffset_={},uint32_t pushconstantSize_={},IndirectStateFlagsNV indirectStateFlags_={},uint32_t indexTypeCount_={},const IndexType * pIndexTypes_={},const uint32_t * pIndexTypeValues_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 80894–80923

```
80922 Пустое тело функции.
```

<a id="sym-1965295"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80925 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV(IndirectCommandsLayoutTokenNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965296"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80927 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV(VkIndirectCommandsLayoutTokenNV const & rhs)
```

AST · строки 80927–80930

```
80928 Инициализирует — : IndirectCommandsLayoutTokenNV( *reinterpret_cast<IndirectCommandsLayoutTokenNV const *>( &rhs ) )
80929 Пустое тело функции.
```

<a id="sym-1965297"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80933 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV(IndirectCommandsTokenTypeNV tokenType_,uint32_t stream_,uint32_t offset_,uint32_t vertexBindingUnit_,Bool32 vertexDynamicStride_,PipelineLayout pushconstantPipelineLayout_,ShaderStageFlags pushconstantShaderStageFlags_,uint32_t pushconstantOffset_,uint32_t pushconstantSize_,IndirectStateFlagsNV indirectStateFlags_,ArrayProxyNoTemporaries<const IndexType> const & indexTypes_,ArrayProxyNoTemporaries<const uint32_t> const & indexTypeValues_={},const void * pNext_=nullptr)
```

AST · строки 80933–80970

```
80946 Инициализирует — : pNext( pNext_ ) , tokenType( tokenType_ ) , stream( stream_ ) , offset( offset_ ) , vertexBindingUnit( vertexBindingUnit_ ) , vertexDynamicStride( vertexDynamicStride_ ) , pushconstantPipelineLayout( pushconstantPipelineLayout_ ) , pushconstantShaderStageFlags( pushconstantShaderStageFlags_ ) , pushconstantOffset( pushconstantOffset_ ) , pushconstantSize( pushconstantSize_ ) , indirectStateFlags( indirectStateFlags_ ) , indexTypeCount( static_cast<uint32_t>( indexTypes_.size() ) ) , pIndexTypes( indexTypes_.data() ) , pIndexTypeValues( indexTypeValues_.data() )
80961 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
80962   Вызывает VULKAN_HPP_ASSERT( indexTypes_.size() == indexTypeValues_.size() )
80963   Ветка препроцессора — # else
80964     Если ( indexTypes_.size() != indexTypeValues_.size() )
80966       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::IndirectCommandsLayoutTokenNV::IndirectCommandsLayoutTokenNV: indexTypes_.size() != indexTypeValues_.size()" );
```

<a id="sym-1965298"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80973 · prototype

```
IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator =(IndirectCommandsLayoutTokenNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965299"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80976 · function

```
IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator =(VkIndirectCommandsLayoutTokenNV const & rhs)
```

Границы Ctags · строки 80976–80980

```
80978 Записывает в *this значение *reinterpret_cast<IndirectCommandsLayoutTokenNV const *>( &rhs )
80979 Возвращает *this
```

<a id="sym-1965300"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80983 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 80983–80987

```
80985 Записывает в pNext значение pNext_
80986 Возвращает *this
```

<a id="sym-1965301"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80989 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 80989–80993

```
80991 Записывает в pNext значение pNext_
80992 Возвращает std::move( *this )
```

<a id="sym-1965302"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setTokenType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80995 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setTokenType(IndirectCommandsTokenTypeNV tokenType_)
```

Границы Ctags · строки 80995–80999

```
80997 Записывает в tokenType значение tokenType_
80998 Возвращает *this
```

<a id="sym-1965303"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setTokenType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81001 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setTokenType(IndirectCommandsTokenTypeNV tokenType_)
```

Границы Ctags · строки 81001–81005

```
81003 Записывает в tokenType значение tokenType_
81004 Возвращает std::move( *this )
```

<a id="sym-1965304"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setStream

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81007 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setStream(uint32_t stream_)
```

Границы Ctags · строки 81007–81011

```
81009 Записывает в stream значение stream_
81010 Возвращает *this
```

<a id="sym-1965305"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setStream

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81013 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setStream(uint32_t stream_)
```

Границы Ctags · строки 81013–81017

```
81015 Записывает в stream значение stream_
81016 Возвращает std::move( *this )
```

<a id="sym-1965306"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81019 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setOffset(uint32_t offset_)
```

Границы Ctags · строки 81019–81023

```
81021 Записывает в offset значение offset_
81022 Возвращает *this
```

<a id="sym-1965307"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81025 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setOffset(uint32_t offset_)
```

Границы Ctags · строки 81025–81029

```
81027 Записывает в offset значение offset_
81028 Возвращает std::move( *this )
```

<a id="sym-1965308"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexBindingUnit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81031 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexBindingUnit(uint32_t vertexBindingUnit_)
```

Границы Ctags · строки 81031–81035

```
81033 Записывает в vertexBindingUnit значение vertexBindingUnit_
81034 Возвращает *this
```

<a id="sym-1965309"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexBindingUnit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81037 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexBindingUnit(uint32_t vertexBindingUnit_)
```

Границы Ctags · строки 81037–81041

```
81039 Записывает в vertexBindingUnit значение vertexBindingUnit_
81040 Возвращает std::move( *this )
```

<a id="sym-1965310"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexDynamicStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81043 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexDynamicStride(Bool32 vertexDynamicStride_)
```

Границы Ctags · строки 81043–81047

```
81045 Записывает в vertexDynamicStride значение vertexDynamicStride_
81046 Возвращает *this
```

<a id="sym-1965311"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexDynamicStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81049 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setVertexDynamicStride(Bool32 vertexDynamicStride_)
```

Границы Ctags · строки 81049–81053

```
81051 Записывает в vertexDynamicStride значение vertexDynamicStride_
81052 Возвращает std::move( *this )
```

<a id="sym-1965312"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81055 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantPipelineLayout(PipelineLayout pushconstantPipelineLayout_)
```

Границы Ctags · строки 81055–81059

```
81057 Записывает в pushconstantPipelineLayout значение pushconstantPipelineLayout_
81058 Возвращает *this
```

<a id="sym-1965313"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81061 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantPipelineLayout(PipelineLayout pushconstantPipelineLayout_)
```

Границы Ctags · строки 81061–81065

```
81063 Записывает в pushconstantPipelineLayout значение pushconstantPipelineLayout_
81064 Возвращает std::move( *this )
```

<a id="sym-1965314"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantShaderStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81067 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantShaderStageFlags(ShaderStageFlags pushconstantShaderStageFlags_)
```

Границы Ctags · строки 81067–81072

```
81070 Записывает в pushconstantShaderStageFlags значение pushconstantShaderStageFlags_
81071 Возвращает *this
```

<a id="sym-1965315"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantShaderStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81074 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantShaderStageFlags(ShaderStageFlags pushconstantShaderStageFlags_)
```

Границы Ctags · строки 81074–81079

```
81077 Записывает в pushconstantShaderStageFlags значение pushconstantShaderStageFlags_
81078 Возвращает std::move( *this )
```

<a id="sym-1965316"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81081 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantOffset(uint32_t pushconstantOffset_)
```

Границы Ctags · строки 81081–81085

```
81083 Записывает в pushconstantOffset значение pushconstantOffset_
81084 Возвращает *this
```

<a id="sym-1965317"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81087 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantOffset(uint32_t pushconstantOffset_)
```

Границы Ctags · строки 81087–81091

```
81089 Записывает в pushconstantOffset значение pushconstantOffset_
81090 Возвращает std::move( *this )
```

<a id="sym-1965318"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81093 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantSize(uint32_t pushconstantSize_)
```

Границы Ctags · строки 81093–81097

```
81095 Записывает в pushconstantSize значение pushconstantSize_
81096 Возвращает *this
```

<a id="sym-1965319"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81099 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPushconstantSize(uint32_t pushconstantSize_)
```

Границы Ctags · строки 81099–81103

```
81101 Записывает в pushconstantSize значение pushconstantSize_
81102 Возвращает std::move( *this )
```

<a id="sym-1965320"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndirectStateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81105 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndirectStateFlags(IndirectStateFlagsNV indirectStateFlags_)
```

Границы Ctags · строки 81105–81109

```
81107 Записывает в indirectStateFlags значение indirectStateFlags_
81108 Возвращает *this
```

<a id="sym-1965321"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndirectStateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81111 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndirectStateFlags(IndirectStateFlagsNV indirectStateFlags_)
```

Границы Ctags · строки 81111–81115

```
81113 Записывает в indirectStateFlags значение indirectStateFlags_
81114 Возвращает std::move( *this )
```

<a id="sym-1965322"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81117 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypeCount(uint32_t indexTypeCount_)
```

Границы Ctags · строки 81117–81121

```
81119 Записывает в indexTypeCount значение indexTypeCount_
81120 Возвращает *this
```

<a id="sym-1965323"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81123 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypeCount(uint32_t indexTypeCount_)
```

Границы Ctags · строки 81123–81127

```
81125 Записывает в indexTypeCount значение indexTypeCount_
81126 Возвращает std::move( *this )
```

<a id="sym-1965324"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81129 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypes(const IndexType * pIndexTypes_)
```

Границы Ctags · строки 81129–81133

```
81131 Записывает в pIndexTypes значение pIndexTypes_
81132 Возвращает *this
```

<a id="sym-1965325"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81135 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypes(const IndexType * pIndexTypes_)
```

Границы Ctags · строки 81135–81139

```
81137 Записывает в pIndexTypes значение pIndexTypes_
81138 Возвращает std::move( *this )
```

<a id="sym-1965326"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81142 · function

```
IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypes(ArrayProxyNoTemporaries<const IndexType> const & indexTypes_)
```

Границы Ctags · строки 81142–81147

```
81144 Записывает в indexTypeCount значение static_cast<uint32_t>( indexTypes_.size() )
81145 Записывает в pIndexTypes значение indexTypes_.data()
81146 Возвращает *this
```

<a id="sym-1965327"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypeValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81150 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypeValues(const uint32_t * pIndexTypeValues_)
```

Границы Ctags · строки 81150–81154

```
81152 Записывает в pIndexTypeValues значение pIndexTypeValues_
81153 Возвращает *this
```

<a id="sym-1965328"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypeValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81156 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setPIndexTypeValues(const uint32_t * pIndexTypeValues_)
```

Границы Ctags · строки 81156–81160

```
81158 Записывает в pIndexTypeValues значение pIndexTypeValues_
81159 Возвращает std::move( *this )
```

<a id="sym-1965329"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypeValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81163 · function

```
IndirectCommandsLayoutTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::setIndexTypeValues(ArrayProxyNoTemporaries<const uint32_t> const & indexTypeValues_)
```

Границы Ctags · строки 81163–81168

```
81165 Записывает в indexTypeCount значение static_cast<uint32_t>( indexTypeValues_.size() )
81166 Записывает в pIndexTypeValues значение indexTypeValues_.data()
81167 Возвращает *this
```

<a id="sym-1965330"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81172 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV const&() const
```

Границы Ctags · строки 81172–81175

```
81174 Возвращает *reinterpret_cast<const VkIndirectCommandsLayoutTokenNV *>( this )
```

<a id="sym-1965331"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81177 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV&()
```

Границы Ctags · строки 81177–81180

```
81179 Возвращает *reinterpret_cast<VkIndirectCommandsLayoutTokenNV *>( this )
```

<a id="sym-1965332"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81182 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV const*() const
```

Границы Ctags · строки 81182–81185

```
81184 Возвращает reinterpret_cast<const VkIndirectCommandsLayoutTokenNV *>( this )
```

<a id="sym-1965333"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81187 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator VkIndirectCommandsLayoutTokenNV*()
```

Границы Ctags · строки 81187–81190

```
81189 Возвращает reinterpret_cast<VkIndirectCommandsLayoutTokenNV *>( this )
```

<a id="sym-1965334"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81208 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tokenType, stream, offset, vertexBindingUnit, vertexDynamicStride, pushconstantPipelineLayout, pushconstantShaderStageFlags, pushconstantOffset, pushconstantSize, indirectStateFlags, indexTypeCount, pIndexTypes, pIndexTypeValues . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81208–81225

```
81210 Возвращает std::tie( sType, pNext, tokenType, stream, offset, vertexBindingUnit, vertexDynamicStride, pushconstantPipelineLayout, pushconstantShaderStageFlags, pushconstantOffset, pushconstantSize, indirectStateFlags, indexTypeCount, pIndexTypes, pIndexTypeValues )
```

<a id="sym-1965335"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81229 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator <=>(IndirectCommandsLayoutTokenNV const &) const
```

Явное объявление · строки 81229–81229

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965336"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81231 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator ==(IndirectCommandsLayoutTokenNV const & rhs) const
```

AST · строки 81231–81243

```
81233 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
81234   Возвращает this->reflect() == rhs.reflect()
81235   Ветка препроцессора — # else
81236     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tokenType == rhs.tokenType ) && ( stream == rhs.stream ) && ( offset == rhs.offset ) && ( vertexBindingUnit == rhs.vertexBindingUnit ) && ( vertexDynamicStride == rhs.vertexDynamicStride ) && ( pushconstantPipelineLayout == rhs.pushconstantPipelineLayout ) && ( pushconstantShaderStageFlags == rhs.pushconstantShaderStageFlags ) && ( pushconstantOffset == rhs.pushconstantOffset ) && ( pushconstantSize == rhs.pushconstantSize ) && ( indirectStateFlags == rhs.indirectStateFlags ) && ( indexTypeCount == rhs.indexTypeCount ) && ( pIndexTypes == rhs.pIndexTypes ) && ( pIndexTypeValues == rhs.pIndexTypeValues )
```

<a id="sym-1965337"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81245 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV::operator !=(IndirectCommandsLayoutTokenNV const & rhs) const
```

AST · строки 81245–81248

```
81247 Возвращает !operator==( rhs )
```

<a id="sym-1965338"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81293 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV(IndirectCommandsLayoutUsageFlagsNV flags_={},PipelineBindPoint pipelineBindPoint_=PipelineBindPoint::eGraphics,uint32_t tokenCount_={},const IndirectCommandsLayoutTokenNV * pTokens_={},uint32_t streamCount_={},const uint32_t * pStreamStrides_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 81293–81308

```
81307 Пустое тело функции.
```

<a id="sym-1965339"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81310 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV(IndirectCommandsLayoutCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965340"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81312 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV(VkIndirectCommandsLayoutCreateInfoNV const & rhs)
```

AST · строки 81312–81315

```
81313 Инициализирует — : IndirectCommandsLayoutCreateInfoNV( *reinterpret_cast<IndirectCommandsLayoutCreateInfoNV const *>( &rhs ) )
81314 Пустое тело функции.
```

<a id="sym-1965341"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81318 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::IndirectCommandsLayoutCreateInfoNV(IndirectCommandsLayoutUsageFlagsNV flags_,PipelineBindPoint pipelineBindPoint_,ArrayProxyNoTemporaries<const IndirectCommandsLayoutTokenNV> const & tokens_,ArrayProxyNoTemporaries<const uint32_t> const & streamStrides_={},const void * pNext_=nullptr)
```

AST · строки 81318–81331

```
81323 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , pipelineBindPoint( pipelineBindPoint_ ) , tokenCount( static_cast<uint32_t>( tokens_.size() ) ) , pTokens( tokens_.data() ) , streamCount( static_cast<uint32_t>( streamStrides_.size() ) ) , pStreamStrides( streamStrides_.data() )
81330 Пустое тело функции.
```

<a id="sym-1965342"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81334 · prototype

```
IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator =(IndirectCommandsLayoutCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965343"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81337 · function

```
IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator =(VkIndirectCommandsLayoutCreateInfoNV const & rhs)
```

Границы Ctags · строки 81337–81341

```
81339 Записывает в *this значение *reinterpret_cast<IndirectCommandsLayoutCreateInfoNV const *>( &rhs )
81340 Возвращает *this
```

<a id="sym-1965344"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81344 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 81344–81348

```
81346 Записывает в pNext значение pNext_
81347 Возвращает *this
```

<a id="sym-1965345"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81350 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 81350–81354

```
81352 Записывает в pNext значение pNext_
81353 Возвращает std::move( *this )
```

<a id="sym-1965346"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81356 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setFlags(IndirectCommandsLayoutUsageFlagsNV flags_)
```

Границы Ctags · строки 81356–81360

```
81358 Записывает в flags значение flags_
81359 Возвращает *this
```

<a id="sym-1965347"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81362 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setFlags(IndirectCommandsLayoutUsageFlagsNV flags_)
```

Границы Ctags · строки 81362–81366

```
81364 Записывает в flags значение flags_
81365 Возвращает std::move( *this )
```

<a id="sym-1965348"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81368 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 81368–81372

```
81370 Записывает в pipelineBindPoint значение pipelineBindPoint_
81371 Возвращает *this
```

<a id="sym-1965349"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81374 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 81374–81378

```
81376 Записывает в pipelineBindPoint значение pipelineBindPoint_
81377 Возвращает std::move( *this )
```

<a id="sym-1965350"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setTokenCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81380 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setTokenCount(uint32_t tokenCount_)
```

Границы Ctags · строки 81380–81384

```
81382 Записывает в tokenCount значение tokenCount_
81383 Возвращает *this
```

<a id="sym-1965351"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setTokenCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81386 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setTokenCount(uint32_t tokenCount_)
```

Границы Ctags · строки 81386–81390

```
81388 Записывает в tokenCount значение tokenCount_
81389 Возвращает std::move( *this )
```

<a id="sym-1965352"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPTokens

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81392 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPTokens(const IndirectCommandsLayoutTokenNV * pTokens_)
```

Границы Ctags · строки 81392–81396

```
81394 Записывает в pTokens значение pTokens_
81395 Возвращает *this
```

<a id="sym-1965353"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPTokens

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81398 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPTokens(const IndirectCommandsLayoutTokenNV * pTokens_)
```

Границы Ctags · строки 81398–81402

```
81400 Записывает в pTokens значение pTokens_
81401 Возвращает std::move( *this )
```

<a id="sym-1965354"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setTokens

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81405 · function

```
IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setTokens(ArrayProxyNoTemporaries<const IndirectCommandsLayoutTokenNV> const & tokens_)
```

Границы Ctags · строки 81405–81410

```
81407 Записывает в tokenCount значение static_cast<uint32_t>( tokens_.size() )
81408 Записывает в pTokens значение tokens_.data()
81409 Возвращает *this
```

<a id="sym-1965355"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setStreamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81413 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setStreamCount(uint32_t streamCount_)
```

Границы Ctags · строки 81413–81417

```
81415 Записывает в streamCount значение streamCount_
81416 Возвращает *this
```

<a id="sym-1965356"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setStreamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81419 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setStreamCount(uint32_t streamCount_)
```

Границы Ctags · строки 81419–81423

```
81421 Записывает в streamCount значение streamCount_
81422 Возвращает std::move( *this )
```

<a id="sym-1965357"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPStreamStrides

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81425 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPStreamStrides(const uint32_t * pStreamStrides_)
```

Границы Ctags · строки 81425–81429

```
81427 Записывает в pStreamStrides значение pStreamStrides_
81428 Возвращает *this
```

<a id="sym-1965358"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPStreamStrides

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81431 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutCreateInfoNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setPStreamStrides(const uint32_t * pStreamStrides_)
```

Границы Ctags · строки 81431–81435

```
81433 Записывает в pStreamStrides значение pStreamStrides_
81434 Возвращает std::move( *this )
```

<a id="sym-1965359"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setStreamStrides

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81438 · function

```
IndirectCommandsLayoutCreateInfoNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::setStreamStrides(ArrayProxyNoTemporaries<const uint32_t> const & streamStrides_)
```

Границы Ctags · строки 81438–81443

```
81440 Записывает в streamCount значение static_cast<uint32_t>( streamStrides_.size() )
81441 Записывает в pStreamStrides значение streamStrides_.data()
81442 Возвращает *this
```

<a id="sym-1965360"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81447 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV const&() const
```

Границы Ctags · строки 81447–81450

```
81449 Возвращает *reinterpret_cast<const VkIndirectCommandsLayoutCreateInfoNV *>( this )
```

<a id="sym-1965361"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81452 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV&()
```

Границы Ctags · строки 81452–81455

```
81454 Возвращает *reinterpret_cast<VkIndirectCommandsLayoutCreateInfoNV *>( this )
```

<a id="sym-1965362"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81457 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV const*() const
```

Границы Ctags · строки 81457–81460

```
81459 Возвращает reinterpret_cast<const VkIndirectCommandsLayoutCreateInfoNV *>( this )
```

<a id="sym-1965363"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81462 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator VkIndirectCommandsLayoutCreateInfoNV*()
```

Границы Ctags · строки 81462–81465

```
81464 Возвращает reinterpret_cast<VkIndirectCommandsLayoutCreateInfoNV *>( this )
```

<a id="sym-1965364"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81476 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pipelineBindPoint, tokenCount, pTokens, streamCount, pStreamStrides . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81476–81479

```
81478 Возвращает std::tie( sType, pNext, flags, pipelineBindPoint, tokenCount, pTokens, streamCount, pStreamStrides )
```

<a id="sym-1965365"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81483 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator <=>(IndirectCommandsLayoutCreateInfoNV const &) const
```

Явное объявление · строки 81483–81483

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965366"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81485 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator ==(IndirectCommandsLayoutCreateInfoNV const & rhs) const
```

AST · строки 81485–81493

```
81487 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
81488   Возвращает this->reflect() == rhs.reflect()
81489   Ветка препроцессора — # else
81490     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( pipelineBindPoint == rhs.pipelineBindPoint ) && ( tokenCount == rhs.tokenCount ) && ( pTokens == rhs.pTokens ) && ( streamCount == rhs.streamCount ) && ( pStreamStrides == rhs.pStreamStrides )
```

<a id="sym-1965367"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81495 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV::operator !=(IndirectCommandsLayoutCreateInfoNV const & rhs) const
```

AST · строки 81495–81498

```
81497 Возвращает !operator==( rhs )
```

<a id="sym-1965368"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::IndirectCommandsLayoutPushDataTokenNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81537 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::IndirectCommandsLayoutPushDataTokenNV(uint32_t pushDataOffset_={},uint32_t pushDataSize_={},const void * pNext_=nullptr)
```

AST · строки 81537–81542

```
81538 Инициализирует — : pNext{ pNext_ } , pushDataOffset{ pushDataOffset_ } , pushDataSize{ pushDataSize_ }
81541 Пустое тело функции.
```

<a id="sym-1965369"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::IndirectCommandsLayoutPushDataTokenNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81544 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::IndirectCommandsLayoutPushDataTokenNV(IndirectCommandsLayoutPushDataTokenNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965370"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::IndirectCommandsLayoutPushDataTokenNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81546 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::IndirectCommandsLayoutPushDataTokenNV(VkIndirectCommandsLayoutPushDataTokenNV const & rhs)
```

AST · строки 81546–81549

```
81547 Инициализирует — : IndirectCommandsLayoutPushDataTokenNV( *reinterpret_cast<IndirectCommandsLayoutPushDataTokenNV const *>( &rhs ) )
81548 Пустое тело функции.
```

<a id="sym-1965371"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81551 · prototype

```
IndirectCommandsLayoutPushDataTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator =(IndirectCommandsLayoutPushDataTokenNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965372"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81554 · function

```
IndirectCommandsLayoutPushDataTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator =(VkIndirectCommandsLayoutPushDataTokenNV const & rhs)
```

Границы Ctags · строки 81554–81558

```
81556 Записывает в *this значение *reinterpret_cast<IndirectCommandsLayoutPushDataTokenNV const *>( &rhs )
81557 Возвращает *this
```

<a id="sym-1965373"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81561 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutPushDataTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 81561–81565

```
81563 Записывает в pNext значение pNext_
81564 Возвращает *this
```

<a id="sym-1965374"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81567 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutPushDataTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 81567–81571

```
81569 Записывает в pNext значение pNext_
81570 Возвращает std::move( *this )
```

<a id="sym-1965375"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81573 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutPushDataTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataOffset(uint32_t pushDataOffset_)
```

Границы Ctags · строки 81573–81577

```
81575 Записывает в pushDataOffset значение pushDataOffset_
81576 Возвращает *this
```

<a id="sym-1965376"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81579 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutPushDataTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataOffset(uint32_t pushDataOffset_)
```

Границы Ctags · строки 81579–81583

```
81581 Записывает в pushDataOffset значение pushDataOffset_
81582 Возвращает std::move( *this )
```

<a id="sym-1965377"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81585 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutPushDataTokenNV & VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataSize(uint32_t pushDataSize_)
```

Границы Ctags · строки 81585–81589

```
81587 Записывает в pushDataSize значение pushDataSize_
81588 Возвращает *this
```

<a id="sym-1965378"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81591 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsLayoutPushDataTokenNV && VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::setPushDataSize(uint32_t pushDataSize_)
```

Границы Ctags · строки 81591–81595

```
81593 Записывает в pushDataSize значение pushDataSize_
81594 Возвращает std::move( *this )
```

<a id="sym-1965379"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81598 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV const&() const
```

Границы Ctags · строки 81598–81601

```
81600 Возвращает *reinterpret_cast<const VkIndirectCommandsLayoutPushDataTokenNV *>( this )
```

<a id="sym-1965380"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81603 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV&()
```

Границы Ctags · строки 81603–81606

```
81605 Возвращает *reinterpret_cast<VkIndirectCommandsLayoutPushDataTokenNV *>( this )
```

<a id="sym-1965381"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81608 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV const*() const
```

Границы Ctags · строки 81608–81611

```
81610 Возвращает reinterpret_cast<const VkIndirectCommandsLayoutPushDataTokenNV *>( this )
```

<a id="sym-1965382"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81613 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator VkIndirectCommandsLayoutPushDataTokenNV*()
```

Границы Ctags · строки 81613–81616

```
81615 Возвращает reinterpret_cast<VkIndirectCommandsLayoutPushDataTokenNV *>( this )
```

<a id="sym-1965383"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81619 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pushDataOffset, pushDataSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81619–81622

```
81621 Возвращает std::tie( sType, pNext, pushDataOffset, pushDataSize )
```

<a id="sym-1965384"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81626 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator <=>(IndirectCommandsLayoutPushDataTokenNV const &) const
```

Явное объявление · строки 81626–81626

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965385"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81628 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator ==(IndirectCommandsLayoutPushDataTokenNV const & rhs) const
```

AST · строки 81628–81635

```
81630 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
81631   Возвращает this->reflect() == rhs.reflect()
81632   Ветка препроцессора — # else
81633     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pushDataOffset == rhs.pushDataOffset ) && ( pushDataSize == rhs.pushDataSize )
```

<a id="sym-1965386"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81637 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV::operator !=(IndirectCommandsLayoutPushDataTokenNV const & rhs) const
```

AST · строки 81637–81640

```
81639 Возвращает !operator==( rhs )
```

<a id="sym-1965387"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::IndirectExecutionSetPipelineInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81675 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::IndirectExecutionSetPipelineInfoEXT(Pipeline initialPipeline_={},uint32_t maxPipelineCount_={},const void * pNext_=nullptr)
```

AST · строки 81675–81680

```
81676 Инициализирует — : pNext{ pNext_ } , initialPipeline{ initialPipeline_ } , maxPipelineCount{ maxPipelineCount_ }
81679 Пустое тело функции.
```

<a id="sym-1965388"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::IndirectExecutionSetPipelineInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81682 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::IndirectExecutionSetPipelineInfoEXT(IndirectExecutionSetPipelineInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965389"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::IndirectExecutionSetPipelineInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81684 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::IndirectExecutionSetPipelineInfoEXT(VkIndirectExecutionSetPipelineInfoEXT const & rhs)
```

AST · строки 81684–81687

```
81685 Инициализирует — : IndirectExecutionSetPipelineInfoEXT( *reinterpret_cast<IndirectExecutionSetPipelineInfoEXT const *>( &rhs ) )
81686 Пустое тело функции.
```

<a id="sym-1965390"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81689 · prototype

```
IndirectExecutionSetPipelineInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator =(IndirectExecutionSetPipelineInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965391"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81692 · function

```
IndirectExecutionSetPipelineInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator =(VkIndirectExecutionSetPipelineInfoEXT const & rhs)
```

Границы Ctags · строки 81692–81696

```
81694 Записывает в *this значение *reinterpret_cast<IndirectExecutionSetPipelineInfoEXT const *>( &rhs )
81695 Возвращает *this
```

<a id="sym-1965392"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81699 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetPipelineInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 81699–81703

```
81701 Записывает в pNext значение pNext_
81702 Возвращает *this
```

<a id="sym-1965393"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81705 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetPipelineInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 81705–81709

```
81707 Записывает в pNext значение pNext_
81708 Возвращает std::move( *this )
```

<a id="sym-1965394"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setInitialPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81711 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetPipelineInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setInitialPipeline(Pipeline initialPipeline_)
```

Границы Ctags · строки 81711–81715

```
81713 Записывает в initialPipeline значение initialPipeline_
81714 Возвращает *this
```

<a id="sym-1965395"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setInitialPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81717 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetPipelineInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setInitialPipeline(Pipeline initialPipeline_)
```

Границы Ctags · строки 81717–81721

```
81719 Записывает в initialPipeline значение initialPipeline_
81720 Возвращает std::move( *this )
```

<a id="sym-1965396"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setMaxPipelineCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81723 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetPipelineInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setMaxPipelineCount(uint32_t maxPipelineCount_)
```

Границы Ctags · строки 81723–81727

```
81725 Записывает в maxPipelineCount значение maxPipelineCount_
81726 Возвращает *this
```

<a id="sym-1965397"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setMaxPipelineCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81729 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetPipelineInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::setMaxPipelineCount(uint32_t maxPipelineCount_)
```

Границы Ctags · строки 81729–81733

```
81731 Записывает в maxPipelineCount значение maxPipelineCount_
81732 Возвращает std::move( *this )
```

<a id="sym-1965398"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81736 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT const&() const
```

Границы Ctags · строки 81736–81739

```
81738 Возвращает *reinterpret_cast<const VkIndirectExecutionSetPipelineInfoEXT *>( this )
```

<a id="sym-1965399"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81741 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT&()
```

Границы Ctags · строки 81741–81744

```
81743 Возвращает *reinterpret_cast<VkIndirectExecutionSetPipelineInfoEXT *>( this )
```

<a id="sym-1965400"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81746 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT const*() const
```

Границы Ctags · строки 81746–81749

```
81748 Возвращает reinterpret_cast<const VkIndirectExecutionSetPipelineInfoEXT *>( this )
```

<a id="sym-1965401"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81751 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator VkIndirectExecutionSetPipelineInfoEXT*()
```

Границы Ctags · строки 81751–81754

```
81753 Возвращает reinterpret_cast<VkIndirectExecutionSetPipelineInfoEXT *>( this )
```

<a id="sym-1965402"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81757 · function

```
std::tuple<StructureType const &,const void * const &,Pipeline const &,uint32_t const &> VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, initialPipeline, maxPipelineCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81757–81760

```
81759 Возвращает std::tie( sType, pNext, initialPipeline, maxPipelineCount )
```

<a id="sym-1965403"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81764 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator <=>(IndirectExecutionSetPipelineInfoEXT const &) const
```

Явное объявление · строки 81764–81764

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965404"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81766 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator ==(IndirectExecutionSetPipelineInfoEXT const & rhs) const
```

AST · строки 81766–81773

```
81768 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
81769   Возвращает this->reflect() == rhs.reflect()
81770   Ветка препроцессора — # else
81771     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( initialPipeline == rhs.initialPipeline ) && ( maxPipelineCount == rhs.maxPipelineCount )
```

<a id="sym-1965405"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81775 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT::operator !=(IndirectExecutionSetPipelineInfoEXT const & rhs) const
```

AST · строки 81775–81778

```
81777 Возвращает !operator==( rhs )
```

<a id="sym-1965406"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81812 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT(uint32_t setLayoutCount_={},const DescriptorSetLayout * pSetLayouts_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 81812–81819

```
81818 Пустое тело функции.
```

<a id="sym-1965407"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81821 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT(IndirectExecutionSetShaderLayoutInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965408"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81823 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT(VkIndirectExecutionSetShaderLayoutInfoEXT const & rhs)
```

AST · строки 81823–81826

```
81824 Инициализирует — : IndirectExecutionSetShaderLayoutInfoEXT( *reinterpret_cast<IndirectExecutionSetShaderLayoutInfoEXT const *>( &rhs ) )
81825 Пустое тело функции.
```

<a id="sym-1965409"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81829 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::IndirectExecutionSetShaderLayoutInfoEXT(ArrayProxyNoTemporaries<const DescriptorSetLayout> const & setLayouts_,const void * pNext_=nullptr)
```

AST · строки 81829–81832

```
81830 Инициализирует — : pNext( pNext_ ), setLayoutCount( static_cast<uint32_t>( setLayouts_.size() ) ), pSetLayouts( setLayouts_.data() )
81831 Пустое тело функции.
```

<a id="sym-1965410"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81835 · prototype

```
IndirectExecutionSetShaderLayoutInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator =(IndirectExecutionSetShaderLayoutInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965411"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81838 · function

```
IndirectExecutionSetShaderLayoutInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator =(VkIndirectExecutionSetShaderLayoutInfoEXT const & rhs)
```

Границы Ctags · строки 81838–81842

```
81840 Записывает в *this значение *reinterpret_cast<IndirectExecutionSetShaderLayoutInfoEXT const *>( &rhs )
81841 Возвращает *this
```

<a id="sym-1965412"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81845 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderLayoutInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 81845–81849

```
81847 Записывает в pNext значение pNext_
81848 Возвращает *this
```

<a id="sym-1965413"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81851 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderLayoutInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 81851–81855

```
81853 Записывает в pNext значение pNext_
81854 Возвращает std::move( *this )
```

<a id="sym-1965414"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setSetLayoutCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81857 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderLayoutInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setSetLayoutCount(uint32_t setLayoutCount_)
```

Границы Ctags · строки 81857–81861

```
81859 Записывает в setLayoutCount значение setLayoutCount_
81860 Возвращает *this
```

<a id="sym-1965415"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setSetLayoutCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81863 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderLayoutInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setSetLayoutCount(uint32_t setLayoutCount_)
```

Границы Ctags · строки 81863–81867

```
81865 Записывает в setLayoutCount значение setLayoutCount_
81866 Возвращает std::move( *this )
```

<a id="sym-1965416"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPSetLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81869 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderLayoutInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPSetLayouts(const DescriptorSetLayout * pSetLayouts_)
```

Границы Ctags · строки 81869–81873

```
81871 Записывает в pSetLayouts значение pSetLayouts_
81872 Возвращает *this
```

<a id="sym-1965417"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPSetLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81875 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderLayoutInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setPSetLayouts(const DescriptorSetLayout * pSetLayouts_)
```

Границы Ctags · строки 81875–81879

```
81877 Записывает в pSetLayouts значение pSetLayouts_
81878 Возвращает std::move( *this )
```

<a id="sym-1965418"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setSetLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81882 · function

```
IndirectExecutionSetShaderLayoutInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::setSetLayouts(ArrayProxyNoTemporaries<const DescriptorSetLayout> const & setLayouts_)
```

Границы Ctags · строки 81882–81887

```
81884 Записывает в setLayoutCount значение static_cast<uint32_t>( setLayouts_.size() )
81885 Записывает в pSetLayouts значение setLayouts_.data()
81886 Возвращает *this
```

<a id="sym-1965419"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81891 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT const&() const
```

Границы Ctags · строки 81891–81894

```
81893 Возвращает *reinterpret_cast<const VkIndirectExecutionSetShaderLayoutInfoEXT *>( this )
```

<a id="sym-1965420"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81896 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT&()
```

Границы Ctags · строки 81896–81899

```
81898 Возвращает *reinterpret_cast<VkIndirectExecutionSetShaderLayoutInfoEXT *>( this )
```

<a id="sym-1965421"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81901 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT const*() const
```

Границы Ctags · строки 81901–81904

```
81903 Возвращает reinterpret_cast<const VkIndirectExecutionSetShaderLayoutInfoEXT *>( this )
```

<a id="sym-1965422"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81906 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator VkIndirectExecutionSetShaderLayoutInfoEXT*()
```

Границы Ctags · строки 81906–81909

```
81908 Возвращает reinterpret_cast<VkIndirectExecutionSetShaderLayoutInfoEXT *>( this )
```

<a id="sym-1965423"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81912 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const DescriptorSetLayout * const &> VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, setLayoutCount, pSetLayouts . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81912–81915

```
81914 Возвращает std::tie( sType, pNext, setLayoutCount, pSetLayouts )
```

<a id="sym-1965424"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81919 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator <=>(IndirectExecutionSetShaderLayoutInfoEXT const &) const
```

Явное объявление · строки 81919–81919

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965425"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81921 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator ==(IndirectExecutionSetShaderLayoutInfoEXT const & rhs) const
```

AST · строки 81921–81928

```
81923 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
81924   Возвращает this->reflect() == rhs.reflect()
81925   Ветка препроцессора — # else
81926     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( setLayoutCount == rhs.setLayoutCount ) && ( pSetLayouts == rhs.pSetLayouts )
```

<a id="sym-1965426"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81930 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT::operator !=(IndirectExecutionSetShaderLayoutInfoEXT const & rhs) const
```

AST · строки 81930–81933

```
81932 Возвращает !operator==( rhs )
```

<a id="sym-1965427"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81967 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT(uint32_t shaderCount_={},const ShaderEXT * pInitialShaders_={},const IndirectExecutionSetShaderLayoutInfoEXT * pSetLayoutInfos_={},uint32_t maxShaderCount_={},uint32_t pushConstantRangeCount_={},const PushConstantRange * pPushConstantRanges_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 81967–81982

```
81981 Пустое тело функции.
```

<a id="sym-1965428"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81984 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT(IndirectExecutionSetShaderInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965429"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81986 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT(VkIndirectExecutionSetShaderInfoEXT const & rhs)
```

AST · строки 81986–81989

```
81987 Инициализирует — : IndirectExecutionSetShaderInfoEXT( *reinterpret_cast<IndirectExecutionSetShaderInfoEXT const *>( &rhs ) )
81988 Пустое тело функции.
```

<a id="sym-1965430"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 81992 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT(ArrayProxyNoTemporaries<const ShaderEXT> const & initialShaders_,ArrayProxyNoTemporaries<const IndirectExecutionSetShaderLayoutInfoEXT> const & setLayoutInfos_={},uint32_t maxShaderCount_={},ArrayProxyNoTemporaries<const PushConstantRange> const & pushConstantRanges_={},const void * pNext_=nullptr)
```

AST · строки 81992–82015

```
81997 Инициализирует — : pNext( pNext_ ) , shaderCount( static_cast<uint32_t>( initialShaders_.size() ) ) , pInitialShaders( initialShaders_.data() ) , pSetLayoutInfos( setLayoutInfos_.data() ) , maxShaderCount( maxShaderCount_ ) , pushConstantRangeCount( static_cast<uint32_t>( pushConstantRanges_.size() ) ) , pPushConstantRanges( pushConstantRanges_.data() )
82005 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
82006   Вызывает VULKAN_HPP_ASSERT( setLayoutInfos_.empty() || ( initialShaders_.size() == setLayoutInfos_.size() ) )
82007   Ветка препроцессора — # else
82008     Если ( !setLayoutInfos_.empty() && ( initialShaders_.size() != setLayoutInfos_.size() ) )
82010       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::IndirectExecutionSetShaderInfoEXT::IndirectExecutionSetShaderInfoEXT: !setLayoutInfos_.empty() && ( initialShaders_.size() != setLayoutInfos_.size() )" );
```

<a id="sym-1965431"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82018 · prototype

```
IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator =(IndirectExecutionSetShaderInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965432"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82021 · function

```
IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator =(VkIndirectExecutionSetShaderInfoEXT const & rhs)
```

Границы Ctags · строки 82021–82025

```
82023 Записывает в *this значение *reinterpret_cast<IndirectExecutionSetShaderInfoEXT const *>( &rhs )
82024 Возвращает *this
```

<a id="sym-1965433"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82028 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 82028–82032

```
82030 Записывает в pNext значение pNext_
82031 Возвращает *this
```

<a id="sym-1965434"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82034 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 82034–82038

```
82036 Записывает в pNext значение pNext_
82037 Возвращает std::move( *this )
```

<a id="sym-1965435"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setShaderCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82040 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setShaderCount(uint32_t shaderCount_)
```

Границы Ctags · строки 82040–82044

```
82042 Записывает в shaderCount значение shaderCount_
82043 Возвращает *this
```

<a id="sym-1965436"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setShaderCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82046 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setShaderCount(uint32_t shaderCount_)
```

Границы Ctags · строки 82046–82050

```
82048 Записывает в shaderCount значение shaderCount_
82049 Возвращает std::move( *this )
```

<a id="sym-1965437"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPInitialShaders

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82052 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPInitialShaders(const ShaderEXT * pInitialShaders_)
```

Границы Ctags · строки 82052–82056

```
82054 Записывает в pInitialShaders значение pInitialShaders_
82055 Возвращает *this
```

<a id="sym-1965438"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPInitialShaders

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82058 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPInitialShaders(const ShaderEXT * pInitialShaders_)
```

Границы Ctags · строки 82058–82062

```
82060 Записывает в pInitialShaders значение pInitialShaders_
82061 Возвращает std::move( *this )
```

<a id="sym-1965439"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setInitialShaders

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82065 · function

```
IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setInitialShaders(ArrayProxyNoTemporaries<const ShaderEXT> const & initialShaders_)
```

Границы Ctags · строки 82065–82070

```
82067 Записывает в shaderCount значение static_cast<uint32_t>( initialShaders_.size() )
82068 Записывает в pInitialShaders значение initialShaders_.data()
82069 Возвращает *this
```

<a id="sym-1965440"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPSetLayoutInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82073 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPSetLayoutInfos(const IndirectExecutionSetShaderLayoutInfoEXT * pSetLayoutInfos_)
```

Границы Ctags · строки 82073–82078

```
82076 Записывает в pSetLayoutInfos значение pSetLayoutInfos_
82077 Возвращает *this
```

<a id="sym-1965441"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPSetLayoutInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82080 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPSetLayoutInfos(const IndirectExecutionSetShaderLayoutInfoEXT * pSetLayoutInfos_)
```

Границы Ctags · строки 82080–82085

```
82083 Записывает в pSetLayoutInfos значение pSetLayoutInfos_
82084 Возвращает std::move( *this )
```

<a id="sym-1965442"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setSetLayoutInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82089 · function

```
IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setSetLayoutInfos(ArrayProxyNoTemporaries<const IndirectExecutionSetShaderLayoutInfoEXT> const & setLayoutInfos_)
```

AST · строки 82089–82094

```
82091 Записывает в shaderCount значение static_cast<uint32_t>( setLayoutInfos_.size() )
82092 Записывает в pSetLayoutInfos значение setLayoutInfos_.data()
82093 Возвращает *this
```

<a id="sym-1965443"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setMaxShaderCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82097 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setMaxShaderCount(uint32_t maxShaderCount_)
```

Границы Ctags · строки 82097–82101

```
82099 Записывает в maxShaderCount значение maxShaderCount_
82100 Возвращает *this
```

<a id="sym-1965444"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setMaxShaderCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82103 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setMaxShaderCount(uint32_t maxShaderCount_)
```

Границы Ctags · строки 82103–82107

```
82105 Записывает в maxShaderCount значение maxShaderCount_
82106 Возвращает std::move( *this )
```

<a id="sym-1965445"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPushConstantRangeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82109 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPushConstantRangeCount(uint32_t pushConstantRangeCount_)
```

Границы Ctags · строки 82109–82113

```
82111 Записывает в pushConstantRangeCount значение pushConstantRangeCount_
82112 Возвращает *this
```

<a id="sym-1965446"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPushConstantRangeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82115 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPushConstantRangeCount(uint32_t pushConstantRangeCount_)
```

Границы Ctags · строки 82115–82119

```
82117 Записывает в pushConstantRangeCount значение pushConstantRangeCount_
82118 Возвращает std::move( *this )
```

<a id="sym-1965447"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPPushConstantRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82121 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPPushConstantRanges(const PushConstantRange * pPushConstantRanges_)
```

Границы Ctags · строки 82121–82125

```
82123 Записывает в pPushConstantRanges значение pPushConstantRanges_
82124 Возвращает *this
```

<a id="sym-1965448"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPPushConstantRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82127 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetShaderInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPPushConstantRanges(const PushConstantRange * pPushConstantRanges_)
```

Границы Ctags · строки 82127–82131

```
82129 Записывает в pPushConstantRanges значение pPushConstantRanges_
82130 Возвращает std::move( *this )
```

<a id="sym-1965449"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPushConstantRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82135 · function

```
IndirectExecutionSetShaderInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::setPushConstantRanges(ArrayProxyNoTemporaries<const PushConstantRange> const & pushConstantRanges_)
```

AST · строки 82135–82140

```
82137 Записывает в pushConstantRangeCount значение static_cast<uint32_t>( pushConstantRanges_.size() )
82138 Записывает в pPushConstantRanges значение pushConstantRanges_.data()
82139 Возвращает *this
```

<a id="sym-1965450"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82144 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT const&() const
```

Границы Ctags · строки 82144–82147

```
82146 Возвращает *reinterpret_cast<const VkIndirectExecutionSetShaderInfoEXT *>( this )
```

<a id="sym-1965451"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82149 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT&()
```

Границы Ctags · строки 82149–82152

```
82151 Возвращает *reinterpret_cast<VkIndirectExecutionSetShaderInfoEXT *>( this )
```

<a id="sym-1965452"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82154 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT const*() const
```

Границы Ctags · строки 82154–82157

```
82156 Возвращает reinterpret_cast<const VkIndirectExecutionSetShaderInfoEXT *>( this )
```

<a id="sym-1965453"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82159 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator VkIndirectExecutionSetShaderInfoEXT*()
```

Границы Ctags · строки 82159–82162

```
82161 Возвращает reinterpret_cast<VkIndirectExecutionSetShaderInfoEXT *>( this )
```

<a id="sym-1965454"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82173 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, shaderCount, pInitialShaders, pSetLayoutInfos, maxShaderCount, pushConstantRangeCount, pPushConstantRanges . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82173–82176

```
82175 Возвращает std::tie( sType, pNext, shaderCount, pInitialShaders, pSetLayoutInfos, maxShaderCount, pushConstantRangeCount, pPushConstantRanges )
```

<a id="sym-1965455"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82180 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator <=>(IndirectExecutionSetShaderInfoEXT const &) const
```

Явное объявление · строки 82180–82180

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965456"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82182 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator ==(IndirectExecutionSetShaderInfoEXT const & rhs) const
```

AST · строки 82182–82191

```
82184 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
82185   Возвращает this->reflect() == rhs.reflect()
82186   Ветка препроцессора — # else
82187     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( shaderCount == rhs.shaderCount ) && ( pInitialShaders == rhs.pInitialShaders ) && ( pSetLayoutInfos == rhs.pSetLayoutInfos ) && ( maxShaderCount == rhs.maxShaderCount ) && ( pushConstantRangeCount == rhs.pushConstantRangeCount ) && ( pPushConstantRanges == rhs.pPushConstantRanges )
```

<a id="sym-1965457"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82193 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT::operator !=(IndirectExecutionSetShaderInfoEXT const & rhs) const
```

AST · строки 82193–82196

```
82195 Возвращает !operator==( rhs )
```

<a id="sym-1965458"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::IndirectExecutionSetInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82229 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::IndirectExecutionSetInfoEXT(const IndirectExecutionSetPipelineInfoEXT * pPipelineInfo_={} )
```

Границы Ctags · строки 82229–82229

```
82229 Пустое тело функции.
```

<a id="sym-1965459"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::IndirectExecutionSetInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82231 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::IndirectExecutionSetInfoEXT(const IndirectExecutionSetShaderInfoEXT * pShaderInfo_)
```

Границы Ctags · строки 82231–82231

```
82231 Пустое тело функции.
```

<a id="sym-1965460"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPPipelineInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82235 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPPipelineInfo(const IndirectExecutionSetPipelineInfoEXT * pPipelineInfo_)
```

Границы Ctags · строки 82235–82239

```
82237 Записывает в pPipelineInfo значение pPipelineInfo_
82238 Возвращает *this
```

<a id="sym-1965461"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPPipelineInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82241 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPPipelineInfo(const IndirectExecutionSetPipelineInfoEXT * pPipelineInfo_)
```

Границы Ctags · строки 82241–82245

```
82243 Записывает в pPipelineInfo значение pPipelineInfo_
82244 Возвращает std::move( *this )
```

<a id="sym-1965462"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPShaderInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82247 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPShaderInfo(const IndirectExecutionSetShaderInfoEXT * pShaderInfo_)
```

Границы Ctags · строки 82247–82251

```
82249 Записывает в pShaderInfo значение pShaderInfo_
82250 Возвращает *this
```

<a id="sym-1965463"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPShaderInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82253 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::setPShaderInfo(const IndirectExecutionSetShaderInfoEXT * pShaderInfo_)
```

Границы Ctags · строки 82253–82257

```
82255 Записывает в pShaderInfo значение pShaderInfo_
82256 Возвращает std::move( *this )
```

<a id="sym-1965464"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::operator VkIndirectExecutionSetInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82260 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::operator VkIndirectExecutionSetInfoEXT const&() const
```

Границы Ctags · строки 82260–82263

```
82262 Возвращает *reinterpret_cast<const VkIndirectExecutionSetInfoEXT *>( this )
```

<a id="sym-1965465"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::operator VkIndirectExecutionSetInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82265 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetInfoEXT::operator VkIndirectExecutionSetInfoEXT&()
```

Границы Ctags · строки 82265–82268

```
82267 Возвращает *reinterpret_cast<VkIndirectExecutionSetInfoEXT *>( this )
```

<a id="sym-1965466"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::IndirectExecutionSetCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82297 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::IndirectExecutionSetCreateInfoEXT(IndirectExecutionSetInfoTypeEXT type_=IndirectExecutionSetInfoTypeEXT::ePipelines,IndirectExecutionSetInfoEXT info_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 82297–82304

```
82303 Пустое тело функции.
```

<a id="sym-1965467"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::IndirectExecutionSetCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82306 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::IndirectExecutionSetCreateInfoEXT(IndirectExecutionSetCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965468"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::IndirectExecutionSetCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82308 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::IndirectExecutionSetCreateInfoEXT(VkIndirectExecutionSetCreateInfoEXT const & rhs)
```

AST · строки 82308–82311

```
82309 Инициализирует — : IndirectExecutionSetCreateInfoEXT( *reinterpret_cast<IndirectExecutionSetCreateInfoEXT const *>( &rhs ) )
82310 Пустое тело функции.
```

<a id="sym-1965469"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82313 · prototype

```
IndirectExecutionSetCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator =(IndirectExecutionSetCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965470"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82316 · function

```
IndirectExecutionSetCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator =(VkIndirectExecutionSetCreateInfoEXT const & rhs)
```

Границы Ctags · строки 82316–82320

```
82318 Записывает в *this значение *reinterpret_cast<IndirectExecutionSetCreateInfoEXT const *>( &rhs )
82319 Возвращает *this
```

<a id="sym-1965471"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82323 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 82323–82327

```
82325 Записывает в pNext значение pNext_
82326 Возвращает *this
```

<a id="sym-1965472"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82329 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 82329–82333

```
82331 Записывает в pNext значение pNext_
82332 Возвращает std::move( *this )
```

<a id="sym-1965473"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82335 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setType(IndirectExecutionSetInfoTypeEXT type_)
```

Границы Ctags · строки 82335–82339

```
82337 Записывает в type значение type_
82338 Возвращает *this
```

<a id="sym-1965474"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82341 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setType(IndirectExecutionSetInfoTypeEXT type_)
```

Границы Ctags · строки 82341–82345

```
82343 Записывает в type значение type_
82344 Возвращает std::move( *this )
```

<a id="sym-1965475"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82347 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetCreateInfoEXT & VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setInfo(IndirectExecutionSetInfoEXT const & info_)
```

Границы Ctags · строки 82347–82351

```
82349 Записывает в info значение info_
82350 Возвращает *this
```

<a id="sym-1965476"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82353 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectExecutionSetCreateInfoEXT && VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::setInfo(IndirectExecutionSetInfoEXT const & info_)
```

Границы Ctags · строки 82353–82357

```
82355 Записывает в info значение info_
82356 Возвращает std::move( *this )
```

<a id="sym-1965477"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82360 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT const&() const
```

Границы Ctags · строки 82360–82363

```
82362 Возвращает *reinterpret_cast<const VkIndirectExecutionSetCreateInfoEXT *>( this )
```

<a id="sym-1965478"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82365 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT&()
```

Границы Ctags · строки 82365–82368

```
82367 Возвращает *reinterpret_cast<VkIndirectExecutionSetCreateInfoEXT *>( this )
```

<a id="sym-1965479"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82370 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT const*() const
```

Границы Ctags · строки 82370–82373

```
82372 Возвращает reinterpret_cast<const VkIndirectExecutionSetCreateInfoEXT *>( this )
```

<a id="sym-1965480"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82375 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::operator VkIndirectExecutionSetCreateInfoEXT*()
```

Границы Ctags · строки 82375–82378

```
82377 Возвращает reinterpret_cast<VkIndirectExecutionSetCreateInfoEXT *>( this )
```

<a id="sym-1965481"></a>

## VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82382 · function

```
std::tuple<StructureType const &,const void * const &,IndirectExecutionSetInfoTypeEXT const &,IndirectExecutionSetInfoEXT const &> VULKAN_HPP_NAMESPACE::IndirectExecutionSetCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, info . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82382–82385

```
82384 Возвращает std::tie( sType, pNext, type, info )
```

<a id="sym-1965482"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::InitializePerformanceApiInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82419 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::InitializePerformanceApiInfoINTEL(void * pUserData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 82419–82423

```
82422 Пустое тело функции.
```

<a id="sym-1965483"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::InitializePerformanceApiInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82425 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::InitializePerformanceApiInfoINTEL(InitializePerformanceApiInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965484"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::InitializePerformanceApiInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82427 · function

```
VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::InitializePerformanceApiInfoINTEL(VkInitializePerformanceApiInfoINTEL const & rhs)
```

AST · строки 82427–82430

```
82428 Инициализирует — : InitializePerformanceApiInfoINTEL( *reinterpret_cast<InitializePerformanceApiInfoINTEL const *>( &rhs ) )
82429 Пустое тело функции.
```

<a id="sym-1965485"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82432 · prototype

```
InitializePerformanceApiInfoINTEL & VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator =(InitializePerformanceApiInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965486"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82435 · function

```
InitializePerformanceApiInfoINTEL & VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator =(VkInitializePerformanceApiInfoINTEL const & rhs)
```

Границы Ctags · строки 82435–82439

```
82437 Записывает в *this значение *reinterpret_cast<InitializePerformanceApiInfoINTEL const *>( &rhs )
82438 Возвращает *this
```

<a id="sym-1965487"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82442 · function

```
VULKAN_HPP_CONSTEXPR_14 InitializePerformanceApiInfoINTEL & VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 82442–82446

```
82444 Записывает в pNext значение pNext_
82445 Возвращает *this
```

<a id="sym-1965488"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82448 · function

```
VULKAN_HPP_CONSTEXPR_14 InitializePerformanceApiInfoINTEL && VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 82448–82452

```
82450 Записывает в pNext значение pNext_
82451 Возвращает std::move( *this )
```

<a id="sym-1965489"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82454 · function

```
VULKAN_HPP_CONSTEXPR_14 InitializePerformanceApiInfoINTEL & VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPUserData(void * pUserData_)
```

Границы Ctags · строки 82454–82458

```
82456 Записывает в pUserData значение pUserData_
82457 Возвращает *this
```

<a id="sym-1965490"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82460 · function

```
VULKAN_HPP_CONSTEXPR_14 InitializePerformanceApiInfoINTEL && VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::setPUserData(void * pUserData_)
```

Границы Ctags · строки 82460–82464

```
82462 Записывает в pUserData значение pUserData_
82463 Возвращает std::move( *this )
```

<a id="sym-1965491"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82467 · function

```
VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL const&() const
```

Границы Ctags · строки 82467–82470

```
82469 Возвращает *reinterpret_cast<const VkInitializePerformanceApiInfoINTEL *>( this )
```

<a id="sym-1965492"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82472 · function

```
VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL&()
```

Границы Ctags · строки 82472–82475

```
82474 Возвращает *reinterpret_cast<VkInitializePerformanceApiInfoINTEL *>( this )
```

<a id="sym-1965493"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82477 · function

```
VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL const*() const
```

Границы Ctags · строки 82477–82480

```
82479 Возвращает reinterpret_cast<const VkInitializePerformanceApiInfoINTEL *>( this )
```

<a id="sym-1965494"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82482 · function

```
VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator VkInitializePerformanceApiInfoINTEL*()
```

Границы Ctags · строки 82482–82485

```
82484 Возвращает reinterpret_cast<VkInitializePerformanceApiInfoINTEL *>( this )
```

<a id="sym-1965495"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82488 · function

```
std::tuple<StructureType const &,const void * const &,void * const &> VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pUserData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82488–82491

```
82490 Возвращает std::tie( sType, pNext, pUserData )
```

<a id="sym-1965496"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82495 · prototype

```
auto VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator <=>(InitializePerformanceApiInfoINTEL const &) const
```

Явное объявление · строки 82495–82495

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965497"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82497 · function

```
bool VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator ==(InitializePerformanceApiInfoINTEL const & rhs) const
```

AST · строки 82497–82504

```
82499 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
82500   Возвращает this->reflect() == rhs.reflect()
82501   Ветка препроцессора — # else
82502     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pUserData == rhs.pUserData )
```

<a id="sym-1965498"></a>

## VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82506 · function

```
bool VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL::operator !=(InitializePerformanceApiInfoINTEL const & rhs) const
```

AST · строки 82506–82509

```
82508 Возвращает !operator==( rhs )
```

<a id="sym-1965499"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::InputAttachmentAspectReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82540 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::InputAttachmentAspectReference(uint32_t subpass_={},uint32_t inputAttachmentIndex_={},ImageAspectFlags aspectMask_={} )
```

AST · строки 82540–82545

```
82541 Инициализирует — : subpass{ subpass_ } , inputAttachmentIndex{ inputAttachmentIndex_ } , aspectMask{ aspectMask_ }
82544 Пустое тело функции.
```

<a id="sym-1965500"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::InputAttachmentAspectReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82547 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::InputAttachmentAspectReference(InputAttachmentAspectReference const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965501"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::InputAttachmentAspectReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82549 · function

```
VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::InputAttachmentAspectReference(VkInputAttachmentAspectReference const & rhs)
```

AST · строки 82549–82552

```
82550 Инициализирует — : InputAttachmentAspectReference( *reinterpret_cast<InputAttachmentAspectReference const *>( &rhs ) )
82551 Пустое тело функции.
```

<a id="sym-1965502"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82554 · prototype

```
InputAttachmentAspectReference & VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator =(InputAttachmentAspectReference const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965503"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82557 · function

```
InputAttachmentAspectReference & VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator =(VkInputAttachmentAspectReference const & rhs)
```

Границы Ctags · строки 82557–82561

```
82559 Записывает в *this значение *reinterpret_cast<InputAttachmentAspectReference const *>( &rhs )
82560 Возвращает *this
```

<a id="sym-1965504"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82564 · function

```
VULKAN_HPP_CONSTEXPR_14 InputAttachmentAspectReference & VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 82564–82568

```
82566 Записывает в subpass значение subpass_
82567 Возвращает *this
```

<a id="sym-1965505"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82570 · function

```
VULKAN_HPP_CONSTEXPR_14 InputAttachmentAspectReference && VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 82570–82574

```
82572 Записывает в subpass значение subpass_
82573 Возвращает std::move( *this )
```

<a id="sym-1965506"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setInputAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82576 · function

```
VULKAN_HPP_CONSTEXPR_14 InputAttachmentAspectReference & VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setInputAttachmentIndex(uint32_t inputAttachmentIndex_)
```

Границы Ctags · строки 82576–82580

```
82578 Записывает в inputAttachmentIndex значение inputAttachmentIndex_
82579 Возвращает *this
```

<a id="sym-1965507"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setInputAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82582 · function

```
VULKAN_HPP_CONSTEXPR_14 InputAttachmentAspectReference && VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setInputAttachmentIndex(uint32_t inputAttachmentIndex_)
```

Границы Ctags · строки 82582–82586

```
82584 Записывает в inputAttachmentIndex значение inputAttachmentIndex_
82585 Возвращает std::move( *this )
```

<a id="sym-1965508"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82588 · function

```
VULKAN_HPP_CONSTEXPR_14 InputAttachmentAspectReference & VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 82588–82592

```
82590 Записывает в aspectMask значение aspectMask_
82591 Возвращает *this
```

<a id="sym-1965509"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82594 · function

```
VULKAN_HPP_CONSTEXPR_14 InputAttachmentAspectReference && VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 82594–82598

```
82596 Записывает в aspectMask значение aspectMask_
82597 Возвращает std::move( *this )
```

<a id="sym-1965510"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82601 · function

```
VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference const&() const
```

Границы Ctags · строки 82601–82604

```
82603 Возвращает *reinterpret_cast<const VkInputAttachmentAspectReference *>( this )
```

<a id="sym-1965511"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82606 · function

```
VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference&()
```

Границы Ctags · строки 82606–82609

```
82608 Возвращает *reinterpret_cast<VkInputAttachmentAspectReference *>( this )
```

<a id="sym-1965512"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82611 · function

```
VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference const*() const
```

Границы Ctags · строки 82611–82614

```
82613 Возвращает reinterpret_cast<const VkInputAttachmentAspectReference *>( this )
```

<a id="sym-1965513"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82616 · function

```
VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator VkInputAttachmentAspectReference*()
```

Границы Ctags · строки 82616–82619

```
82618 Возвращает reinterpret_cast<VkInputAttachmentAspectReference *>( this )
```

<a id="sym-1965514"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82622 · function

```
std::tuple<uint32_t const &,uint32_t const &,ImageAspectFlags const &> VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::reflect() const
```

Возвращает результат std::tie с аргументами  subpass, inputAttachmentIndex, aspectMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82622–82625

```
82624 Возвращает std::tie( subpass, inputAttachmentIndex, aspectMask )
```

<a id="sym-1965515"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82629 · prototype

```
auto VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator <=>(InputAttachmentAspectReference const &) const
```

Явное объявление · строки 82629–82629

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965516"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82631 · function

```
bool VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator ==(InputAttachmentAspectReference const & rhs) const
```

AST · строки 82631–82638

```
82633 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
82634   Возвращает this->reflect() == rhs.reflect()
82635   Ветка препроцессора — # else
82636     Возвращает ( subpass == rhs.subpass ) && ( inputAttachmentIndex == rhs.inputAttachmentIndex ) && ( aspectMask == rhs.aspectMask )
```

<a id="sym-1965517"></a>

## VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82640 · function

```
bool VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference::operator !=(InputAttachmentAspectReference const & rhs) const
```

AST · строки 82640–82643

```
82642 Возвращает !operator==( rhs )
```

<a id="sym-1965518"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82670 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo(InstanceCreateFlags flags_={},const ApplicationInfo * pApplicationInfo_={},uint32_t enabledLayerCount_={},const char * const * ppEnabledLayerNames_={},uint32_t enabledExtensionCount_={},const char * const * ppEnabledExtensionNames_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 82670–82685

```
82684 Пустое тело функции.
```

<a id="sym-1965519"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82687 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo(InstanceCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965520"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82689 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo(VkInstanceCreateInfo const & rhs)
```

AST · строки 82689–82689

```
82689 Инициализирует — : InstanceCreateInfo( *reinterpret_cast<InstanceCreateInfo const *>( &rhs ) )
82689 Пустое тело функции.
```

<a id="sym-1965521"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82692 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::InstanceCreateInfo(InstanceCreateFlags flags_,const ApplicationInfo * pApplicationInfo_,ArrayProxyNoTemporaries<const char * const> const & pEnabledLayerNames_,ArrayProxyNoTemporaries<const char * const> const & pEnabledExtensionNames_={},const void * pNext_=nullptr)
```

AST · строки 82692–82705

```
82697 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , pApplicationInfo( pApplicationInfo_ ) , enabledLayerCount( static_cast<uint32_t>( pEnabledLayerNames_.size() ) ) , ppEnabledLayerNames( pEnabledLayerNames_.data() ) , enabledExtensionCount( static_cast<uint32_t>( pEnabledExtensionNames_.size() ) ) , ppEnabledExtensionNames( pEnabledExtensionNames_.data() )
82704 Пустое тело функции.
```

<a id="sym-1965522"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82708 · prototype

```
InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator =(InstanceCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965523"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82711 · function

```
InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator =(VkInstanceCreateInfo const & rhs)
```

Границы Ctags · строки 82711–82715

```
82713 Записывает в *this значение *reinterpret_cast<InstanceCreateInfo const *>( &rhs )
82714 Возвращает *this
```

<a id="sym-1965524"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82718 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 82718–82722

```
82720 Записывает в pNext значение pNext_
82721 Возвращает *this
```

<a id="sym-1965525"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82724 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo && VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 82724–82728

```
82726 Записывает в pNext значение pNext_
82727 Возвращает std::move( *this )
```

<a id="sym-1965526"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82730 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setFlags(InstanceCreateFlags flags_)
```

Границы Ctags · строки 82730–82734

```
82732 Записывает в flags значение flags_
82733 Возвращает *this
```

<a id="sym-1965527"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82736 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo && VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setFlags(InstanceCreateFlags flags_)
```

Границы Ctags · строки 82736–82740

```
82738 Записывает в flags значение flags_
82739 Возвращает std::move( *this )
```

<a id="sym-1965528"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPApplicationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82742 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPApplicationInfo(const ApplicationInfo * pApplicationInfo_)
```

Границы Ctags · строки 82742–82746

```
82744 Записывает в pApplicationInfo значение pApplicationInfo_
82745 Возвращает *this
```

<a id="sym-1965529"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPApplicationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82748 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo && VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPApplicationInfo(const ApplicationInfo * pApplicationInfo_)
```

Границы Ctags · строки 82748–82752

```
82750 Записывает в pApplicationInfo значение pApplicationInfo_
82751 Возвращает std::move( *this )
```

<a id="sym-1965530"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82754 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledLayerCount(uint32_t enabledLayerCount_)
```

Границы Ctags · строки 82754–82758

```
82756 Записывает в enabledLayerCount значение enabledLayerCount_
82757 Возвращает *this
```

<a id="sym-1965531"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82760 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo && VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledLayerCount(uint32_t enabledLayerCount_)
```

Границы Ctags · строки 82760–82764

```
82762 Записывает в enabledLayerCount значение enabledLayerCount_
82763 Возвращает std::move( *this )
```

<a id="sym-1965532"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledLayerNames

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82766 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledLayerNames(const char * const * ppEnabledLayerNames_)
```

Границы Ctags · строки 82766–82770

```
82768 Записывает в ppEnabledLayerNames значение ppEnabledLayerNames_
82769 Возвращает *this
```

<a id="sym-1965533"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledLayerNames

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82772 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo && VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledLayerNames(const char * const * ppEnabledLayerNames_)
```

Границы Ctags · строки 82772–82776

```
82774 Записывает в ppEnabledLayerNames значение ppEnabledLayerNames_
82775 Возвращает std::move( *this )
```

<a id="sym-1965534"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPEnabledLayerNames

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82779 · function

```
InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPEnabledLayerNames(ArrayProxyNoTemporaries<const char * const> const & pEnabledLayerNames_)
```

Границы Ctags · строки 82779–82784

```
82781 Записывает в enabledLayerCount значение static_cast<uint32_t>( pEnabledLayerNames_.size() )
82782 Записывает в ppEnabledLayerNames значение pEnabledLayerNames_.data()
82783 Возвращает *this
```

<a id="sym-1965535"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledExtensionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82787 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledExtensionCount(uint32_t enabledExtensionCount_)
```

Границы Ctags · строки 82787–82791

```
82789 Записывает в enabledExtensionCount значение enabledExtensionCount_
82790 Возвращает *this
```

<a id="sym-1965536"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledExtensionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82793 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo && VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setEnabledExtensionCount(uint32_t enabledExtensionCount_)
```

Границы Ctags · строки 82793–82797

```
82795 Записывает в enabledExtensionCount значение enabledExtensionCount_
82796 Возвращает std::move( *this )
```

<a id="sym-1965537"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledExtensionNames

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82799 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledExtensionNames(const char * const * ppEnabledExtensionNames_)
```

Границы Ctags · строки 82799–82803

```
82801 Записывает в ppEnabledExtensionNames значение ppEnabledExtensionNames_
82802 Возвращает *this
```

<a id="sym-1965538"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledExtensionNames

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82805 · function

```
VULKAN_HPP_CONSTEXPR_14 InstanceCreateInfo && VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPpEnabledExtensionNames(const char * const * ppEnabledExtensionNames_)
```

Границы Ctags · строки 82805–82809

```
82807 Записывает в ppEnabledExtensionNames значение ppEnabledExtensionNames_
82808 Возвращает std::move( *this )
```

<a id="sym-1965539"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPEnabledExtensionNames

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82812 · function

```
InstanceCreateInfo & VULKAN_HPP_NAMESPACE::InstanceCreateInfo::setPEnabledExtensionNames(ArrayProxyNoTemporaries<const char * const> const & pEnabledExtensionNames_)
```

Границы Ctags · строки 82812–82817

```
82814 Записывает в enabledExtensionCount значение static_cast<uint32_t>( pEnabledExtensionNames_.size() )
82815 Записывает в ppEnabledExtensionNames значение pEnabledExtensionNames_.data()
82816 Возвращает *this
```

<a id="sym-1965540"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82821 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo const&() const
```

Границы Ctags · строки 82821–82824

```
82823 Возвращает *reinterpret_cast<const VkInstanceCreateInfo *>( this )
```

<a id="sym-1965541"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82826 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo&()
```

Границы Ctags · строки 82826–82829

```
82828 Возвращает *reinterpret_cast<VkInstanceCreateInfo *>( this )
```

<a id="sym-1965542"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82831 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo const*() const
```

Границы Ctags · строки 82831–82834

```
82833 Возвращает reinterpret_cast<const VkInstanceCreateInfo *>( this )
```

<a id="sym-1965543"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82836 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator VkInstanceCreateInfo*()
```

Границы Ctags · строки 82836–82839

```
82838 Возвращает reinterpret_cast<VkInstanceCreateInfo *>( this )
```

<a id="sym-1965544"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82850 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pApplicationInfo, enabledLayerCount, ppEnabledLayerNames, enabledExtensionCount, ppEnabledExtensionNames . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82850–82853

```
82852 Возвращает std::tie( sType, pNext, flags, pApplicationInfo, enabledLayerCount, ppEnabledLayerNames, enabledExtensionCount, ppEnabledExtensionNames )
```

<a id="sym-1965545"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82857 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator <=>(InstanceCreateInfo const & rhs) const
```

AST · строки 82857–82885

```
82859 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
82860   Возвращает cmp
82861 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
82862   Возвращает cmp
82863 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
82864   Возвращает cmp
82865 Если ( auto cmp = pApplicationInfo <=> rhs.pApplicationInfo; cmp != 0 )
82866   Возвращает cmp
82867 Если ( auto cmp = enabledLayerCount <=> rhs.enabledLayerCount; cmp != 0 )
82868   Возвращает cmp
82869 Цикл — for ( size_t i = 0; i < enabledLayerCount; ++i )
82871   Если ( ppEnabledLayerNames[i] != rhs.ppEnabledLayerNames[i] )
82872     Если ( auto cmp = strcmp( ppEnabledLayerNames[i], rhs.ppEnabledLayerNames[i] ); cmp != 0 )
82873       Возвращает cmp < 0 ? std::strong_ordering::less : std::strong_ordering::greater
82875 Если ( auto cmp = enabledExtensionCount <=> rhs.enabledExtensionCount; cmp != 0 )
82876   Возвращает cmp
82877 Цикл — for ( size_t i = 0; i < enabledExtensionCount; ++i )
82879   Если ( ppEnabledExtensionNames[i] != rhs.ppEnabledExtensionNames[i] )
82880     Если ( auto cmp = strcmp( ppEnabledExtensionNames[i], rhs.ppEnabledExtensionNames[i] ); cmp != 0 )
82881       Возвращает cmp < 0 ? std::strong_ordering::less : std::strong_ordering::greater
82884 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1965546"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82888 · function

```
bool VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator ==(InstanceCreateInfo const & rhs) const
```

Границы Ctags · строки 82888–82901

```
82890 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( pApplicationInfo == rhs.pApplicationInfo ) && ( enabledLayerCount == rhs.enabledLayerCount ) && std::equal( ppEnabledLayerNames, ppEnabledLayerNames + enabledLayerCount, rhs.ppEnabledLayerNames, []( char const * left, char const * right ) { return ( left == right ) || ( strcmp( left, right ) == 0 ); } ) && ( enabledExtensionCount == rhs.enabledExtensionCount ) && std::equal( ppEnabledExtensionNames, ppEnabledExtensionNames + enabledExtensionCount, rhs.ppEnabledExtensionNames, []( char const * left, char const * right ) { return ( left == right ) || ( strcmp( left, right ) == 0 ); } )
```

<a id="sym-1965547"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator ==::__anon0579d1d00202

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82895 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator ==::__anon0579d1d00202( char const * left, char const * right )
```

Лямбда AST · строки 82895–82895

```
82895 Захват лямбды — []
82895 Возвращает ( left == right ) || ( strcmp( left, right ) == 0 )
```

<a id="sym-1965548"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator ==::__anon0579d1d00302

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82900 · function

```
VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator ==::__anon0579d1d00302( char const * left, char const * right )
```

Лямбда AST · строки 82900–82900

```
82900 Захват лямбды — []
82900 Возвращает ( left == right ) || ( strcmp( left, right ) == 0 )
```

<a id="sym-1965549"></a>

## VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82903 · function

```
bool VULKAN_HPP_NAMESPACE::InstanceCreateInfo::operator !=(InstanceCreateInfo const & rhs) const
```

AST · строки 82903–82906

```
82905 Возвращает !operator==( rhs )
```

<a id="sym-1965550"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::LatencySleepInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82942 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::LatencySleepInfoNV(Semaphore signalSemaphore_={},uint64_t value_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 82942–82947

```
82946 Пустое тело функции.
```

<a id="sym-1965551"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::LatencySleepInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82949 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::LatencySleepInfoNV(LatencySleepInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965552"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::LatencySleepInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82951 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::LatencySleepInfoNV(VkLatencySleepInfoNV const & rhs)
```

AST · строки 82951–82951

```
82951 Инициализирует — : LatencySleepInfoNV( *reinterpret_cast<LatencySleepInfoNV const *>( &rhs ) )
82951 Пустое тело функции.
```

<a id="sym-1965553"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82953 · prototype

```
LatencySleepInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator =(LatencySleepInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965554"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82956 · function

```
LatencySleepInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator =(VkLatencySleepInfoNV const & rhs)
```

Границы Ctags · строки 82956–82960

```
82958 Записывает в *this значение *reinterpret_cast<LatencySleepInfoNV const *>( &rhs )
82959 Возвращает *this
```

<a id="sym-1965555"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82963 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 82963–82967

```
82965 Записывает в pNext значение pNext_
82966 Возвращает *this
```

<a id="sym-1965556"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82969 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepInfoNV && VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 82969–82973

```
82971 Записывает в pNext значение pNext_
82972 Возвращает std::move( *this )
```

<a id="sym-1965557"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setSignalSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82975 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setSignalSemaphore(Semaphore signalSemaphore_)
```

Границы Ctags · строки 82975–82979

```
82977 Записывает в signalSemaphore значение signalSemaphore_
82978 Возвращает *this
```

<a id="sym-1965558"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setSignalSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82981 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepInfoNV && VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setSignalSemaphore(Semaphore signalSemaphore_)
```

Границы Ctags · строки 82981–82985

```
82983 Записывает в signalSemaphore значение signalSemaphore_
82984 Возвращает std::move( *this )
```

<a id="sym-1965559"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82987 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setValue(uint64_t value_)
```

Границы Ctags · строки 82987–82991

```
82989 Записывает в value значение value_
82990 Возвращает *this
```

<a id="sym-1965560"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 82993 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepInfoNV && VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::setValue(uint64_t value_)
```

Границы Ctags · строки 82993–82997

```
82995 Записывает в value значение value_
82996 Возвращает std::move( *this )
```

<a id="sym-1965561"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83000 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV const&() const
```

Границы Ctags · строки 83000–83003

```
83002 Возвращает *reinterpret_cast<const VkLatencySleepInfoNV *>( this )
```

<a id="sym-1965562"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83005 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV&()
```

Границы Ctags · строки 83005–83008

```
83007 Возвращает *reinterpret_cast<VkLatencySleepInfoNV *>( this )
```

<a id="sym-1965563"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83010 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV const*() const
```

Границы Ctags · строки 83010–83013

```
83012 Возвращает reinterpret_cast<const VkLatencySleepInfoNV *>( this )
```

<a id="sym-1965564"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83015 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator VkLatencySleepInfoNV*()
```

Границы Ctags · строки 83015–83018

```
83017 Возвращает reinterpret_cast<VkLatencySleepInfoNV *>( this )
```

<a id="sym-1965565"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83021 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,uint64_t const &> VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, signalSemaphore, value . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83021–83024

```
83023 Возвращает std::tie( sType, pNext, signalSemaphore, value )
```

<a id="sym-1965566"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83028 · prototype

```
auto VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator <=>(LatencySleepInfoNV const &) const
```

Явное объявление · строки 83028–83028

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965567"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83030 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator ==(LatencySleepInfoNV const & rhs) const
```

AST · строки 83030–83037

```
83032 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
83033   Возвращает this->reflect() == rhs.reflect()
83034   Ветка препроцессора — # else
83035     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( signalSemaphore == rhs.signalSemaphore ) && ( value == rhs.value )
```

<a id="sym-1965568"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83039 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySleepInfoNV::operator !=(LatencySleepInfoNV const & rhs) const
```

AST · строки 83039–83042

```
83041 Возвращает !operator==( rhs )
```

<a id="sym-1965569"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::LatencySleepModeInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83075 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::LatencySleepModeInfoNV(Bool32 lowLatencyMode_={},Bool32 lowLatencyBoost_={},uint32_t minimumIntervalUs_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 83075–83084

```
83083 Пустое тело функции.
```

<a id="sym-1965570"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::LatencySleepModeInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83086 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::LatencySleepModeInfoNV(LatencySleepModeInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965571"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::LatencySleepModeInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83088 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::LatencySleepModeInfoNV(VkLatencySleepModeInfoNV const & rhs)
```

AST · строки 83088–83091

```
83089 Инициализирует — : LatencySleepModeInfoNV( *reinterpret_cast<LatencySleepModeInfoNV const *>( &rhs ) )
83090 Пустое тело функции.
```

<a id="sym-1965572"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83093 · prototype

```
LatencySleepModeInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator =(LatencySleepModeInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965573"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83096 · function

```
LatencySleepModeInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator =(VkLatencySleepModeInfoNV const & rhs)
```

Границы Ctags · строки 83096–83100

```
83098 Записывает в *this значение *reinterpret_cast<LatencySleepModeInfoNV const *>( &rhs )
83099 Возвращает *this
```

<a id="sym-1965574"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83103 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 83103–83107

```
83105 Записывает в pNext значение pNext_
83106 Возвращает *this
```

<a id="sym-1965575"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83109 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV && VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 83109–83113

```
83111 Записывает в pNext значение pNext_
83112 Возвращает std::move( *this )
```

<a id="sym-1965576"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83115 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyMode(Bool32 lowLatencyMode_)
```

Границы Ctags · строки 83115–83119

```
83117 Записывает в lowLatencyMode значение lowLatencyMode_
83118 Возвращает *this
```

<a id="sym-1965577"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83121 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV && VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyMode(Bool32 lowLatencyMode_)
```

Границы Ctags · строки 83121–83125

```
83123 Записывает в lowLatencyMode значение lowLatencyMode_
83124 Возвращает std::move( *this )
```

<a id="sym-1965578"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyBoost

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83127 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyBoost(Bool32 lowLatencyBoost_)
```

Границы Ctags · строки 83127–83131

```
83129 Записывает в lowLatencyBoost значение lowLatencyBoost_
83130 Возвращает *this
```

<a id="sym-1965579"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyBoost

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83133 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV && VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setLowLatencyBoost(Bool32 lowLatencyBoost_)
```

Границы Ctags · строки 83133–83137

```
83135 Записывает в lowLatencyBoost значение lowLatencyBoost_
83136 Возвращает std::move( *this )
```

<a id="sym-1965580"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setMinimumIntervalUs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83139 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV & VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setMinimumIntervalUs(uint32_t minimumIntervalUs_)
```

Границы Ctags · строки 83139–83143

```
83141 Записывает в minimumIntervalUs значение minimumIntervalUs_
83142 Возвращает *this
```

<a id="sym-1965581"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setMinimumIntervalUs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83145 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySleepModeInfoNV && VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::setMinimumIntervalUs(uint32_t minimumIntervalUs_)
```

Границы Ctags · строки 83145–83149

```
83147 Записывает в minimumIntervalUs значение minimumIntervalUs_
83148 Возвращает std::move( *this )
```

<a id="sym-1965582"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83152 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV const&() const
```

Границы Ctags · строки 83152–83155

```
83154 Возвращает *reinterpret_cast<const VkLatencySleepModeInfoNV *>( this )
```

<a id="sym-1965583"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83157 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV&()
```

Границы Ctags · строки 83157–83160

```
83159 Возвращает *reinterpret_cast<VkLatencySleepModeInfoNV *>( this )
```

<a id="sym-1965584"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83162 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV const*() const
```

Границы Ctags · строки 83162–83165

```
83164 Возвращает reinterpret_cast<const VkLatencySleepModeInfoNV *>( this )
```

<a id="sym-1965585"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83167 · function

```
VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator VkLatencySleepModeInfoNV*()
```

Границы Ctags · строки 83167–83170

```
83169 Возвращает reinterpret_cast<VkLatencySleepModeInfoNV *>( this )
```

<a id="sym-1965586"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83173 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &,Bool32 const &,uint32_t const &> VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, lowLatencyMode, lowLatencyBoost, minimumIntervalUs . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83173–83176

```
83175 Возвращает std::tie( sType, pNext, lowLatencyMode, lowLatencyBoost, minimumIntervalUs )
```

<a id="sym-1965587"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83180 · prototype

```
auto VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator <=>(LatencySleepModeInfoNV const &) const
```

Явное объявление · строки 83180–83180

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965588"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83182 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator ==(LatencySleepModeInfoNV const & rhs) const
```

AST · строки 83182–83190

```
83184 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
83185   Возвращает this->reflect() == rhs.reflect()
83186   Ветка препроцессора — # else
83187     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( lowLatencyMode == rhs.lowLatencyMode ) && ( lowLatencyBoost == rhs.lowLatencyBoost ) && ( minimumIntervalUs == rhs.minimumIntervalUs )
```

<a id="sym-1965589"></a>

## VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83192 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV::operator !=(LatencySleepModeInfoNV const & rhs) const
```

AST · строки 83192–83195

```
83194 Возвращает !operator==( rhs )
```

<a id="sym-1965590"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::LatencySubmissionPresentIdNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83229 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::LatencySubmissionPresentIdNV(uint64_t presentID_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 83229–83233

```
83232 Пустое тело функции.
```

<a id="sym-1965591"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::LatencySubmissionPresentIdNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83235 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::LatencySubmissionPresentIdNV(LatencySubmissionPresentIdNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965592"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::LatencySubmissionPresentIdNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83237 · function

```
VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::LatencySubmissionPresentIdNV(VkLatencySubmissionPresentIdNV const & rhs)
```

AST · строки 83237–83240

```
83238 Инициализирует — : LatencySubmissionPresentIdNV( *reinterpret_cast<LatencySubmissionPresentIdNV const *>( &rhs ) )
83239 Пустое тело функции.
```

<a id="sym-1965593"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83242 · prototype

```
LatencySubmissionPresentIdNV & VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator =(LatencySubmissionPresentIdNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965594"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83245 · function

```
LatencySubmissionPresentIdNV & VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator =(VkLatencySubmissionPresentIdNV const & rhs)
```

Границы Ctags · строки 83245–83249

```
83247 Записывает в *this значение *reinterpret_cast<LatencySubmissionPresentIdNV const *>( &rhs )
83248 Возвращает *this
```

<a id="sym-1965595"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83252 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySubmissionPresentIdNV & VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 83252–83256

```
83254 Записывает в pNext значение pNext_
83255 Возвращает *this
```

<a id="sym-1965596"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83258 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySubmissionPresentIdNV && VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 83258–83262

```
83260 Записывает в pNext значение pNext_
83261 Возвращает std::move( *this )
```

<a id="sym-1965597"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPresentID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83264 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySubmissionPresentIdNV & VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPresentID(uint64_t presentID_)
```

Границы Ctags · строки 83264–83268

```
83266 Записывает в presentID значение presentID_
83267 Возвращает *this
```

<a id="sym-1965598"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPresentID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83270 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySubmissionPresentIdNV && VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::setPresentID(uint64_t presentID_)
```

Границы Ctags · строки 83270–83274

```
83272 Записывает в presentID значение presentID_
83273 Возвращает std::move( *this )
```

<a id="sym-1965599"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83277 · function

```
VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV const&() const
```

Границы Ctags · строки 83277–83280

```
83279 Возвращает *reinterpret_cast<const VkLatencySubmissionPresentIdNV *>( this )
```

<a id="sym-1965600"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83282 · function

```
VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV&()
```

Границы Ctags · строки 83282–83285

```
83284 Возвращает *reinterpret_cast<VkLatencySubmissionPresentIdNV *>( this )
```

<a id="sym-1965601"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83287 · function

```
VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV const*() const
```

Границы Ctags · строки 83287–83290

```
83289 Возвращает reinterpret_cast<const VkLatencySubmissionPresentIdNV *>( this )
```

<a id="sym-1965602"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83292 · function

```
VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator VkLatencySubmissionPresentIdNV*()
```

Границы Ctags · строки 83292–83295

```
83294 Возвращает reinterpret_cast<VkLatencySubmissionPresentIdNV *>( this )
```

<a id="sym-1965603"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83298 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentID . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83298–83301

```
83300 Возвращает std::tie( sType, pNext, presentID )
```

<a id="sym-1965604"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83305 · prototype

```
auto VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator <=>(LatencySubmissionPresentIdNV const &) const
```

Явное объявление · строки 83305–83305

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965605"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83307 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator ==(LatencySubmissionPresentIdNV const & rhs) const
```

AST · строки 83307–83314

```
83309 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
83310   Возвращает this->reflect() == rhs.reflect()
83311   Ветка препроцессора — # else
83312     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentID == rhs.presentID )
```

<a id="sym-1965606"></a>

## VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83316 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV::operator !=(LatencySubmissionPresentIdNV const & rhs) const
```

AST · строки 83316–83319

```
83318 Возвращает !operator==( rhs )
```

<a id="sym-1965607"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83352 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV(uint32_t presentModeCount_={},PresentModeKHR * pPresentModes_={},const void * pNext_=nullptr)
```

AST · строки 83352–83357

```
83353 Инициализирует — : pNext{ pNext_ } , presentModeCount{ presentModeCount_ } , pPresentModes{ pPresentModes_ }
83356 Пустое тело функции.
```

<a id="sym-1965608"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83359 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV(LatencySurfaceCapabilitiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965609"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83361 · function

```
VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV(VkLatencySurfaceCapabilitiesNV const & rhs)
```

AST · строки 83361–83364

```
83362 Инициализирует — : LatencySurfaceCapabilitiesNV( *reinterpret_cast<LatencySurfaceCapabilitiesNV const *>( &rhs ) )
83363 Пустое тело функции.
```

<a id="sym-1965610"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83367 · function

```
VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::LatencySurfaceCapabilitiesNV(ArrayProxyNoTemporaries<PresentModeKHR> const & presentModes_,const void * pNext_=nullptr)
```

AST · строки 83367–83370

```
83368 Инициализирует — : pNext( pNext_ ), presentModeCount( static_cast<uint32_t>( presentModes_.size() ) ), pPresentModes( presentModes_.data() )
83369 Пустое тело функции.
```

<a id="sym-1965611"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83373 · prototype

```
LatencySurfaceCapabilitiesNV & VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator =(LatencySurfaceCapabilitiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965612"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83376 · function

```
LatencySurfaceCapabilitiesNV & VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator =(VkLatencySurfaceCapabilitiesNV const & rhs)
```

Границы Ctags · строки 83376–83380

```
83378 Записывает в *this значение *reinterpret_cast<LatencySurfaceCapabilitiesNV const *>( &rhs )
83379 Возвращает *this
```

<a id="sym-1965613"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83383 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySurfaceCapabilitiesNV & VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 83383–83387

```
83385 Записывает в pNext значение pNext_
83386 Возвращает *this
```

<a id="sym-1965614"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83389 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySurfaceCapabilitiesNV && VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 83389–83393

```
83391 Записывает в pNext значение pNext_
83392 Возвращает std::move( *this )
```

<a id="sym-1965615"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPresentModeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83395 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySurfaceCapabilitiesNV & VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPresentModeCount(uint32_t presentModeCount_)
```

Границы Ctags · строки 83395–83399

```
83397 Записывает в presentModeCount значение presentModeCount_
83398 Возвращает *this
```

<a id="sym-1965616"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPresentModeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83401 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySurfaceCapabilitiesNV && VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPresentModeCount(uint32_t presentModeCount_)
```

Границы Ctags · строки 83401–83405

```
83403 Записывает в presentModeCount значение presentModeCount_
83404 Возвращает std::move( *this )
```

<a id="sym-1965617"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83407 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySurfaceCapabilitiesNV & VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPPresentModes(PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 83407–83411

```
83409 Записывает в pPresentModes значение pPresentModes_
83410 Возвращает *this
```

<a id="sym-1965618"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83413 · function

```
VULKAN_HPP_CONSTEXPR_14 LatencySurfaceCapabilitiesNV && VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPPresentModes(PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 83413–83417

```
83415 Записывает в pPresentModes значение pPresentModes_
83416 Возвращает std::move( *this )
```

<a id="sym-1965619"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83420 · function

```
LatencySurfaceCapabilitiesNV & VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::setPresentModes(ArrayProxyNoTemporaries<PresentModeKHR> const & presentModes_)
```

Границы Ctags · строки 83420–83425

```
83422 Записывает в presentModeCount значение static_cast<uint32_t>( presentModes_.size() )
83423 Записывает в pPresentModes значение presentModes_.data()
83424 Возвращает *this
```

<a id="sym-1965620"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83429 · function

```
VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV const&() const
```

Границы Ctags · строки 83429–83432

```
83431 Возвращает *reinterpret_cast<const VkLatencySurfaceCapabilitiesNV *>( this )
```

<a id="sym-1965621"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83434 · function

```
VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV&()
```

Границы Ctags · строки 83434–83437

```
83436 Возвращает *reinterpret_cast<VkLatencySurfaceCapabilitiesNV *>( this )
```

<a id="sym-1965622"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83439 · function

```
VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV const*() const
```

Границы Ctags · строки 83439–83442

```
83441 Возвращает reinterpret_cast<const VkLatencySurfaceCapabilitiesNV *>( this )
```

<a id="sym-1965623"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83444 · function

```
VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator VkLatencySurfaceCapabilitiesNV*()
```

Границы Ctags · строки 83444–83447

```
83446 Возвращает reinterpret_cast<VkLatencySurfaceCapabilitiesNV *>( this )
```

<a id="sym-1965624"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83450 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,PresentModeKHR * const &> VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentModeCount, pPresentModes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83450–83453

```
83452 Возвращает std::tie( sType, pNext, presentModeCount, pPresentModes )
```

<a id="sym-1965625"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83457 · prototype

```
auto VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator <=>(LatencySurfaceCapabilitiesNV const &) const
```

Явное объявление · строки 83457–83457

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965626"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83459 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator ==(LatencySurfaceCapabilitiesNV const & rhs) const
```

AST · строки 83459–83466

```
83461 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
83462   Возвращает this->reflect() == rhs.reflect()
83463   Ветка препроцессора — # else
83464     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentModeCount == rhs.presentModeCount ) && ( pPresentModes == rhs.pPresentModes )
```

<a id="sym-1965627"></a>

## VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83468 · function

```
bool VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV::operator !=(LatencySurfaceCapabilitiesNV const & rhs) const
```

AST · строки 83468–83471

```
83470 Возвращает !operator==( rhs )
```

<a id="sym-1965628"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::LayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83501 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::LayerProperties::LayerProperties(std::array<char,VK_MAX_EXTENSION_NAME_SIZE> const & layerName_={},uint32_t specVersion_={},uint32_t implementationVersion_={},std::array<char,VK_MAX_DESCRIPTION_SIZE> const & description_={} )
```

Границы Ctags · строки 83501–83510

```
83509 Пустое тело функции.
```

<a id="sym-1965629"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::LayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83512 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::LayerProperties::LayerProperties(LayerProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965630"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::LayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83514 · function

```
VULKAN_HPP_NAMESPACE::LayerProperties::LayerProperties(VkLayerProperties const & rhs)
```

AST · строки 83514–83514

```
83514 Инициализирует — : LayerProperties( *reinterpret_cast<LayerProperties const *>( &rhs ) )
83514 Пустое тело функции.
```

<a id="sym-1965631"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83516 · prototype

```
LayerProperties & VULKAN_HPP_NAMESPACE::LayerProperties::operator =(LayerProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965632"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83519 · function

```
LayerProperties & VULKAN_HPP_NAMESPACE::LayerProperties::operator =(VkLayerProperties const & rhs)
```

Границы Ctags · строки 83519–83523

```
83521 Записывает в *this значение *reinterpret_cast<LayerProperties const *>( &rhs )
83522 Возвращает *this
```

<a id="sym-1965633"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83525 · function

```
VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties const&() const
```

Границы Ctags · строки 83525–83528

```
83527 Возвращает *reinterpret_cast<const VkLayerProperties *>( this )
```

<a id="sym-1965634"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83530 · function

```
VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties&()
```

Границы Ctags · строки 83530–83533

```
83532 Возвращает *reinterpret_cast<VkLayerProperties *>( this )
```

<a id="sym-1965635"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83535 · function

```
VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties const*() const
```

Границы Ctags · строки 83535–83538

```
83537 Возвращает reinterpret_cast<const VkLayerProperties *>( this )
```

<a id="sym-1965636"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83540 · function

```
VULKAN_HPP_NAMESPACE::LayerProperties::operator VkLayerProperties*()
```

Границы Ctags · строки 83540–83543

```
83542 Возвращает reinterpret_cast<VkLayerProperties *>( this )
```

<a id="sym-1965637"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83548 · function

```
std::tuple<ArrayWrapper1D<char,VK_MAX_EXTENSION_NAME_SIZE> const &,uint32_t const &,uint32_t const &,ArrayWrapper1D<char,VK_MAX_DESCRIPTION_SIZE> const &> VULKAN_HPP_NAMESPACE::LayerProperties::reflect() const
```

Возвращает результат std::tie с аргументами  layerName, specVersion, implementationVersion, description . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83548–83551

```
83550 Возвращает std::tie( layerName, specVersion, implementationVersion, description )
```

<a id="sym-1965638"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83555 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::LayerProperties::operator <=>(LayerProperties const & rhs) const
```

AST · строки 83555–83567

```
83557 Если ( auto cmp = strcmp( layerName, rhs.layerName ); cmp != 0 )
83558   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
83559 Если ( auto cmp = specVersion <=> rhs.specVersion; cmp != 0 )
83560   Возвращает cmp
83561 Если ( auto cmp = implementationVersion <=> rhs.implementationVersion; cmp != 0 )
83562   Возвращает cmp
83563 Если ( auto cmp = strcmp( description, rhs.description ); cmp != 0 )
83564   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
83566 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1965639"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83570 · function

```
bool VULKAN_HPP_NAMESPACE::LayerProperties::operator ==(LayerProperties const & rhs) const
```

AST · строки 83570–83574

```
83572 Возвращает ( strcmp( layerName, rhs.layerName ) == 0 ) && ( specVersion == rhs.specVersion ) && ( implementationVersion == rhs.implementationVersion ) && ( strcmp( description, rhs.description ) == 0 )
```

<a id="sym-1965640"></a>

## VULKAN_HPP_NAMESPACE::LayerProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83576 · function

```
bool VULKAN_HPP_NAMESPACE::LayerProperties::operator !=(LayerProperties const & rhs) const
```

AST · строки 83576–83579

```
83578 Возвращает !operator==( rhs )
```

<a id="sym-1965641"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83602 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(const char * pLayerName_={},const char * pSettingName_={},LayerSettingTypeEXT type_=LayerSettingTypeEXT::eBool32,uint32_t valueCount_={},const void * pValues_={} )
```

Границы Ctags · строки 83602–83613

```
83612 Пустое тело функции.
```

<a id="sym-1965642"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83615 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(LayerSettingEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965643"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83617 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(VkLayerSettingEXT const & rhs)
```

AST · строки 83617–83617

```
83617 Инициализирует — : LayerSettingEXT( *reinterpret_cast<LayerSettingEXT const *>( &rhs ) )
83617 Пустое тело функции.
```

<a id="sym-1965644"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83621 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(char const * pLayerName_,char const * pSettingName_,LayerSettingTypeEXT type_,ArrayProxyNoTemporaries<const int32_t> const & values_)
```

AST · строки 83621–83629

```
83622 Инициализирует — : pLayerName( pLayerName_ ) , pSettingName( pSettingName_ ) , type( type_ ) , valueCount( static_cast<uint32_t>( values_.size() ) ) , pValues( values_.data() )
83628 Вызывает VULKAN_HPP_ASSERT( isSameType<int32_t>( type ) )
```

<a id="sym-1965645"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83631 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(char const * pLayerName_,char const * pSettingName_,LayerSettingTypeEXT type_,ArrayProxyNoTemporaries<const int64_t> const & values_)
```

AST · строки 83631–83639

```
83632 Инициализирует — : pLayerName( pLayerName_ ) , pSettingName( pSettingName_ ) , type( type_ ) , valueCount( static_cast<uint32_t>( values_.size() ) ) , pValues( values_.data() )
83638 Вызывает VULKAN_HPP_ASSERT( isSameType<int64_t>( type ) )
```

<a id="sym-1965646"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83641 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(char const * pLayerName_,char const * pSettingName_,LayerSettingTypeEXT type_,ArrayProxyNoTemporaries<const uint32_t> const & values_)
```

AST · строки 83641–83649

```
83642 Инициализирует — : pLayerName( pLayerName_ ) , pSettingName( pSettingName_ ) , type( type_ ) , valueCount( static_cast<uint32_t>( values_.size() ) ) , pValues( values_.data() )
83648 Вызывает VULKAN_HPP_ASSERT( isSameType<uint32_t>( type ) )
```

<a id="sym-1965647"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83651 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(char const * pLayerName_,char const * pSettingName_,LayerSettingTypeEXT type_,ArrayProxyNoTemporaries<const uint64_t> const & values_)
```

AST · строки 83651–83659

```
83652 Инициализирует — : pLayerName( pLayerName_ ) , pSettingName( pSettingName_ ) , type( type_ ) , valueCount( static_cast<uint32_t>( values_.size() ) ) , pValues( values_.data() )
83658 Вызывает VULKAN_HPP_ASSERT( isSameType<uint64_t>( type ) )
```

<a id="sym-1965648"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83661 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(char const * pLayerName_,char const * pSettingName_,LayerSettingTypeEXT type_,ArrayProxyNoTemporaries<const float> const & values_)
```

AST · строки 83661–83669

```
83662 Инициализирует — : pLayerName( pLayerName_ ) , pSettingName( pSettingName_ ) , type( type_ ) , valueCount( static_cast<uint32_t>( values_.size() ) ) , pValues( values_.data() )
83668 Вызывает VULKAN_HPP_ASSERT( isSameType<float>( type ) )
```

<a id="sym-1965649"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83671 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(char const * pLayerName_,char const * pSettingName_,LayerSettingTypeEXT type_,ArrayProxyNoTemporaries<const double> const & values_)
```

AST · строки 83671–83679

```
83672 Инициализирует — : pLayerName( pLayerName_ ) , pSettingName( pSettingName_ ) , type( type_ ) , valueCount( static_cast<uint32_t>( values_.size() ) ) , pValues( values_.data() )
83678 Вызывает VULKAN_HPP_ASSERT( isSameType<double>( type ) )
```

<a id="sym-1965650"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83681 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::LayerSettingEXT(char const * pLayerName_,char const * pSettingName_,LayerSettingTypeEXT type_,ArrayProxyNoTemporaries<const char * > const & values_)
```

AST · строки 83681–83689

```
83682 Инициализирует — : pLayerName( pLayerName_ ) , pSettingName( pSettingName_ ) , type( type_ ) , valueCount( static_cast<uint32_t>( values_.size() ) ) , pValues( values_.data() )
83688 Вызывает VULKAN_HPP_ASSERT( isSameType<char *>( type ) )
```

<a id="sym-1965651"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83692 · prototype

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator =(LayerSettingEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965652"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83695 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator =(VkLayerSettingEXT const & rhs)
```

Границы Ctags · строки 83695–83699

```
83697 Записывает в *this значение *reinterpret_cast<LayerSettingEXT const *>( &rhs )
83698 Возвращает *this
```

<a id="sym-1965653"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPLayerName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83702 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPLayerName(const char * pLayerName_)
```

Границы Ctags · строки 83702–83706

```
83704 Записывает в pLayerName значение pLayerName_
83705 Возвращает *this
```

<a id="sym-1965654"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPLayerName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83708 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT && VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPLayerName(const char * pLayerName_)
```

Границы Ctags · строки 83708–83712

```
83710 Записывает в pLayerName значение pLayerName_
83711 Возвращает std::move( *this )
```

<a id="sym-1965655"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPSettingName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83714 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPSettingName(const char * pSettingName_)
```

Границы Ctags · строки 83714–83718

```
83716 Записывает в pSettingName значение pSettingName_
83717 Возвращает *this
```

<a id="sym-1965656"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPSettingName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83720 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT && VULKAN_HPP_NAMESPACE::LayerSettingEXT::setPSettingName(const char * pSettingName_)
```

Границы Ctags · строки 83720–83724

```
83722 Записывает в pSettingName значение pSettingName_
83723 Возвращает std::move( *this )
```

<a id="sym-1965657"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83726 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setType(LayerSettingTypeEXT type_)
```

Границы Ctags · строки 83726–83730

```
83728 Записывает в type значение type_
83729 Возвращает *this
```

<a id="sym-1965658"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83732 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT && VULKAN_HPP_NAMESPACE::LayerSettingEXT::setType(LayerSettingTypeEXT type_)
```

Границы Ctags · строки 83732–83736

```
83734 Записывает в type значение type_
83735 Возвращает std::move( *this )
```

<a id="sym-1965659"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83738 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValueCount(uint32_t valueCount_)
```

Границы Ctags · строки 83738–83742

```
83740 Записывает в valueCount значение valueCount_
83741 Возвращает *this
```

<a id="sym-1965660"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83744 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingEXT && VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValueCount(uint32_t valueCount_)
```

Границы Ctags · строки 83744–83748

```
83746 Записывает в valueCount значение valueCount_
83747 Возвращает std::move( *this )
```

<a id="sym-1965661"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83751 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues(ArrayProxyNoTemporaries<const int32_t> const & values_)
```

Границы Ctags · строки 83751–83756

```
83753 Записывает в valueCount значение static_cast<uint32_t>( values_.size() )
83754 Записывает в pValues значение values_.data()
83755 Возвращает *this
```

<a id="sym-1965662"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83758 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues(ArrayProxyNoTemporaries<const int64_t> const & values_)
```

Границы Ctags · строки 83758–83763

```
83760 Записывает в valueCount значение static_cast<uint32_t>( values_.size() )
83761 Записывает в pValues значение values_.data()
83762 Возвращает *this
```

<a id="sym-1965663"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83765 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues(ArrayProxyNoTemporaries<const uint32_t> const & values_)
```

Границы Ctags · строки 83765–83770

```
83767 Записывает в valueCount значение static_cast<uint32_t>( values_.size() )
83768 Записывает в pValues значение values_.data()
83769 Возвращает *this
```

<a id="sym-1965664"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83772 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues(ArrayProxyNoTemporaries<const uint64_t> const & values_)
```

Границы Ctags · строки 83772–83777

```
83774 Записывает в valueCount значение static_cast<uint32_t>( values_.size() )
83775 Записывает в pValues значение values_.data()
83776 Возвращает *this
```

<a id="sym-1965665"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83779 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues(ArrayProxyNoTemporaries<const float> const & values_)
```

Границы Ctags · строки 83779–83784

```
83781 Записывает в valueCount значение static_cast<uint32_t>( values_.size() )
83782 Записывает в pValues значение values_.data()
83783 Возвращает *this
```

<a id="sym-1965666"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83786 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues(ArrayProxyNoTemporaries<const double> const & values_)
```

Границы Ctags · строки 83786–83791

```
83788 Записывает в valueCount значение static_cast<uint32_t>( values_.size() )
83789 Записывает в pValues значение values_.data()
83790 Возвращает *this
```

<a id="sym-1965667"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83793 · function

```
LayerSettingEXT & VULKAN_HPP_NAMESPACE::LayerSettingEXT::setValues(ArrayProxyNoTemporaries<const char * > const & values_)
```

Границы Ctags · строки 83793–83798

```
83795 Записывает в valueCount значение static_cast<uint32_t>( values_.size() )
83796 Записывает в pValues значение values_.data()
83797 Возвращает *this
```

<a id="sym-1965668"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83802 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT const&() const
```

Границы Ctags · строки 83802–83805

```
83804 Возвращает *reinterpret_cast<const VkLayerSettingEXT *>( this )
```

<a id="sym-1965669"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83807 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT&()
```

Границы Ctags · строки 83807–83810

```
83809 Возвращает *reinterpret_cast<VkLayerSettingEXT *>( this )
```

<a id="sym-1965670"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83812 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT const*() const
```

Границы Ctags · строки 83812–83815

```
83814 Возвращает reinterpret_cast<const VkLayerSettingEXT *>( this )
```

<a id="sym-1965671"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83817 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator VkLayerSettingEXT*()
```

Границы Ctags · строки 83817–83820

```
83819 Возвращает reinterpret_cast<VkLayerSettingEXT *>( this )
```

<a id="sym-1965672"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83824 · function

```
std::tuple<const char * const &,const char * const &,LayerSettingTypeEXT const &,uint32_t const &,const void * const &> VULKAN_HPP_NAMESPACE::LayerSettingEXT::reflect() const
```

Возвращает результат std::tie с аргументами  pLayerName, pSettingName, type, valueCount, pValues . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83824–83827

```
83826 Возвращает std::tie( pLayerName, pSettingName, type, valueCount, pValues )
```

<a id="sym-1965673"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83831 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator <=>(LayerSettingEXT const & rhs) const
```

AST · строки 83831–83847

```
83833 Если ( pLayerName != rhs.pLayerName )
83834   Если ( auto cmp = strcmp( pLayerName, rhs.pLayerName ); cmp != 0 )
83835     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
83836 Если ( pSettingName != rhs.pSettingName )
83837   Если ( auto cmp = strcmp( pSettingName, rhs.pSettingName ); cmp != 0 )
83838     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
83839 Если ( auto cmp = type <=> rhs.type; cmp != 0 )
83840   Возвращает cmp
83841 Если ( auto cmp = valueCount <=> rhs.valueCount; cmp != 0 )
83842   Возвращает cmp
83843 Если ( auto cmp = pValues <=> rhs.pValues; cmp != 0 )
83844   Возвращает cmp
83846 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1965674"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83850 · function

```
bool VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator ==(LayerSettingEXT const & rhs) const
```

AST · строки 83850–83855

```
83852 Возвращает ( ( pLayerName == rhs.pLayerName ) || ( strcmp( pLayerName, rhs.pLayerName ) == 0 ) ) && ( ( pSettingName == rhs.pSettingName ) || ( strcmp( pSettingName, rhs.pSettingName ) == 0 ) ) && ( type == rhs.type ) && ( valueCount == rhs.valueCount ) && ( pValues == rhs.pValues )
```

<a id="sym-1965675"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83857 · function

```
bool VULKAN_HPP_NAMESPACE::LayerSettingEXT::operator !=(LayerSettingEXT const & rhs) const
```

AST · строки 83857–83860

```
83859 Возвращает !operator==( rhs )
```

<a id="sym-1965676"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83888 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT(uint32_t settingCount_={},const LayerSettingEXT * pSettings_={},const void * pNext_=nullptr)
```

AST · строки 83888–83893

```
83889 Инициализирует — : pNext{ pNext_ } , settingCount{ settingCount_ } , pSettings{ pSettings_ }
83892 Пустое тело функции.
```

<a id="sym-1965677"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83895 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT(LayerSettingsCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965678"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83897 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT(VkLayerSettingsCreateInfoEXT const & rhs)
```

AST · строки 83897–83900

```
83898 Инициализирует — : LayerSettingsCreateInfoEXT( *reinterpret_cast<LayerSettingsCreateInfoEXT const *>( &rhs ) )
83899 Пустое тело функции.
```

<a id="sym-1965679"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83903 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::LayerSettingsCreateInfoEXT(ArrayProxyNoTemporaries<const LayerSettingEXT> const & settings_,const void * pNext_=nullptr)
```

AST · строки 83903–83906

```
83904 Инициализирует — : pNext( pNext_ ), settingCount( static_cast<uint32_t>( settings_.size() ) ), pSettings( settings_.data() )
83905 Пустое тело функции.
```

<a id="sym-1965680"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83909 · prototype

```
LayerSettingsCreateInfoEXT & VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator =(LayerSettingsCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965681"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83912 · function

```
LayerSettingsCreateInfoEXT & VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator =(VkLayerSettingsCreateInfoEXT const & rhs)
```

Границы Ctags · строки 83912–83916

```
83914 Записывает в *this значение *reinterpret_cast<LayerSettingsCreateInfoEXT const *>( &rhs )
83915 Возвращает *this
```

<a id="sym-1965682"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83919 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingsCreateInfoEXT & VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 83919–83923

```
83921 Записывает в pNext значение pNext_
83922 Возвращает *this
```

<a id="sym-1965683"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83925 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingsCreateInfoEXT && VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 83925–83929

```
83927 Записывает в pNext значение pNext_
83928 Возвращает std::move( *this )
```

<a id="sym-1965684"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setSettingCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83931 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingsCreateInfoEXT & VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setSettingCount(uint32_t settingCount_)
```

Границы Ctags · строки 83931–83935

```
83933 Записывает в settingCount значение settingCount_
83934 Возвращает *this
```

<a id="sym-1965685"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setSettingCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83937 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingsCreateInfoEXT && VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setSettingCount(uint32_t settingCount_)
```

Границы Ctags · строки 83937–83941

```
83939 Записывает в settingCount значение settingCount_
83940 Возвращает std::move( *this )
```

<a id="sym-1965686"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPSettings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83943 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingsCreateInfoEXT & VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPSettings(const LayerSettingEXT * pSettings_)
```

Границы Ctags · строки 83943–83947

```
83945 Записывает в pSettings значение pSettings_
83946 Возвращает *this
```

<a id="sym-1965687"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPSettings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83949 · function

```
VULKAN_HPP_CONSTEXPR_14 LayerSettingsCreateInfoEXT && VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setPSettings(const LayerSettingEXT * pSettings_)
```

Границы Ctags · строки 83949–83953

```
83951 Записывает в pSettings значение pSettings_
83952 Возвращает std::move( *this )
```

<a id="sym-1965688"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setSettings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83956 · function

```
LayerSettingsCreateInfoEXT & VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::setSettings(ArrayProxyNoTemporaries<const LayerSettingEXT> const & settings_)
```

Границы Ctags · строки 83956–83961

```
83958 Записывает в settingCount значение static_cast<uint32_t>( settings_.size() )
83959 Записывает в pSettings значение settings_.data()
83960 Возвращает *this
```

<a id="sym-1965689"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83965 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT const&() const
```

Границы Ctags · строки 83965–83968

```
83967 Возвращает *reinterpret_cast<const VkLayerSettingsCreateInfoEXT *>( this )
```

<a id="sym-1965690"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83970 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT&()
```

Границы Ctags · строки 83970–83973

```
83972 Возвращает *reinterpret_cast<VkLayerSettingsCreateInfoEXT *>( this )
```

<a id="sym-1965691"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83975 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT const*() const
```

Границы Ctags · строки 83975–83978

```
83977 Возвращает reinterpret_cast<const VkLayerSettingsCreateInfoEXT *>( this )
```

<a id="sym-1965692"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83980 · function

```
VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator VkLayerSettingsCreateInfoEXT*()
```

Границы Ctags · строки 83980–83983

```
83982 Возвращает reinterpret_cast<VkLayerSettingsCreateInfoEXT *>( this )
```

<a id="sym-1965693"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83986 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const LayerSettingEXT * const &> VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, settingCount, pSettings . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83986–83989

```
83988 Возвращает std::tie( sType, pNext, settingCount, pSettings )
```

<a id="sym-1965694"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83993 · prototype

```
auto VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator <=>(LayerSettingsCreateInfoEXT const &) const
```

Явное объявление · строки 83993–83993

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965695"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 83995 · function

```
bool VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator ==(LayerSettingsCreateInfoEXT const & rhs) const
```

AST · строки 83995–84002

```
83997 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
83998   Возвращает this->reflect() == rhs.reflect()
83999   Ветка препроцессора — # else
84000     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( settingCount == rhs.settingCount ) && ( pSettings == rhs.pSettings )
```

<a id="sym-1965696"></a>

## VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84004 · function

```
bool VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT::operator !=(LayerSettingsCreateInfoEXT const & rhs) const
```

AST · строки 84004–84007

```
84006 Возвращает !operator==( rhs )
```

<a id="sym-1965697"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::MacOSSurfaceCreateInfoMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84042 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::MacOSSurfaceCreateInfoMVK(MacOSSurfaceCreateFlagsMVK flags_={},const void * pView_={},const void * pNext_=nullptr)
```

AST · строки 84042–84047

```
84043 Инициализирует — : pNext{ pNext_ } , flags{ flags_ } , pView{ pView_ }
84046 Пустое тело функции.
```

<a id="sym-1965698"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::MacOSSurfaceCreateInfoMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84049 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::MacOSSurfaceCreateInfoMVK(MacOSSurfaceCreateInfoMVK const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965699"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::MacOSSurfaceCreateInfoMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84051 · function

```
VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::MacOSSurfaceCreateInfoMVK(VkMacOSSurfaceCreateInfoMVK const & rhs)
```

AST · строки 84051–84054

```
84052 Инициализирует — : MacOSSurfaceCreateInfoMVK( *reinterpret_cast<MacOSSurfaceCreateInfoMVK const *>( &rhs ) )
84053 Пустое тело функции.
```

<a id="sym-1965700"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84056 · prototype

```
MacOSSurfaceCreateInfoMVK & VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator =(MacOSSurfaceCreateInfoMVK const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965701"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84059 · function

```
MacOSSurfaceCreateInfoMVK & VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator =(VkMacOSSurfaceCreateInfoMVK const & rhs)
```

Границы Ctags · строки 84059–84063

```
84061 Записывает в *this значение *reinterpret_cast<MacOSSurfaceCreateInfoMVK const *>( &rhs )
84062 Возвращает *this
```

<a id="sym-1965702"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84066 · function

```
VULKAN_HPP_CONSTEXPR_14 MacOSSurfaceCreateInfoMVK & VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPNext(const void * pNext_)
```

Границы Ctags · строки 84066–84070

```
84068 Записывает в pNext значение pNext_
84069 Возвращает *this
```

<a id="sym-1965703"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84072 · function

```
VULKAN_HPP_CONSTEXPR_14 MacOSSurfaceCreateInfoMVK && VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPNext(const void * pNext_)
```

Границы Ctags · строки 84072–84076

```
84074 Записывает в pNext значение pNext_
84075 Возвращает std::move( *this )
```

<a id="sym-1965704"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84078 · function

```
VULKAN_HPP_CONSTEXPR_14 MacOSSurfaceCreateInfoMVK & VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setFlags(MacOSSurfaceCreateFlagsMVK flags_)
```

Границы Ctags · строки 84078–84082

```
84080 Записывает в flags значение flags_
84081 Возвращает *this
```

<a id="sym-1965705"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84084 · function

```
VULKAN_HPP_CONSTEXPR_14 MacOSSurfaceCreateInfoMVK && VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setFlags(MacOSSurfaceCreateFlagsMVK flags_)
```

Границы Ctags · строки 84084–84088

```
84086 Записывает в flags значение flags_
84087 Возвращает std::move( *this )
```

<a id="sym-1965706"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84090 · function

```
VULKAN_HPP_CONSTEXPR_14 MacOSSurfaceCreateInfoMVK & VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPView(const void * pView_)
```

Границы Ctags · строки 84090–84094

```
84092 Записывает в pView значение pView_
84093 Возвращает *this
```

<a id="sym-1965707"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84096 · function

```
VULKAN_HPP_CONSTEXPR_14 MacOSSurfaceCreateInfoMVK && VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::setPView(const void * pView_)
```

Границы Ctags · строки 84096–84100

```
84098 Записывает в pView значение pView_
84099 Возвращает std::move( *this )
```

<a id="sym-1965708"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84103 · function

```
VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK const&() const
```

Границы Ctags · строки 84103–84106

```
84105 Возвращает *reinterpret_cast<const VkMacOSSurfaceCreateInfoMVK *>( this )
```

<a id="sym-1965709"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84108 · function

```
VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK&()
```

Границы Ctags · строки 84108–84111

```
84110 Возвращает *reinterpret_cast<VkMacOSSurfaceCreateInfoMVK *>( this )
```

<a id="sym-1965710"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84113 · function

```
VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK const*() const
```

Границы Ctags · строки 84113–84116

```
84115 Возвращает reinterpret_cast<const VkMacOSSurfaceCreateInfoMVK *>( this )
```

<a id="sym-1965711"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84118 · function

```
VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator VkMacOSSurfaceCreateInfoMVK*()
```

Границы Ctags · строки 84118–84121

```
84120 Возвращает reinterpret_cast<VkMacOSSurfaceCreateInfoMVK *>( this )
```

<a id="sym-1965712"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84124 · function

```
std::tuple<StructureType const &,const void * const &,MacOSSurfaceCreateFlagsMVK const &,const void * const &> VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pView . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84124–84127

```
84126 Возвращает std::tie( sType, pNext, flags, pView )
```

<a id="sym-1965713"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84131 · prototype

```
auto VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator <=>(MacOSSurfaceCreateInfoMVK const &) const
```

Явное объявление · строки 84131–84131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965714"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84133 · function

```
bool VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator ==(MacOSSurfaceCreateInfoMVK const & rhs) const
```

AST · строки 84133–84140

```
84135 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
84136   Возвращает this->reflect() == rhs.reflect()
84137   Ветка препроцессора — # else
84138     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( pView == rhs.pView )
```

<a id="sym-1965715"></a>

## VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84142 · function

```
bool VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK::operator !=(MacOSSurfaceCreateInfoMVK const & rhs) const
```

AST · строки 84142–84145

```
84144 Возвращает !operator==( rhs )
```

<a id="sym-1965716"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::MappedMemoryRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84180 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MappedMemoryRange::MappedMemoryRange(DeviceMemory memory_={},DeviceSize offset_={},DeviceSize size_={},const void * pNext_=nullptr)
```

AST · строки 84180–84186

```
84181 Инициализирует — : pNext{ pNext_ } , memory{ memory_ } , offset{ offset_ } , size{ size_ }
84185 Пустое тело функции.
```

<a id="sym-1965717"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::MappedMemoryRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84188 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MappedMemoryRange::MappedMemoryRange(MappedMemoryRange const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965718"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::MappedMemoryRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84190 · function

```
VULKAN_HPP_NAMESPACE::MappedMemoryRange::MappedMemoryRange(VkMappedMemoryRange const & rhs)
```

AST · строки 84190–84190

```
84190 Инициализирует — : MappedMemoryRange( *reinterpret_cast<MappedMemoryRange const *>( &rhs ) )
84190 Пустое тело функции.
```

<a id="sym-1965719"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84192 · prototype

```
MappedMemoryRange & VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator =(MappedMemoryRange const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965720"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84195 · function

```
MappedMemoryRange & VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator =(VkMappedMemoryRange const & rhs)
```

Границы Ctags · строки 84195–84199

```
84197 Записывает в *this значение *reinterpret_cast<MappedMemoryRange const *>( &rhs )
84198 Возвращает *this
```

<a id="sym-1965721"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84202 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange & VULKAN_HPP_NAMESPACE::MappedMemoryRange::setPNext(const void * pNext_)
```

Границы Ctags · строки 84202–84206

```
84204 Записывает в pNext значение pNext_
84205 Возвращает *this
```

<a id="sym-1965722"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84208 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange && VULKAN_HPP_NAMESPACE::MappedMemoryRange::setPNext(const void * pNext_)
```

Границы Ctags · строки 84208–84212

```
84210 Записывает в pNext значение pNext_
84211 Возвращает std::move( *this )
```

<a id="sym-1965723"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84214 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange & VULKAN_HPP_NAMESPACE::MappedMemoryRange::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 84214–84218

```
84216 Записывает в memory значение memory_
84217 Возвращает *this
```

<a id="sym-1965724"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84220 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange && VULKAN_HPP_NAMESPACE::MappedMemoryRange::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 84220–84224

```
84222 Записывает в memory значение memory_
84223 Возвращает std::move( *this )
```

<a id="sym-1965725"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84226 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange & VULKAN_HPP_NAMESPACE::MappedMemoryRange::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 84226–84230

```
84228 Записывает в offset значение offset_
84229 Возвращает *this
```

<a id="sym-1965726"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84232 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange && VULKAN_HPP_NAMESPACE::MappedMemoryRange::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 84232–84236

```
84234 Записывает в offset значение offset_
84235 Возвращает std::move( *this )
```

<a id="sym-1965727"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84238 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange & VULKAN_HPP_NAMESPACE::MappedMemoryRange::setSize(DeviceSize size_)
```

Границы Ctags · строки 84238–84242

```
84240 Записывает в size значение size_
84241 Возвращает *this
```

<a id="sym-1965728"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84244 · function

```
VULKAN_HPP_CONSTEXPR_14 MappedMemoryRange && VULKAN_HPP_NAMESPACE::MappedMemoryRange::setSize(DeviceSize size_)
```

Границы Ctags · строки 84244–84248

```
84246 Записывает в size значение size_
84247 Возвращает std::move( *this )
```

<a id="sym-1965729"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84251 · function

```
VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange const&() const
```

Границы Ctags · строки 84251–84254

```
84253 Возвращает *reinterpret_cast<const VkMappedMemoryRange *>( this )
```

<a id="sym-1965730"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84256 · function

```
VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange&()
```

Границы Ctags · строки 84256–84259

```
84258 Возвращает *reinterpret_cast<VkMappedMemoryRange *>( this )
```

<a id="sym-1965731"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84261 · function

```
VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange const*() const
```

Границы Ctags · строки 84261–84264

```
84263 Возвращает reinterpret_cast<const VkMappedMemoryRange *>( this )
```

<a id="sym-1965732"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84266 · function

```
VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator VkMappedMemoryRange*()
```

Границы Ctags · строки 84266–84269

```
84268 Возвращает reinterpret_cast<VkMappedMemoryRange *>( this )
```

<a id="sym-1965733"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84272 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::MappedMemoryRange::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory, offset, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84272–84275

```
84274 Возвращает std::tie( sType, pNext, memory, offset, size )
```

<a id="sym-1965734"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84279 · prototype

```
auto VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator <=>(MappedMemoryRange const &) const
```

Явное объявление · строки 84279–84279

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965735"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84281 · function

```
bool VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator ==(MappedMemoryRange const & rhs) const
```

AST · строки 84281–84288

```
84283 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
84284   Возвращает this->reflect() == rhs.reflect()
84285   Ветка препроцессора — # else
84286     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory ) && ( offset == rhs.offset ) && ( size == rhs.size )
```

<a id="sym-1965736"></a>

## VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84290 · function

```
bool VULKAN_HPP_NAMESPACE::MappedMemoryRange::operator !=(MappedMemoryRange const & rhs) const
```

AST · строки 84290–84293

```
84292 Возвращает !operator==( rhs )
```

<a id="sym-1965737"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::MemoryAllocateFlagsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84328 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::MemoryAllocateFlagsInfo(MemoryAllocateFlags flags_={},uint32_t deviceMask_={},const void * pNext_=nullptr)
```

AST · строки 84328–84333

```
84329 Инициализирует — : pNext{ pNext_ } , flags{ flags_ } , deviceMask{ deviceMask_ }
84332 Пустое тело функции.
```

<a id="sym-1965738"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::MemoryAllocateFlagsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84335 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::MemoryAllocateFlagsInfo(MemoryAllocateFlagsInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965739"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::MemoryAllocateFlagsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84337 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::MemoryAllocateFlagsInfo(VkMemoryAllocateFlagsInfo const & rhs)
```

AST · строки 84337–84340

```
84338 Инициализирует — : MemoryAllocateFlagsInfo( *reinterpret_cast<MemoryAllocateFlagsInfo const *>( &rhs ) )
84339 Пустое тело функции.
```

<a id="sym-1965740"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84342 · prototype

```
MemoryAllocateFlagsInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator =(MemoryAllocateFlagsInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965741"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84345 · function

```
MemoryAllocateFlagsInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator =(VkMemoryAllocateFlagsInfo const & rhs)
```

Границы Ctags · строки 84345–84349

```
84347 Записывает в *this значение *reinterpret_cast<MemoryAllocateFlagsInfo const *>( &rhs )
84348 Возвращает *this
```

<a id="sym-1965742"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84352 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateFlagsInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 84352–84356

```
84354 Записывает в pNext значение pNext_
84355 Возвращает *this
```

<a id="sym-1965743"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84358 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateFlagsInfo && VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 84358–84362

```
84360 Записывает в pNext значение pNext_
84361 Возвращает std::move( *this )
```

<a id="sym-1965744"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84364 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateFlagsInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setFlags(MemoryAllocateFlags flags_)
```

Границы Ctags · строки 84364–84368

```
84366 Записывает в flags значение flags_
84367 Возвращает *this
```

<a id="sym-1965745"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84370 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateFlagsInfo && VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setFlags(MemoryAllocateFlags flags_)
```

Границы Ctags · строки 84370–84374

```
84372 Записывает в flags значение flags_
84373 Возвращает std::move( *this )
```

<a id="sym-1965746"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84376 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateFlagsInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setDeviceMask(uint32_t deviceMask_)
```

Границы Ctags · строки 84376–84380

```
84378 Записывает в deviceMask значение deviceMask_
84379 Возвращает *this
```

<a id="sym-1965747"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84382 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateFlagsInfo && VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::setDeviceMask(uint32_t deviceMask_)
```

Границы Ctags · строки 84382–84386

```
84384 Записывает в deviceMask значение deviceMask_
84385 Возвращает std::move( *this )
```

<a id="sym-1965748"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84389 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo const&() const
```

Границы Ctags · строки 84389–84392

```
84391 Возвращает *reinterpret_cast<const VkMemoryAllocateFlagsInfo *>( this )
```

<a id="sym-1965749"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84394 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo&()
```

Границы Ctags · строки 84394–84397

```
84396 Возвращает *reinterpret_cast<VkMemoryAllocateFlagsInfo *>( this )
```

<a id="sym-1965750"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84399 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo const*() const
```

Границы Ctags · строки 84399–84402

```
84401 Возвращает reinterpret_cast<const VkMemoryAllocateFlagsInfo *>( this )
```

<a id="sym-1965751"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84404 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator VkMemoryAllocateFlagsInfo*()
```

Границы Ctags · строки 84404–84407

```
84406 Возвращает reinterpret_cast<VkMemoryAllocateFlagsInfo *>( this )
```

<a id="sym-1965752"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84410 · function

```
std::tuple<StructureType const &,const void * const &,MemoryAllocateFlags const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, deviceMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84410–84413

```
84412 Возвращает std::tie( sType, pNext, flags, deviceMask )
```

<a id="sym-1965753"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84417 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator <=>(MemoryAllocateFlagsInfo const &) const
```

Явное объявление · строки 84417–84417

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965754"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84419 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator ==(MemoryAllocateFlagsInfo const & rhs) const
```

AST · строки 84419–84426

```
84421 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
84422   Возвращает this->reflect() == rhs.reflect()
84423   Ветка препроцессора — # else
84424     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( deviceMask == rhs.deviceMask )
```

<a id="sym-1965755"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84428 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo::operator !=(MemoryAllocateFlagsInfo const & rhs) const
```

AST · строки 84428–84431

```
84430 Возвращает !operator==( rhs )
```

<a id="sym-1965756"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::MemoryAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84467 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::MemoryAllocateInfo(DeviceSize allocationSize_={},uint32_t memoryTypeIndex_={},const void * pNext_=nullptr)
```

AST · строки 84467–84472

```
84468 Инициализирует — : pNext{ pNext_ } , allocationSize{ allocationSize_ } , memoryTypeIndex{ memoryTypeIndex_ }
84471 Пустое тело функции.
```

<a id="sym-1965757"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::MemoryAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84474 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::MemoryAllocateInfo(MemoryAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965758"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::MemoryAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84476 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::MemoryAllocateInfo(VkMemoryAllocateInfo const & rhs)
```

AST · строки 84476–84476

```
84476 Инициализирует — : MemoryAllocateInfo( *reinterpret_cast<MemoryAllocateInfo const *>( &rhs ) )
84476 Пустое тело функции.
```

<a id="sym-1965759"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84478 · prototype

```
MemoryAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator =(MemoryAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965760"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84481 · function

```
MemoryAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator =(VkMemoryAllocateInfo const & rhs)
```

Границы Ctags · строки 84481–84485

```
84483 Записывает в *this значение *reinterpret_cast<MemoryAllocateInfo const *>( &rhs )
84484 Возвращает *this
```

<a id="sym-1965761"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84488 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 84488–84492

```
84490 Записывает в pNext значение pNext_
84491 Возвращает *this
```

<a id="sym-1965762"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84494 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 84494–84498

```
84496 Записывает в pNext значение pNext_
84497 Возвращает std::move( *this )
```

<a id="sym-1965763"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setAllocationSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84500 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setAllocationSize(DeviceSize allocationSize_)
```

Границы Ctags · строки 84500–84504

```
84502 Записывает в allocationSize значение allocationSize_
84503 Возвращает *this
```

<a id="sym-1965764"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setAllocationSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84506 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setAllocationSize(DeviceSize allocationSize_)
```

Границы Ctags · строки 84506–84510

```
84508 Записывает в allocationSize значение allocationSize_
84509 Возвращает std::move( *this )
```

<a id="sym-1965765"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84512 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setMemoryTypeIndex(uint32_t memoryTypeIndex_)
```

Границы Ctags · строки 84512–84516

```
84514 Записывает в memoryTypeIndex значение memoryTypeIndex_
84515 Возвращает *this
```

<a id="sym-1965766"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84518 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::setMemoryTypeIndex(uint32_t memoryTypeIndex_)
```

Границы Ctags · строки 84518–84522

```
84520 Записывает в memoryTypeIndex значение memoryTypeIndex_
84521 Возвращает std::move( *this )
```

<a id="sym-1965767"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84525 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo const&() const
```

Границы Ctags · строки 84525–84528

```
84527 Возвращает *reinterpret_cast<const VkMemoryAllocateInfo *>( this )
```

<a id="sym-1965768"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84530 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo&()
```

Границы Ctags · строки 84530–84533

```
84532 Возвращает *reinterpret_cast<VkMemoryAllocateInfo *>( this )
```

<a id="sym-1965769"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84535 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo const*() const
```

Границы Ctags · строки 84535–84538

```
84537 Возвращает reinterpret_cast<const VkMemoryAllocateInfo *>( this )
```

<a id="sym-1965770"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84540 · function

```
VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator VkMemoryAllocateInfo*()
```

Границы Ctags · строки 84540–84543

```
84542 Возвращает reinterpret_cast<VkMemoryAllocateInfo *>( this )
```

<a id="sym-1965771"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84546 · function

```
std::tuple<StructureType const &,const void * const &,DeviceSize const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, allocationSize, memoryTypeIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84546–84549

```
84548 Возвращает std::tie( sType, pNext, allocationSize, memoryTypeIndex )
```

<a id="sym-1965772"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84553 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator <=>(MemoryAllocateInfo const &) const
```

Явное объявление · строки 84553–84553

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965773"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84555 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator ==(MemoryAllocateInfo const & rhs) const
```

AST · строки 84555–84562

```
84557 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
84558   Возвращает this->reflect() == rhs.reflect()
84559   Ветка препроцессора — # else
84560     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( allocationSize == rhs.allocationSize ) && ( memoryTypeIndex == rhs.memoryTypeIndex )
```

<a id="sym-1965774"></a>

## VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84564 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryAllocateInfo::operator !=(MemoryAllocateInfo const & rhs) const
```

AST · строки 84564–84567

```
84566 Возвращает !operator==( rhs )
```

<a id="sym-1965775"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::MemoryBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84600 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryBarrier::MemoryBarrier(AccessFlags srcAccessMask_={},AccessFlags dstAccessMask_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 84600–84605

```
84604 Пустое тело функции.
```

<a id="sym-1965776"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::MemoryBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84607 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryBarrier::MemoryBarrier(MemoryBarrier const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965777"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::MemoryBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84609 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier::MemoryBarrier(VkMemoryBarrier const & rhs)
```

AST · строки 84609–84609

```
84609 Инициализирует — : MemoryBarrier( *reinterpret_cast<MemoryBarrier const *>( &rhs ) )
84609 Пустое тело функции.
```

<a id="sym-1965778"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84611 · prototype

```
MemoryBarrier & VULKAN_HPP_NAMESPACE::MemoryBarrier::operator =(MemoryBarrier const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965779"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84614 · function

```
MemoryBarrier & VULKAN_HPP_NAMESPACE::MemoryBarrier::operator =(VkMemoryBarrier const & rhs)
```

Границы Ctags · строки 84614–84618

```
84616 Записывает в *this значение *reinterpret_cast<MemoryBarrier const *>( &rhs )
84617 Возвращает *this
```

<a id="sym-1965780"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84621 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier & VULKAN_HPP_NAMESPACE::MemoryBarrier::setPNext(const void * pNext_)
```

Границы Ctags · строки 84621–84625

```
84623 Записывает в pNext значение pNext_
84624 Возвращает *this
```

<a id="sym-1965781"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84627 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier && VULKAN_HPP_NAMESPACE::MemoryBarrier::setPNext(const void * pNext_)
```

Границы Ctags · строки 84627–84631

```
84629 Записывает в pNext значение pNext_
84630 Возвращает std::move( *this )
```

<a id="sym-1965782"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84633 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier & VULKAN_HPP_NAMESPACE::MemoryBarrier::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 84633–84637

```
84635 Записывает в srcAccessMask значение srcAccessMask_
84636 Возвращает *this
```

<a id="sym-1965783"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84639 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier && VULKAN_HPP_NAMESPACE::MemoryBarrier::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 84639–84643

```
84641 Записывает в srcAccessMask значение srcAccessMask_
84642 Возвращает std::move( *this )
```

<a id="sym-1965784"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84645 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier & VULKAN_HPP_NAMESPACE::MemoryBarrier::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 84645–84649

```
84647 Записывает в dstAccessMask значение dstAccessMask_
84648 Возвращает *this
```

<a id="sym-1965785"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84651 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier && VULKAN_HPP_NAMESPACE::MemoryBarrier::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 84651–84655

```
84653 Записывает в dstAccessMask значение dstAccessMask_
84654 Возвращает std::move( *this )
```

<a id="sym-1965786"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84658 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier const&() const
```

Границы Ctags · строки 84658–84661

```
84660 Возвращает *reinterpret_cast<const VkMemoryBarrier *>( this )
```

<a id="sym-1965787"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84663 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier&()
```

Границы Ctags · строки 84663–84666

```
84665 Возвращает *reinterpret_cast<VkMemoryBarrier *>( this )
```

<a id="sym-1965788"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84668 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier const*() const
```

Границы Ctags · строки 84668–84671

```
84670 Возвращает reinterpret_cast<const VkMemoryBarrier *>( this )
```

<a id="sym-1965789"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84673 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier::operator VkMemoryBarrier*()
```

Границы Ctags · строки 84673–84676

```
84675 Возвращает reinterpret_cast<VkMemoryBarrier *>( this )
```

<a id="sym-1965790"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84679 · function

```
std::tuple<StructureType const &,const void * const &,AccessFlags const &,AccessFlags const &> VULKAN_HPP_NAMESPACE::MemoryBarrier::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcAccessMask, dstAccessMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84679–84682

```
84681 Возвращает std::tie( sType, pNext, srcAccessMask, dstAccessMask )
```

<a id="sym-1965791"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84686 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryBarrier::operator <=>(MemoryBarrier const &) const
```

Явное объявление · строки 84686–84686

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965792"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84688 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryBarrier::operator ==(MemoryBarrier const & rhs) const
```

AST · строки 84688–84695

```
84690 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
84691   Возвращает this->reflect() == rhs.reflect()
84692   Ветка препроцессора — # else
84693     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcAccessMask == rhs.srcAccessMask ) && ( dstAccessMask == rhs.dstAccessMask )
```

<a id="sym-1965793"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84697 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryBarrier::operator !=(MemoryBarrier const & rhs) const
```

AST · строки 84697–84700

```
84699 Возвращает !operator==( rhs )
```

<a id="sym-1965794"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::MemoryBarrierAccessFlags3KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84733 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::MemoryBarrierAccessFlags3KHR(AccessFlags3KHR srcAccessMask3_={},AccessFlags3KHR dstAccessMask3_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 84733–84740

```
84739 Пустое тело функции.
```

<a id="sym-1965795"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::MemoryBarrierAccessFlags3KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84742 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::MemoryBarrierAccessFlags3KHR(MemoryBarrierAccessFlags3KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965796"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::MemoryBarrierAccessFlags3KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84744 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::MemoryBarrierAccessFlags3KHR(VkMemoryBarrierAccessFlags3KHR const & rhs)
```

AST · строки 84744–84747

```
84745 Инициализирует — : MemoryBarrierAccessFlags3KHR( *reinterpret_cast<MemoryBarrierAccessFlags3KHR const *>( &rhs ) )
84746 Пустое тело функции.
```

<a id="sym-1965797"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84749 · prototype

```
MemoryBarrierAccessFlags3KHR & VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator =(MemoryBarrierAccessFlags3KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965798"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84752 · function

```
MemoryBarrierAccessFlags3KHR & VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator =(VkMemoryBarrierAccessFlags3KHR const & rhs)
```

Границы Ctags · строки 84752–84756

```
84754 Записывает в *this значение *reinterpret_cast<MemoryBarrierAccessFlags3KHR const *>( &rhs )
84755 Возвращает *this
```

<a id="sym-1965799"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84759 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrierAccessFlags3KHR & VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 84759–84763

```
84761 Записывает в pNext значение pNext_
84762 Возвращает *this
```

<a id="sym-1965800"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84765 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrierAccessFlags3KHR && VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 84765–84769

```
84767 Записывает в pNext значение pNext_
84768 Возвращает std::move( *this )
```

<a id="sym-1965801"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setSrcAccessMask3

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84771 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrierAccessFlags3KHR & VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setSrcAccessMask3(AccessFlags3KHR srcAccessMask3_)
```

Границы Ctags · строки 84771–84775

```
84773 Записывает в srcAccessMask3 значение srcAccessMask3_
84774 Возвращает *this
```

<a id="sym-1965802"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setSrcAccessMask3

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84777 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrierAccessFlags3KHR && VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setSrcAccessMask3(AccessFlags3KHR srcAccessMask3_)
```

Границы Ctags · строки 84777–84781

```
84779 Записывает в srcAccessMask3 значение srcAccessMask3_
84780 Возвращает std::move( *this )
```

<a id="sym-1965803"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setDstAccessMask3

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84783 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrierAccessFlags3KHR & VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setDstAccessMask3(AccessFlags3KHR dstAccessMask3_)
```

Границы Ctags · строки 84783–84787

```
84785 Записывает в dstAccessMask3 значение dstAccessMask3_
84786 Возвращает *this
```

<a id="sym-1965804"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setDstAccessMask3

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84789 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrierAccessFlags3KHR && VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::setDstAccessMask3(AccessFlags3KHR dstAccessMask3_)
```

Границы Ctags · строки 84789–84793

```
84791 Записывает в dstAccessMask3 значение dstAccessMask3_
84792 Возвращает std::move( *this )
```

<a id="sym-1965805"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84796 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR const&() const
```

Границы Ctags · строки 84796–84799

```
84798 Возвращает *reinterpret_cast<const VkMemoryBarrierAccessFlags3KHR *>( this )
```

<a id="sym-1965806"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84801 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR&()
```

Границы Ctags · строки 84801–84804

```
84803 Возвращает *reinterpret_cast<VkMemoryBarrierAccessFlags3KHR *>( this )
```

<a id="sym-1965807"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84806 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR const*() const
```

Границы Ctags · строки 84806–84809

```
84808 Возвращает reinterpret_cast<const VkMemoryBarrierAccessFlags3KHR *>( this )
```

<a id="sym-1965808"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84811 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator VkMemoryBarrierAccessFlags3KHR*()
```

Границы Ctags · строки 84811–84814

```
84813 Возвращает reinterpret_cast<VkMemoryBarrierAccessFlags3KHR *>( this )
```

<a id="sym-1965809"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84817 · function

```
std::tuple<StructureType const &,const void * const &,AccessFlags3KHR const &,AccessFlags3KHR const &> VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcAccessMask3, dstAccessMask3 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84817–84820

```
84819 Возвращает std::tie( sType, pNext, srcAccessMask3, dstAccessMask3 )
```

<a id="sym-1965810"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84824 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator <=>(MemoryBarrierAccessFlags3KHR const &) const
```

Явное объявление · строки 84824–84824

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965811"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84826 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator ==(MemoryBarrierAccessFlags3KHR const & rhs) const
```

AST · строки 84826–84833

```
84828 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
84829   Возвращает this->reflect() == rhs.reflect()
84830   Ветка препроцессора — # else
84831     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcAccessMask3 == rhs.srcAccessMask3 ) && ( dstAccessMask3 == rhs.dstAccessMask3 )
```

<a id="sym-1965812"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84835 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR::operator !=(MemoryBarrierAccessFlags3KHR const & rhs) const
```

AST · строки 84835–84838

```
84837 Возвращает !operator==( rhs )
```

<a id="sym-1965813"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::MemoryDedicatedAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84871 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::MemoryDedicatedAllocateInfo(Image image_={},Buffer buffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 84871–84876

```
84875 Пустое тело функции.
```

<a id="sym-1965814"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::MemoryDedicatedAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84878 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::MemoryDedicatedAllocateInfo(MemoryDedicatedAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965815"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::MemoryDedicatedAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84880 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::MemoryDedicatedAllocateInfo(VkMemoryDedicatedAllocateInfo const & rhs)
```

AST · строки 84880–84883

```
84881 Инициализирует — : MemoryDedicatedAllocateInfo( *reinterpret_cast<MemoryDedicatedAllocateInfo const *>( &rhs ) )
84882 Пустое тело функции.
```

<a id="sym-1965816"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84885 · prototype

```
MemoryDedicatedAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator =(MemoryDedicatedAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965817"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84888 · function

```
MemoryDedicatedAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator =(VkMemoryDedicatedAllocateInfo const & rhs)
```

Границы Ctags · строки 84888–84892

```
84890 Записывает в *this значение *reinterpret_cast<MemoryDedicatedAllocateInfo const *>( &rhs )
84891 Возвращает *this
```

<a id="sym-1965818"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84895 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 84895–84899

```
84897 Записывает в pNext значение pNext_
84898 Возвращает *this
```

<a id="sym-1965819"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84901 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 84901–84905

```
84903 Записывает в pNext значение pNext_
84904 Возвращает std::move( *this )
```

<a id="sym-1965820"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84907 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setImage(Image image_)
```

Границы Ctags · строки 84907–84911

```
84909 Записывает в image значение image_
84910 Возвращает *this
```

<a id="sym-1965821"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84913 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setImage(Image image_)
```

Границы Ctags · строки 84913–84917

```
84915 Записывает в image значение image_
84916 Возвращает std::move( *this )
```

<a id="sym-1965822"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84919 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 84919–84923

```
84921 Записывает в buffer значение buffer_
84922 Возвращает *this
```

<a id="sym-1965823"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84925 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 84925–84929

```
84927 Записывает в buffer значение buffer_
84928 Возвращает std::move( *this )
```

<a id="sym-1965824"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84932 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo const&() const
```

Границы Ctags · строки 84932–84935

```
84934 Возвращает *reinterpret_cast<const VkMemoryDedicatedAllocateInfo *>( this )
```

<a id="sym-1965825"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84937 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo&()
```

Границы Ctags · строки 84937–84940

```
84939 Возвращает *reinterpret_cast<VkMemoryDedicatedAllocateInfo *>( this )
```

<a id="sym-1965826"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84942 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo const*() const
```

Границы Ctags · строки 84942–84945

```
84944 Возвращает reinterpret_cast<const VkMemoryDedicatedAllocateInfo *>( this )
```

<a id="sym-1965827"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84947 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator VkMemoryDedicatedAllocateInfo*()
```

Границы Ctags · строки 84947–84950

```
84949 Возвращает reinterpret_cast<VkMemoryDedicatedAllocateInfo *>( this )
```

<a id="sym-1965828"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84953 · function

```
std::tuple<StructureType const &,const void * const &,Image const &,Buffer const &> VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, image, buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84953–84956

```
84955 Возвращает std::tie( sType, pNext, image, buffer )
```

<a id="sym-1965829"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84960 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator <=>(MemoryDedicatedAllocateInfo const &) const
```

Явное объявление · строки 84960–84960

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965830"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84962 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator ==(MemoryDedicatedAllocateInfo const & rhs) const
```

AST · строки 84962–84969

```
84964 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
84965   Возвращает this->reflect() == rhs.reflect()
84966   Ветка препроцессора — # else
84967     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( image == rhs.image ) && ( buffer == rhs.buffer )
```

<a id="sym-1965831"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 84971 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo::operator !=(MemoryDedicatedAllocateInfo const & rhs) const
```

AST · строки 84971–84974

```
84973 Возвращает !operator==( rhs )
```

<a id="sym-1965832"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::MemoryDedicatedAllocateInfoTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85010 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::MemoryDedicatedAllocateInfoTensorARM(TensorARM tensor_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 85010–85014

```
85013 Пустое тело функции.
```

<a id="sym-1965833"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::MemoryDedicatedAllocateInfoTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85016 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::MemoryDedicatedAllocateInfoTensorARM(MemoryDedicatedAllocateInfoTensorARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965834"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::MemoryDedicatedAllocateInfoTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85018 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::MemoryDedicatedAllocateInfoTensorARM(VkMemoryDedicatedAllocateInfoTensorARM const & rhs)
```

AST · строки 85018–85021

```
85019 Инициализирует — : MemoryDedicatedAllocateInfoTensorARM( *reinterpret_cast<MemoryDedicatedAllocateInfoTensorARM const *>( &rhs ) )
85020 Пустое тело функции.
```

<a id="sym-1965835"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85023 · prototype

```
MemoryDedicatedAllocateInfoTensorARM & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator =(MemoryDedicatedAllocateInfoTensorARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965836"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85026 · function

```
MemoryDedicatedAllocateInfoTensorARM & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator =(VkMemoryDedicatedAllocateInfoTensorARM const & rhs)
```

Границы Ctags · строки 85026–85030

```
85028 Записывает в *this значение *reinterpret_cast<MemoryDedicatedAllocateInfoTensorARM const *>( &rhs )
85029 Возвращает *this
```

<a id="sym-1965837"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85033 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfoTensorARM & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 85033–85037

```
85035 Записывает в pNext значение pNext_
85036 Возвращает *this
```

<a id="sym-1965838"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85039 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfoTensorARM && VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 85039–85043

```
85041 Записывает в pNext значение pNext_
85042 Возвращает std::move( *this )
```

<a id="sym-1965839"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85045 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfoTensorARM & VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 85045–85049

```
85047 Записывает в tensor значение tensor_
85048 Возвращает *this
```

<a id="sym-1965840"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85051 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryDedicatedAllocateInfoTensorARM && VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 85051–85055

```
85053 Записывает в tensor значение tensor_
85054 Возвращает std::move( *this )
```

<a id="sym-1965841"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85058 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM const&() const
```

Границы Ctags · строки 85058–85061

```
85060 Возвращает *reinterpret_cast<const VkMemoryDedicatedAllocateInfoTensorARM *>( this )
```

<a id="sym-1965842"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85063 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM&()
```

Границы Ctags · строки 85063–85066

```
85065 Возвращает *reinterpret_cast<VkMemoryDedicatedAllocateInfoTensorARM *>( this )
```

<a id="sym-1965843"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85068 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM const*() const
```

Границы Ctags · строки 85068–85071

```
85070 Возвращает reinterpret_cast<const VkMemoryDedicatedAllocateInfoTensorARM *>( this )
```

<a id="sym-1965844"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85073 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator VkMemoryDedicatedAllocateInfoTensorARM*()
```

Границы Ctags · строки 85073–85076

```
85075 Возвращает reinterpret_cast<VkMemoryDedicatedAllocateInfoTensorARM *>( this )
```

<a id="sym-1965845"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85079 · function

```
std::tuple<StructureType const &,const void * const &,TensorARM const &> VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensor . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85079–85082

```
85081 Возвращает std::tie( sType, pNext, tensor )
```

<a id="sym-1965846"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85086 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator <=>(MemoryDedicatedAllocateInfoTensorARM const &) const
```

Явное объявление · строки 85086–85086

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965847"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85088 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator ==(MemoryDedicatedAllocateInfoTensorARM const & rhs) const
```

AST · строки 85088–85095

```
85090 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85091   Возвращает this->reflect() == rhs.reflect()
85092   Ветка препроцессора — # else
85093     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensor == rhs.tensor )
```

<a id="sym-1965848"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85097 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM::operator !=(MemoryDedicatedAllocateInfoTensorARM const & rhs) const
```

AST · строки 85097–85100

```
85099 Возвращает !operator==( rhs )
```

<a id="sym-1965849"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::MemoryDedicatedRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85132 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::MemoryDedicatedRequirements(Bool32 prefersDedicatedAllocation_={},Bool32 requiresDedicatedAllocation_={},void * pNext_=nullptr)
```

Границы Ctags · строки 85132–85139

```
85138 Пустое тело функции.
```

<a id="sym-1965850"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::MemoryDedicatedRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85141 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::MemoryDedicatedRequirements(MemoryDedicatedRequirements const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965851"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::MemoryDedicatedRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85143 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::MemoryDedicatedRequirements(VkMemoryDedicatedRequirements const & rhs)
```

AST · строки 85143–85146

```
85144 Инициализирует — : MemoryDedicatedRequirements( *reinterpret_cast<MemoryDedicatedRequirements const *>( &rhs ) )
85145 Пустое тело функции.
```

<a id="sym-1965852"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85148 · prototype

```
MemoryDedicatedRequirements & VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator =(MemoryDedicatedRequirements const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965853"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85151 · function

```
MemoryDedicatedRequirements & VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator =(VkMemoryDedicatedRequirements const & rhs)
```

Границы Ctags · строки 85151–85155

```
85153 Записывает в *this значение *reinterpret_cast<MemoryDedicatedRequirements const *>( &rhs )
85154 Возвращает *this
```

<a id="sym-1965854"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85157 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements const&() const
```

Границы Ctags · строки 85157–85160

```
85159 Возвращает *reinterpret_cast<const VkMemoryDedicatedRequirements *>( this )
```

<a id="sym-1965855"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85162 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements&()
```

Границы Ctags · строки 85162–85165

```
85164 Возвращает *reinterpret_cast<VkMemoryDedicatedRequirements *>( this )
```

<a id="sym-1965856"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85167 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements const*() const
```

Границы Ctags · строки 85167–85170

```
85169 Возвращает reinterpret_cast<const VkMemoryDedicatedRequirements *>( this )
```

<a id="sym-1965857"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85172 · function

```
VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator VkMemoryDedicatedRequirements*()
```

Границы Ctags · строки 85172–85175

```
85174 Возвращает reinterpret_cast<VkMemoryDedicatedRequirements *>( this )
```

<a id="sym-1965858"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85178 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, prefersDedicatedAllocation, requiresDedicatedAllocation . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85178–85181

```
85180 Возвращает std::tie( sType, pNext, prefersDedicatedAllocation, requiresDedicatedAllocation )
```

<a id="sym-1965859"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85185 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator <=>(MemoryDedicatedRequirements const &) const
```

Явное объявление · строки 85185–85185

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965860"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85187 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator ==(MemoryDedicatedRequirements const & rhs) const
```

AST · строки 85187–85195

```
85189 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85190   Возвращает this->reflect() == rhs.reflect()
85191   Ветка препроцессора — # else
85192     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( prefersDedicatedAllocation == rhs.prefersDedicatedAllocation ) && ( requiresDedicatedAllocation == rhs.requiresDedicatedAllocation )
```

<a id="sym-1965861"></a>

## VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85197 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements::operator !=(MemoryDedicatedRequirements const & rhs) const
```

AST · строки 85197–85200

```
85199 Возвращает !operator==( rhs )
```

<a id="sym-1965862"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::MemoryFdPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85235 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::MemoryFdPropertiesKHR(uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

Границы Ctags · строки 85235–85239

```
85238 Пустое тело функции.
```

<a id="sym-1965863"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::MemoryFdPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85241 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::MemoryFdPropertiesKHR(MemoryFdPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965864"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::MemoryFdPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85243 · function

```
VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::MemoryFdPropertiesKHR(VkMemoryFdPropertiesKHR const & rhs)
```

AST · строки 85243–85246

```
85244 Инициализирует — : MemoryFdPropertiesKHR( *reinterpret_cast<MemoryFdPropertiesKHR const *>( &rhs ) )
85245 Пустое тело функции.
```

<a id="sym-1965865"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85248 · prototype

```
MemoryFdPropertiesKHR & VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator =(MemoryFdPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965866"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85251 · function

```
MemoryFdPropertiesKHR & VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator =(VkMemoryFdPropertiesKHR const & rhs)
```

Границы Ctags · строки 85251–85255

```
85253 Записывает в *this значение *reinterpret_cast<MemoryFdPropertiesKHR const *>( &rhs )
85254 Возвращает *this
```

<a id="sym-1965867"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85257 · function

```
VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR const&() const
```

Границы Ctags · строки 85257–85260

```
85259 Возвращает *reinterpret_cast<const VkMemoryFdPropertiesKHR *>( this )
```

<a id="sym-1965868"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85262 · function

```
VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR&()
```

Границы Ctags · строки 85262–85265

```
85264 Возвращает *reinterpret_cast<VkMemoryFdPropertiesKHR *>( this )
```

<a id="sym-1965869"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85267 · function

```
VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR const*() const
```

Границы Ctags · строки 85267–85270

```
85269 Возвращает reinterpret_cast<const VkMemoryFdPropertiesKHR *>( this )
```

<a id="sym-1965870"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85272 · function

```
VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator VkMemoryFdPropertiesKHR*()
```

Границы Ctags · строки 85272–85275

```
85274 Возвращает reinterpret_cast<VkMemoryFdPropertiesKHR *>( this )
```

<a id="sym-1965871"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85278 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85278–85281

```
85280 Возвращает std::tie( sType, pNext, memoryTypeBits )
```

<a id="sym-1965872"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85285 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator <=>(MemoryFdPropertiesKHR const &) const
```

Явное объявление · строки 85285–85285

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965873"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85287 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator ==(MemoryFdPropertiesKHR const & rhs) const
```

AST · строки 85287–85294

```
85289 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85290   Возвращает this->reflect() == rhs.reflect()
85291   Ветка препроцессора — # else
85292     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1965874"></a>

## VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85296 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR::operator !=(MemoryFdPropertiesKHR const & rhs) const
```

AST · строки 85296–85299

```
85298 Возвращает !operator==( rhs )
```

<a id="sym-1965875"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::MemoryGetAndroidHardwareBufferInfoANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85333 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::MemoryGetAndroidHardwareBufferInfoANDROID(DeviceMemory memory_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 85333–85337

```
85336 Пустое тело функции.
```

<a id="sym-1965876"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::MemoryGetAndroidHardwareBufferInfoANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85339 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::MemoryGetAndroidHardwareBufferInfoANDROID(MemoryGetAndroidHardwareBufferInfoANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965877"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::MemoryGetAndroidHardwareBufferInfoANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85341 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::MemoryGetAndroidHardwareBufferInfoANDROID(VkMemoryGetAndroidHardwareBufferInfoANDROID const & rhs)
```

AST · строки 85341–85344

```
85342 Инициализирует — : MemoryGetAndroidHardwareBufferInfoANDROID( *reinterpret_cast<MemoryGetAndroidHardwareBufferInfoANDROID const *>( &rhs ) )
85343 Пустое тело функции.
```

<a id="sym-1965878"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85346 · prototype

```
MemoryGetAndroidHardwareBufferInfoANDROID & VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator =(MemoryGetAndroidHardwareBufferInfoANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965879"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85349 · function

```
MemoryGetAndroidHardwareBufferInfoANDROID & VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator =(VkMemoryGetAndroidHardwareBufferInfoANDROID const & rhs)
```

Границы Ctags · строки 85349–85353

```
85351 Записывает в *this значение *reinterpret_cast<MemoryGetAndroidHardwareBufferInfoANDROID const *>( &rhs )
85352 Возвращает *this
```

<a id="sym-1965880"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85356 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetAndroidHardwareBufferInfoANDROID & VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setPNext(const void * pNext_)
```

Границы Ctags · строки 85356–85360

```
85358 Записывает в pNext значение pNext_
85359 Возвращает *this
```

<a id="sym-1965881"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85362 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetAndroidHardwareBufferInfoANDROID && VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setPNext(const void * pNext_)
```

Границы Ctags · строки 85362–85366

```
85364 Записывает в pNext значение pNext_
85365 Возвращает std::move( *this )
```

<a id="sym-1965882"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85368 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetAndroidHardwareBufferInfoANDROID & VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85368–85372

```
85370 Записывает в memory значение memory_
85371 Возвращает *this
```

<a id="sym-1965883"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85374 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetAndroidHardwareBufferInfoANDROID && VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85374–85378

```
85376 Записывает в memory значение memory_
85377 Возвращает std::move( *this )
```

<a id="sym-1965884"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85381 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID const&() const
```

Границы Ctags · строки 85381–85384

```
85383 Возвращает *reinterpret_cast<const VkMemoryGetAndroidHardwareBufferInfoANDROID *>( this )
```

<a id="sym-1965885"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85386 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID&()
```

Границы Ctags · строки 85386–85389

```
85388 Возвращает *reinterpret_cast<VkMemoryGetAndroidHardwareBufferInfoANDROID *>( this )
```

<a id="sym-1965886"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85391 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID const*() const
```

Границы Ctags · строки 85391–85394

```
85393 Возвращает reinterpret_cast<const VkMemoryGetAndroidHardwareBufferInfoANDROID *>( this )
```

<a id="sym-1965887"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85396 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator VkMemoryGetAndroidHardwareBufferInfoANDROID*()
```

Границы Ctags · строки 85396–85399

```
85398 Возвращает reinterpret_cast<VkMemoryGetAndroidHardwareBufferInfoANDROID *>( this )
```

<a id="sym-1965888"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85402 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &> VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85402–85405

```
85404 Возвращает std::tie( sType, pNext, memory )
```

<a id="sym-1965889"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85409 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator <=>(MemoryGetAndroidHardwareBufferInfoANDROID const &) const
```

Явное объявление · строки 85409–85409

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965890"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85411 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator ==(MemoryGetAndroidHardwareBufferInfoANDROID const & rhs) const
```

AST · строки 85411–85418

```
85413 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85414   Возвращает this->reflect() == rhs.reflect()
85415   Ветка препроцессора — # else
85416     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory )
```

<a id="sym-1965891"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85420 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID::operator !=(MemoryGetAndroidHardwareBufferInfoANDROID const & rhs) const
```

AST · строки 85420–85423

```
85422 Возвращает !operator==( rhs )
```

<a id="sym-1965892"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::MemoryGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85456 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::MemoryGetFdInfoKHR(DeviceMemory memory_={},ExternalMemoryHandleTypeFlagBits handleType_=ExternalMemoryHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 85456–85463

```
85462 Пустое тело функции.
```

<a id="sym-1965893"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::MemoryGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85465 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::MemoryGetFdInfoKHR(MemoryGetFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965894"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::MemoryGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85467 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::MemoryGetFdInfoKHR(VkMemoryGetFdInfoKHR const & rhs)
```

AST · строки 85467–85467

```
85467 Инициализирует — : MemoryGetFdInfoKHR( *reinterpret_cast<MemoryGetFdInfoKHR const *>( &rhs ) )
85467 Пустое тело функции.
```

<a id="sym-1965895"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85469 · prototype

```
MemoryGetFdInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator =(MemoryGetFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965896"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85472 · function

```
MemoryGetFdInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator =(VkMemoryGetFdInfoKHR const & rhs)
```

Границы Ctags · строки 85472–85476

```
85474 Записывает в *this значение *reinterpret_cast<MemoryGetFdInfoKHR const *>( &rhs )
85475 Возвращает *this
```

<a id="sym-1965897"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85479 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetFdInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 85479–85483

```
85481 Записывает в pNext значение pNext_
85482 Возвращает *this
```

<a id="sym-1965898"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85485 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetFdInfoKHR && VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 85485–85489

```
85487 Записывает в pNext значение pNext_
85488 Возвращает std::move( *this )
```

<a id="sym-1965899"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85491 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetFdInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85491–85495

```
85493 Записывает в memory значение memory_
85494 Возвращает *this
```

<a id="sym-1965900"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85497 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetFdInfoKHR && VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85497–85501

```
85499 Записывает в memory значение memory_
85500 Возвращает std::move( *this )
```

<a id="sym-1965901"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85503 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetFdInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 85503–85507

```
85505 Записывает в handleType значение handleType_
85506 Возвращает *this
```

<a id="sym-1965902"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85509 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetFdInfoKHR && VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 85509–85513

```
85511 Записывает в handleType значение handleType_
85512 Возвращает std::move( *this )
```

<a id="sym-1965903"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85516 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR const&() const
```

Границы Ctags · строки 85516–85519

```
85518 Возвращает *reinterpret_cast<const VkMemoryGetFdInfoKHR *>( this )
```

<a id="sym-1965904"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85521 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR&()
```

Границы Ctags · строки 85521–85524

```
85523 Возвращает *reinterpret_cast<VkMemoryGetFdInfoKHR *>( this )
```

<a id="sym-1965905"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85526 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR const*() const
```

Границы Ctags · строки 85526–85529

```
85528 Возвращает reinterpret_cast<const VkMemoryGetFdInfoKHR *>( this )
```

<a id="sym-1965906"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85531 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator VkMemoryGetFdInfoKHR*()
```

Границы Ctags · строки 85531–85534

```
85533 Возвращает reinterpret_cast<VkMemoryGetFdInfoKHR *>( this )
```

<a id="sym-1965907"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85537 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &,ExternalMemoryHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85537–85540

```
85539 Возвращает std::tie( sType, pNext, memory, handleType )
```

<a id="sym-1965908"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85544 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator <=>(MemoryGetFdInfoKHR const &) const
```

Явное объявление · строки 85544–85544

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965909"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85546 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator ==(MemoryGetFdInfoKHR const & rhs) const
```

AST · строки 85546–85553

```
85548 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85549   Возвращает this->reflect() == rhs.reflect()
85550   Ветка препроцессора — # else
85551     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory ) && ( handleType == rhs.handleType )
```

<a id="sym-1965910"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85555 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR::operator !=(MemoryGetFdInfoKHR const & rhs) const
```

AST · строки 85555–85558

```
85557 Возвращает !operator==( rhs )
```

<a id="sym-1965911"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::MemoryGetMetalHandleInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85592 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::MemoryGetMetalHandleInfoEXT(DeviceMemory memory_={},ExternalMemoryHandleTypeFlagBits handleType_=ExternalMemoryHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 85592–85599

```
85598 Пустое тело функции.
```

<a id="sym-1965912"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::MemoryGetMetalHandleInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85601 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::MemoryGetMetalHandleInfoEXT(MemoryGetMetalHandleInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965913"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::MemoryGetMetalHandleInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85603 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::MemoryGetMetalHandleInfoEXT(VkMemoryGetMetalHandleInfoEXT const & rhs)
```

AST · строки 85603–85606

```
85604 Инициализирует — : MemoryGetMetalHandleInfoEXT( *reinterpret_cast<MemoryGetMetalHandleInfoEXT const *>( &rhs ) )
85605 Пустое тело функции.
```

<a id="sym-1965914"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85608 · prototype

```
MemoryGetMetalHandleInfoEXT & VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator =(MemoryGetMetalHandleInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965915"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85611 · function

```
MemoryGetMetalHandleInfoEXT & VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator =(VkMemoryGetMetalHandleInfoEXT const & rhs)
```

Границы Ctags · строки 85611–85615

```
85613 Записывает в *this значение *reinterpret_cast<MemoryGetMetalHandleInfoEXT const *>( &rhs )
85614 Возвращает *this
```

<a id="sym-1965916"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85618 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetMetalHandleInfoEXT & VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 85618–85622

```
85620 Записывает в pNext значение pNext_
85621 Возвращает *this
```

<a id="sym-1965917"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85624 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetMetalHandleInfoEXT && VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 85624–85628

```
85626 Записывает в pNext значение pNext_
85627 Возвращает std::move( *this )
```

<a id="sym-1965918"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85630 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetMetalHandleInfoEXT & VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85630–85634

```
85632 Записывает в memory значение memory_
85633 Возвращает *this
```

<a id="sym-1965919"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85636 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetMetalHandleInfoEXT && VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85636–85640

```
85638 Записывает в memory значение memory_
85639 Возвращает std::move( *this )
```

<a id="sym-1965920"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85642 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetMetalHandleInfoEXT & VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 85642–85646

```
85644 Записывает в handleType значение handleType_
85645 Возвращает *this
```

<a id="sym-1965921"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85648 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetMetalHandleInfoEXT && VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 85648–85652

```
85650 Записывает в handleType значение handleType_
85651 Возвращает std::move( *this )
```

<a id="sym-1965922"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85655 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT const&() const
```

Границы Ctags · строки 85655–85658

```
85657 Возвращает *reinterpret_cast<const VkMemoryGetMetalHandleInfoEXT *>( this )
```

<a id="sym-1965923"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85660 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT&()
```

Границы Ctags · строки 85660–85663

```
85662 Возвращает *reinterpret_cast<VkMemoryGetMetalHandleInfoEXT *>( this )
```

<a id="sym-1965924"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85665 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT const*() const
```

Границы Ctags · строки 85665–85668

```
85667 Возвращает reinterpret_cast<const VkMemoryGetMetalHandleInfoEXT *>( this )
```

<a id="sym-1965925"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85670 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator VkMemoryGetMetalHandleInfoEXT*()
```

Границы Ctags · строки 85670–85673

```
85672 Возвращает reinterpret_cast<VkMemoryGetMetalHandleInfoEXT *>( this )
```

<a id="sym-1965926"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85676 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &,ExternalMemoryHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85676–85679

```
85678 Возвращает std::tie( sType, pNext, memory, handleType )
```

<a id="sym-1965927"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85683 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator <=>(MemoryGetMetalHandleInfoEXT const &) const
```

Явное объявление · строки 85683–85683

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965928"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85685 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator ==(MemoryGetMetalHandleInfoEXT const & rhs) const
```

AST · строки 85685–85692

```
85687 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85688   Возвращает this->reflect() == rhs.reflect()
85689   Ветка препроцессора — # else
85690     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory ) && ( handleType == rhs.handleType )
```

<a id="sym-1965929"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85694 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT::operator !=(MemoryGetMetalHandleInfoEXT const & rhs) const
```

AST · строки 85694–85697

```
85696 Возвращает !operator==( rhs )
```

<a id="sym-1965930"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::MemoryGetNativeBufferInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85733 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::MemoryGetNativeBufferInfoOHOS(DeviceMemory memory_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 85733–85737

```
85736 Пустое тело функции.
```

<a id="sym-1965931"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::MemoryGetNativeBufferInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85739 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::MemoryGetNativeBufferInfoOHOS(MemoryGetNativeBufferInfoOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965932"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::MemoryGetNativeBufferInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85741 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::MemoryGetNativeBufferInfoOHOS(VkMemoryGetNativeBufferInfoOHOS const & rhs)
```

AST · строки 85741–85744

```
85742 Инициализирует — : MemoryGetNativeBufferInfoOHOS( *reinterpret_cast<MemoryGetNativeBufferInfoOHOS const *>( &rhs ) )
85743 Пустое тело функции.
```

<a id="sym-1965933"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85746 · prototype

```
MemoryGetNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator =(MemoryGetNativeBufferInfoOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965934"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85749 · function

```
MemoryGetNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator =(VkMemoryGetNativeBufferInfoOHOS const & rhs)
```

Границы Ctags · строки 85749–85753

```
85751 Записывает в *this значение *reinterpret_cast<MemoryGetNativeBufferInfoOHOS const *>( &rhs )
85752 Возвращает *this
```

<a id="sym-1965935"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85756 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setPNext(const void * pNext_)
```

Границы Ctags · строки 85756–85760

```
85758 Записывает в pNext значение pNext_
85759 Возвращает *this
```

<a id="sym-1965936"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85762 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetNativeBufferInfoOHOS && VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setPNext(const void * pNext_)
```

Границы Ctags · строки 85762–85766

```
85764 Записывает в pNext значение pNext_
85765 Возвращает std::move( *this )
```

<a id="sym-1965937"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85768 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetNativeBufferInfoOHOS & VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85768–85772

```
85770 Записывает в memory значение memory_
85771 Возвращает *this
```

<a id="sym-1965938"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85774 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetNativeBufferInfoOHOS && VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85774–85778

```
85776 Записывает в memory значение memory_
85777 Возвращает std::move( *this )
```

<a id="sym-1965939"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85781 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS const&() const
```

Границы Ctags · строки 85781–85784

```
85783 Возвращает *reinterpret_cast<const VkMemoryGetNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965940"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85786 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS&()
```

Границы Ctags · строки 85786–85789

```
85788 Возвращает *reinterpret_cast<VkMemoryGetNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965941"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85791 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS const*() const
```

Границы Ctags · строки 85791–85794

```
85793 Возвращает reinterpret_cast<const VkMemoryGetNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965942"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85796 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator VkMemoryGetNativeBufferInfoOHOS*()
```

Границы Ctags · строки 85796–85799

```
85798 Возвращает reinterpret_cast<VkMemoryGetNativeBufferInfoOHOS *>( this )
```

<a id="sym-1965943"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85802 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &> VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85802–85805

```
85804 Возвращает std::tie( sType, pNext, memory )
```

<a id="sym-1965944"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85809 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator <=>(MemoryGetNativeBufferInfoOHOS const &) const
```

Явное объявление · строки 85809–85809

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965945"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85811 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator ==(MemoryGetNativeBufferInfoOHOS const & rhs) const
```

AST · строки 85811–85818

```
85813 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85814   Возвращает this->reflect() == rhs.reflect()
85815   Ветка препроцессора — # else
85816     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory )
```

<a id="sym-1965946"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85820 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS::operator !=(MemoryGetNativeBufferInfoOHOS const & rhs) const
```

AST · строки 85820–85823

```
85822 Возвращает !operator==( rhs )
```

<a id="sym-1965947"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::MemoryGetRemoteAddressInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85856 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::MemoryGetRemoteAddressInfoNV(DeviceMemory memory_={},ExternalMemoryHandleTypeFlagBits handleType_=ExternalMemoryHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 85856–85863

```
85862 Пустое тело функции.
```

<a id="sym-1965948"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::MemoryGetRemoteAddressInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85865 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::MemoryGetRemoteAddressInfoNV(MemoryGetRemoteAddressInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965949"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::MemoryGetRemoteAddressInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85867 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::MemoryGetRemoteAddressInfoNV(VkMemoryGetRemoteAddressInfoNV const & rhs)
```

AST · строки 85867–85870

```
85868 Инициализирует — : MemoryGetRemoteAddressInfoNV( *reinterpret_cast<MemoryGetRemoteAddressInfoNV const *>( &rhs ) )
85869 Пустое тело функции.
```

<a id="sym-1965950"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85872 · prototype

```
MemoryGetRemoteAddressInfoNV & VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator =(MemoryGetRemoteAddressInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965951"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85875 · function

```
MemoryGetRemoteAddressInfoNV & VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator =(VkMemoryGetRemoteAddressInfoNV const & rhs)
```

Границы Ctags · строки 85875–85879

```
85877 Записывает в *this значение *reinterpret_cast<MemoryGetRemoteAddressInfoNV const *>( &rhs )
85878 Возвращает *this
```

<a id="sym-1965952"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85882 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetRemoteAddressInfoNV & VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 85882–85886

```
85884 Записывает в pNext значение pNext_
85885 Возвращает *this
```

<a id="sym-1965953"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85888 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetRemoteAddressInfoNV && VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 85888–85892

```
85890 Записывает в pNext значение pNext_
85891 Возвращает std::move( *this )
```

<a id="sym-1965954"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85894 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetRemoteAddressInfoNV & VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85894–85898

```
85896 Записывает в memory значение memory_
85897 Возвращает *this
```

<a id="sym-1965955"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85900 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetRemoteAddressInfoNV && VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 85900–85904

```
85902 Записывает в memory значение memory_
85903 Возвращает std::move( *this )
```

<a id="sym-1965956"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85906 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetRemoteAddressInfoNV & VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 85906–85910

```
85908 Записывает в handleType значение handleType_
85909 Возвращает *this
```

<a id="sym-1965957"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85912 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetRemoteAddressInfoNV && VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 85912–85916

```
85914 Записывает в handleType значение handleType_
85915 Возвращает std::move( *this )
```

<a id="sym-1965958"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85919 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV const&() const
```

Границы Ctags · строки 85919–85922

```
85921 Возвращает *reinterpret_cast<const VkMemoryGetRemoteAddressInfoNV *>( this )
```

<a id="sym-1965959"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85924 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV&()
```

Границы Ctags · строки 85924–85927

```
85926 Возвращает *reinterpret_cast<VkMemoryGetRemoteAddressInfoNV *>( this )
```

<a id="sym-1965960"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85929 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV const*() const
```

Границы Ctags · строки 85929–85932

```
85931 Возвращает reinterpret_cast<const VkMemoryGetRemoteAddressInfoNV *>( this )
```

<a id="sym-1965961"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85934 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator VkMemoryGetRemoteAddressInfoNV*()
```

Границы Ctags · строки 85934–85937

```
85936 Возвращает reinterpret_cast<VkMemoryGetRemoteAddressInfoNV *>( this )
```

<a id="sym-1965962"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85940 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &,ExternalMemoryHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85940–85943

```
85942 Возвращает std::tie( sType, pNext, memory, handleType )
```

<a id="sym-1965963"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85947 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator <=>(MemoryGetRemoteAddressInfoNV const &) const
```

Явное объявление · строки 85947–85947

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965964"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85949 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator ==(MemoryGetRemoteAddressInfoNV const & rhs) const
```

AST · строки 85949–85956

```
85951 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
85952   Возвращает this->reflect() == rhs.reflect()
85953   Ветка препроцессора — # else
85954     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory ) && ( handleType == rhs.handleType )
```

<a id="sym-1965965"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85958 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV::operator !=(MemoryGetRemoteAddressInfoNV const & rhs) const
```

AST · строки 85958–85961

```
85960 Возвращает !operator==( rhs )
```

<a id="sym-1965966"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::MemoryGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 85995 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::MemoryGetWin32HandleInfoKHR(DeviceMemory memory_={},ExternalMemoryHandleTypeFlagBits handleType_=ExternalMemoryHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 85995–86002

```
86001 Пустое тело функции.
```

<a id="sym-1965967"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::MemoryGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86004 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::MemoryGetWin32HandleInfoKHR(MemoryGetWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965968"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::MemoryGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86006 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::MemoryGetWin32HandleInfoKHR(VkMemoryGetWin32HandleInfoKHR const & rhs)
```

AST · строки 86006–86009

```
86007 Инициализирует — : MemoryGetWin32HandleInfoKHR( *reinterpret_cast<MemoryGetWin32HandleInfoKHR const *>( &rhs ) )
86008 Пустое тело функции.
```

<a id="sym-1965969"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86011 · prototype

```
MemoryGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator =(MemoryGetWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965970"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86014 · function

```
MemoryGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator =(VkMemoryGetWin32HandleInfoKHR const & rhs)
```

Границы Ctags · строки 86014–86018

```
86016 Записывает в *this значение *reinterpret_cast<MemoryGetWin32HandleInfoKHR const *>( &rhs )
86017 Возвращает *this
```

<a id="sym-1965971"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86021 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 86021–86025

```
86023 Записывает в pNext значение pNext_
86024 Возвращает *this
```

<a id="sym-1965972"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86027 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 86027–86031

```
86029 Записывает в pNext значение pNext_
86030 Возвращает std::move( *this )
```

<a id="sym-1965973"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86033 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 86033–86037

```
86035 Записывает в memory значение memory_
86036 Возвращает *this
```

<a id="sym-1965974"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86039 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 86039–86043

```
86041 Записывает в memory значение memory_
86042 Возвращает std::move( *this )
```

<a id="sym-1965975"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86045 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 86045–86049

```
86047 Записывает в handleType значение handleType_
86048 Возвращает *this
```

<a id="sym-1965976"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86051 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 86051–86055

```
86053 Записывает в handleType значение handleType_
86054 Возвращает std::move( *this )
```

<a id="sym-1965977"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86058 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR const&() const
```

Границы Ctags · строки 86058–86061

```
86060 Возвращает *reinterpret_cast<const VkMemoryGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1965978"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86063 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR&()
```

Границы Ctags · строки 86063–86066

```
86065 Возвращает *reinterpret_cast<VkMemoryGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1965979"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86068 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR const*() const
```

Границы Ctags · строки 86068–86071

```
86070 Возвращает reinterpret_cast<const VkMemoryGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1965980"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86073 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator VkMemoryGetWin32HandleInfoKHR*()
```

Границы Ctags · строки 86073–86076

```
86075 Возвращает reinterpret_cast<VkMemoryGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1965981"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86079 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &,ExternalMemoryHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86079–86082

```
86081 Возвращает std::tie( sType, pNext, memory, handleType )
```

<a id="sym-1965982"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86086 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator <=>(MemoryGetWin32HandleInfoKHR const &) const
```

Явное объявление · строки 86086–86086

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1965983"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86088 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator ==(MemoryGetWin32HandleInfoKHR const & rhs) const
```

AST · строки 86088–86095

```
86090 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86091   Возвращает this->reflect() == rhs.reflect()
86092   Ветка препроцессора — # else
86093     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory ) && ( handleType == rhs.handleType )
```

<a id="sym-1965984"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86097 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR::operator !=(MemoryGetWin32HandleInfoKHR const & rhs) const
```

AST · строки 86097–86100

```
86099 Возвращает !operator==( rhs )
```

<a id="sym-1965985"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::MemoryGetZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86136 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::MemoryGetZirconHandleInfoFUCHSIA(DeviceMemory memory_={},ExternalMemoryHandleTypeFlagBits handleType_=ExternalMemoryHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 86136–86143

```
86142 Пустое тело функции.
```

<a id="sym-1965986"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::MemoryGetZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86145 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::MemoryGetZirconHandleInfoFUCHSIA(MemoryGetZirconHandleInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965987"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::MemoryGetZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86147 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::MemoryGetZirconHandleInfoFUCHSIA(VkMemoryGetZirconHandleInfoFUCHSIA const & rhs)
```

AST · строки 86147–86150

```
86148 Инициализирует — : MemoryGetZirconHandleInfoFUCHSIA( *reinterpret_cast<MemoryGetZirconHandleInfoFUCHSIA const *>( &rhs ) )
86149 Пустое тело функции.
```

<a id="sym-1965988"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86152 · prototype

```
MemoryGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator =(MemoryGetZirconHandleInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1965989"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86155 · function

```
MemoryGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator =(VkMemoryGetZirconHandleInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 86155–86159

```
86157 Записывает в *this значение *reinterpret_cast<MemoryGetZirconHandleInfoFUCHSIA const *>( &rhs )
86158 Возвращает *this
```

<a id="sym-1965990"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86162 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 86162–86166

```
86164 Записывает в pNext значение pNext_
86165 Возвращает *this
```

<a id="sym-1965991"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86168 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 86168–86172

```
86170 Записывает в pNext значение pNext_
86171 Возвращает std::move( *this )
```

<a id="sym-1965992"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86174 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 86174–86178

```
86176 Записывает в memory значение memory_
86177 Возвращает *this
```

<a id="sym-1965993"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86180 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 86180–86184

```
86182 Записывает в memory значение memory_
86183 Возвращает std::move( *this )
```

<a id="sym-1965994"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86186 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 86186–86190

```
86188 Записывает в handleType значение handleType_
86189 Возвращает *this
```

<a id="sym-1965995"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86192 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryGetZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::setHandleType(ExternalMemoryHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 86192–86196

```
86194 Записывает в handleType значение handleType_
86195 Возвращает std::move( *this )
```

<a id="sym-1965996"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86199 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA const&() const
```

Границы Ctags · строки 86199–86202

```
86201 Возвращает *reinterpret_cast<const VkMemoryGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1965997"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86204 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA&()
```

Границы Ctags · строки 86204–86207

```
86206 Возвращает *reinterpret_cast<VkMemoryGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1965998"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86209 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA const*() const
```

Границы Ctags · строки 86209–86212

```
86211 Возвращает reinterpret_cast<const VkMemoryGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1965999"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86214 · function

```
VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator VkMemoryGetZirconHandleInfoFUCHSIA*()
```

Границы Ctags · строки 86214–86217

```
86216 Возвращает reinterpret_cast<VkMemoryGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1966000"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86220 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &,ExternalMemoryHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86220–86223

```
86222 Возвращает std::tie( sType, pNext, memory, handleType )
```

