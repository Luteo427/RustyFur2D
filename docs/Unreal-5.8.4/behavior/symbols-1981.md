# Записи 1980001–1981000

[По модулям](README.md) · [Предыдущий том](symbols-1980.md) · [Следующий том](symbols-1982.md)

<a id="sym-1980001"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator VkVideoEncodeH265GopRemainingFrameInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197671 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator VkVideoEncodeH265GopRemainingFrameInfoKHR const*() const
```

Границы Ctags · строки 197671–197674

```
197673 Возвращает reinterpret_cast<const VkVideoEncodeH265GopRemainingFrameInfoKHR *>( this )
```

<a id="sym-1980002"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator VkVideoEncodeH265GopRemainingFrameInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197676 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator VkVideoEncodeH265GopRemainingFrameInfoKHR*()
```

Границы Ctags · строки 197676–197679

```
197678 Возвращает reinterpret_cast<VkVideoEncodeH265GopRemainingFrameInfoKHR *>( this )
```

<a id="sym-1980003"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197683 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, useGopRemainingFrames, gopRemainingI, gopRemainingP, gopRemainingB . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197683–197686

```
197685 Возвращает std::tie( sType, pNext, useGopRemainingFrames, gopRemainingI, gopRemainingP, gopRemainingB )
```

<a id="sym-1980004"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197690 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator <=>(VideoEncodeH265GopRemainingFrameInfoKHR const &) const
```

Явное объявление · строки 197690–197690

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980005"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197692 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator ==(VideoEncodeH265GopRemainingFrameInfoKHR const & rhs) const
```

AST · строки 197692–197700

```
197694 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
197695   Возвращает this->reflect() == rhs.reflect()
197696   Ветка препроцессора — # else
197697     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( useGopRemainingFrames == rhs.useGopRemainingFrames ) && ( gopRemainingI == rhs.gopRemainingI ) && ( gopRemainingP == rhs.gopRemainingP ) && ( gopRemainingB == rhs.gopRemainingB )
```

<a id="sym-1980006"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197702 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR::operator !=(VideoEncodeH265GopRemainingFrameInfoKHR const & rhs) const
```

AST · строки 197702–197705

```
197704 Возвращает !operator==( rhs )
```

<a id="sym-1980007"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::VideoEncodeH265NaluSliceSegmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197741 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::VideoEncodeH265NaluSliceSegmentInfoKHR(int32_t constantQp_={},const StdVideoEncodeH265SliceSegmentHeader * pStdSliceSegmentHeader_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 197741–197748

```
197747 Пустое тело функции.
```

<a id="sym-1980008"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::VideoEncodeH265NaluSliceSegmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197750 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::VideoEncodeH265NaluSliceSegmentInfoKHR(VideoEncodeH265NaluSliceSegmentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980009"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::VideoEncodeH265NaluSliceSegmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197752 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::VideoEncodeH265NaluSliceSegmentInfoKHR(VkVideoEncodeH265NaluSliceSegmentInfoKHR const & rhs)
```

AST · строки 197752–197755

```
197753 Инициализирует — : VideoEncodeH265NaluSliceSegmentInfoKHR( *reinterpret_cast<VideoEncodeH265NaluSliceSegmentInfoKHR const *>( &rhs ) )
197754 Пустое тело функции.
```

<a id="sym-1980010"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197757 · prototype

```
VideoEncodeH265NaluSliceSegmentInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator =(VideoEncodeH265NaluSliceSegmentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980011"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197760 · function

```
VideoEncodeH265NaluSliceSegmentInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator =(VkVideoEncodeH265NaluSliceSegmentInfoKHR const & rhs)
```

Границы Ctags · строки 197760–197764

```
197762 Записывает в *this значение *reinterpret_cast<VideoEncodeH265NaluSliceSegmentInfoKHR const *>( &rhs )
197763 Возвращает *this
```

<a id="sym-1980012"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197767 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265NaluSliceSegmentInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 197767–197771

```
197769 Записывает в pNext значение pNext_
197770 Возвращает *this
```

<a id="sym-1980013"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197773 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265NaluSliceSegmentInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 197773–197777

```
197775 Записывает в pNext значение pNext_
197776 Возвращает std::move( *this )
```

<a id="sym-1980014"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setConstantQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197779 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265NaluSliceSegmentInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setConstantQp(int32_t constantQp_)
```

Границы Ctags · строки 197779–197783

```
197781 Записывает в constantQp значение constantQp_
197782 Возвращает *this
```

<a id="sym-1980015"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setConstantQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197785 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265NaluSliceSegmentInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setConstantQp(int32_t constantQp_)
```

Границы Ctags · строки 197785–197789

```
197787 Записывает в constantQp значение constantQp_
197788 Возвращает std::move( *this )
```

<a id="sym-1980016"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPStdSliceSegmentHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197792 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265NaluSliceSegmentInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPStdSliceSegmentHeader(const StdVideoEncodeH265SliceSegmentHeader * pStdSliceSegmentHeader_)
```

AST · строки 197792–197797

```
197795 Записывает в pStdSliceSegmentHeader значение pStdSliceSegmentHeader_
197796 Возвращает *this
```

<a id="sym-1980017"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPStdSliceSegmentHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197800 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265NaluSliceSegmentInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::setPStdSliceSegmentHeader(const StdVideoEncodeH265SliceSegmentHeader * pStdSliceSegmentHeader_)
```

AST · строки 197800–197805

```
197803 Записывает в pStdSliceSegmentHeader значение pStdSliceSegmentHeader_
197804 Возвращает std::move( *this )
```

<a id="sym-1980018"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197808 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR const&() const
```

Границы Ctags · строки 197808–197811

```
197810 Возвращает *reinterpret_cast<const VkVideoEncodeH265NaluSliceSegmentInfoKHR *>( this )
```

<a id="sym-1980019"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197813 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR&()
```

Границы Ctags · строки 197813–197816

```
197815 Возвращает *reinterpret_cast<VkVideoEncodeH265NaluSliceSegmentInfoKHR *>( this )
```

<a id="sym-1980020"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197818 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR const*() const
```

Границы Ctags · строки 197818–197821

```
197820 Возвращает reinterpret_cast<const VkVideoEncodeH265NaluSliceSegmentInfoKHR *>( this )
```

<a id="sym-1980021"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197823 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator VkVideoEncodeH265NaluSliceSegmentInfoKHR*()
```

Границы Ctags · строки 197823–197826

```
197825 Возвращает reinterpret_cast<VkVideoEncodeH265NaluSliceSegmentInfoKHR *>( this )
```

<a id="sym-1980022"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197830 · function

```
std::tuple<StructureType const &,const void * const &,int32_t const &,const StdVideoEncodeH265SliceSegmentHeader * const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, constantQp, pStdSliceSegmentHeader . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197830–197833

```
197832 Возвращает std::tie( sType, pNext, constantQp, pStdSliceSegmentHeader )
```

<a id="sym-1980023"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197837 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator <=>(VideoEncodeH265NaluSliceSegmentInfoKHR const &) const
```

Явное объявление · строки 197837–197837

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980024"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197839 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator ==(VideoEncodeH265NaluSliceSegmentInfoKHR const & rhs) const
```

AST · строки 197839–197846

```
197841 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
197842   Возвращает this->reflect() == rhs.reflect()
197843   Ветка препроцессора — # else
197844     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( constantQp == rhs.constantQp ) && ( pStdSliceSegmentHeader == rhs.pStdSliceSegmentHeader )
```

<a id="sym-1980025"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197848 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR::operator !=(VideoEncodeH265NaluSliceSegmentInfoKHR const & rhs) const
```

AST · строки 197848–197851

```
197850 Возвращает !operator==( rhs )
```

<a id="sym-1980026"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197885 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR(uint32_t naluSliceSegmentEntryCount_={},const VideoEncodeH265NaluSliceSegmentInfoKHR * pNaluSliceSegmentEntries_={},const StdVideoEncodeH265PictureInfo * pStdPictureInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 197885–197894

```
197893 Пустое тело функции.
```

<a id="sym-1980027"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197896 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR(VideoEncodeH265PictureInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980028"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197898 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR(VkVideoEncodeH265PictureInfoKHR const & rhs)
```

AST · строки 197898–197901

```
197899 Инициализирует — : VideoEncodeH265PictureInfoKHR( *reinterpret_cast<VideoEncodeH265PictureInfoKHR const *>( &rhs ) )
197900 Пустое тело функции.
```

<a id="sym-1980029"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197904 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::VideoEncodeH265PictureInfoKHR(ArrayProxyNoTemporaries<const VideoEncodeH265NaluSliceSegmentInfoKHR> const & naluSliceSegmentEntries_,const StdVideoEncodeH265PictureInfo * pStdPictureInfo_={},const void * pNext_=nullptr)
```

AST · строки 197904–197912

```
197907 Инициализирует — : pNext( pNext_ ) , naluSliceSegmentEntryCount( static_cast<uint32_t>( naluSliceSegmentEntries_.size() ) ) , pNaluSliceSegmentEntries( naluSliceSegmentEntries_.data() ) , pStdPictureInfo( pStdPictureInfo_ )
197911 Пустое тело функции.
```

<a id="sym-1980030"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197915 · prototype

```
VideoEncodeH265PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator =(VideoEncodeH265PictureInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980031"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197918 · function

```
VideoEncodeH265PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator =(VkVideoEncodeH265PictureInfoKHR const & rhs)
```

Границы Ctags · строки 197918–197922

```
197920 Записывает в *this значение *reinterpret_cast<VideoEncodeH265PictureInfoKHR const *>( &rhs )
197921 Возвращает *this
```

<a id="sym-1980032"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197925 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 197925–197929

```
197927 Записывает в pNext значение pNext_
197928 Возвращает *this
```

<a id="sym-1980033"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197931 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 197931–197935

```
197933 Записывает в pNext значение pNext_
197934 Возвращает std::move( *this )
```

<a id="sym-1980034"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setNaluSliceSegmentEntryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197937 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setNaluSliceSegmentEntryCount(uint32_t naluSliceSegmentEntryCount_)
```

Границы Ctags · строки 197937–197941

```
197939 Записывает в naluSliceSegmentEntryCount значение naluSliceSegmentEntryCount_
197940 Возвращает *this
```

<a id="sym-1980035"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setNaluSliceSegmentEntryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197943 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setNaluSliceSegmentEntryCount(uint32_t naluSliceSegmentEntryCount_)
```

Границы Ctags · строки 197943–197947

```
197945 Записывает в naluSliceSegmentEntryCount значение naluSliceSegmentEntryCount_
197946 Возвращает std::move( *this )
```

<a id="sym-1980036"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNaluSliceSegmentEntries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197950 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNaluSliceSegmentEntries(const VideoEncodeH265NaluSliceSegmentInfoKHR * pNaluSliceSegmentEntries_)
```

AST · строки 197950–197955

```
197953 Записывает в pNaluSliceSegmentEntries значение pNaluSliceSegmentEntries_
197954 Возвращает *this
```

<a id="sym-1980037"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNaluSliceSegmentEntries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197958 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPNaluSliceSegmentEntries(const VideoEncodeH265NaluSliceSegmentInfoKHR * pNaluSliceSegmentEntries_)
```

AST · строки 197958–197963

```
197961 Записывает в pNaluSliceSegmentEntries значение pNaluSliceSegmentEntries_
197962 Возвращает std::move( *this )
```

<a id="sym-1980038"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setNaluSliceSegmentEntries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197967 · function

```
VideoEncodeH265PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setNaluSliceSegmentEntries(ArrayProxyNoTemporaries<const VideoEncodeH265NaluSliceSegmentInfoKHR> const & naluSliceSegmentEntries_)
```

AST · строки 197967–197972

```
197969 Записывает в naluSliceSegmentEntryCount значение static_cast<uint32_t>( naluSliceSegmentEntries_.size() )
197970 Записывает в pNaluSliceSegmentEntries значение naluSliceSegmentEntries_.data()
197971 Возвращает *this
```

<a id="sym-1980039"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPStdPictureInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197975 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPStdPictureInfo(const StdVideoEncodeH265PictureInfo * pStdPictureInfo_)
```

Границы Ctags · строки 197975–197979

```
197977 Записывает в pStdPictureInfo значение pStdPictureInfo_
197978 Возвращает *this
```

<a id="sym-1980040"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPStdPictureInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197981 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::setPStdPictureInfo(const StdVideoEncodeH265PictureInfo * pStdPictureInfo_)
```

Границы Ctags · строки 197981–197985

```
197983 Записывает в pStdPictureInfo значение pStdPictureInfo_
197984 Возвращает std::move( *this )
```

<a id="sym-1980041"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197988 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR const&() const
```

Границы Ctags · строки 197988–197991

```
197990 Возвращает *reinterpret_cast<const VkVideoEncodeH265PictureInfoKHR *>( this )
```

<a id="sym-1980042"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197993 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR&()
```

Границы Ctags · строки 197993–197996

```
197995 Возвращает *reinterpret_cast<VkVideoEncodeH265PictureInfoKHR *>( this )
```

<a id="sym-1980043"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197998 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR const*() const
```

Границы Ctags · строки 197998–198001

```
198000 Возвращает reinterpret_cast<const VkVideoEncodeH265PictureInfoKHR *>( this )
```

<a id="sym-1980044"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198003 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator VkVideoEncodeH265PictureInfoKHR*()
```

Границы Ctags · строки 198003–198006

```
198005 Возвращает reinterpret_cast<VkVideoEncodeH265PictureInfoKHR *>( this )
```

<a id="sym-1980045"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198014 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const VideoEncodeH265NaluSliceSegmentInfoKHR * const &,const StdVideoEncodeH265PictureInfo * const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, naluSliceSegmentEntryCount, pNaluSliceSegmentEntries, pStdPictureInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198014–198017

```
198016 Возвращает std::tie( sType, pNext, naluSliceSegmentEntryCount, pNaluSliceSegmentEntries, pStdPictureInfo )
```

<a id="sym-1980046"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198021 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator <=>(VideoEncodeH265PictureInfoKHR const &) const
```

Явное объявление · строки 198021–198021

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980047"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198023 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator ==(VideoEncodeH265PictureInfoKHR const & rhs) const
```

AST · строки 198023–198031

```
198025 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
198026   Возвращает this->reflect() == rhs.reflect()
198027   Ветка препроцессора — # else
198028     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( naluSliceSegmentEntryCount == rhs.naluSliceSegmentEntryCount ) && ( pNaluSliceSegmentEntries == rhs.pNaluSliceSegmentEntries ) && ( pStdPictureInfo == rhs.pStdPictureInfo )
```

<a id="sym-1980048"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198033 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR::operator !=(VideoEncodeH265PictureInfoKHR const & rhs) const
```

AST · строки 198033–198036

```
198035 Возвращает !operator==( rhs )
```

<a id="sym-1980049"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::VideoEncodeH265ProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198071 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::VideoEncodeH265ProfileInfoKHR(StdVideoH265ProfileIdc stdProfileIdc_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 198071–198075

```
198074 Пустое тело функции.
```

<a id="sym-1980050"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::VideoEncodeH265ProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198077 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::VideoEncodeH265ProfileInfoKHR(VideoEncodeH265ProfileInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980051"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::VideoEncodeH265ProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198079 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::VideoEncodeH265ProfileInfoKHR(VkVideoEncodeH265ProfileInfoKHR const & rhs)
```

AST · строки 198079–198082

```
198080 Инициализирует — : VideoEncodeH265ProfileInfoKHR( *reinterpret_cast<VideoEncodeH265ProfileInfoKHR const *>( &rhs ) )
198081 Пустое тело функции.
```

<a id="sym-1980052"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198084 · prototype

```
VideoEncodeH265ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator =(VideoEncodeH265ProfileInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980053"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198087 · function

```
VideoEncodeH265ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator =(VkVideoEncodeH265ProfileInfoKHR const & rhs)
```

Границы Ctags · строки 198087–198091

```
198089 Записывает в *this значение *reinterpret_cast<VideoEncodeH265ProfileInfoKHR const *>( &rhs )
198090 Возвращает *this
```

<a id="sym-1980054"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198094 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 198094–198098

```
198096 Записывает в pNext значение pNext_
198097 Возвращает *this
```

<a id="sym-1980055"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198100 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265ProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 198100–198104

```
198102 Записывает в pNext значение pNext_
198103 Возвращает std::move( *this )
```

<a id="sym-1980056"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setStdProfileIdc

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198106 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setStdProfileIdc(StdVideoH265ProfileIdc stdProfileIdc_)
```

Границы Ctags · строки 198106–198110

```
198108 Записывает в stdProfileIdc значение stdProfileIdc_
198109 Возвращает *this
```

<a id="sym-1980057"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setStdProfileIdc

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198112 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265ProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::setStdProfileIdc(StdVideoH265ProfileIdc stdProfileIdc_)
```

Границы Ctags · строки 198112–198116

```
198114 Записывает в stdProfileIdc значение stdProfileIdc_
198115 Возвращает std::move( *this )
```

<a id="sym-1980058"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198119 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR const&() const
```

Границы Ctags · строки 198119–198122

```
198121 Возвращает *reinterpret_cast<const VkVideoEncodeH265ProfileInfoKHR *>( this )
```

<a id="sym-1980059"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198124 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR&()
```

Границы Ctags · строки 198124–198127

```
198126 Возвращает *reinterpret_cast<VkVideoEncodeH265ProfileInfoKHR *>( this )
```

<a id="sym-1980060"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198129 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR const*() const
```

Границы Ctags · строки 198129–198132

```
198131 Возвращает reinterpret_cast<const VkVideoEncodeH265ProfileInfoKHR *>( this )
```

<a id="sym-1980061"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198134 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator VkVideoEncodeH265ProfileInfoKHR*()
```

Границы Ctags · строки 198134–198137

```
198136 Возвращает reinterpret_cast<VkVideoEncodeH265ProfileInfoKHR *>( this )
```

<a id="sym-1980062"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198140 · function

```
std::tuple<StructureType const &,const void * const &,StdVideoH265ProfileIdc const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stdProfileIdc . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198140–198143

```
198142 Возвращает std::tie( sType, pNext, stdProfileIdc )
```

<a id="sym-1980063"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198147 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator <=>(VideoEncodeH265ProfileInfoKHR const & rhs) const
```

AST · строки 198147–198157

```
198149 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
198150   Возвращает cmp
198151 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
198152   Возвращает cmp
198153 Если ( auto cmp = memcmp( &stdProfileIdc, &rhs.stdProfileIdc, sizeof( StdVideoH265ProfileIdc ) ); cmp != 0 )
198154   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
198156 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1980064"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198160 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator ==(VideoEncodeH265ProfileInfoKHR const & rhs) const
```

AST · строки 198160–198163

```
198162 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memcmp( &stdProfileIdc, &rhs.stdProfileIdc, sizeof( StdVideoH265ProfileIdc ) ) == 0 )
```

<a id="sym-1980065"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198165 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR::operator !=(VideoEncodeH265ProfileInfoKHR const & rhs) const
```

AST · строки 198165–198168

```
198167 Возвращает !operator==( rhs )
```

<a id="sym-1980066"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::VideoEncodeH265QpKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198196 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::VideoEncodeH265QpKHR(int32_t qpI_={},int32_t qpP_={},int32_t qpB_={} )
```

Границы Ctags · строки 198196–198201

```
198200 Пустое тело функции.
```

<a id="sym-1980067"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::VideoEncodeH265QpKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198203 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::VideoEncodeH265QpKHR(VideoEncodeH265QpKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980068"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::VideoEncodeH265QpKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198205 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::VideoEncodeH265QpKHR(VkVideoEncodeH265QpKHR const & rhs)
```

AST · строки 198205–198208

```
198206 Инициализирует — : VideoEncodeH265QpKHR( *reinterpret_cast<VideoEncodeH265QpKHR const *>( &rhs ) )
198207 Пустое тело функции.
```

<a id="sym-1980069"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198210 · prototype

```
VideoEncodeH265QpKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator =(VideoEncodeH265QpKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980070"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198213 · function

```
VideoEncodeH265QpKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator =(VkVideoEncodeH265QpKHR const & rhs)
```

Границы Ctags · строки 198213–198217

```
198215 Записывает в *this значение *reinterpret_cast<VideoEncodeH265QpKHR const *>( &rhs )
198216 Возвращает *this
```

<a id="sym-1980071"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198220 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265QpKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpI(int32_t qpI_)
```

Границы Ctags · строки 198220–198224

```
198222 Записывает в qpI значение qpI_
198223 Возвращает *this
```

<a id="sym-1980072"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198226 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265QpKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpI(int32_t qpI_)
```

Границы Ctags · строки 198226–198230

```
198228 Записывает в qpI значение qpI_
198229 Возвращает std::move( *this )
```

<a id="sym-1980073"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198232 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265QpKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpP(int32_t qpP_)
```

Границы Ctags · строки 198232–198236

```
198234 Записывает в qpP значение qpP_
198235 Возвращает *this
```

<a id="sym-1980074"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198238 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265QpKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpP(int32_t qpP_)
```

Границы Ctags · строки 198238–198242

```
198240 Записывает в qpP значение qpP_
198241 Возвращает std::move( *this )
```

<a id="sym-1980075"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198244 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265QpKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpB(int32_t qpB_)
```

Границы Ctags · строки 198244–198248

```
198246 Записывает в qpB значение qpB_
198247 Возвращает *this
```

<a id="sym-1980076"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198250 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265QpKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::setQpB(int32_t qpB_)
```

Границы Ctags · строки 198250–198254

```
198252 Записывает в qpB значение qpB_
198253 Возвращает std::move( *this )
```

<a id="sym-1980077"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198257 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR const&() const
```

Границы Ctags · строки 198257–198260

```
198259 Возвращает *reinterpret_cast<const VkVideoEncodeH265QpKHR *>( this )
```

<a id="sym-1980078"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198262 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR&()
```

Границы Ctags · строки 198262–198265

```
198264 Возвращает *reinterpret_cast<VkVideoEncodeH265QpKHR *>( this )
```

<a id="sym-1980079"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198267 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR const*() const
```

Границы Ctags · строки 198267–198270

```
198269 Возвращает reinterpret_cast<const VkVideoEncodeH265QpKHR *>( this )
```

<a id="sym-1980080"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198272 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator VkVideoEncodeH265QpKHR*()
```

Границы Ctags · строки 198272–198275

```
198274 Возвращает reinterpret_cast<VkVideoEncodeH265QpKHR *>( this )
```

<a id="sym-1980081"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198278 · function

```
std::tuple<int32_t const &,int32_t const &,int32_t const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::reflect() const
```

Возвращает результат std::tie с аргументами  qpI, qpP, qpB . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198278–198281

```
198280 Возвращает std::tie( qpI, qpP, qpB )
```

<a id="sym-1980082"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198285 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator <=>(VideoEncodeH265QpKHR const &) const
```

Явное объявление · строки 198285–198285

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980083"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198287 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator ==(VideoEncodeH265QpKHR const & rhs) const
```

AST · строки 198287–198294

```
198289 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
198290   Возвращает this->reflect() == rhs.reflect()
198291   Ветка препроцессора — # else
198292     Возвращает ( qpI == rhs.qpI ) && ( qpP == rhs.qpP ) && ( qpB == rhs.qpB )
```

<a id="sym-1980084"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198296 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR::operator !=(VideoEncodeH265QpKHR const & rhs) const
```

AST · строки 198296–198299

```
198298 Возвращает !operator==( rhs )
```

<a id="sym-1980085"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::VideoEncodeH265QualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198326 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::VideoEncodeH265QualityLevelPropertiesKHR(VideoEncodeH265RateControlFlagsKHR preferredRateControlFlags_={},uint32_t preferredGopFrameCount_={},uint32_t preferredIdrPeriod_={},uint32_t preferredConsecutiveBFrameCount_={},uint32_t preferredSubLayerCount_={},VideoEncodeH265QpKHR preferredConstantQp_={},uint32_t preferredMaxL0ReferenceCount_={},uint32_t preferredMaxL1ReferenceCount_={},void * pNext_=nullptr)
```

Границы Ctags · строки 198326–198345

```
198344 Пустое тело функции.
```

<a id="sym-1980086"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::VideoEncodeH265QualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198347 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::VideoEncodeH265QualityLevelPropertiesKHR(VideoEncodeH265QualityLevelPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980087"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::VideoEncodeH265QualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198349 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::VideoEncodeH265QualityLevelPropertiesKHR(VkVideoEncodeH265QualityLevelPropertiesKHR const & rhs)
```

AST · строки 198349–198352

```
198350 Инициализирует — : VideoEncodeH265QualityLevelPropertiesKHR( *reinterpret_cast<VideoEncodeH265QualityLevelPropertiesKHR const *>( &rhs ) )
198351 Пустое тело функции.
```

<a id="sym-1980088"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198354 · prototype

```
VideoEncodeH265QualityLevelPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator =(VideoEncodeH265QualityLevelPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980089"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198357 · function

```
VideoEncodeH265QualityLevelPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator =(VkVideoEncodeH265QualityLevelPropertiesKHR const & rhs)
```

Границы Ctags · строки 198357–198361

```
198359 Записывает в *this значение *reinterpret_cast<VideoEncodeH265QualityLevelPropertiesKHR const *>( &rhs )
198360 Возвращает *this
```

<a id="sym-1980090"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198363 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR const&() const
```

Границы Ctags · строки 198363–198366

```
198365 Возвращает *reinterpret_cast<const VkVideoEncodeH265QualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980091"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198368 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR&()
```

Границы Ctags · строки 198368–198371

```
198370 Возвращает *reinterpret_cast<VkVideoEncodeH265QualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980092"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198373 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR const*() const
```

Границы Ctags · строки 198373–198376

```
198375 Возвращает reinterpret_cast<const VkVideoEncodeH265QualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980093"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198378 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator VkVideoEncodeH265QualityLevelPropertiesKHR*()
```

Границы Ctags · строки 198378–198381

```
198380 Возвращает reinterpret_cast<VkVideoEncodeH265QualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980094"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198394 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, preferredRateControlFlags, preferredGopFrameCount, preferredIdrPeriod, preferredConsecutiveBFrameCount, preferredSubLayerCount, preferredConstantQp, preferredMaxL0ReferenceCount, preferredMaxL1ReferenceCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198394–198406

```
198396 Возвращает std::tie( sType, pNext, preferredRateControlFlags, preferredGopFrameCount, preferredIdrPeriod, preferredConsecutiveBFrameCount, preferredSubLayerCount, preferredConstantQp, preferredMaxL0ReferenceCount, preferredMaxL1ReferenceCount )
```

<a id="sym-1980095"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198410 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator <=>(VideoEncodeH265QualityLevelPropertiesKHR const &) const
```

Явное объявление · строки 198410–198410

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980096"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198412 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator ==(VideoEncodeH265QualityLevelPropertiesKHR const & rhs) const
```

AST · строки 198412–198423

```
198414 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
198415   Возвращает this->reflect() == rhs.reflect()
198416   Ветка препроцессора — # else
198417     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( preferredRateControlFlags == rhs.preferredRateControlFlags ) && ( preferredGopFrameCount == rhs.preferredGopFrameCount ) && ( preferredIdrPeriod == rhs.preferredIdrPeriod ) && ( preferredConsecutiveBFrameCount == rhs.preferredConsecutiveBFrameCount ) && ( preferredSubLayerCount == rhs.preferredSubLayerCount ) && ( preferredConstantQp == rhs.preferredConstantQp ) && ( preferredMaxL0ReferenceCount == rhs.preferredMaxL0ReferenceCount ) && ( preferredMaxL1ReferenceCount == rhs.preferredMaxL1ReferenceCount )
```

<a id="sym-1980097"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198425 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR::operator !=(VideoEncodeH265QualityLevelPropertiesKHR const & rhs) const
```

AST · строки 198425–198428

```
198427 Возвращает !operator==( rhs )
```

<a id="sym-1980098"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::VideoEncodeH265QuantizationMapCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198469 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::VideoEncodeH265QuantizationMapCapabilitiesKHR(int32_t minQpDelta_={},int32_t maxQpDelta_={},void * pNext_=nullptr)
```

AST · строки 198469–198474

```
198470 Инициализирует — : pNext{ pNext_ } , minQpDelta{ minQpDelta_ } , maxQpDelta{ maxQpDelta_ }
198473 Пустое тело функции.
```

<a id="sym-1980099"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::VideoEncodeH265QuantizationMapCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198477 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::VideoEncodeH265QuantizationMapCapabilitiesKHR(VideoEncodeH265QuantizationMapCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980100"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::VideoEncodeH265QuantizationMapCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198479 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::VideoEncodeH265QuantizationMapCapabilitiesKHR(VkVideoEncodeH265QuantizationMapCapabilitiesKHR const & rhs)
```

AST · строки 198479–198482

```
198480 Инициализирует — : VideoEncodeH265QuantizationMapCapabilitiesKHR( *reinterpret_cast<VideoEncodeH265QuantizationMapCapabilitiesKHR const *>( &rhs ) )
198481 Пустое тело функции.
```

<a id="sym-1980101"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198484 · prototype

```
VideoEncodeH265QuantizationMapCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator =(VideoEncodeH265QuantizationMapCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980102"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198487 · function

```
VideoEncodeH265QuantizationMapCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator =(VkVideoEncodeH265QuantizationMapCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 198487–198491

```
198489 Записывает в *this значение *reinterpret_cast<VideoEncodeH265QuantizationMapCapabilitiesKHR const *>( &rhs )
198490 Возвращает *this
```

<a id="sym-1980103"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198493 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR const&() const
```

Границы Ctags · строки 198493–198496

```
198495 Возвращает *reinterpret_cast<const VkVideoEncodeH265QuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980104"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198498 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR&()
```

Границы Ctags · строки 198498–198501

```
198500 Возвращает *reinterpret_cast<VkVideoEncodeH265QuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980105"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198503 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR const*() const
```

Границы Ctags · строки 198503–198506

```
198505 Возвращает reinterpret_cast<const VkVideoEncodeH265QuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980106"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198508 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator VkVideoEncodeH265QuantizationMapCapabilitiesKHR*()
```

Границы Ctags · строки 198508–198511

```
198510 Возвращает reinterpret_cast<VkVideoEncodeH265QuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980107"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198514 · function

```
std::tuple<StructureType const &,void * const &,int32_t const &,int32_t const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, minQpDelta, maxQpDelta . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198514–198517

```
198516 Возвращает std::tie( sType, pNext, minQpDelta, maxQpDelta )
```

<a id="sym-1980108"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198521 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator <=>(VideoEncodeH265QuantizationMapCapabilitiesKHR const &) const
```

Явное объявление · строки 198521–198521

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980109"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198523 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator ==(VideoEncodeH265QuantizationMapCapabilitiesKHR const & rhs) const
```

AST · строки 198523–198530

```
198525 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
198526   Возвращает this->reflect() == rhs.reflect()
198527   Ветка препроцессора — # else
198528     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( minQpDelta == rhs.minQpDelta ) && ( maxQpDelta == rhs.maxQpDelta )
```

<a id="sym-1980110"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198532 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR::operator !=(VideoEncodeH265QuantizationMapCapabilitiesKHR const & rhs) const
```

AST · строки 198532–198535

```
198534 Возвращает !operator==( rhs )
```

<a id="sym-1980111"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::VideoEncodeH265RateControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198569 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::VideoEncodeH265RateControlInfoKHR(VideoEncodeH265RateControlFlagsKHR flags_={},uint32_t gopFrameCount_={},uint32_t idrPeriod_={},uint32_t consecutiveBFrameCount_={},uint32_t subLayerCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 198569–198582

```
198581 Пустое тело функции.
```

<a id="sym-1980112"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::VideoEncodeH265RateControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198584 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::VideoEncodeH265RateControlInfoKHR(VideoEncodeH265RateControlInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980113"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::VideoEncodeH265RateControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198586 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::VideoEncodeH265RateControlInfoKHR(VkVideoEncodeH265RateControlInfoKHR const & rhs)
```

AST · строки 198586–198589

```
198587 Инициализирует — : VideoEncodeH265RateControlInfoKHR( *reinterpret_cast<VideoEncodeH265RateControlInfoKHR const *>( &rhs ) )
198588 Пустое тело функции.
```

<a id="sym-1980114"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198591 · prototype

```
VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator =(VideoEncodeH265RateControlInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980115"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198594 · function

```
VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator =(VkVideoEncodeH265RateControlInfoKHR const & rhs)
```

Границы Ctags · строки 198594–198598

```
198596 Записывает в *this значение *reinterpret_cast<VideoEncodeH265RateControlInfoKHR const *>( &rhs )
198597 Возвращает *this
```

<a id="sym-1980116"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198601 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 198601–198605

```
198603 Записывает в pNext значение pNext_
198604 Возвращает *this
```

<a id="sym-1980117"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198607 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 198607–198611

```
198609 Записывает в pNext значение pNext_
198610 Возвращает std::move( *this )
```

<a id="sym-1980118"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198613 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setFlags(VideoEncodeH265RateControlFlagsKHR flags_)
```

Границы Ctags · строки 198613–198617

```
198615 Записывает в flags значение flags_
198616 Возвращает *this
```

<a id="sym-1980119"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198619 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setFlags(VideoEncodeH265RateControlFlagsKHR flags_)
```

Границы Ctags · строки 198619–198623

```
198621 Записывает в flags значение flags_
198622 Возвращает std::move( *this )
```

<a id="sym-1980120"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setGopFrameCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198625 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setGopFrameCount(uint32_t gopFrameCount_)
```

Границы Ctags · строки 198625–198629

```
198627 Записывает в gopFrameCount значение gopFrameCount_
198628 Возвращает *this
```

<a id="sym-1980121"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setGopFrameCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198631 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setGopFrameCount(uint32_t gopFrameCount_)
```

Границы Ctags · строки 198631–198635

```
198633 Записывает в gopFrameCount значение gopFrameCount_
198634 Возвращает std::move( *this )
```

<a id="sym-1980122"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setIdrPeriod

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198637 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setIdrPeriod(uint32_t idrPeriod_)
```

Границы Ctags · строки 198637–198641

```
198639 Записывает в idrPeriod значение idrPeriod_
198640 Возвращает *this
```

<a id="sym-1980123"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setIdrPeriod

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198643 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setIdrPeriod(uint32_t idrPeriod_)
```

Границы Ctags · строки 198643–198647

```
198645 Записывает в idrPeriod значение idrPeriod_
198646 Возвращает std::move( *this )
```

<a id="sym-1980124"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setConsecutiveBFrameCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198649 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setConsecutiveBFrameCount(uint32_t consecutiveBFrameCount_)
```

Границы Ctags · строки 198649–198653

```
198651 Записывает в consecutiveBFrameCount значение consecutiveBFrameCount_
198652 Возвращает *this
```

<a id="sym-1980125"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setConsecutiveBFrameCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198655 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setConsecutiveBFrameCount(uint32_t consecutiveBFrameCount_)
```

Границы Ctags · строки 198655–198659

```
198657 Записывает в consecutiveBFrameCount значение consecutiveBFrameCount_
198658 Возвращает std::move( *this )
```

<a id="sym-1980126"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setSubLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198661 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setSubLayerCount(uint32_t subLayerCount_)
```

Границы Ctags · строки 198661–198665

```
198663 Записывает в subLayerCount значение subLayerCount_
198664 Возвращает *this
```

<a id="sym-1980127"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setSubLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198667 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::setSubLayerCount(uint32_t subLayerCount_)
```

Границы Ctags · строки 198667–198671

```
198669 Записывает в subLayerCount значение subLayerCount_
198670 Возвращает std::move( *this )
```

<a id="sym-1980128"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198674 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR const&() const
```

Границы Ctags · строки 198674–198677

```
198676 Возвращает *reinterpret_cast<const VkVideoEncodeH265RateControlInfoKHR *>( this )
```

<a id="sym-1980129"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198679 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR&()
```

Границы Ctags · строки 198679–198682

```
198681 Возвращает *reinterpret_cast<VkVideoEncodeH265RateControlInfoKHR *>( this )
```

<a id="sym-1980130"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198684 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR const*() const
```

Границы Ctags · строки 198684–198687

```
198686 Возвращает reinterpret_cast<const VkVideoEncodeH265RateControlInfoKHR *>( this )
```

<a id="sym-1980131"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198689 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator VkVideoEncodeH265RateControlInfoKHR*()
```

Границы Ctags · строки 198689–198692

```
198691 Возвращает reinterpret_cast<VkVideoEncodeH265RateControlInfoKHR *>( this )
```

<a id="sym-1980132"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198702 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, gopFrameCount, idrPeriod, consecutiveBFrameCount, subLayerCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198702–198705

```
198704 Возвращает std::tie( sType, pNext, flags, gopFrameCount, idrPeriod, consecutiveBFrameCount, subLayerCount )
```

<a id="sym-1980133"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198709 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator <=>(VideoEncodeH265RateControlInfoKHR const &) const
```

Явное объявление · строки 198709–198709

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980134"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198711 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator ==(VideoEncodeH265RateControlInfoKHR const & rhs) const
```

AST · строки 198711–198719

```
198713 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
198714   Возвращает this->reflect() == rhs.reflect()
198715   Ветка препроцессора — # else
198716     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( gopFrameCount == rhs.gopFrameCount ) && ( idrPeriod == rhs.idrPeriod ) && ( consecutiveBFrameCount == rhs.consecutiveBFrameCount ) && ( subLayerCount == rhs.subLayerCount )
```

<a id="sym-1980135"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198721 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR::operator !=(VideoEncodeH265RateControlInfoKHR const & rhs) const
```

AST · строки 198721–198724

```
198723 Возвращает !operator==( rhs )
```

<a id="sym-1980136"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::VideoEncodeH265RateControlLayerInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198761 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::VideoEncodeH265RateControlLayerInfoKHR(Bool32 useMinQp_={},VideoEncodeH265QpKHR minQp_={},Bool32 useMaxQp_={},VideoEncodeH265QpKHR maxQp_={},Bool32 useMaxFrameSize_={},VideoEncodeH265FrameSizeKHR maxFrameSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 198761–198776

```
198775 Пустое тело функции.
```

<a id="sym-1980137"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::VideoEncodeH265RateControlLayerInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198778 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::VideoEncodeH265RateControlLayerInfoKHR(VideoEncodeH265RateControlLayerInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980138"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::VideoEncodeH265RateControlLayerInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198780 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::VideoEncodeH265RateControlLayerInfoKHR(VkVideoEncodeH265RateControlLayerInfoKHR const & rhs)
```

AST · строки 198780–198783

```
198781 Инициализирует — : VideoEncodeH265RateControlLayerInfoKHR( *reinterpret_cast<VideoEncodeH265RateControlLayerInfoKHR const *>( &rhs ) )
198782 Пустое тело функции.
```

<a id="sym-1980139"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198785 · prototype

```
VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator =(VideoEncodeH265RateControlLayerInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980140"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198788 · function

```
VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator =(VkVideoEncodeH265RateControlLayerInfoKHR const & rhs)
```

Границы Ctags · строки 198788–198792

```
198790 Записывает в *this значение *reinterpret_cast<VideoEncodeH265RateControlLayerInfoKHR const *>( &rhs )
198791 Возвращает *this
```

<a id="sym-1980141"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198795 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 198795–198799

```
198797 Записывает в pNext значение pNext_
198798 Возвращает *this
```

<a id="sym-1980142"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198801 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 198801–198805

```
198803 Записывает в pNext значение pNext_
198804 Возвращает std::move( *this )
```

<a id="sym-1980143"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMinQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198807 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMinQp(Bool32 useMinQp_)
```

Границы Ctags · строки 198807–198811

```
198809 Записывает в useMinQp значение useMinQp_
198810 Возвращает *this
```

<a id="sym-1980144"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMinQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198813 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMinQp(Bool32 useMinQp_)
```

Границы Ctags · строки 198813–198817

```
198815 Записывает в useMinQp значение useMinQp_
198816 Возвращает std::move( *this )
```

<a id="sym-1980145"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMinQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198819 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMinQp(VideoEncodeH265QpKHR const & minQp_)
```

Границы Ctags · строки 198819–198823

```
198821 Записывает в minQp значение minQp_
198822 Возвращает *this
```

<a id="sym-1980146"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMinQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198825 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMinQp(VideoEncodeH265QpKHR const & minQp_)
```

Границы Ctags · строки 198825–198829

```
198827 Записывает в minQp значение minQp_
198828 Возвращает std::move( *this )
```

<a id="sym-1980147"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198831 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxQp(Bool32 useMaxQp_)
```

Границы Ctags · строки 198831–198835

```
198833 Записывает в useMaxQp значение useMaxQp_
198834 Возвращает *this
```

<a id="sym-1980148"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198837 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxQp(Bool32 useMaxQp_)
```

Границы Ctags · строки 198837–198841

```
198839 Записывает в useMaxQp значение useMaxQp_
198840 Возвращает std::move( *this )
```

<a id="sym-1980149"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198843 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxQp(VideoEncodeH265QpKHR const & maxQp_)
```

Границы Ctags · строки 198843–198847

```
198845 Записывает в maxQp значение maxQp_
198846 Возвращает *this
```

<a id="sym-1980150"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxQp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198849 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxQp(VideoEncodeH265QpKHR const & maxQp_)
```

Границы Ctags · строки 198849–198853

```
198851 Записывает в maxQp значение maxQp_
198852 Возвращает std::move( *this )
```

<a id="sym-1980151"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxFrameSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198855 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxFrameSize(Bool32 useMaxFrameSize_)
```

Границы Ctags · строки 198855–198859

```
198857 Записывает в useMaxFrameSize значение useMaxFrameSize_
198858 Возвращает *this
```

<a id="sym-1980152"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxFrameSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198861 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setUseMaxFrameSize(Bool32 useMaxFrameSize_)
```

Границы Ctags · строки 198861–198865

```
198863 Записывает в useMaxFrameSize значение useMaxFrameSize_
198864 Возвращает std::move( *this )
```

<a id="sym-1980153"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxFrameSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198867 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxFrameSize(VideoEncodeH265FrameSizeKHR const & maxFrameSize_)
```

Границы Ctags · строки 198867–198871

```
198869 Записывает в maxFrameSize значение maxFrameSize_
198870 Возвращает *this
```

<a id="sym-1980154"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxFrameSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198873 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265RateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::setMaxFrameSize(VideoEncodeH265FrameSizeKHR const & maxFrameSize_)
```

Границы Ctags · строки 198873–198878

```
198876 Записывает в maxFrameSize значение maxFrameSize_
198877 Возвращает std::move( *this )
```

<a id="sym-1980155"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198881 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR const&() const
```

Границы Ctags · строки 198881–198884

```
198883 Возвращает *reinterpret_cast<const VkVideoEncodeH265RateControlLayerInfoKHR *>( this )
```

<a id="sym-1980156"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198886 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR&()
```

Границы Ctags · строки 198886–198889

```
198888 Возвращает *reinterpret_cast<VkVideoEncodeH265RateControlLayerInfoKHR *>( this )
```

<a id="sym-1980157"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198891 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR const*() const
```

Границы Ctags · строки 198891–198894

```
198893 Возвращает reinterpret_cast<const VkVideoEncodeH265RateControlLayerInfoKHR *>( this )
```

<a id="sym-1980158"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198896 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator VkVideoEncodeH265RateControlLayerInfoKHR*()
```

Границы Ctags · строки 198896–198899

```
198898 Возвращает reinterpret_cast<VkVideoEncodeH265RateControlLayerInfoKHR *>( this )
```

<a id="sym-1980159"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198910 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, useMinQp, minQp, useMaxQp, maxQp, useMaxFrameSize, maxFrameSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198910–198913

```
198912 Возвращает std::tie( sType, pNext, useMinQp, minQp, useMaxQp, maxQp, useMaxFrameSize, maxFrameSize )
```

<a id="sym-1980160"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198917 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator <=>(VideoEncodeH265RateControlLayerInfoKHR const &) const
```

Явное объявление · строки 198917–198917

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980161"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198919 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator ==(VideoEncodeH265RateControlLayerInfoKHR const & rhs) const
```

AST · строки 198919–198927

```
198921 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
198922   Возвращает this->reflect() == rhs.reflect()
198923   Ветка препроцессора — # else
198924     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( useMinQp == rhs.useMinQp ) && ( minQp == rhs.minQp ) && ( useMaxQp == rhs.useMaxQp ) && ( maxQp == rhs.maxQp ) && ( useMaxFrameSize == rhs.useMaxFrameSize ) && ( maxFrameSize == rhs.maxFrameSize )
```

<a id="sym-1980162"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198929 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR::operator !=(VideoEncodeH265RateControlLayerInfoKHR const & rhs) const
```

AST · строки 198929–198932

```
198931 Возвращает !operator==( rhs )
```

<a id="sym-1980163"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::VideoEncodeH265SessionCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198970 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::VideoEncodeH265SessionCreateInfoKHR(Bool32 useMaxLevelIdc_={},StdVideoH265LevelIdc maxLevelIdc_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 198970–198977

```
198976 Пустое тело функции.
```

<a id="sym-1980164"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::VideoEncodeH265SessionCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198979 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::VideoEncodeH265SessionCreateInfoKHR(VideoEncodeH265SessionCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980165"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::VideoEncodeH265SessionCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198981 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::VideoEncodeH265SessionCreateInfoKHR(VkVideoEncodeH265SessionCreateInfoKHR const & rhs)
```

AST · строки 198981–198984

```
198982 Инициализирует — : VideoEncodeH265SessionCreateInfoKHR( *reinterpret_cast<VideoEncodeH265SessionCreateInfoKHR const *>( &rhs ) )
198983 Пустое тело функции.
```

<a id="sym-1980166"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198986 · prototype

```
VideoEncodeH265SessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator =(VideoEncodeH265SessionCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980167"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198989 · function

```
VideoEncodeH265SessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator =(VkVideoEncodeH265SessionCreateInfoKHR const & rhs)
```

Границы Ctags · строки 198989–198993

```
198991 Записывает в *this значение *reinterpret_cast<VideoEncodeH265SessionCreateInfoKHR const *>( &rhs )
198992 Возвращает *this
```

<a id="sym-1980168"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 198996 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 198996–199000

```
198998 Записывает в pNext значение pNext_
198999 Возвращает *this
```

<a id="sym-1980169"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199002 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199002–199006

```
199004 Записывает в pNext значение pNext_
199005 Возвращает std::move( *this )
```

<a id="sym-1980170"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setUseMaxLevelIdc

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199008 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setUseMaxLevelIdc(Bool32 useMaxLevelIdc_)
```

Границы Ctags · строки 199008–199012

```
199010 Записывает в useMaxLevelIdc значение useMaxLevelIdc_
199011 Возвращает *this
```

<a id="sym-1980171"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setUseMaxLevelIdc

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199014 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setUseMaxLevelIdc(Bool32 useMaxLevelIdc_)
```

Границы Ctags · строки 199014–199018

```
199016 Записывает в useMaxLevelIdc значение useMaxLevelIdc_
199017 Возвращает std::move( *this )
```

<a id="sym-1980172"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setMaxLevelIdc

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199020 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setMaxLevelIdc(StdVideoH265LevelIdc maxLevelIdc_)
```

Границы Ctags · строки 199020–199024

```
199022 Записывает в maxLevelIdc значение maxLevelIdc_
199023 Возвращает *this
```

<a id="sym-1980173"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setMaxLevelIdc

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199026 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::setMaxLevelIdc(StdVideoH265LevelIdc maxLevelIdc_)
```

Границы Ctags · строки 199026–199030

```
199028 Записывает в maxLevelIdc значение maxLevelIdc_
199029 Возвращает std::move( *this )
```

<a id="sym-1980174"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199033 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR const&() const
```

Границы Ctags · строки 199033–199036

```
199035 Возвращает *reinterpret_cast<const VkVideoEncodeH265SessionCreateInfoKHR *>( this )
```

<a id="sym-1980175"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199038 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR&()
```

Границы Ctags · строки 199038–199041

```
199040 Возвращает *reinterpret_cast<VkVideoEncodeH265SessionCreateInfoKHR *>( this )
```

<a id="sym-1980176"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199043 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR const*() const
```

Границы Ctags · строки 199043–199046

```
199045 Возвращает reinterpret_cast<const VkVideoEncodeH265SessionCreateInfoKHR *>( this )
```

<a id="sym-1980177"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199048 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator VkVideoEncodeH265SessionCreateInfoKHR*()
```

Границы Ctags · строки 199048–199051

```
199050 Возвращает reinterpret_cast<VkVideoEncodeH265SessionCreateInfoKHR *>( this )
```

<a id="sym-1980178"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199054 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &,StdVideoH265LevelIdc const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, useMaxLevelIdc, maxLevelIdc . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 199054–199057

```
199056 Возвращает std::tie( sType, pNext, useMaxLevelIdc, maxLevelIdc )
```

<a id="sym-1980179"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199061 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator <=>(VideoEncodeH265SessionCreateInfoKHR const & rhs) const
```

AST · строки 199061–199073

```
199063 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
199064   Возвращает cmp
199065 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
199066   Возвращает cmp
199067 Если ( auto cmp = useMaxLevelIdc <=> rhs.useMaxLevelIdc; cmp != 0 )
199068   Возвращает cmp
199069 Если ( auto cmp = memcmp( &maxLevelIdc, &rhs.maxLevelIdc, sizeof( StdVideoH265LevelIdc ) ); cmp != 0 )
199070   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
199072 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1980180"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199076 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator ==(VideoEncodeH265SessionCreateInfoKHR const & rhs) const
```

AST · строки 199076–199080

```
199078 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( useMaxLevelIdc == rhs.useMaxLevelIdc ) && ( memcmp( &maxLevelIdc, &rhs.maxLevelIdc, sizeof( StdVideoH265LevelIdc ) ) == 0 )
```

<a id="sym-1980181"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199082 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR::operator !=(VideoEncodeH265SessionCreateInfoKHR const & rhs) const
```

AST · строки 199082–199085

```
199084 Возвращает !operator==( rhs )
```

<a id="sym-1980182"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199118 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR(uint32_t stdVPSCount_={},const StdVideoH265VideoParameterSet * pStdVPSs_={},uint32_t stdSPSCount_={},const StdVideoH265SequenceParameterSet * pStdSPSs_={},uint32_t stdPPSCount_={},const StdVideoH265PictureParameterSet * pStdPPSs_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 199118–199133

```
199132 Пустое тело функции.
```

<a id="sym-1980183"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199135 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR(VideoEncodeH265SessionParametersAddInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980184"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199137 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR(VkVideoEncodeH265SessionParametersAddInfoKHR const & rhs)
```

AST · строки 199137–199140

```
199138 Инициализирует — : VideoEncodeH265SessionParametersAddInfoKHR( *reinterpret_cast<VideoEncodeH265SessionParametersAddInfoKHR const *>( &rhs ) )
199139 Пустое тело функции.
```

<a id="sym-1980185"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199143 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::VideoEncodeH265SessionParametersAddInfoKHR(ArrayProxyNoTemporaries<const StdVideoH265VideoParameterSet> const & stdVPSs_,ArrayProxyNoTemporaries<const StdVideoH265SequenceParameterSet> const & stdSPSs_={},ArrayProxyNoTemporaries<const StdVideoH265PictureParameterSet> const & stdPPSs_={},const void * pNext_=nullptr)
```

AST · строки 199143–199155

```
199147 Инициализирует — : pNext( pNext_ ) , stdVPSCount( static_cast<uint32_t>( stdVPSs_.size() ) ) , pStdVPSs( stdVPSs_.data() ) , stdSPSCount( static_cast<uint32_t>( stdSPSs_.size() ) ) , pStdSPSs( stdSPSs_.data() ) , stdPPSCount( static_cast<uint32_t>( stdPPSs_.size() ) ) , pStdPPSs( stdPPSs_.data() )
199154 Пустое тело функции.
```

<a id="sym-1980186"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199158 · prototype

```
VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator =(VideoEncodeH265SessionParametersAddInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980187"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199161 · function

```
VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator =(VkVideoEncodeH265SessionParametersAddInfoKHR const & rhs)
```

Границы Ctags · строки 199161–199165

```
199163 Записывает в *this значение *reinterpret_cast<VideoEncodeH265SessionParametersAddInfoKHR const *>( &rhs )
199164 Возвращает *this
```

<a id="sym-1980188"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199168 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199168–199172

```
199170 Записывает в pNext значение pNext_
199171 Возвращает *this
```

<a id="sym-1980189"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199174 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199174–199178

```
199176 Записывает в pNext значение pNext_
199177 Возвращает std::move( *this )
```

<a id="sym-1980190"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdVPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199180 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdVPSCount(uint32_t stdVPSCount_)
```

Границы Ctags · строки 199180–199184

```
199182 Записывает в stdVPSCount значение stdVPSCount_
199183 Возвращает *this
```

<a id="sym-1980191"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdVPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199186 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdVPSCount(uint32_t stdVPSCount_)
```

Границы Ctags · строки 199186–199190

```
199188 Записывает в stdVPSCount значение stdVPSCount_
199189 Возвращает std::move( *this )
```

<a id="sym-1980192"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdVPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199192 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdVPSs(const StdVideoH265VideoParameterSet * pStdVPSs_)
```

Границы Ctags · строки 199192–199196

```
199194 Записывает в pStdVPSs значение pStdVPSs_
199195 Возвращает *this
```

<a id="sym-1980193"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdVPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199198 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdVPSs(const StdVideoH265VideoParameterSet * pStdVPSs_)
```

Границы Ctags · строки 199198–199202

```
199200 Записывает в pStdVPSs значение pStdVPSs_
199201 Возвращает std::move( *this )
```

<a id="sym-1980194"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdVPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199205 · function

```
VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdVPSs(ArrayProxyNoTemporaries<const StdVideoH265VideoParameterSet> const & stdVPSs_)
```

Границы Ctags · строки 199205–199210

```
199207 Записывает в stdVPSCount значение static_cast<uint32_t>( stdVPSs_.size() )
199208 Записывает в pStdVPSs значение stdVPSs_.data()
199209 Возвращает *this
```

<a id="sym-1980195"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdSPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199213 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdSPSCount(uint32_t stdSPSCount_)
```

Границы Ctags · строки 199213–199217

```
199215 Записывает в stdSPSCount значение stdSPSCount_
199216 Возвращает *this
```

<a id="sym-1980196"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdSPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199219 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdSPSCount(uint32_t stdSPSCount_)
```

Границы Ctags · строки 199219–199223

```
199221 Записывает в stdSPSCount значение stdSPSCount_
199222 Возвращает std::move( *this )
```

<a id="sym-1980197"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdSPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199225 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdSPSs(const StdVideoH265SequenceParameterSet * pStdSPSs_)
```

Границы Ctags · строки 199225–199229

```
199227 Записывает в pStdSPSs значение pStdSPSs_
199228 Возвращает *this
```

<a id="sym-1980198"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdSPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199231 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdSPSs(const StdVideoH265SequenceParameterSet * pStdSPSs_)
```

Границы Ctags · строки 199231–199236

```
199234 Записывает в pStdSPSs значение pStdSPSs_
199235 Возвращает std::move( *this )
```

<a id="sym-1980199"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdSPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199240 · function

```
VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdSPSs(ArrayProxyNoTemporaries<const StdVideoH265SequenceParameterSet> const & stdSPSs_)
```

AST · строки 199240–199245

```
199242 Записывает в stdSPSCount значение static_cast<uint32_t>( stdSPSs_.size() )
199243 Записывает в pStdSPSs значение stdSPSs_.data()
199244 Возвращает *this
```

<a id="sym-1980200"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdPPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199248 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdPPSCount(uint32_t stdPPSCount_)
```

Границы Ctags · строки 199248–199252

```
199250 Записывает в stdPPSCount значение stdPPSCount_
199251 Возвращает *this
```

<a id="sym-1980201"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdPPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199254 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdPPSCount(uint32_t stdPPSCount_)
```

Границы Ctags · строки 199254–199258

```
199256 Записывает в stdPPSCount значение stdPPSCount_
199257 Возвращает std::move( *this )
```

<a id="sym-1980202"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdPPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199260 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdPPSs(const StdVideoH265PictureParameterSet * pStdPPSs_)
```

Границы Ctags · строки 199260–199264

```
199262 Записывает в pStdPPSs значение pStdPPSs_
199263 Возвращает *this
```

<a id="sym-1980203"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdPPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199266 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersAddInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setPStdPPSs(const StdVideoH265PictureParameterSet * pStdPPSs_)
```

Границы Ctags · строки 199266–199271

```
199269 Записывает в pStdPPSs значение pStdPPSs_
199270 Возвращает std::move( *this )
```

<a id="sym-1980204"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdPPSs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199275 · function

```
VideoEncodeH265SessionParametersAddInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::setStdPPSs(ArrayProxyNoTemporaries<const StdVideoH265PictureParameterSet> const & stdPPSs_)
```

AST · строки 199275–199280

```
199277 Записывает в stdPPSCount значение static_cast<uint32_t>( stdPPSs_.size() )
199278 Записывает в pStdPPSs значение stdPPSs_.data()
199279 Возвращает *this
```

<a id="sym-1980205"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199284 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR const&() const
```

Границы Ctags · строки 199284–199287

```
199286 Возвращает *reinterpret_cast<const VkVideoEncodeH265SessionParametersAddInfoKHR *>( this )
```

<a id="sym-1980206"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199289 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR&()
```

Границы Ctags · строки 199289–199292

```
199291 Возвращает *reinterpret_cast<VkVideoEncodeH265SessionParametersAddInfoKHR *>( this )
```

<a id="sym-1980207"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199294 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR const*() const
```

Границы Ctags · строки 199294–199297

```
199296 Возвращает reinterpret_cast<const VkVideoEncodeH265SessionParametersAddInfoKHR *>( this )
```

<a id="sym-1980208"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199299 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator VkVideoEncodeH265SessionParametersAddInfoKHR*()
```

Границы Ctags · строки 199299–199302

```
199301 Возвращает reinterpret_cast<VkVideoEncodeH265SessionParametersAddInfoKHR *>( this )
```

<a id="sym-1980209"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199313 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stdVPSCount, pStdVPSs, stdSPSCount, pStdSPSs, stdPPSCount, pStdPPSs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199313–199316

```
199315 Возвращает std::tie( sType, pNext, stdVPSCount, pStdVPSs, stdSPSCount, pStdSPSs, stdPPSCount, pStdPPSs )
```

<a id="sym-1980210"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199320 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator <=>(VideoEncodeH265SessionParametersAddInfoKHR const &) const
```

Явное объявление · строки 199320–199320

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980211"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199322 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator ==(VideoEncodeH265SessionParametersAddInfoKHR const & rhs) const
```

AST · строки 199322–199330

```
199324 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
199325   Возвращает this->reflect() == rhs.reflect()
199326   Ветка препроцессора — # else
199327     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stdVPSCount == rhs.stdVPSCount ) && ( pStdVPSs == rhs.pStdVPSs ) && ( stdSPSCount == rhs.stdSPSCount ) && ( pStdSPSs == rhs.pStdSPSs ) && ( stdPPSCount == rhs.stdPPSCount ) && ( pStdPPSs == rhs.pStdPPSs )
```

<a id="sym-1980212"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199332 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR::operator !=(VideoEncodeH265SessionParametersAddInfoKHR const & rhs) const
```

AST · строки 199332–199335

```
199334 Возвращает !operator==( rhs )
```

<a id="sym-1980213"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::VideoEncodeH265SessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199373 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::VideoEncodeH265SessionParametersCreateInfoKHR(uint32_t maxStdVPSCount_={},uint32_t maxStdSPSCount_={},uint32_t maxStdPPSCount_={},const VideoEncodeH265SessionParametersAddInfoKHR * pParametersAddInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 199373–199384

```
199383 Пустое тело функции.
```

<a id="sym-1980214"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::VideoEncodeH265SessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199387 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::VideoEncodeH265SessionParametersCreateInfoKHR(VideoEncodeH265SessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980215"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::VideoEncodeH265SessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199389 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::VideoEncodeH265SessionParametersCreateInfoKHR(VkVideoEncodeH265SessionParametersCreateInfoKHR const & rhs)
```

AST · строки 199389–199392

```
199390 Инициализирует — : VideoEncodeH265SessionParametersCreateInfoKHR( *reinterpret_cast<VideoEncodeH265SessionParametersCreateInfoKHR const *>( &rhs ) )
199391 Пустое тело функции.
```

<a id="sym-1980216"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199394 · prototype

```
VideoEncodeH265SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator =(VideoEncodeH265SessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980217"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199397 · function

```
VideoEncodeH265SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator =(VkVideoEncodeH265SessionParametersCreateInfoKHR const & rhs)
```

Границы Ctags · строки 199397–199401

```
199399 Записывает в *this значение *reinterpret_cast<VideoEncodeH265SessionParametersCreateInfoKHR const *>( &rhs )
199400 Возвращает *this
```

<a id="sym-1980218"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199404 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199404–199408

```
199406 Записывает в pNext значение pNext_
199407 Возвращает *this
```

<a id="sym-1980219"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199410 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199410–199414

```
199412 Записывает в pNext значение pNext_
199413 Возвращает std::move( *this )
```

<a id="sym-1980220"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdVPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199416 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdVPSCount(uint32_t maxStdVPSCount_)
```

Границы Ctags · строки 199416–199420

```
199418 Записывает в maxStdVPSCount значение maxStdVPSCount_
199419 Возвращает *this
```

<a id="sym-1980221"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdVPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199422 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdVPSCount(uint32_t maxStdVPSCount_)
```

Границы Ctags · строки 199422–199426

```
199424 Записывает в maxStdVPSCount значение maxStdVPSCount_
199425 Возвращает std::move( *this )
```

<a id="sym-1980222"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdSPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199428 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdSPSCount(uint32_t maxStdSPSCount_)
```

Границы Ctags · строки 199428–199432

```
199430 Записывает в maxStdSPSCount значение maxStdSPSCount_
199431 Возвращает *this
```

<a id="sym-1980223"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdSPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199434 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdSPSCount(uint32_t maxStdSPSCount_)
```

Границы Ctags · строки 199434–199438

```
199436 Записывает в maxStdSPSCount значение maxStdSPSCount_
199437 Возвращает std::move( *this )
```

<a id="sym-1980224"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdPPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199440 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdPPSCount(uint32_t maxStdPPSCount_)
```

Границы Ctags · строки 199440–199444

```
199442 Записывает в maxStdPPSCount значение maxStdPPSCount_
199443 Возвращает *this
```

<a id="sym-1980225"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdPPSCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199446 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setMaxStdPPSCount(uint32_t maxStdPPSCount_)
```

Границы Ctags · строки 199446–199450

```
199448 Записывает в maxStdPPSCount значение maxStdPPSCount_
199449 Возвращает std::move( *this )
```

<a id="sym-1980226"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPParametersAddInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199453 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPParametersAddInfo(const VideoEncodeH265SessionParametersAddInfoKHR * pParametersAddInfo_)
```

AST · строки 199453–199458

```
199456 Записывает в pParametersAddInfo значение pParametersAddInfo_
199457 Возвращает *this
```

<a id="sym-1980227"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPParametersAddInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199461 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::setPParametersAddInfo(const VideoEncodeH265SessionParametersAddInfoKHR * pParametersAddInfo_)
```

AST · строки 199461–199466

```
199464 Записывает в pParametersAddInfo значение pParametersAddInfo_
199465 Возвращает std::move( *this )
```

<a id="sym-1980228"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199469 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR const&() const
```

Границы Ctags · строки 199469–199472

```
199471 Возвращает *reinterpret_cast<const VkVideoEncodeH265SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980229"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199474 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR&()
```

Границы Ctags · строки 199474–199477

```
199476 Возвращает *reinterpret_cast<VkVideoEncodeH265SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980230"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199479 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR const*() const
```

Границы Ctags · строки 199479–199482

```
199481 Возвращает reinterpret_cast<const VkVideoEncodeH265SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980231"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199484 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator VkVideoEncodeH265SessionParametersCreateInfoKHR*()
```

Границы Ctags · строки 199484–199487

```
199486 Возвращает reinterpret_cast<VkVideoEncodeH265SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980232"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199496 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxStdVPSCount, maxStdSPSCount, maxStdPPSCount, pParametersAddInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199496–199499

```
199498 Возвращает std::tie( sType, pNext, maxStdVPSCount, maxStdSPSCount, maxStdPPSCount, pParametersAddInfo )
```

<a id="sym-1980233"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199503 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator <=>(VideoEncodeH265SessionParametersCreateInfoKHR const &) const
```

Явное объявление · строки 199503–199503

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980234"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199505 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator ==(VideoEncodeH265SessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 199505–199513

```
199507 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
199508   Возвращает this->reflect() == rhs.reflect()
199509   Ветка препроцессора — # else
199510     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxStdVPSCount == rhs.maxStdVPSCount ) && ( maxStdSPSCount == rhs.maxStdSPSCount ) && ( maxStdPPSCount == rhs.maxStdPPSCount ) && ( pParametersAddInfo == rhs.pParametersAddInfo )
```

<a id="sym-1980235"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199515 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR::operator !=(VideoEncodeH265SessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 199515–199518

```
199517 Возвращает !operator==( rhs )
```

<a id="sym-1980236"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::VideoEncodeH265SessionParametersFeedbackInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199554 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::VideoEncodeH265SessionParametersFeedbackInfoKHR(Bool32 hasStdVPSOverrides_={},Bool32 hasStdSPSOverrides_={},Bool32 hasStdPPSOverrides_={},void * pNext_=nullptr)
```

Границы Ctags · строки 199554–199563

```
199562 Пустое тело функции.
```

<a id="sym-1980237"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::VideoEncodeH265SessionParametersFeedbackInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199566 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::VideoEncodeH265SessionParametersFeedbackInfoKHR(VideoEncodeH265SessionParametersFeedbackInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980238"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::VideoEncodeH265SessionParametersFeedbackInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199568 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::VideoEncodeH265SessionParametersFeedbackInfoKHR(VkVideoEncodeH265SessionParametersFeedbackInfoKHR const & rhs)
```

AST · строки 199568–199571

```
199569 Инициализирует — : VideoEncodeH265SessionParametersFeedbackInfoKHR( *reinterpret_cast<VideoEncodeH265SessionParametersFeedbackInfoKHR const *>( &rhs ) )
199570 Пустое тело функции.
```

<a id="sym-1980239"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199573 · prototype

```
VideoEncodeH265SessionParametersFeedbackInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator =(VideoEncodeH265SessionParametersFeedbackInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980240"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199576 · function

```
VideoEncodeH265SessionParametersFeedbackInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator =(VkVideoEncodeH265SessionParametersFeedbackInfoKHR const & rhs)
```

Границы Ctags · строки 199576–199580

```
199578 Записывает в *this значение *reinterpret_cast<VideoEncodeH265SessionParametersFeedbackInfoKHR const *>( &rhs )
199579 Возвращает *this
```

<a id="sym-1980241"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199582 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR const&() const
```

Границы Ctags · строки 199582–199585

```
199584 Возвращает *reinterpret_cast<const VkVideoEncodeH265SessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980242"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199587 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR&()
```

Границы Ctags · строки 199587–199590

```
199589 Возвращает *reinterpret_cast<VkVideoEncodeH265SessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980243"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199592 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR const*() const
```

Границы Ctags · строки 199592–199595

```
199594 Возвращает reinterpret_cast<const VkVideoEncodeH265SessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980244"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199597 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator VkVideoEncodeH265SessionParametersFeedbackInfoKHR*()
```

Границы Ctags · строки 199597–199600

```
199599 Возвращает reinterpret_cast<VkVideoEncodeH265SessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980245"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199603 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, hasStdVPSOverrides, hasStdSPSOverrides, hasStdPPSOverrides . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 199603–199606

```
199605 Возвращает std::tie( sType, pNext, hasStdVPSOverrides, hasStdSPSOverrides, hasStdPPSOverrides )
```

<a id="sym-1980246"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199610 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator <=>(VideoEncodeH265SessionParametersFeedbackInfoKHR const &) const
```

Явное объявление · строки 199610–199610

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980247"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199612 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator ==(VideoEncodeH265SessionParametersFeedbackInfoKHR const & rhs) const
```

AST · строки 199612–199620

```
199614 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
199615   Возвращает this->reflect() == rhs.reflect()
199616   Ветка препроцессора — # else
199617     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( hasStdVPSOverrides == rhs.hasStdVPSOverrides ) && ( hasStdSPSOverrides == rhs.hasStdSPSOverrides ) && ( hasStdPPSOverrides == rhs.hasStdPPSOverrides )
```

<a id="sym-1980248"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199622 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR::operator !=(VideoEncodeH265SessionParametersFeedbackInfoKHR const & rhs) const
```

AST · строки 199622–199625

```
199624 Возвращает !operator==( rhs )
```

<a id="sym-1980249"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::VideoEncodeH265SessionParametersGetInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199660 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::VideoEncodeH265SessionParametersGetInfoKHR(Bool32 writeStdVPS_={},Bool32 writeStdSPS_={},Bool32 writeStdPPS_={},uint32_t stdVPSId_={},uint32_t stdSPSId_={},uint32_t stdPPSId_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 199660–199675

```
199674 Пустое тело функции.
```

<a id="sym-1980250"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::VideoEncodeH265SessionParametersGetInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199677 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::VideoEncodeH265SessionParametersGetInfoKHR(VideoEncodeH265SessionParametersGetInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980251"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::VideoEncodeH265SessionParametersGetInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199679 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::VideoEncodeH265SessionParametersGetInfoKHR(VkVideoEncodeH265SessionParametersGetInfoKHR const & rhs)
```

AST · строки 199679–199682

```
199680 Инициализирует — : VideoEncodeH265SessionParametersGetInfoKHR( *reinterpret_cast<VideoEncodeH265SessionParametersGetInfoKHR const *>( &rhs ) )
199681 Пустое тело функции.
```

<a id="sym-1980252"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199684 · prototype

```
VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator =(VideoEncodeH265SessionParametersGetInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980253"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199687 · function

```
VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator =(VkVideoEncodeH265SessionParametersGetInfoKHR const & rhs)
```

Границы Ctags · строки 199687–199691

```
199689 Записывает в *this значение *reinterpret_cast<VideoEncodeH265SessionParametersGetInfoKHR const *>( &rhs )
199690 Возвращает *this
```

<a id="sym-1980254"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199694 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199694–199698

```
199696 Записывает в pNext значение pNext_
199697 Возвращает *this
```

<a id="sym-1980255"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199700 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199700–199704

```
199702 Записывает в pNext значение pNext_
199703 Возвращает std::move( *this )
```

<a id="sym-1980256"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdVPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199706 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdVPS(Bool32 writeStdVPS_)
```

Границы Ctags · строки 199706–199710

```
199708 Записывает в writeStdVPS значение writeStdVPS_
199709 Возвращает *this
```

<a id="sym-1980257"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdVPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199712 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdVPS(Bool32 writeStdVPS_)
```

Границы Ctags · строки 199712–199716

```
199714 Записывает в writeStdVPS значение writeStdVPS_
199715 Возвращает std::move( *this )
```

<a id="sym-1980258"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdSPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199718 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdSPS(Bool32 writeStdSPS_)
```

Границы Ctags · строки 199718–199722

```
199720 Записывает в writeStdSPS значение writeStdSPS_
199721 Возвращает *this
```

<a id="sym-1980259"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdSPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199724 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdSPS(Bool32 writeStdSPS_)
```

Границы Ctags · строки 199724–199728

```
199726 Записывает в writeStdSPS значение writeStdSPS_
199727 Возвращает std::move( *this )
```

<a id="sym-1980260"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdPPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199730 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdPPS(Bool32 writeStdPPS_)
```

Границы Ctags · строки 199730–199734

```
199732 Записывает в writeStdPPS значение writeStdPPS_
199733 Возвращает *this
```

<a id="sym-1980261"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdPPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199736 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setWriteStdPPS(Bool32 writeStdPPS_)
```

Границы Ctags · строки 199736–199740

```
199738 Записывает в writeStdPPS значение writeStdPPS_
199739 Возвращает std::move( *this )
```

<a id="sym-1980262"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdVPSId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199742 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdVPSId(uint32_t stdVPSId_)
```

Границы Ctags · строки 199742–199746

```
199744 Записывает в stdVPSId значение stdVPSId_
199745 Возвращает *this
```

<a id="sym-1980263"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdVPSId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199748 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdVPSId(uint32_t stdVPSId_)
```

Границы Ctags · строки 199748–199752

```
199750 Записывает в stdVPSId значение stdVPSId_
199751 Возвращает std::move( *this )
```

<a id="sym-1980264"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdSPSId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199754 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdSPSId(uint32_t stdSPSId_)
```

Границы Ctags · строки 199754–199758

```
199756 Записывает в stdSPSId значение stdSPSId_
199757 Возвращает *this
```

<a id="sym-1980265"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdSPSId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199760 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdSPSId(uint32_t stdSPSId_)
```

Границы Ctags · строки 199760–199764

```
199762 Записывает в stdSPSId значение stdSPSId_
199763 Возвращает std::move( *this )
```

<a id="sym-1980266"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdPPSId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199766 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdPPSId(uint32_t stdPPSId_)
```

Границы Ctags · строки 199766–199770

```
199768 Записывает в stdPPSId значение stdPPSId_
199769 Возвращает *this
```

<a id="sym-1980267"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdPPSId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199772 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeH265SessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::setStdPPSId(uint32_t stdPPSId_)
```

Границы Ctags · строки 199772–199776

```
199774 Записывает в stdPPSId значение stdPPSId_
199775 Возвращает std::move( *this )
```

<a id="sym-1980268"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199779 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR const&() const
```

Границы Ctags · строки 199779–199782

```
199781 Возвращает *reinterpret_cast<const VkVideoEncodeH265SessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980269"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199784 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR&()
```

Границы Ctags · строки 199784–199787

```
199786 Возвращает *reinterpret_cast<VkVideoEncodeH265SessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980270"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199789 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR const*() const
```

Границы Ctags · строки 199789–199792

```
199791 Возвращает reinterpret_cast<const VkVideoEncodeH265SessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980271"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199794 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator VkVideoEncodeH265SessionParametersGetInfoKHR*()
```

Границы Ctags · строки 199794–199797

```
199796 Возвращает reinterpret_cast<VkVideoEncodeH265SessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980272"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199802 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, writeStdVPS, writeStdSPS, writeStdPPS, stdVPSId, stdSPSId, stdPPSId . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199802–199805

```
199804 Возвращает std::tie( sType, pNext, writeStdVPS, writeStdSPS, writeStdPPS, stdVPSId, stdSPSId, stdPPSId )
```

<a id="sym-1980273"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199809 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator <=>(VideoEncodeH265SessionParametersGetInfoKHR const &) const
```

Явное объявление · строки 199809–199809

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980274"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199811 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator ==(VideoEncodeH265SessionParametersGetInfoKHR const & rhs) const
```

AST · строки 199811–199819

```
199813 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
199814   Возвращает this->reflect() == rhs.reflect()
199815   Ветка препроцессора — # else
199816     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( writeStdVPS == rhs.writeStdVPS ) && ( writeStdSPS == rhs.writeStdSPS ) && ( writeStdPPS == rhs.writeStdPPS ) && ( stdVPSId == rhs.stdVPSId ) && ( stdSPSId == rhs.stdSPSId ) && ( stdPPSId == rhs.stdPPSId )
```

<a id="sym-1980275"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199821 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR::operator !=(VideoEncodeH265SessionParametersGetInfoKHR const & rhs) const
```

AST · строки 199821–199824

```
199823 Возвращает !operator==( rhs )
```

<a id="sym-1980276"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199861 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR(VideoEncodeFlagsKHR flags_={},Buffer dstBuffer_={},DeviceSize dstBufferOffset_={},DeviceSize dstBufferRange_={},VideoPictureResourceInfoKHR srcPictureResource_={},const VideoReferenceSlotInfoKHR * pSetupReferenceSlot_={},uint32_t referenceSlotCount_={},const VideoReferenceSlotInfoKHR * pReferenceSlots_={},uint32_t precedingExternallyEncodedBytes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 199861–199882

```
199881 Пустое тело функции.
```

<a id="sym-1980277"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199884 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR(VideoEncodeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980278"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199886 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR(VkVideoEncodeInfoKHR const & rhs)
```

AST · строки 199886–199886

```
199886 Инициализирует — : VideoEncodeInfoKHR( *reinterpret_cast<VideoEncodeInfoKHR const *>( &rhs ) )
199886 Пустое тело функции.
```

<a id="sym-1980279"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199889 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::VideoEncodeInfoKHR(VideoEncodeFlagsKHR flags_,Buffer dstBuffer_,DeviceSize dstBufferOffset_,DeviceSize dstBufferRange_,VideoPictureResourceInfoKHR srcPictureResource_,const VideoReferenceSlotInfoKHR * pSetupReferenceSlot_,ArrayProxyNoTemporaries<const VideoReferenceSlotInfoKHR> const & referenceSlots_,uint32_t precedingExternallyEncodedBytes_={},const void * pNext_=nullptr)
```

AST · строки 199889–199909

```
199898 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , dstBuffer( dstBuffer_ ) , dstBufferOffset( dstBufferOffset_ ) , dstBufferRange( dstBufferRange_ ) , srcPictureResource( srcPictureResource_ ) , pSetupReferenceSlot( pSetupReferenceSlot_ ) , referenceSlotCount( static_cast<uint32_t>( referenceSlots_.size() ) ) , pReferenceSlots( referenceSlots_.data() ) , precedingExternallyEncodedBytes( precedingExternallyEncodedBytes_ )
199908 Пустое тело функции.
```

<a id="sym-1980280"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199912 · prototype

```
VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator =(VideoEncodeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980281"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199915 · function

```
VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator =(VkVideoEncodeInfoKHR const & rhs)
```

Границы Ctags · строки 199915–199919

```
199917 Записывает в *this значение *reinterpret_cast<VideoEncodeInfoKHR const *>( &rhs )
199918 Возвращает *this
```

<a id="sym-1980282"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199922 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199922–199926

```
199924 Записывает в pNext значение pNext_
199925 Возвращает *this
```

<a id="sym-1980283"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199928 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 199928–199932

```
199930 Записывает в pNext значение pNext_
199931 Возвращает std::move( *this )
```

<a id="sym-1980284"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199934 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setFlags(VideoEncodeFlagsKHR flags_)
```

Границы Ctags · строки 199934–199938

```
199936 Записывает в flags значение flags_
199937 Возвращает *this
```

<a id="sym-1980285"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199940 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setFlags(VideoEncodeFlagsKHR flags_)
```

Границы Ctags · строки 199940–199944

```
199942 Записывает в flags значение flags_
199943 Возвращает std::move( *this )
```

<a id="sym-1980286"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199946 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBuffer(Buffer dstBuffer_)
```

Границы Ctags · строки 199946–199950

```
199948 Записывает в dstBuffer значение dstBuffer_
199949 Возвращает *this
```

<a id="sym-1980287"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199952 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBuffer(Buffer dstBuffer_)
```

Границы Ctags · строки 199952–199956

```
199954 Записывает в dstBuffer значение dstBuffer_
199955 Возвращает std::move( *this )
```

<a id="sym-1980288"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199958 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferOffset(DeviceSize dstBufferOffset_)
```

Границы Ctags · строки 199958–199962

```
199960 Записывает в dstBufferOffset значение dstBufferOffset_
199961 Возвращает *this
```

<a id="sym-1980289"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199964 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferOffset(DeviceSize dstBufferOffset_)
```

Границы Ctags · строки 199964–199968

```
199966 Записывает в dstBufferOffset значение dstBufferOffset_
199967 Возвращает std::move( *this )
```

<a id="sym-1980290"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199970 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferRange(DeviceSize dstBufferRange_)
```

Границы Ctags · строки 199970–199974

```
199972 Записывает в dstBufferRange значение dstBufferRange_
199973 Возвращает *this
```

<a id="sym-1980291"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199976 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setDstBufferRange(DeviceSize dstBufferRange_)
```

Границы Ctags · строки 199976–199980

```
199978 Записывает в dstBufferRange значение dstBufferRange_
199979 Возвращает std::move( *this )
```

<a id="sym-1980292"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setSrcPictureResource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199982 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setSrcPictureResource(VideoPictureResourceInfoKHR const & srcPictureResource_)
```

Границы Ctags · строки 199982–199986

```
199984 Записывает в srcPictureResource значение srcPictureResource_
199985 Возвращает *this
```

<a id="sym-1980293"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setSrcPictureResource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199988 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setSrcPictureResource(VideoPictureResourceInfoKHR const & srcPictureResource_)
```

Границы Ctags · строки 199988–199992

```
199990 Записывает в srcPictureResource значение srcPictureResource_
199991 Возвращает std::move( *this )
```

<a id="sym-1980294"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPSetupReferenceSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199994 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPSetupReferenceSlot(const VideoReferenceSlotInfoKHR * pSetupReferenceSlot_)
```

Границы Ctags · строки 199994–199998

```
199996 Записывает в pSetupReferenceSlot значение pSetupReferenceSlot_
199997 Возвращает *this
```

<a id="sym-1980295"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPSetupReferenceSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200000 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPSetupReferenceSlot(const VideoReferenceSlotInfoKHR * pSetupReferenceSlot_)
```

Границы Ctags · строки 200000–200004

```
200002 Записывает в pSetupReferenceSlot значение pSetupReferenceSlot_
200003 Возвращает std::move( *this )
```

<a id="sym-1980296"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setReferenceSlotCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200006 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setReferenceSlotCount(uint32_t referenceSlotCount_)
```

Границы Ctags · строки 200006–200010

```
200008 Записывает в referenceSlotCount значение referenceSlotCount_
200009 Возвращает *this
```

<a id="sym-1980297"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setReferenceSlotCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200012 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setReferenceSlotCount(uint32_t referenceSlotCount_)
```

Границы Ctags · строки 200012–200016

```
200014 Записывает в referenceSlotCount значение referenceSlotCount_
200015 Возвращает std::move( *this )
```

<a id="sym-1980298"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPReferenceSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200018 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPReferenceSlots(const VideoReferenceSlotInfoKHR * pReferenceSlots_)
```

Границы Ctags · строки 200018–200022

```
200020 Записывает в pReferenceSlots значение pReferenceSlots_
200021 Возвращает *this
```

<a id="sym-1980299"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPReferenceSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200024 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPReferenceSlots(const VideoReferenceSlotInfoKHR * pReferenceSlots_)
```

Границы Ctags · строки 200024–200028

```
200026 Записывает в pReferenceSlots значение pReferenceSlots_
200027 Возвращает std::move( *this )
```

<a id="sym-1980300"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setReferenceSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200031 · function

```
VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setReferenceSlots(ArrayProxyNoTemporaries<const VideoReferenceSlotInfoKHR> const & referenceSlots_)
```

Границы Ctags · строки 200031–200036

```
200033 Записывает в referenceSlotCount значение static_cast<uint32_t>( referenceSlots_.size() )
200034 Записывает в pReferenceSlots значение referenceSlots_.data()
200035 Возвращает *this
```

<a id="sym-1980301"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPrecedingExternallyEncodedBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200039 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPrecedingExternallyEncodedBytes(uint32_t precedingExternallyEncodedBytes_)
```

Границы Ctags · строки 200039–200043

```
200041 Записывает в precedingExternallyEncodedBytes значение precedingExternallyEncodedBytes_
200042 Возвращает *this
```

<a id="sym-1980302"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPrecedingExternallyEncodedBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200045 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::setPrecedingExternallyEncodedBytes(uint32_t precedingExternallyEncodedBytes_)
```

Границы Ctags · строки 200045–200049

```
200047 Записывает в precedingExternallyEncodedBytes значение precedingExternallyEncodedBytes_
200048 Возвращает std::move( *this )
```

<a id="sym-1980303"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200052 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR const&() const
```

Границы Ctags · строки 200052–200055

```
200054 Возвращает *reinterpret_cast<const VkVideoEncodeInfoKHR *>( this )
```

<a id="sym-1980304"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200057 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR&()
```

Границы Ctags · строки 200057–200060

```
200059 Возвращает *reinterpret_cast<VkVideoEncodeInfoKHR *>( this )
```

<a id="sym-1980305"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200062 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR const*() const
```

Границы Ctags · строки 200062–200065

```
200064 Возвращает reinterpret_cast<const VkVideoEncodeInfoKHR *>( this )
```

<a id="sym-1980306"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200067 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator VkVideoEncodeInfoKHR*()
```

Границы Ctags · строки 200067–200070

```
200069 Возвращает reinterpret_cast<VkVideoEncodeInfoKHR *>( this )
```

<a id="sym-1980307"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200084 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, dstBuffer, dstBufferOffset, dstBufferRange, srcPictureResource, pSetupReferenceSlot, referenceSlotCount, pReferenceSlots, precedingExternallyEncodedBytes . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200084–200097

```
200086 Возвращает std::tie( sType, pNext, flags, dstBuffer, dstBufferOffset, dstBufferRange, srcPictureResource, pSetupReferenceSlot, referenceSlotCount, pReferenceSlots, precedingExternallyEncodedBytes )
```

<a id="sym-1980308"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200101 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator <=>(VideoEncodeInfoKHR const &) const
```

Явное объявление · строки 200101–200101

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980309"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200103 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator ==(VideoEncodeInfoKHR const & rhs) const
```

AST · строки 200103–200113

```
200105 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200106   Возвращает this->reflect() == rhs.reflect()
200107   Ветка препроцессора — # else
200108     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( dstBuffer == rhs.dstBuffer ) && ( dstBufferOffset == rhs.dstBufferOffset ) && ( dstBufferRange == rhs.dstBufferRange ) && ( srcPictureResource == rhs.srcPictureResource ) && ( pSetupReferenceSlot == rhs.pSetupReferenceSlot ) && ( referenceSlotCount == rhs.referenceSlotCount ) && ( pReferenceSlots == rhs.pReferenceSlots ) && ( precedingExternallyEncodedBytes == rhs.precedingExternallyEncodedBytes )
```

<a id="sym-1980310"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200115 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR::operator !=(VideoEncodeInfoKHR const & rhs) const
```

AST · строки 200115–200118

```
200117 Возвращает !operator==( rhs )
```

<a id="sym-1980311"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::VideoEncodeIntraRefreshCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200159 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::VideoEncodeIntraRefreshCapabilitiesKHR(VideoEncodeIntraRefreshModeFlagsKHR intraRefreshModes_={},uint32_t maxIntraRefreshCycleDuration_={},uint32_t maxIntraRefreshActiveReferencePictures_={},Bool32 partitionIndependentIntraRefreshRegions_={},Bool32 nonRectangularIntraRefreshRegions_={},void * pNext_=nullptr)
```

Границы Ctags · строки 200159–200172

```
200171 Пустое тело функции.
```

<a id="sym-1980312"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::VideoEncodeIntraRefreshCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200174 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::VideoEncodeIntraRefreshCapabilitiesKHR(VideoEncodeIntraRefreshCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980313"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::VideoEncodeIntraRefreshCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200176 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::VideoEncodeIntraRefreshCapabilitiesKHR(VkVideoEncodeIntraRefreshCapabilitiesKHR const & rhs)
```

AST · строки 200176–200179

```
200177 Инициализирует — : VideoEncodeIntraRefreshCapabilitiesKHR( *reinterpret_cast<VideoEncodeIntraRefreshCapabilitiesKHR const *>( &rhs ) )
200178 Пустое тело функции.
```

<a id="sym-1980314"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200181 · prototype

```
VideoEncodeIntraRefreshCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator =(VideoEncodeIntraRefreshCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980315"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200184 · function

```
VideoEncodeIntraRefreshCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator =(VkVideoEncodeIntraRefreshCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 200184–200188

```
200186 Записывает в *this значение *reinterpret_cast<VideoEncodeIntraRefreshCapabilitiesKHR const *>( &rhs )
200187 Возвращает *this
```

<a id="sym-1980316"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200190 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR const&() const
```

Границы Ctags · строки 200190–200193

```
200192 Возвращает *reinterpret_cast<const VkVideoEncodeIntraRefreshCapabilitiesKHR *>( this )
```

<a id="sym-1980317"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200195 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR&()
```

Границы Ctags · строки 200195–200198

```
200197 Возвращает *reinterpret_cast<VkVideoEncodeIntraRefreshCapabilitiesKHR *>( this )
```

<a id="sym-1980318"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200200 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR const*() const
```

Границы Ctags · строки 200200–200203

```
200202 Возвращает reinterpret_cast<const VkVideoEncodeIntraRefreshCapabilitiesKHR *>( this )
```

<a id="sym-1980319"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200205 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator VkVideoEncodeIntraRefreshCapabilitiesKHR*()
```

Границы Ctags · строки 200205–200208

```
200207 Возвращает reinterpret_cast<VkVideoEncodeIntraRefreshCapabilitiesKHR *>( this )
```

<a id="sym-1980320"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200218 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, intraRefreshModes, maxIntraRefreshCycleDuration, maxIntraRefreshActiveReferencePictures, partitionIndependentIntraRefreshRegions, nonRectangularIntraRefreshRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200218–200227

```
200220 Возвращает std::tie( sType, pNext, intraRefreshModes, maxIntraRefreshCycleDuration, maxIntraRefreshActiveReferencePictures, partitionIndependentIntraRefreshRegions, nonRectangularIntraRefreshRegions )
```

<a id="sym-1980321"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200231 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator <=>(VideoEncodeIntraRefreshCapabilitiesKHR const &) const
```

Явное объявление · строки 200231–200231

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980322"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200233 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator ==(VideoEncodeIntraRefreshCapabilitiesKHR const & rhs) const
```

AST · строки 200233–200244

```
200235 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200236   Возвращает this->reflect() == rhs.reflect()
200237   Ветка препроцессора — # else
200238     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( intraRefreshModes == rhs.intraRefreshModes ) && ( maxIntraRefreshCycleDuration == rhs.maxIntraRefreshCycleDuration ) && ( maxIntraRefreshActiveReferencePictures == rhs.maxIntraRefreshActiveReferencePictures ) && ( partitionIndependentIntraRefreshRegions == rhs.partitionIndependentIntraRefreshRegions ) && ( nonRectangularIntraRefreshRegions == rhs.nonRectangularIntraRefreshRegions )
```

<a id="sym-1980323"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200246 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR::operator !=(VideoEncodeIntraRefreshCapabilitiesKHR const & rhs) const
```

AST · строки 200246–200249

```
200248 Возвращает !operator==( rhs )
```

<a id="sym-1980324"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::VideoEncodeIntraRefreshInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200286 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::VideoEncodeIntraRefreshInfoKHR(uint32_t intraRefreshCycleDuration_={},uint32_t intraRefreshIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 200286–200293

```
200292 Пустое тело функции.
```

<a id="sym-1980325"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::VideoEncodeIntraRefreshInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200295 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::VideoEncodeIntraRefreshInfoKHR(VideoEncodeIntraRefreshInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980326"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::VideoEncodeIntraRefreshInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200297 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::VideoEncodeIntraRefreshInfoKHR(VkVideoEncodeIntraRefreshInfoKHR const & rhs)
```

AST · строки 200297–200300

```
200298 Инициализирует — : VideoEncodeIntraRefreshInfoKHR( *reinterpret_cast<VideoEncodeIntraRefreshInfoKHR const *>( &rhs ) )
200299 Пустое тело функции.
```

<a id="sym-1980327"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200302 · prototype

```
VideoEncodeIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator =(VideoEncodeIntraRefreshInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980328"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200305 · function

```
VideoEncodeIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator =(VkVideoEncodeIntraRefreshInfoKHR const & rhs)
```

Границы Ctags · строки 200305–200309

```
200307 Записывает в *this значение *reinterpret_cast<VideoEncodeIntraRefreshInfoKHR const *>( &rhs )
200308 Возвращает *this
```

<a id="sym-1980329"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200312 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 200312–200316

```
200314 Записывает в pNext значение pNext_
200315 Возвращает *this
```

<a id="sym-1980330"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200318 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeIntraRefreshInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 200318–200322

```
200320 Записывает в pNext значение pNext_
200321 Возвращает std::move( *this )
```

<a id="sym-1980331"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshCycleDuration

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200324 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshCycleDuration(uint32_t intraRefreshCycleDuration_)
```

Границы Ctags · строки 200324–200328

```
200326 Записывает в intraRefreshCycleDuration значение intraRefreshCycleDuration_
200327 Возвращает *this
```

<a id="sym-1980332"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshCycleDuration

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200330 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeIntraRefreshInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshCycleDuration(uint32_t intraRefreshCycleDuration_)
```

Границы Ctags · строки 200330–200334

```
200332 Записывает в intraRefreshCycleDuration значение intraRefreshCycleDuration_
200333 Возвращает std::move( *this )
```

<a id="sym-1980333"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200336 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshIndex(uint32_t intraRefreshIndex_)
```

Границы Ctags · строки 200336–200340

```
200338 Записывает в intraRefreshIndex значение intraRefreshIndex_
200339 Возвращает *this
```

<a id="sym-1980334"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200342 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeIntraRefreshInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::setIntraRefreshIndex(uint32_t intraRefreshIndex_)
```

Границы Ctags · строки 200342–200346

```
200344 Записывает в intraRefreshIndex значение intraRefreshIndex_
200345 Возвращает std::move( *this )
```

<a id="sym-1980335"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200349 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR const&() const
```

Границы Ctags · строки 200349–200352

```
200351 Возвращает *reinterpret_cast<const VkVideoEncodeIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980336"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200354 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR&()
```

Границы Ctags · строки 200354–200357

```
200356 Возвращает *reinterpret_cast<VkVideoEncodeIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980337"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200359 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR const*() const
```

Границы Ctags · строки 200359–200362

```
200361 Возвращает reinterpret_cast<const VkVideoEncodeIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980338"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200364 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator VkVideoEncodeIntraRefreshInfoKHR*()
```

Границы Ctags · строки 200364–200367

```
200366 Возвращает reinterpret_cast<VkVideoEncodeIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980339"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200370 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, intraRefreshCycleDuration, intraRefreshIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200370–200373

```
200372 Возвращает std::tie( sType, pNext, intraRefreshCycleDuration, intraRefreshIndex )
```

<a id="sym-1980340"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200377 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator <=>(VideoEncodeIntraRefreshInfoKHR const &) const
```

Явное объявление · строки 200377–200377

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980341"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200379 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator ==(VideoEncodeIntraRefreshInfoKHR const & rhs) const
```

AST · строки 200379–200387

```
200381 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200382   Возвращает this->reflect() == rhs.reflect()
200383   Ветка препроцессора — # else
200384     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( intraRefreshCycleDuration == rhs.intraRefreshCycleDuration ) && ( intraRefreshIndex == rhs.intraRefreshIndex )
```

<a id="sym-1980342"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200389 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR::operator !=(VideoEncodeIntraRefreshInfoKHR const & rhs) const
```

AST · строки 200389–200392

```
200391 Возвращает !operator==( rhs )
```

<a id="sym-1980343"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::VideoEncodeProfileRgbConversionInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200426 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::VideoEncodeProfileRgbConversionInfoVALVE(Bool32 performEncodeRgbConversion_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 200426–200430

```
200429 Пустое тело функции.
```

<a id="sym-1980344"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::VideoEncodeProfileRgbConversionInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200432 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::VideoEncodeProfileRgbConversionInfoVALVE(VideoEncodeProfileRgbConversionInfoVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980345"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::VideoEncodeProfileRgbConversionInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200434 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::VideoEncodeProfileRgbConversionInfoVALVE(VkVideoEncodeProfileRgbConversionInfoVALVE const & rhs)
```

AST · строки 200434–200437

```
200435 Инициализирует — : VideoEncodeProfileRgbConversionInfoVALVE( *reinterpret_cast<VideoEncodeProfileRgbConversionInfoVALVE const *>( &rhs ) )
200436 Пустое тело функции.
```

<a id="sym-1980346"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200439 · prototype

```
VideoEncodeProfileRgbConversionInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator =(VideoEncodeProfileRgbConversionInfoVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980347"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200442 · function

```
VideoEncodeProfileRgbConversionInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator =(VkVideoEncodeProfileRgbConversionInfoVALVE const & rhs)
```

Границы Ctags · строки 200442–200446

```
200444 Записывает в *this значение *reinterpret_cast<VideoEncodeProfileRgbConversionInfoVALVE const *>( &rhs )
200445 Возвращает *this
```

<a id="sym-1980348"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200449 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeProfileRgbConversionInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPNext(const void * pNext_)
```

Границы Ctags · строки 200449–200453

```
200451 Записывает в pNext значение pNext_
200452 Возвращает *this
```

<a id="sym-1980349"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200455 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeProfileRgbConversionInfoVALVE && VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPNext(const void * pNext_)
```

Границы Ctags · строки 200455–200459

```
200457 Записывает в pNext значение pNext_
200458 Возвращает std::move( *this )
```

<a id="sym-1980350"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPerformEncodeRgbConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200461 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeProfileRgbConversionInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPerformEncodeRgbConversion(Bool32 performEncodeRgbConversion_)
```

Границы Ctags · строки 200461–200465

```
200463 Записывает в performEncodeRgbConversion значение performEncodeRgbConversion_
200464 Возвращает *this
```

<a id="sym-1980351"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPerformEncodeRgbConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200467 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeProfileRgbConversionInfoVALVE && VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::setPerformEncodeRgbConversion(Bool32 performEncodeRgbConversion_)
```

Границы Ctags · строки 200467–200472

```
200470 Записывает в performEncodeRgbConversion значение performEncodeRgbConversion_
200471 Возвращает std::move( *this )
```

<a id="sym-1980352"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200475 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE const&() const
```

Границы Ctags · строки 200475–200478

```
200477 Возвращает *reinterpret_cast<const VkVideoEncodeProfileRgbConversionInfoVALVE *>( this )
```

<a id="sym-1980353"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200480 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE&()
```

Границы Ctags · строки 200480–200483

```
200482 Возвращает *reinterpret_cast<VkVideoEncodeProfileRgbConversionInfoVALVE *>( this )
```

<a id="sym-1980354"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200485 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE const*() const
```

Границы Ctags · строки 200485–200488

```
200487 Возвращает reinterpret_cast<const VkVideoEncodeProfileRgbConversionInfoVALVE *>( this )
```

<a id="sym-1980355"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200490 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator VkVideoEncodeProfileRgbConversionInfoVALVE*()
```

Границы Ctags · строки 200490–200493

```
200492 Возвращает reinterpret_cast<VkVideoEncodeProfileRgbConversionInfoVALVE *>( this )
```

<a id="sym-1980356"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200496 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, performEncodeRgbConversion . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200496–200499

```
200498 Возвращает std::tie( sType, pNext, performEncodeRgbConversion )
```

<a id="sym-1980357"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200503 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator <=>(VideoEncodeProfileRgbConversionInfoVALVE const &) const
```

Явное объявление · строки 200503–200503

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980358"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200505 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator ==(VideoEncodeProfileRgbConversionInfoVALVE const & rhs) const
```

AST · строки 200505–200512

```
200507 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200508   Возвращает this->reflect() == rhs.reflect()
200509   Ветка препроцессора — # else
200510     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( performEncodeRgbConversion == rhs.performEncodeRgbConversion )
```

<a id="sym-1980359"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200514 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE::operator !=(VideoEncodeProfileRgbConversionInfoVALVE const & rhs) const
```

AST · строки 200514–200517

```
200516 Возвращает !operator==( rhs )
```

<a id="sym-1980360"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::VideoEncodeQualityLevelInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200550 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::VideoEncodeQualityLevelInfoKHR(uint32_t qualityLevel_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 200550–200554

```
200553 Пустое тело функции.
```

<a id="sym-1980361"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::VideoEncodeQualityLevelInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200556 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::VideoEncodeQualityLevelInfoKHR(VideoEncodeQualityLevelInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980362"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::VideoEncodeQualityLevelInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200558 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::VideoEncodeQualityLevelInfoKHR(VkVideoEncodeQualityLevelInfoKHR const & rhs)
```

AST · строки 200558–200561

```
200559 Инициализирует — : VideoEncodeQualityLevelInfoKHR( *reinterpret_cast<VideoEncodeQualityLevelInfoKHR const *>( &rhs ) )
200560 Пустое тело функции.
```

<a id="sym-1980363"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200563 · prototype

```
VideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator =(VideoEncodeQualityLevelInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980364"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200566 · function

```
VideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator =(VkVideoEncodeQualityLevelInfoKHR const & rhs)
```

Границы Ctags · строки 200566–200570

```
200568 Записывает в *this значение *reinterpret_cast<VideoEncodeQualityLevelInfoKHR const *>( &rhs )
200569 Возвращает *this
```

<a id="sym-1980365"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200573 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 200573–200577

```
200575 Записывает в pNext значение pNext_
200576 Возвращает *this
```

<a id="sym-1980366"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200579 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQualityLevelInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 200579–200583

```
200581 Записывает в pNext значение pNext_
200582 Возвращает std::move( *this )
```

<a id="sym-1980367"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setQualityLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200585 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setQualityLevel(uint32_t qualityLevel_)
```

Границы Ctags · строки 200585–200589

```
200587 Записывает в qualityLevel значение qualityLevel_
200588 Возвращает *this
```

<a id="sym-1980368"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setQualityLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200591 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQualityLevelInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::setQualityLevel(uint32_t qualityLevel_)
```

Границы Ctags · строки 200591–200595

```
200593 Записывает в qualityLevel значение qualityLevel_
200594 Возвращает std::move( *this )
```

<a id="sym-1980369"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200598 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR const&() const
```

Границы Ctags · строки 200598–200601

```
200600 Возвращает *reinterpret_cast<const VkVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1980370"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200603 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR&()
```

Границы Ctags · строки 200603–200606

```
200605 Возвращает *reinterpret_cast<VkVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1980371"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200608 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR const*() const
```

Границы Ctags · строки 200608–200611

```
200610 Возвращает reinterpret_cast<const VkVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1980372"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200613 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator VkVideoEncodeQualityLevelInfoKHR*()
```

Границы Ctags · строки 200613–200616

```
200615 Возвращает reinterpret_cast<VkVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1980373"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200619 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, qualityLevel . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200619–200622

```
200621 Возвращает std::tie( sType, pNext, qualityLevel )
```

<a id="sym-1980374"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200626 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator <=>(VideoEncodeQualityLevelInfoKHR const &) const
```

Явное объявление · строки 200626–200626

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980375"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200628 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator ==(VideoEncodeQualityLevelInfoKHR const & rhs) const
```

AST · строки 200628–200635

```
200630 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200631   Возвращает this->reflect() == rhs.reflect()
200632   Ветка препроцессора — # else
200633     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( qualityLevel == rhs.qualityLevel )
```

<a id="sym-1980376"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200637 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR::operator !=(VideoEncodeQualityLevelInfoKHR const & rhs) const
```

AST · строки 200637–200640

```
200639 Возвращает !operator==( rhs )
```

<a id="sym-1980377"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::VideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200674 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::VideoEncodeQualityLevelPropertiesKHR(VideoEncodeRateControlModeFlagBitsKHR preferredRateControlMode_=VideoEncodeRateControlModeFlagBitsKHR::eDefault,uint32_t preferredRateControlLayerCount_={},void * pNext_=nullptr)
```

AST · строки 200674–200681

```
200677 Инициализирует — : pNext{ pNext_ } , preferredRateControlMode{ preferredRateControlMode_ } , preferredRateControlLayerCount{ preferredRateControlLayerCount_ }
200680 Пустое тело функции.
```

<a id="sym-1980378"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::VideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200683 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::VideoEncodeQualityLevelPropertiesKHR(VideoEncodeQualityLevelPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980379"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::VideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200685 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::VideoEncodeQualityLevelPropertiesKHR(VkVideoEncodeQualityLevelPropertiesKHR const & rhs)
```

AST · строки 200685–200688

```
200686 Инициализирует — : VideoEncodeQualityLevelPropertiesKHR( *reinterpret_cast<VideoEncodeQualityLevelPropertiesKHR const *>( &rhs ) )
200687 Пустое тело функции.
```

<a id="sym-1980380"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200690 · prototype

```
VideoEncodeQualityLevelPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator =(VideoEncodeQualityLevelPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980381"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200693 · function

```
VideoEncodeQualityLevelPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator =(VkVideoEncodeQualityLevelPropertiesKHR const & rhs)
```

Границы Ctags · строки 200693–200697

```
200695 Записывает в *this значение *reinterpret_cast<VideoEncodeQualityLevelPropertiesKHR const *>( &rhs )
200696 Возвращает *this
```

<a id="sym-1980382"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200699 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR const&() const
```

Границы Ctags · строки 200699–200702

```
200701 Возвращает *reinterpret_cast<const VkVideoEncodeQualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980383"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200704 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR&()
```

Границы Ctags · строки 200704–200707

```
200706 Возвращает *reinterpret_cast<VkVideoEncodeQualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980384"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200709 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR const*() const
```

Границы Ctags · строки 200709–200712

```
200711 Возвращает reinterpret_cast<const VkVideoEncodeQualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980385"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200714 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator VkVideoEncodeQualityLevelPropertiesKHR*()
```

Границы Ctags · строки 200714–200717

```
200716 Возвращает reinterpret_cast<VkVideoEncodeQualityLevelPropertiesKHR *>( this )
```

<a id="sym-1980386"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200720 · function

```
std::tuple<StructureType const &,void * const &,VideoEncodeRateControlModeFlagBitsKHR const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, preferredRateControlMode, preferredRateControlLayerCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200720–200723

```
200722 Возвращает std::tie( sType, pNext, preferredRateControlMode, preferredRateControlLayerCount )
```

<a id="sym-1980387"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200727 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator <=>(VideoEncodeQualityLevelPropertiesKHR const &) const
```

Явное объявление · строки 200727–200727

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980388"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200729 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator ==(VideoEncodeQualityLevelPropertiesKHR const & rhs) const
```

AST · строки 200729–200737

```
200731 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200732   Возвращает this->reflect() == rhs.reflect()
200733   Ветка препроцессора — # else
200734     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( preferredRateControlMode == rhs.preferredRateControlMode ) && ( preferredRateControlLayerCount == rhs.preferredRateControlLayerCount )
```

<a id="sym-1980389"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200739 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR::operator !=(VideoEncodeQualityLevelPropertiesKHR const & rhs) const
```

AST · строки 200739–200742

```
200741 Возвращает !operator==( rhs )
```

<a id="sym-1980390"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::VideoEncodeQuantizationMapCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200776 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::VideoEncodeQuantizationMapCapabilitiesKHR(Extent2D maxQuantizationMapExtent_={},void * pNext_=nullptr)
```

Границы Ctags · строки 200776–200780

```
200779 Пустое тело функции.
```

<a id="sym-1980391"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::VideoEncodeQuantizationMapCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200782 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::VideoEncodeQuantizationMapCapabilitiesKHR(VideoEncodeQuantizationMapCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980392"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::VideoEncodeQuantizationMapCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200784 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::VideoEncodeQuantizationMapCapabilitiesKHR(VkVideoEncodeQuantizationMapCapabilitiesKHR const & rhs)
```

AST · строки 200784–200787

```
200785 Инициализирует — : VideoEncodeQuantizationMapCapabilitiesKHR( *reinterpret_cast<VideoEncodeQuantizationMapCapabilitiesKHR const *>( &rhs ) )
200786 Пустое тело функции.
```

<a id="sym-1980393"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200789 · prototype

```
VideoEncodeQuantizationMapCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator =(VideoEncodeQuantizationMapCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980394"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200792 · function

```
VideoEncodeQuantizationMapCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator =(VkVideoEncodeQuantizationMapCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 200792–200796

```
200794 Записывает в *this значение *reinterpret_cast<VideoEncodeQuantizationMapCapabilitiesKHR const *>( &rhs )
200795 Возвращает *this
```

<a id="sym-1980395"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200798 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR const&() const
```

Границы Ctags · строки 200798–200801

```
200800 Возвращает *reinterpret_cast<const VkVideoEncodeQuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980396"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200803 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR&()
```

Границы Ctags · строки 200803–200806

```
200805 Возвращает *reinterpret_cast<VkVideoEncodeQuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980397"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200808 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR const*() const
```

Границы Ctags · строки 200808–200811

```
200810 Возвращает reinterpret_cast<const VkVideoEncodeQuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980398"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200813 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator VkVideoEncodeQuantizationMapCapabilitiesKHR*()
```

Границы Ctags · строки 200813–200816

```
200815 Возвращает reinterpret_cast<VkVideoEncodeQuantizationMapCapabilitiesKHR *>( this )
```

<a id="sym-1980399"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200819 · function

```
std::tuple<StructureType const &,void * const &,Extent2D const &> VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxQuantizationMapExtent . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200819–200822

```
200821 Возвращает std::tie( sType, pNext, maxQuantizationMapExtent )
```

<a id="sym-1980400"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200826 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator <=>(VideoEncodeQuantizationMapCapabilitiesKHR const &) const
```

Явное объявление · строки 200826–200826

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980401"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200828 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator ==(VideoEncodeQuantizationMapCapabilitiesKHR const & rhs) const
```

AST · строки 200828–200835

```
200830 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200831   Возвращает this->reflect() == rhs.reflect()
200832   Ветка препроцессора — # else
200833     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxQuantizationMapExtent == rhs.maxQuantizationMapExtent )
```

<a id="sym-1980402"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200837 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR::operator !=(VideoEncodeQuantizationMapCapabilitiesKHR const & rhs) const
```

AST · строки 200837–200840

```
200839 Возвращает !operator==( rhs )
```

<a id="sym-1980403"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::VideoEncodeQuantizationMapInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200873 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::VideoEncodeQuantizationMapInfoKHR(ImageView quantizationMap_={},Extent2D quantizationMapExtent_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 200873–200880

```
200879 Пустое тело функции.
```

<a id="sym-1980404"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::VideoEncodeQuantizationMapInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200882 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::VideoEncodeQuantizationMapInfoKHR(VideoEncodeQuantizationMapInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980405"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::VideoEncodeQuantizationMapInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200884 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::VideoEncodeQuantizationMapInfoKHR(VkVideoEncodeQuantizationMapInfoKHR const & rhs)
```

AST · строки 200884–200887

```
200885 Инициализирует — : VideoEncodeQuantizationMapInfoKHR( *reinterpret_cast<VideoEncodeQuantizationMapInfoKHR const *>( &rhs ) )
200886 Пустое тело функции.
```

<a id="sym-1980406"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200889 · prototype

```
VideoEncodeQuantizationMapInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator =(VideoEncodeQuantizationMapInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980407"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200892 · function

```
VideoEncodeQuantizationMapInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator =(VkVideoEncodeQuantizationMapInfoKHR const & rhs)
```

Границы Ctags · строки 200892–200896

```
200894 Записывает в *this значение *reinterpret_cast<VideoEncodeQuantizationMapInfoKHR const *>( &rhs )
200895 Возвращает *this
```

<a id="sym-1980408"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200899 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 200899–200903

```
200901 Записывает в pNext значение pNext_
200902 Возвращает *this
```

<a id="sym-1980409"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200905 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 200905–200909

```
200907 Записывает в pNext значение pNext_
200908 Возвращает std::move( *this )
```

<a id="sym-1980410"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200911 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMap(ImageView quantizationMap_)
```

Границы Ctags · строки 200911–200915

```
200913 Записывает в quantizationMap значение quantizationMap_
200914 Возвращает *this
```

<a id="sym-1980411"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200917 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMap(ImageView quantizationMap_)
```

Границы Ctags · строки 200917–200921

```
200919 Записывает в quantizationMap значение quantizationMap_
200920 Возвращает std::move( *this )
```

<a id="sym-1980412"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMapExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200923 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMapExtent(Extent2D const & quantizationMapExtent_)
```

Границы Ctags · строки 200923–200927

```
200925 Записывает в quantizationMapExtent значение quantizationMapExtent_
200926 Возвращает *this
```

<a id="sym-1980413"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMapExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200929 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::setQuantizationMapExtent(Extent2D const & quantizationMapExtent_)
```

Границы Ctags · строки 200929–200933

```
200931 Записывает в quantizationMapExtent значение quantizationMapExtent_
200932 Возвращает std::move( *this )
```

<a id="sym-1980414"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200936 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR const&() const
```

Границы Ctags · строки 200936–200939

```
200938 Возвращает *reinterpret_cast<const VkVideoEncodeQuantizationMapInfoKHR *>( this )
```

<a id="sym-1980415"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200941 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR&()
```

Границы Ctags · строки 200941–200944

```
200943 Возвращает *reinterpret_cast<VkVideoEncodeQuantizationMapInfoKHR *>( this )
```

<a id="sym-1980416"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200946 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR const*() const
```

Границы Ctags · строки 200946–200949

```
200948 Возвращает reinterpret_cast<const VkVideoEncodeQuantizationMapInfoKHR *>( this )
```

<a id="sym-1980417"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200951 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator VkVideoEncodeQuantizationMapInfoKHR*()
```

Границы Ctags · строки 200951–200954

```
200953 Возвращает reinterpret_cast<VkVideoEncodeQuantizationMapInfoKHR *>( this )
```

<a id="sym-1980418"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200957 · function

```
std::tuple<StructureType const &,const void * const &,ImageView const &,Extent2D const &> VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, quantizationMap, quantizationMapExtent . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200957–200960

```
200959 Возвращает std::tie( sType, pNext, quantizationMap, quantizationMapExtent )
```

<a id="sym-1980419"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200964 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator <=>(VideoEncodeQuantizationMapInfoKHR const &) const
```

Явное объявление · строки 200964–200964

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980420"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200966 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator ==(VideoEncodeQuantizationMapInfoKHR const & rhs) const
```

AST · строки 200966–200974

```
200968 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
200969   Возвращает this->reflect() == rhs.reflect()
200970   Ветка препроцессора — # else
200971     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( quantizationMap == rhs.quantizationMap ) && ( quantizationMapExtent == rhs.quantizationMapExtent )
```

<a id="sym-1980421"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 200976 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR::operator !=(VideoEncodeQuantizationMapInfoKHR const & rhs) const
```

AST · строки 200976–200979

```
200978 Возвращает !operator==( rhs )
```

<a id="sym-1980422"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201013 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR(Extent2D quantizationMapTexelSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 201013–201018

```
201017 Пустое тело функции.
```

<a id="sym-1980423"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201020 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR(VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980424"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201023 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR(VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR const & rhs)
```

AST · строки 201023–201026

```
201024 Инициализирует — : VideoEncodeQuantizationMapSessionParametersCreateInfoKHR( *reinterpret_cast<VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const *>( &rhs ) )
201025 Пустое тело функции.
```

<a id="sym-1980425"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201029 · prototype

```
VideoEncodeQuantizationMapSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator =(VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980426"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201033 · function

```
VideoEncodeQuantizationMapSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator =(VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR const & rhs)
```

AST · строки 201033–201037

```
201035 Записывает в *this значение *reinterpret_cast<VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const *>( &rhs )
201036 Возвращает *this
```

<a id="sym-1980427"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201040 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201040–201044

```
201042 Записывает в pNext значение pNext_
201043 Возвращает *this
```

<a id="sym-1980428"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201046 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapSessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201046–201050

```
201048 Записывает в pNext значение pNext_
201049 Возвращает std::move( *this )
```

<a id="sym-1980429"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setQuantizationMapTexelSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201053 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setQuantizationMapTexelSize(Extent2D const & quantizationMapTexelSize_)
```

AST · строки 201053–201058

```
201056 Записывает в quantizationMapTexelSize значение quantizationMapTexelSize_
201057 Возвращает *this
```

<a id="sym-1980430"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setQuantizationMapTexelSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201061 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeQuantizationMapSessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::setQuantizationMapTexelSize(Extent2D const & quantizationMapTexelSize_)
```

AST · строки 201061–201066

```
201064 Записывает в quantizationMapTexelSize значение quantizationMapTexelSize_
201065 Возвращает std::move( *this )
```

<a id="sym-1980431"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201069 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR const&() const
```

Границы Ctags · строки 201069–201072

```
201071 Возвращает *reinterpret_cast<const VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980432"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201074 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR&()
```

Границы Ctags · строки 201074–201077

```
201076 Возвращает *reinterpret_cast<VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980433"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201079 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR const*() const
```

Границы Ctags · строки 201079–201082

```
201081 Возвращает reinterpret_cast<const VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980434"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201084 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR*()
```

Границы Ctags · строки 201084–201087

```
201086 Возвращает reinterpret_cast<VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980435"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201090 · function

```
std::tuple<StructureType const &,const void * const &,Extent2D const &> VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, quantizationMapTexelSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 201090–201093

```
201092 Возвращает std::tie( sType, pNext, quantizationMapTexelSize )
```

<a id="sym-1980436"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201097 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator <=>(VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const &) const
```

Явное объявление · строки 201097–201097

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980437"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201099 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator ==(VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 201099–201106

```
201101 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
201102   Возвращает this->reflect() == rhs.reflect()
201103   Ветка препроцессора — # else
201104     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( quantizationMapTexelSize == rhs.quantizationMapTexelSize )
```

<a id="sym-1980438"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201108 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR::operator !=(VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 201108–201111

```
201110 Возвращает !operator==( rhs )
```

<a id="sym-1980439"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::VideoEncodeRateControlLayerInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201144 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::VideoEncodeRateControlLayerInfoKHR(uint64_t averageBitrate_={},uint64_t maxBitrate_={},uint32_t frameRateNumerator_={},uint32_t frameRateDenominator_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 201144–201155

```
201154 Пустое тело функции.
```

<a id="sym-1980440"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::VideoEncodeRateControlLayerInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201157 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::VideoEncodeRateControlLayerInfoKHR(VideoEncodeRateControlLayerInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980441"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::VideoEncodeRateControlLayerInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201159 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::VideoEncodeRateControlLayerInfoKHR(VkVideoEncodeRateControlLayerInfoKHR const & rhs)
```

AST · строки 201159–201162

```
201160 Инициализирует — : VideoEncodeRateControlLayerInfoKHR( *reinterpret_cast<VideoEncodeRateControlLayerInfoKHR const *>( &rhs ) )
201161 Пустое тело функции.
```

<a id="sym-1980442"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201164 · prototype

```
VideoEncodeRateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator =(VideoEncodeRateControlLayerInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980443"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201167 · function

```
VideoEncodeRateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator =(VkVideoEncodeRateControlLayerInfoKHR const & rhs)
```

Границы Ctags · строки 201167–201171

```
201169 Записывает в *this значение *reinterpret_cast<VideoEncodeRateControlLayerInfoKHR const *>( &rhs )
201170 Возвращает *this
```

<a id="sym-1980444"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201174 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201174–201178

```
201176 Записывает в pNext значение pNext_
201177 Возвращает *this
```

<a id="sym-1980445"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201180 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201180–201184

```
201182 Записывает в pNext значение pNext_
201183 Возвращает std::move( *this )
```

<a id="sym-1980446"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setAverageBitrate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201186 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setAverageBitrate(uint64_t averageBitrate_)
```

Границы Ctags · строки 201186–201190

```
201188 Записывает в averageBitrate значение averageBitrate_
201189 Возвращает *this
```

<a id="sym-1980447"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setAverageBitrate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201192 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setAverageBitrate(uint64_t averageBitrate_)
```

Границы Ctags · строки 201192–201196

```
201194 Записывает в averageBitrate значение averageBitrate_
201195 Возвращает std::move( *this )
```

<a id="sym-1980448"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setMaxBitrate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201198 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setMaxBitrate(uint64_t maxBitrate_)
```

Границы Ctags · строки 201198–201202

```
201200 Записывает в maxBitrate значение maxBitrate_
201201 Возвращает *this
```

<a id="sym-1980449"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setMaxBitrate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201204 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setMaxBitrate(uint64_t maxBitrate_)
```

Границы Ctags · строки 201204–201208

```
201206 Записывает в maxBitrate значение maxBitrate_
201207 Возвращает std::move( *this )
```

<a id="sym-1980450"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateNumerator

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201210 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateNumerator(uint32_t frameRateNumerator_)
```

Границы Ctags · строки 201210–201214

```
201212 Записывает в frameRateNumerator значение frameRateNumerator_
201213 Возвращает *this
```

<a id="sym-1980451"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateNumerator

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201216 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateNumerator(uint32_t frameRateNumerator_)
```

Границы Ctags · строки 201216–201220

```
201218 Записывает в frameRateNumerator значение frameRateNumerator_
201219 Возвращает std::move( *this )
```

<a id="sym-1980452"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateDenominator

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201222 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateDenominator(uint32_t frameRateDenominator_)
```

Границы Ctags · строки 201222–201226

```
201224 Записывает в frameRateDenominator значение frameRateDenominator_
201225 Возвращает *this
```

<a id="sym-1980453"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateDenominator

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201228 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlLayerInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::setFrameRateDenominator(uint32_t frameRateDenominator_)
```

Границы Ctags · строки 201228–201232

```
201230 Записывает в frameRateDenominator значение frameRateDenominator_
201231 Возвращает std::move( *this )
```

<a id="sym-1980454"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201235 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR const&() const
```

Границы Ctags · строки 201235–201238

```
201237 Возвращает *reinterpret_cast<const VkVideoEncodeRateControlLayerInfoKHR *>( this )
```

<a id="sym-1980455"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201240 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR&()
```

Границы Ctags · строки 201240–201243

```
201242 Возвращает *reinterpret_cast<VkVideoEncodeRateControlLayerInfoKHR *>( this )
```

<a id="sym-1980456"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201245 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR const*() const
```

Границы Ctags · строки 201245–201248

```
201247 Возвращает reinterpret_cast<const VkVideoEncodeRateControlLayerInfoKHR *>( this )
```

<a id="sym-1980457"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201250 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator VkVideoEncodeRateControlLayerInfoKHR*()
```

Границы Ctags · строки 201250–201253

```
201252 Возвращает reinterpret_cast<VkVideoEncodeRateControlLayerInfoKHR *>( this )
```

<a id="sym-1980458"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201257 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &,uint64_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, averageBitrate, maxBitrate, frameRateNumerator, frameRateDenominator . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201257–201260

```
201259 Возвращает std::tie( sType, pNext, averageBitrate, maxBitrate, frameRateNumerator, frameRateDenominator )
```

<a id="sym-1980459"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201264 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator <=>(VideoEncodeRateControlLayerInfoKHR const &) const
```

Явное объявление · строки 201264–201264

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980460"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201266 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator ==(VideoEncodeRateControlLayerInfoKHR const & rhs) const
```

AST · строки 201266–201274

```
201268 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
201269   Возвращает this->reflect() == rhs.reflect()
201270   Ветка препроцессора — # else
201271     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( averageBitrate == rhs.averageBitrate ) && ( maxBitrate == rhs.maxBitrate ) && ( frameRateNumerator == rhs.frameRateNumerator ) && ( frameRateDenominator == rhs.frameRateDenominator )
```

<a id="sym-1980461"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201276 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR::operator !=(VideoEncodeRateControlLayerInfoKHR const & rhs) const
```

AST · строки 201276–201279

```
201278 Возвращает !operator==( rhs )
```

<a id="sym-1980462"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201316 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR(VideoEncodeRateControlFlagsKHR flags_={},VideoEncodeRateControlModeFlagBitsKHR rateControlMode_=VideoEncodeRateControlModeFlagBitsKHR::eDefault,uint32_t layerCount_={},const VideoEncodeRateControlLayerInfoKHR * pLayers_={},uint32_t virtualBufferSizeInMs_={},uint32_t initialVirtualBufferSizeInMs_={},const void * pNext_=nullptr)
```

AST · строки 201316–201331

```
201323 Инициализирует — : pNext{ pNext_ } , flags{ flags_ } , rateControlMode{ rateControlMode_ } , layerCount{ layerCount_ } , pLayers{ pLayers_ } , virtualBufferSizeInMs{ virtualBufferSizeInMs_ } , initialVirtualBufferSizeInMs{ initialVirtualBufferSizeInMs_ }
201330 Пустое тело функции.
```

<a id="sym-1980463"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201333 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR(VideoEncodeRateControlInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980464"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201335 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR(VkVideoEncodeRateControlInfoKHR const & rhs)
```

AST · строки 201335–201338

```
201336 Инициализирует — : VideoEncodeRateControlInfoKHR( *reinterpret_cast<VideoEncodeRateControlInfoKHR const *>( &rhs ) )
201337 Пустое тело функции.
```

<a id="sym-1980465"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201341 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::VideoEncodeRateControlInfoKHR(VideoEncodeRateControlFlagsKHR flags_,VideoEncodeRateControlModeFlagBitsKHR rateControlMode_,ArrayProxyNoTemporaries<const VideoEncodeRateControlLayerInfoKHR> const & layers_,uint32_t virtualBufferSizeInMs_={},uint32_t initialVirtualBufferSizeInMs_={},const void * pNext_=nullptr)
```

AST · строки 201341–201355

```
201347 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , rateControlMode( rateControlMode_ ) , layerCount( static_cast<uint32_t>( layers_.size() ) ) , pLayers( layers_.data() ) , virtualBufferSizeInMs( virtualBufferSizeInMs_ ) , initialVirtualBufferSizeInMs( initialVirtualBufferSizeInMs_ )
201354 Пустое тело функции.
```

<a id="sym-1980466"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201358 · prototype

```
VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator =(VideoEncodeRateControlInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980467"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201361 · function

```
VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator =(VkVideoEncodeRateControlInfoKHR const & rhs)
```

Границы Ctags · строки 201361–201365

```
201363 Записывает в *this значение *reinterpret_cast<VideoEncodeRateControlInfoKHR const *>( &rhs )
201364 Возвращает *this
```

<a id="sym-1980468"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201368 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201368–201372

```
201370 Записывает в pNext значение pNext_
201371 Возвращает *this
```

<a id="sym-1980469"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201374 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201374–201378

```
201376 Записывает в pNext значение pNext_
201377 Возвращает std::move( *this )
```

<a id="sym-1980470"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201380 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setFlags(VideoEncodeRateControlFlagsKHR flags_)
```

Границы Ctags · строки 201380–201384

```
201382 Записывает в flags значение flags_
201383 Возвращает *this
```

<a id="sym-1980471"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201386 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setFlags(VideoEncodeRateControlFlagsKHR flags_)
```

Границы Ctags · строки 201386–201390

```
201388 Записывает в flags значение flags_
201389 Возвращает std::move( *this )
```

<a id="sym-1980472"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setRateControlMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201392 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setRateControlMode(VideoEncodeRateControlModeFlagBitsKHR rateControlMode_)
```

Границы Ctags · строки 201392–201396

```
201394 Записывает в rateControlMode значение rateControlMode_
201395 Возвращает *this
```

<a id="sym-1980473"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setRateControlMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201398 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setRateControlMode(VideoEncodeRateControlModeFlagBitsKHR rateControlMode_)
```

Границы Ctags · строки 201398–201402

```
201400 Записывает в rateControlMode значение rateControlMode_
201401 Возвращает std::move( *this )
```

<a id="sym-1980474"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201404 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 201404–201408

```
201406 Записывает в layerCount значение layerCount_
201407 Возвращает *this
```

<a id="sym-1980475"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201410 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 201410–201414

```
201412 Записывает в layerCount значение layerCount_
201413 Возвращает std::move( *this )
```

<a id="sym-1980476"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201416 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPLayers(const VideoEncodeRateControlLayerInfoKHR * pLayers_)
```

Границы Ctags · строки 201416–201420

```
201418 Записывает в pLayers значение pLayers_
201419 Возвращает *this
```

<a id="sym-1980477"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201422 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setPLayers(const VideoEncodeRateControlLayerInfoKHR * pLayers_)
```

Границы Ctags · строки 201422–201426

```
201424 Записывает в pLayers значение pLayers_
201425 Возвращает std::move( *this )
```

<a id="sym-1980478"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201429 · function

```
VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setLayers(ArrayProxyNoTemporaries<const VideoEncodeRateControlLayerInfoKHR> const & layers_)
```

Границы Ctags · строки 201429–201434

```
201431 Записывает в layerCount значение static_cast<uint32_t>( layers_.size() )
201432 Записывает в pLayers значение layers_.data()
201433 Возвращает *this
```

<a id="sym-1980479"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setVirtualBufferSizeInMs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201437 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setVirtualBufferSizeInMs(uint32_t virtualBufferSizeInMs_)
```

Границы Ctags · строки 201437–201441

```
201439 Записывает в virtualBufferSizeInMs значение virtualBufferSizeInMs_
201440 Возвращает *this
```

<a id="sym-1980480"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setVirtualBufferSizeInMs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201443 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setVirtualBufferSizeInMs(uint32_t virtualBufferSizeInMs_)
```

Границы Ctags · строки 201443–201447

```
201445 Записывает в virtualBufferSizeInMs значение virtualBufferSizeInMs_
201446 Возвращает std::move( *this )
```

<a id="sym-1980481"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setInitialVirtualBufferSizeInMs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201449 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setInitialVirtualBufferSizeInMs(uint32_t initialVirtualBufferSizeInMs_)
```

Границы Ctags · строки 201449–201453

```
201451 Записывает в initialVirtualBufferSizeInMs значение initialVirtualBufferSizeInMs_
201452 Возвращает *this
```

<a id="sym-1980482"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setInitialVirtualBufferSizeInMs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201455 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeRateControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::setInitialVirtualBufferSizeInMs(uint32_t initialVirtualBufferSizeInMs_)
```

Границы Ctags · строки 201455–201459

```
201457 Записывает в initialVirtualBufferSizeInMs значение initialVirtualBufferSizeInMs_
201458 Возвращает std::move( *this )
```

<a id="sym-1980483"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201462 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR const&() const
```

Границы Ctags · строки 201462–201465

```
201464 Возвращает *reinterpret_cast<const VkVideoEncodeRateControlInfoKHR *>( this )
```

<a id="sym-1980484"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201467 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR&()
```

Границы Ctags · строки 201467–201470

```
201469 Возвращает *reinterpret_cast<VkVideoEncodeRateControlInfoKHR *>( this )
```

<a id="sym-1980485"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201472 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR const*() const
```

Границы Ctags · строки 201472–201475

```
201474 Возвращает reinterpret_cast<const VkVideoEncodeRateControlInfoKHR *>( this )
```

<a id="sym-1980486"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201477 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator VkVideoEncodeRateControlInfoKHR*()
```

Границы Ctags · строки 201477–201480

```
201479 Возвращает reinterpret_cast<VkVideoEncodeRateControlInfoKHR *>( this )
```

<a id="sym-1980487"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201491 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, rateControlMode, layerCount, pLayers, virtualBufferSizeInMs, initialVirtualBufferSizeInMs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201491–201494

```
201493 Возвращает std::tie( sType, pNext, flags, rateControlMode, layerCount, pLayers, virtualBufferSizeInMs, initialVirtualBufferSizeInMs )
```

<a id="sym-1980488"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201498 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator <=>(VideoEncodeRateControlInfoKHR const &) const
```

Явное объявление · строки 201498–201498

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980489"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201500 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator ==(VideoEncodeRateControlInfoKHR const & rhs) const
```

AST · строки 201500–201509

```
201502 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
201503   Возвращает this->reflect() == rhs.reflect()
201504   Ветка препроцессора — # else
201505     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( rateControlMode == rhs.rateControlMode ) && ( layerCount == rhs.layerCount ) && ( pLayers == rhs.pLayers ) && ( virtualBufferSizeInMs == rhs.virtualBufferSizeInMs ) && ( initialVirtualBufferSizeInMs == rhs.initialVirtualBufferSizeInMs )
```

<a id="sym-1980490"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201511 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR::operator !=(VideoEncodeRateControlInfoKHR const & rhs) const
```

AST · строки 201511–201514

```
201513 Возвращает !operator==( rhs )
```

<a id="sym-1980491"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::VideoEncodeRgbConversionCapabilitiesVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201552 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::VideoEncodeRgbConversionCapabilitiesVALVE(VideoEncodeRgbModelConversionFlagsVALVE rgbModels_={},VideoEncodeRgbRangeCompressionFlagsVALVE rgbRanges_={},VideoEncodeRgbChromaOffsetFlagsVALVE xChromaOffsets_={},VideoEncodeRgbChromaOffsetFlagsVALVE yChromaOffsets_={},void * pNext_=nullptr)
```

Границы Ctags · строки 201552–201563

```
201562 Пустое тело функции.
```

<a id="sym-1980492"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::VideoEncodeRgbConversionCapabilitiesVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201565 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::VideoEncodeRgbConversionCapabilitiesVALVE(VideoEncodeRgbConversionCapabilitiesVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980493"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::VideoEncodeRgbConversionCapabilitiesVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201567 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::VideoEncodeRgbConversionCapabilitiesVALVE(VkVideoEncodeRgbConversionCapabilitiesVALVE const & rhs)
```

AST · строки 201567–201570

```
201568 Инициализирует — : VideoEncodeRgbConversionCapabilitiesVALVE( *reinterpret_cast<VideoEncodeRgbConversionCapabilitiesVALVE const *>( &rhs ) )
201569 Пустое тело функции.
```

<a id="sym-1980494"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201572 · prototype

```
VideoEncodeRgbConversionCapabilitiesVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator =(VideoEncodeRgbConversionCapabilitiesVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980495"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201575 · function

```
VideoEncodeRgbConversionCapabilitiesVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator =(VkVideoEncodeRgbConversionCapabilitiesVALVE const & rhs)
```

Границы Ctags · строки 201575–201579

```
201577 Записывает в *this значение *reinterpret_cast<VideoEncodeRgbConversionCapabilitiesVALVE const *>( &rhs )
201578 Возвращает *this
```

<a id="sym-1980496"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201581 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE const&() const
```

Границы Ctags · строки 201581–201584

```
201583 Возвращает *reinterpret_cast<const VkVideoEncodeRgbConversionCapabilitiesVALVE *>( this )
```

<a id="sym-1980497"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201586 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE&()
```

Границы Ctags · строки 201586–201589

```
201588 Возвращает *reinterpret_cast<VkVideoEncodeRgbConversionCapabilitiesVALVE *>( this )
```

<a id="sym-1980498"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201591 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE const*() const
```

Границы Ctags · строки 201591–201594

```
201593 Возвращает reinterpret_cast<const VkVideoEncodeRgbConversionCapabilitiesVALVE *>( this )
```

<a id="sym-1980499"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201596 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator VkVideoEncodeRgbConversionCapabilitiesVALVE*()
```

Границы Ctags · строки 201596–201599

```
201598 Возвращает reinterpret_cast<VkVideoEncodeRgbConversionCapabilitiesVALVE *>( this )
```

<a id="sym-1980500"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201608 · function

```
std::tuple<StructureType const &,void * const &,VideoEncodeRgbModelConversionFlagsVALVE const &,VideoEncodeRgbRangeCompressionFlagsVALVE const &,VideoEncodeRgbChromaOffsetFlagsVALVE const &,VideoEncodeRgbChromaOffsetFlagsVALVE const &> VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, rgbModels, rgbRanges, xChromaOffsets, yChromaOffsets . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201608–201611

```
201610 Возвращает std::tie( sType, pNext, rgbModels, rgbRanges, xChromaOffsets, yChromaOffsets )
```

<a id="sym-1980501"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201615 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator <=>(VideoEncodeRgbConversionCapabilitiesVALVE const &) const
```

Явное объявление · строки 201615–201615

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980502"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201617 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator ==(VideoEncodeRgbConversionCapabilitiesVALVE const & rhs) const
```

AST · строки 201617–201625

```
201619 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
201620   Возвращает this->reflect() == rhs.reflect()
201621   Ветка препроцессора — # else
201622     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( rgbModels == rhs.rgbModels ) && ( rgbRanges == rhs.rgbRanges ) && ( xChromaOffsets == rhs.xChromaOffsets ) && ( yChromaOffsets == rhs.yChromaOffsets )
```

<a id="sym-1980503"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201627 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE::operator !=(VideoEncodeRgbConversionCapabilitiesVALVE const & rhs) const
```

AST · строки 201627–201630

```
201629 Возвращает !operator==( rhs )
```

<a id="sym-1980504"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::VideoEncodeSessionIntraRefreshCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201667 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::VideoEncodeSessionIntraRefreshCreateInfoKHR(VideoEncodeIntraRefreshModeFlagBitsKHR intraRefreshMode_=VideoEncodeIntraRefreshModeFlagBitsKHR::eNone,const void * pNext_=nullptr)
```

AST · строки 201667–201672

```
201669 Инициализирует — : pNext{ pNext_ } , intraRefreshMode{ intraRefreshMode_ }
201671 Пустое тело функции.
```

<a id="sym-1980505"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::VideoEncodeSessionIntraRefreshCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201674 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::VideoEncodeSessionIntraRefreshCreateInfoKHR(VideoEncodeSessionIntraRefreshCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980506"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::VideoEncodeSessionIntraRefreshCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201676 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::VideoEncodeSessionIntraRefreshCreateInfoKHR(VkVideoEncodeSessionIntraRefreshCreateInfoKHR const & rhs)
```

AST · строки 201676–201679

```
201677 Инициализирует — : VideoEncodeSessionIntraRefreshCreateInfoKHR( *reinterpret_cast<VideoEncodeSessionIntraRefreshCreateInfoKHR const *>( &rhs ) )
201678 Пустое тело функции.
```

<a id="sym-1980507"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201681 · prototype

```
VideoEncodeSessionIntraRefreshCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator =(VideoEncodeSessionIntraRefreshCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980508"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201684 · function

```
VideoEncodeSessionIntraRefreshCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator =(VkVideoEncodeSessionIntraRefreshCreateInfoKHR const & rhs)
```

Границы Ctags · строки 201684–201688

```
201686 Записывает в *this значение *reinterpret_cast<VideoEncodeSessionIntraRefreshCreateInfoKHR const *>( &rhs )
201687 Возвращает *this
```

<a id="sym-1980509"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201691 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionIntraRefreshCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201691–201695

```
201693 Записывает в pNext значение pNext_
201694 Возвращает *this
```

<a id="sym-1980510"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201697 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionIntraRefreshCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201697–201701

```
201699 Записывает в pNext значение pNext_
201700 Возвращает std::move( *this )
```

<a id="sym-1980511"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setIntraRefreshMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201703 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionIntraRefreshCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setIntraRefreshMode(VideoEncodeIntraRefreshModeFlagBitsKHR intraRefreshMode_)
```

Границы Ctags · строки 201703–201708

```
201706 Записывает в intraRefreshMode значение intraRefreshMode_
201707 Возвращает *this
```

<a id="sym-1980512"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setIntraRefreshMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201710 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionIntraRefreshCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::setIntraRefreshMode(VideoEncodeIntraRefreshModeFlagBitsKHR intraRefreshMode_)
```

Границы Ctags · строки 201710–201715

```
201713 Записывает в intraRefreshMode значение intraRefreshMode_
201714 Возвращает std::move( *this )
```

<a id="sym-1980513"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201718 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR const&() const
```

Границы Ctags · строки 201718–201721

```
201720 Возвращает *reinterpret_cast<const VkVideoEncodeSessionIntraRefreshCreateInfoKHR *>( this )
```

<a id="sym-1980514"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201723 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR&()
```

Границы Ctags · строки 201723–201726

```
201725 Возвращает *reinterpret_cast<VkVideoEncodeSessionIntraRefreshCreateInfoKHR *>( this )
```

<a id="sym-1980515"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201728 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR const*() const
```

Границы Ctags · строки 201728–201731

```
201730 Возвращает reinterpret_cast<const VkVideoEncodeSessionIntraRefreshCreateInfoKHR *>( this )
```

<a id="sym-1980516"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201733 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator VkVideoEncodeSessionIntraRefreshCreateInfoKHR*()
```

Границы Ctags · строки 201733–201736

```
201735 Возвращает reinterpret_cast<VkVideoEncodeSessionIntraRefreshCreateInfoKHR *>( this )
```

<a id="sym-1980517"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201739 · function

```
std::tuple<StructureType const &,const void * const &,VideoEncodeIntraRefreshModeFlagBitsKHR const &> VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, intraRefreshMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 201739–201742

```
201741 Возвращает std::tie( sType, pNext, intraRefreshMode )
```

<a id="sym-1980518"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201746 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator <=>(VideoEncodeSessionIntraRefreshCreateInfoKHR const &) const
```

Явное объявление · строки 201746–201746

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980519"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201748 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator ==(VideoEncodeSessionIntraRefreshCreateInfoKHR const & rhs) const
```

AST · строки 201748–201755

```
201750 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
201751   Возвращает this->reflect() == rhs.reflect()
201752   Ветка препроцессора — # else
201753     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( intraRefreshMode == rhs.intraRefreshMode )
```

<a id="sym-1980520"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201757 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR::operator !=(VideoEncodeSessionIntraRefreshCreateInfoKHR const & rhs) const
```

AST · строки 201757–201760

```
201759 Возвращает !operator==( rhs )
```

<a id="sym-1980521"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::VideoEncodeSessionParametersFeedbackInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201793 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::VideoEncodeSessionParametersFeedbackInfoKHR(Bool32 hasOverrides_={},void * pNext_=nullptr)
```

Границы Ctags · строки 201793–201797

```
201796 Пустое тело функции.
```

<a id="sym-1980522"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::VideoEncodeSessionParametersFeedbackInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201799 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::VideoEncodeSessionParametersFeedbackInfoKHR(VideoEncodeSessionParametersFeedbackInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980523"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::VideoEncodeSessionParametersFeedbackInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201801 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::VideoEncodeSessionParametersFeedbackInfoKHR(VkVideoEncodeSessionParametersFeedbackInfoKHR const & rhs)
```

AST · строки 201801–201804

```
201802 Инициализирует — : VideoEncodeSessionParametersFeedbackInfoKHR( *reinterpret_cast<VideoEncodeSessionParametersFeedbackInfoKHR const *>( &rhs ) )
201803 Пустое тело функции.
```

<a id="sym-1980524"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201806 · prototype

```
VideoEncodeSessionParametersFeedbackInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator =(VideoEncodeSessionParametersFeedbackInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980525"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201809 · function

```
VideoEncodeSessionParametersFeedbackInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator =(VkVideoEncodeSessionParametersFeedbackInfoKHR const & rhs)
```

Границы Ctags · строки 201809–201813

```
201811 Записывает в *this значение *reinterpret_cast<VideoEncodeSessionParametersFeedbackInfoKHR const *>( &rhs )
201812 Возвращает *this
```

<a id="sym-1980526"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201815 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR const&() const
```

Границы Ctags · строки 201815–201818

```
201817 Возвращает *reinterpret_cast<const VkVideoEncodeSessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980527"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201820 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR&()
```

Границы Ctags · строки 201820–201823

```
201822 Возвращает *reinterpret_cast<VkVideoEncodeSessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980528"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201825 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR const*() const
```

Границы Ctags · строки 201825–201828

```
201827 Возвращает reinterpret_cast<const VkVideoEncodeSessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980529"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201830 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator VkVideoEncodeSessionParametersFeedbackInfoKHR*()
```

Границы Ctags · строки 201830–201833

```
201832 Возвращает reinterpret_cast<VkVideoEncodeSessionParametersFeedbackInfoKHR *>( this )
```

<a id="sym-1980530"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201836 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, hasOverrides . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 201836–201839

```
201838 Возвращает std::tie( sType, pNext, hasOverrides )
```

<a id="sym-1980531"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201843 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator <=>(VideoEncodeSessionParametersFeedbackInfoKHR const &) const
```

Явное объявление · строки 201843–201843

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980532"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201845 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator ==(VideoEncodeSessionParametersFeedbackInfoKHR const & rhs) const
```

AST · строки 201845–201852

```
201847 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
201848   Возвращает this->reflect() == rhs.reflect()
201849   Ветка препроцессора — # else
201850     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( hasOverrides == rhs.hasOverrides )
```

<a id="sym-1980533"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201854 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR::operator !=(VideoEncodeSessionParametersFeedbackInfoKHR const & rhs) const
```

AST · строки 201854–201857

```
201856 Возвращает !operator==( rhs )
```

<a id="sym-1980534"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::VideoEncodeSessionParametersGetInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201890 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::VideoEncodeSessionParametersGetInfoKHR(VideoSessionParametersKHR videoSessionParameters_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 201890–201895

```
201894 Пустое тело функции.
```

<a id="sym-1980535"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::VideoEncodeSessionParametersGetInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201897 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::VideoEncodeSessionParametersGetInfoKHR(VideoEncodeSessionParametersGetInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980536"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::VideoEncodeSessionParametersGetInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201899 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::VideoEncodeSessionParametersGetInfoKHR(VkVideoEncodeSessionParametersGetInfoKHR const & rhs)
```

AST · строки 201899–201902

```
201900 Инициализирует — : VideoEncodeSessionParametersGetInfoKHR( *reinterpret_cast<VideoEncodeSessionParametersGetInfoKHR const *>( &rhs ) )
201901 Пустое тело функции.
```

<a id="sym-1980537"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201904 · prototype

```
VideoEncodeSessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator =(VideoEncodeSessionParametersGetInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980538"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201907 · function

```
VideoEncodeSessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator =(VkVideoEncodeSessionParametersGetInfoKHR const & rhs)
```

Границы Ctags · строки 201907–201911

```
201909 Записывает в *this значение *reinterpret_cast<VideoEncodeSessionParametersGetInfoKHR const *>( &rhs )
201910 Возвращает *this
```

<a id="sym-1980539"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201914 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201914–201918

```
201916 Записывает в pNext значение pNext_
201917 Возвращает *this
```

<a id="sym-1980540"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201920 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 201920–201924

```
201922 Записывает в pNext значение pNext_
201923 Возвращает std::move( *this )
```

<a id="sym-1980541"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setVideoSessionParameters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201926 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionParametersGetInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setVideoSessionParameters(VideoSessionParametersKHR videoSessionParameters_)
```

Границы Ctags · строки 201926–201931

```
201929 Записывает в videoSessionParameters значение videoSessionParameters_
201930 Возвращает *this
```

<a id="sym-1980542"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setVideoSessionParameters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201933 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionParametersGetInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::setVideoSessionParameters(VideoSessionParametersKHR videoSessionParameters_)
```

Границы Ctags · строки 201933–201938

```
201936 Записывает в videoSessionParameters значение videoSessionParameters_
201937 Возвращает std::move( *this )
```

<a id="sym-1980543"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201941 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR const&() const
```

Границы Ctags · строки 201941–201944

```
201943 Возвращает *reinterpret_cast<const VkVideoEncodeSessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980544"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201946 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR&()
```

Границы Ctags · строки 201946–201949

```
201948 Возвращает *reinterpret_cast<VkVideoEncodeSessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980545"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201951 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR const*() const
```

Границы Ctags · строки 201951–201954

```
201953 Возвращает reinterpret_cast<const VkVideoEncodeSessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980546"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201956 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator VkVideoEncodeSessionParametersGetInfoKHR*()
```

Границы Ctags · строки 201956–201959

```
201958 Возвращает reinterpret_cast<VkVideoEncodeSessionParametersGetInfoKHR *>( this )
```

<a id="sym-1980547"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201962 · function

```
std::tuple<StructureType const &,const void * const &,VideoSessionParametersKHR const &> VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoSessionParameters . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 201962–201965

```
201964 Возвращает std::tie( sType, pNext, videoSessionParameters )
```

<a id="sym-1980548"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201969 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator <=>(VideoEncodeSessionParametersGetInfoKHR const &) const
```

Явное объявление · строки 201969–201969

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980549"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201971 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator ==(VideoEncodeSessionParametersGetInfoKHR const & rhs) const
```

AST · строки 201971–201978

```
201973 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
201974   Возвращает this->reflect() == rhs.reflect()
201975   Ветка препроцессора — # else
201976     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoSessionParameters == rhs.videoSessionParameters )
```

<a id="sym-1980550"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 201980 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR::operator !=(VideoEncodeSessionParametersGetInfoKHR const & rhs) const
```

AST · строки 201980–201983

```
201982 Возвращает !operator==( rhs )
```

<a id="sym-1980551"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::VideoEncodeSessionRgbConversionCreateInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202016 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::VideoEncodeSessionRgbConversionCreateInfoVALVE(VideoEncodeRgbModelConversionFlagBitsVALVE rgbModel_=VideoEncodeRgbModelConversionFlagBitsVALVE::eRgbIdentity,VideoEncodeRgbRangeCompressionFlagBitsVALVE rgbRange_=VideoEncodeRgbRangeCompressionFlagBitsVALVE::eFullRange,VideoEncodeRgbChromaOffsetFlagBitsVALVE xChromaOffset_=VideoEncodeRgbChromaOffsetFlagBitsVALVE::eCositedEven,VideoEncodeRgbChromaOffsetFlagBitsVALVE yChromaOffset_=VideoEncodeRgbChromaOffsetFlagBitsVALVE::eCositedEven,const void * pNext_=nullptr)
```

Границы Ctags · строки 202016–202028

```
202027 Пустое тело функции.
```

<a id="sym-1980552"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::VideoEncodeSessionRgbConversionCreateInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202031 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::VideoEncodeSessionRgbConversionCreateInfoVALVE(VideoEncodeSessionRgbConversionCreateInfoVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980553"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::VideoEncodeSessionRgbConversionCreateInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202033 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::VideoEncodeSessionRgbConversionCreateInfoVALVE(VkVideoEncodeSessionRgbConversionCreateInfoVALVE const & rhs)
```

AST · строки 202033–202036

```
202034 Инициализирует — : VideoEncodeSessionRgbConversionCreateInfoVALVE( *reinterpret_cast<VideoEncodeSessionRgbConversionCreateInfoVALVE const *>( &rhs ) )
202035 Пустое тело функции.
```

<a id="sym-1980554"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202038 · prototype

```
VideoEncodeSessionRgbConversionCreateInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator =(VideoEncodeSessionRgbConversionCreateInfoVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980555"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202041 · function

```
VideoEncodeSessionRgbConversionCreateInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator =(VkVideoEncodeSessionRgbConversionCreateInfoVALVE const & rhs)
```

Границы Ctags · строки 202041–202045

```
202043 Записывает в *this значение *reinterpret_cast<VideoEncodeSessionRgbConversionCreateInfoVALVE const *>( &rhs )
202044 Возвращает *this
```

<a id="sym-1980556"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202048 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setPNext(const void * pNext_)
```

Границы Ctags · строки 202048–202052

```
202050 Записывает в pNext значение pNext_
202051 Возвращает *this
```

<a id="sym-1980557"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202054 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE && VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setPNext(const void * pNext_)
```

Границы Ctags · строки 202054–202058

```
202056 Записывает в pNext значение pNext_
202057 Возвращает std::move( *this )
```

<a id="sym-1980558"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202060 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbModel(VideoEncodeRgbModelConversionFlagBitsVALVE rgbModel_)
```

Границы Ctags · строки 202060–202065

```
202063 Записывает в rgbModel значение rgbModel_
202064 Возвращает *this
```

<a id="sym-1980559"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202067 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE && VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbModel(VideoEncodeRgbModelConversionFlagBitsVALVE rgbModel_)
```

Границы Ctags · строки 202067–202072

```
202070 Записывает в rgbModel значение rgbModel_
202071 Возвращает std::move( *this )
```

<a id="sym-1980560"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202074 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbRange(VideoEncodeRgbRangeCompressionFlagBitsVALVE rgbRange_)
```

Границы Ctags · строки 202074–202079

```
202077 Записывает в rgbRange значение rgbRange_
202078 Возвращает *this
```

<a id="sym-1980561"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202081 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE && VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setRgbRange(VideoEncodeRgbRangeCompressionFlagBitsVALVE rgbRange_)
```

Границы Ctags · строки 202081–202086

```
202084 Записывает в rgbRange значение rgbRange_
202085 Возвращает std::move( *this )
```

<a id="sym-1980562"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setXChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202088 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setXChromaOffset(VideoEncodeRgbChromaOffsetFlagBitsVALVE xChromaOffset_)
```

Границы Ctags · строки 202088–202093

```
202091 Записывает в xChromaOffset значение xChromaOffset_
202092 Возвращает *this
```

<a id="sym-1980563"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setXChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202095 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE && VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setXChromaOffset(VideoEncodeRgbChromaOffsetFlagBitsVALVE xChromaOffset_)
```

Границы Ctags · строки 202095–202100

```
202098 Записывает в xChromaOffset значение xChromaOffset_
202099 Возвращает std::move( *this )
```

<a id="sym-1980564"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setYChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202102 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE & VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setYChromaOffset(VideoEncodeRgbChromaOffsetFlagBitsVALVE yChromaOffset_)
```

Границы Ctags · строки 202102–202107

```
202105 Записывает в yChromaOffset значение yChromaOffset_
202106 Возвращает *this
```

<a id="sym-1980565"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setYChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202109 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeSessionRgbConversionCreateInfoVALVE && VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::setYChromaOffset(VideoEncodeRgbChromaOffsetFlagBitsVALVE yChromaOffset_)
```

Границы Ctags · строки 202109–202114

```
202112 Записывает в yChromaOffset значение yChromaOffset_
202113 Возвращает std::move( *this )
```

<a id="sym-1980566"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202117 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE const&() const
```

Границы Ctags · строки 202117–202120

```
202119 Возвращает *reinterpret_cast<const VkVideoEncodeSessionRgbConversionCreateInfoVALVE *>( this )
```

<a id="sym-1980567"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202122 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE&()
```

Границы Ctags · строки 202122–202125

```
202124 Возвращает *reinterpret_cast<VkVideoEncodeSessionRgbConversionCreateInfoVALVE *>( this )
```

<a id="sym-1980568"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202127 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE const*() const
```

Границы Ctags · строки 202127–202130

```
202129 Возвращает reinterpret_cast<const VkVideoEncodeSessionRgbConversionCreateInfoVALVE *>( this )
```

<a id="sym-1980569"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202132 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator VkVideoEncodeSessionRgbConversionCreateInfoVALVE*()
```

Границы Ctags · строки 202132–202135

```
202134 Возвращает reinterpret_cast<VkVideoEncodeSessionRgbConversionCreateInfoVALVE *>( this )
```

<a id="sym-1980570"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202144 · function

```
std::tuple<StructureType const &,const void * const &,VideoEncodeRgbModelConversionFlagBitsVALVE const &,VideoEncodeRgbRangeCompressionFlagBitsVALVE const &,VideoEncodeRgbChromaOffsetFlagBitsVALVE const &,VideoEncodeRgbChromaOffsetFlagBitsVALVE const &> VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, rgbModel, rgbRange, xChromaOffset, yChromaOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202144–202147

```
202146 Возвращает std::tie( sType, pNext, rgbModel, rgbRange, xChromaOffset, yChromaOffset )
```

<a id="sym-1980571"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202151 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator <=>(VideoEncodeSessionRgbConversionCreateInfoVALVE const &) const
```

Явное объявление · строки 202151–202151

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980572"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202153 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator ==(VideoEncodeSessionRgbConversionCreateInfoVALVE const & rhs) const
```

AST · строки 202153–202161

```
202155 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
202156   Возвращает this->reflect() == rhs.reflect()
202157   Ветка препроцессора — # else
202158     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( rgbModel == rhs.rgbModel ) && ( rgbRange == rhs.rgbRange ) && ( xChromaOffset == rhs.xChromaOffset ) && ( yChromaOffset == rhs.yChromaOffset )
```

<a id="sym-1980573"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202163 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE::operator !=(VideoEncodeSessionRgbConversionCreateInfoVALVE const & rhs) const
```

AST · строки 202163–202166

```
202165 Возвращает !operator==( rhs )
```

<a id="sym-1980574"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::VideoEncodeUsageInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202201 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::VideoEncodeUsageInfoKHR(VideoEncodeUsageFlagsKHR videoUsageHints_={},VideoEncodeContentFlagsKHR videoContentHints_={},VideoEncodeTuningModeKHR tuningMode_=VideoEncodeTuningModeKHR::eDefault,const void * pNext_=nullptr)
```

Границы Ctags · строки 202201–202210

```
202209 Пустое тело функции.
```

<a id="sym-1980575"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::VideoEncodeUsageInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202212 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::VideoEncodeUsageInfoKHR(VideoEncodeUsageInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980576"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::VideoEncodeUsageInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202214 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::VideoEncodeUsageInfoKHR(VkVideoEncodeUsageInfoKHR const & rhs)
```

AST · строки 202214–202217

```
202215 Инициализирует — : VideoEncodeUsageInfoKHR( *reinterpret_cast<VideoEncodeUsageInfoKHR const *>( &rhs ) )
202216 Пустое тело функции.
```

<a id="sym-1980577"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202219 · prototype

```
VideoEncodeUsageInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator =(VideoEncodeUsageInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980578"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202222 · function

```
VideoEncodeUsageInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator =(VkVideoEncodeUsageInfoKHR const & rhs)
```

Границы Ctags · строки 202222–202226

```
202224 Записывает в *this значение *reinterpret_cast<VideoEncodeUsageInfoKHR const *>( &rhs )
202225 Возвращает *this
```

<a id="sym-1980579"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202229 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 202229–202233

```
202231 Записывает в pNext значение pNext_
202232 Возвращает *this
```

<a id="sym-1980580"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202235 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 202235–202239

```
202237 Записывает в pNext значение pNext_
202238 Возвращает std::move( *this )
```

<a id="sym-1980581"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoUsageHints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202241 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoUsageHints(VideoEncodeUsageFlagsKHR videoUsageHints_)
```

Границы Ctags · строки 202241–202245

```
202243 Записывает в videoUsageHints значение videoUsageHints_
202244 Возвращает *this
```

<a id="sym-1980582"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoUsageHints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202247 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoUsageHints(VideoEncodeUsageFlagsKHR videoUsageHints_)
```

Границы Ctags · строки 202247–202251

```
202249 Записывает в videoUsageHints значение videoUsageHints_
202250 Возвращает std::move( *this )
```

<a id="sym-1980583"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoContentHints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202253 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoContentHints(VideoEncodeContentFlagsKHR videoContentHints_)
```

Границы Ctags · строки 202253–202257

```
202255 Записывает в videoContentHints значение videoContentHints_
202256 Возвращает *this
```

<a id="sym-1980584"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoContentHints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202259 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setVideoContentHints(VideoEncodeContentFlagsKHR videoContentHints_)
```

Границы Ctags · строки 202259–202263

```
202261 Записывает в videoContentHints значение videoContentHints_
202262 Возвращает std::move( *this )
```

<a id="sym-1980585"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setTuningMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202265 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR & VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setTuningMode(VideoEncodeTuningModeKHR tuningMode_)
```

Границы Ctags · строки 202265–202269

```
202267 Записывает в tuningMode значение tuningMode_
202268 Возвращает *this
```

<a id="sym-1980586"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setTuningMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202271 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEncodeUsageInfoKHR && VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::setTuningMode(VideoEncodeTuningModeKHR tuningMode_)
```

Границы Ctags · строки 202271–202275

```
202273 Записывает в tuningMode значение tuningMode_
202274 Возвращает std::move( *this )
```

<a id="sym-1980587"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202278 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR const&() const
```

Границы Ctags · строки 202278–202281

```
202280 Возвращает *reinterpret_cast<const VkVideoEncodeUsageInfoKHR *>( this )
```

<a id="sym-1980588"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202283 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR&()
```

Границы Ctags · строки 202283–202286

```
202285 Возвращает *reinterpret_cast<VkVideoEncodeUsageInfoKHR *>( this )
```

<a id="sym-1980589"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202288 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR const*() const
```

Границы Ctags · строки 202288–202291

```
202290 Возвращает reinterpret_cast<const VkVideoEncodeUsageInfoKHR *>( this )
```

<a id="sym-1980590"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202293 · function

```
VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator VkVideoEncodeUsageInfoKHR*()
```

Границы Ctags · строки 202293–202296

```
202295 Возвращает reinterpret_cast<VkVideoEncodeUsageInfoKHR *>( this )
```

<a id="sym-1980591"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202301 · function

```
std::tuple<StructureType const &,const void * const &,VideoEncodeUsageFlagsKHR const &,VideoEncodeContentFlagsKHR const &,VideoEncodeTuningModeKHR const &> VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoUsageHints, videoContentHints, tuningMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202301–202304

```
202303 Возвращает std::tie( sType, pNext, videoUsageHints, videoContentHints, tuningMode )
```

<a id="sym-1980592"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202308 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator <=>(VideoEncodeUsageInfoKHR const &) const
```

Явное объявление · строки 202308–202308

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980593"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202310 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator ==(VideoEncodeUsageInfoKHR const & rhs) const
```

AST · строки 202310–202318

```
202312 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
202313   Возвращает this->reflect() == rhs.reflect()
202314   Ветка препроцессора — # else
202315     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoUsageHints == rhs.videoUsageHints ) && ( videoContentHints == rhs.videoContentHints ) && ( tuningMode == rhs.tuningMode )
```

<a id="sym-1980594"></a>

## VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202320 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR::operator !=(VideoEncodeUsageInfoKHR const & rhs) const
```

AST · строки 202320–202323

```
202322 Возвращает !operator==( rhs )
```

<a id="sym-1980595"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::VideoEndCodingInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202357 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::VideoEndCodingInfoKHR(VideoEndCodingFlagsKHR flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 202357–202361

```
202360 Пустое тело функции.
```

<a id="sym-1980596"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::VideoEndCodingInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202363 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::VideoEndCodingInfoKHR(VideoEndCodingInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980597"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::VideoEndCodingInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202365 · function

```
VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::VideoEndCodingInfoKHR(VkVideoEndCodingInfoKHR const & rhs)
```

AST · строки 202365–202368

```
202366 Инициализирует — : VideoEndCodingInfoKHR( *reinterpret_cast<VideoEndCodingInfoKHR const *>( &rhs ) )
202367 Пустое тело функции.
```

<a id="sym-1980598"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202370 · prototype

```
VideoEndCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator =(VideoEndCodingInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980599"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202373 · function

```
VideoEndCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator =(VkVideoEndCodingInfoKHR const & rhs)
```

Границы Ctags · строки 202373–202377

```
202375 Записывает в *this значение *reinterpret_cast<VideoEndCodingInfoKHR const *>( &rhs )
202376 Возвращает *this
```

<a id="sym-1980600"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202380 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEndCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 202380–202384

```
202382 Записывает в pNext значение pNext_
202383 Возвращает *this
```

<a id="sym-1980601"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202386 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEndCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 202386–202390

```
202388 Записывает в pNext значение pNext_
202389 Возвращает std::move( *this )
```

<a id="sym-1980602"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202392 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEndCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setFlags(VideoEndCodingFlagsKHR flags_)
```

Границы Ctags · строки 202392–202396

```
202394 Записывает в flags значение flags_
202395 Возвращает *this
```

<a id="sym-1980603"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202398 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoEndCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::setFlags(VideoEndCodingFlagsKHR flags_)
```

Границы Ctags · строки 202398–202402

```
202400 Записывает в flags значение flags_
202401 Возвращает std::move( *this )
```

<a id="sym-1980604"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202405 · function

```
VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR const&() const
```

Границы Ctags · строки 202405–202408

```
202407 Возвращает *reinterpret_cast<const VkVideoEndCodingInfoKHR *>( this )
```

<a id="sym-1980605"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202410 · function

```
VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR&()
```

Границы Ctags · строки 202410–202413

```
202412 Возвращает *reinterpret_cast<VkVideoEndCodingInfoKHR *>( this )
```

<a id="sym-1980606"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202415 · function

```
VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR const*() const
```

Границы Ctags · строки 202415–202418

```
202417 Возвращает reinterpret_cast<const VkVideoEndCodingInfoKHR *>( this )
```

<a id="sym-1980607"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202420 · function

```
VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator VkVideoEndCodingInfoKHR*()
```

Границы Ctags · строки 202420–202423

```
202422 Возвращает reinterpret_cast<VkVideoEndCodingInfoKHR *>( this )
```

<a id="sym-1980608"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202426 · function

```
std::tuple<StructureType const &,const void * const &,VideoEndCodingFlagsKHR const &> VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202426–202429

```
202428 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1980609"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202433 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator <=>(VideoEndCodingInfoKHR const &) const
```

Явное объявление · строки 202433–202433

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980610"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202435 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator ==(VideoEndCodingInfoKHR const & rhs) const
```

AST · строки 202435–202442

```
202437 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
202438   Возвращает this->reflect() == rhs.reflect()
202439   Ветка препроцессора — # else
202440     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1980611"></a>

## VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202444 · function

```
bool VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR::operator !=(VideoEndCodingInfoKHR const & rhs) const
```

AST · строки 202444–202447

```
202446 Возвращает !operator==( rhs )
```

<a id="sym-1980612"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::VideoFormatAV1QuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202480 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::VideoFormatAV1QuantizationMapPropertiesKHR(VideoEncodeAV1SuperblockSizeFlagsKHR compatibleSuperblockSizes_={},void * pNext_=nullptr)
```

Границы Ctags · строки 202480–202485

```
202484 Пустое тело функции.
```

<a id="sym-1980613"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::VideoFormatAV1QuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202487 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::VideoFormatAV1QuantizationMapPropertiesKHR(VideoFormatAV1QuantizationMapPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980614"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::VideoFormatAV1QuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202489 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::VideoFormatAV1QuantizationMapPropertiesKHR(VkVideoFormatAV1QuantizationMapPropertiesKHR const & rhs)
```

AST · строки 202489–202492

```
202490 Инициализирует — : VideoFormatAV1QuantizationMapPropertiesKHR( *reinterpret_cast<VideoFormatAV1QuantizationMapPropertiesKHR const *>( &rhs ) )
202491 Пустое тело функции.
```

<a id="sym-1980615"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202494 · prototype

```
VideoFormatAV1QuantizationMapPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator =(VideoFormatAV1QuantizationMapPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980616"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202497 · function

```
VideoFormatAV1QuantizationMapPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator =(VkVideoFormatAV1QuantizationMapPropertiesKHR const & rhs)
```

Границы Ctags · строки 202497–202501

```
202499 Записывает в *this значение *reinterpret_cast<VideoFormatAV1QuantizationMapPropertiesKHR const *>( &rhs )
202500 Возвращает *this
```

<a id="sym-1980617"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202503 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR const&() const
```

Границы Ctags · строки 202503–202506

```
202505 Возвращает *reinterpret_cast<const VkVideoFormatAV1QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980618"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202508 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR&()
```

Границы Ctags · строки 202508–202511

```
202510 Возвращает *reinterpret_cast<VkVideoFormatAV1QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980619"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202513 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR const*() const
```

Границы Ctags · строки 202513–202516

```
202515 Возвращает reinterpret_cast<const VkVideoFormatAV1QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980620"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202518 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator VkVideoFormatAV1QuantizationMapPropertiesKHR*()
```

Границы Ctags · строки 202518–202521

```
202520 Возвращает reinterpret_cast<VkVideoFormatAV1QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980621"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202524 · function

```
std::tuple<StructureType const &,void * const &,VideoEncodeAV1SuperblockSizeFlagsKHR const &> VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, compatibleSuperblockSizes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202524–202527

```
202526 Возвращает std::tie( sType, pNext, compatibleSuperblockSizes )
```

<a id="sym-1980622"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202531 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator <=>(VideoFormatAV1QuantizationMapPropertiesKHR const &) const
```

Явное объявление · строки 202531–202531

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980623"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202533 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator ==(VideoFormatAV1QuantizationMapPropertiesKHR const & rhs) const
```

AST · строки 202533–202540

```
202535 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
202536   Возвращает this->reflect() == rhs.reflect()
202537   Ветка препроцессора — # else
202538     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( compatibleSuperblockSizes == rhs.compatibleSuperblockSizes )
```

<a id="sym-1980624"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202542 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR::operator !=(VideoFormatAV1QuantizationMapPropertiesKHR const & rhs) const
```

AST · строки 202542–202545

```
202544 Возвращает !operator==( rhs )
```

<a id="sym-1980625"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::VideoFormatH265QuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202578 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::VideoFormatH265QuantizationMapPropertiesKHR(VideoEncodeH265CtbSizeFlagsKHR compatibleCtbSizes_={},void * pNext_=nullptr)
```

Границы Ctags · строки 202578–202583

```
202582 Пустое тело функции.
```

<a id="sym-1980626"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::VideoFormatH265QuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202585 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::VideoFormatH265QuantizationMapPropertiesKHR(VideoFormatH265QuantizationMapPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980627"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::VideoFormatH265QuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202587 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::VideoFormatH265QuantizationMapPropertiesKHR(VkVideoFormatH265QuantizationMapPropertiesKHR const & rhs)
```

AST · строки 202587–202590

```
202588 Инициализирует — : VideoFormatH265QuantizationMapPropertiesKHR( *reinterpret_cast<VideoFormatH265QuantizationMapPropertiesKHR const *>( &rhs ) )
202589 Пустое тело функции.
```

<a id="sym-1980628"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202592 · prototype

```
VideoFormatH265QuantizationMapPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator =(VideoFormatH265QuantizationMapPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980629"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202595 · function

```
VideoFormatH265QuantizationMapPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator =(VkVideoFormatH265QuantizationMapPropertiesKHR const & rhs)
```

Границы Ctags · строки 202595–202599

```
202597 Записывает в *this значение *reinterpret_cast<VideoFormatH265QuantizationMapPropertiesKHR const *>( &rhs )
202598 Возвращает *this
```

<a id="sym-1980630"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202601 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR const&() const
```

Границы Ctags · строки 202601–202604

```
202603 Возвращает *reinterpret_cast<const VkVideoFormatH265QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980631"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202606 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR&()
```

Границы Ctags · строки 202606–202609

```
202608 Возвращает *reinterpret_cast<VkVideoFormatH265QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980632"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202611 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR const*() const
```

Границы Ctags · строки 202611–202614

```
202613 Возвращает reinterpret_cast<const VkVideoFormatH265QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980633"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202616 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator VkVideoFormatH265QuantizationMapPropertiesKHR*()
```

Границы Ctags · строки 202616–202619

```
202618 Возвращает reinterpret_cast<VkVideoFormatH265QuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980634"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202622 · function

```
std::tuple<StructureType const &,void * const &,VideoEncodeH265CtbSizeFlagsKHR const &> VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, compatibleCtbSizes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202622–202625

```
202624 Возвращает std::tie( sType, pNext, compatibleCtbSizes )
```

<a id="sym-1980635"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202629 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator <=>(VideoFormatH265QuantizationMapPropertiesKHR const &) const
```

Явное объявление · строки 202629–202629

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980636"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202631 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator ==(VideoFormatH265QuantizationMapPropertiesKHR const & rhs) const
```

AST · строки 202631–202638

```
202633 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
202634   Возвращает this->reflect() == rhs.reflect()
202635   Ветка препроцессора — # else
202636     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( compatibleCtbSizes == rhs.compatibleCtbSizes )
```

<a id="sym-1980637"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202640 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR::operator !=(VideoFormatH265QuantizationMapPropertiesKHR const & rhs) const
```

AST · строки 202640–202643

```
202642 Возвращает !operator==( rhs )
```

<a id="sym-1980638"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::VideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202675 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::VideoFormatPropertiesKHR(Format format_=Format::eUndefined,ComponentMapping componentMapping_={},ImageCreateFlags imageCreateFlags_={},ImageType imageType_=ImageType::e1D,ImageTiling imageTiling_=ImageTiling::eOptimal,ImageUsageFlags imageUsageFlags_={},void * pNext_=nullptr)
```

Границы Ctags · строки 202675–202690

```
202689 Пустое тело функции.
```

<a id="sym-1980639"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::VideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202692 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::VideoFormatPropertiesKHR(VideoFormatPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980640"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::VideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202694 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::VideoFormatPropertiesKHR(VkVideoFormatPropertiesKHR const & rhs)
```

AST · строки 202694–202697

```
202695 Инициализирует — : VideoFormatPropertiesKHR( *reinterpret_cast<VideoFormatPropertiesKHR const *>( &rhs ) )
202696 Пустое тело функции.
```

<a id="sym-1980641"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202699 · prototype

```
VideoFormatPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator =(VideoFormatPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980642"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202702 · function

```
VideoFormatPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator =(VkVideoFormatPropertiesKHR const & rhs)
```

Границы Ctags · строки 202702–202706

```
202704 Записывает в *this значение *reinterpret_cast<VideoFormatPropertiesKHR const *>( &rhs )
202705 Возвращает *this
```

<a id="sym-1980643"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202708 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR const&() const
```

Границы Ctags · строки 202708–202711

```
202710 Возвращает *reinterpret_cast<const VkVideoFormatPropertiesKHR *>( this )
```

<a id="sym-1980644"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202713 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR&()
```

Границы Ctags · строки 202713–202716

```
202715 Возвращает *reinterpret_cast<VkVideoFormatPropertiesKHR *>( this )
```

<a id="sym-1980645"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202718 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR const*() const
```

Границы Ctags · строки 202718–202721

```
202720 Возвращает reinterpret_cast<const VkVideoFormatPropertiesKHR *>( this )
```

<a id="sym-1980646"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202723 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator VkVideoFormatPropertiesKHR*()
```

Границы Ctags · строки 202723–202726

```
202725 Возвращает reinterpret_cast<VkVideoFormatPropertiesKHR *>( this )
```

<a id="sym-1980647"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202737 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format, componentMapping, imageCreateFlags, imageType, imageTiling, imageUsageFlags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202737–202740

```
202739 Возвращает std::tie( sType, pNext, format, componentMapping, imageCreateFlags, imageType, imageTiling, imageUsageFlags )
```

<a id="sym-1980648"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202744 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator <=>(VideoFormatPropertiesKHR const &) const
```

Явное объявление · строки 202744–202744

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980649"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202746 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator ==(VideoFormatPropertiesKHR const & rhs) const
```

AST · строки 202746–202755

```
202748 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
202749   Возвращает this->reflect() == rhs.reflect()
202750   Ветка препроцессора — # else
202751     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format ) && ( componentMapping == rhs.componentMapping ) && ( imageCreateFlags == rhs.imageCreateFlags ) && ( imageType == rhs.imageType ) && ( imageTiling == rhs.imageTiling ) && ( imageUsageFlags == rhs.imageUsageFlags )
```

<a id="sym-1980650"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202757 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR::operator !=(VideoFormatPropertiesKHR const & rhs) const
```

AST · строки 202757–202760

```
202759 Возвращает !operator==( rhs )
```

<a id="sym-1980651"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::VideoFormatQuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202798 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::VideoFormatQuantizationMapPropertiesKHR(Extent2D quantizationMapTexelSize_={},void * pNext_=nullptr)
```

Границы Ctags · строки 202798–202802

```
202801 Пустое тело функции.
```

<a id="sym-1980652"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::VideoFormatQuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202804 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::VideoFormatQuantizationMapPropertiesKHR(VideoFormatQuantizationMapPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980653"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::VideoFormatQuantizationMapPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202806 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::VideoFormatQuantizationMapPropertiesKHR(VkVideoFormatQuantizationMapPropertiesKHR const & rhs)
```

AST · строки 202806–202809

```
202807 Инициализирует — : VideoFormatQuantizationMapPropertiesKHR( *reinterpret_cast<VideoFormatQuantizationMapPropertiesKHR const *>( &rhs ) )
202808 Пустое тело функции.
```

<a id="sym-1980654"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202811 · prototype

```
VideoFormatQuantizationMapPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator =(VideoFormatQuantizationMapPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980655"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202814 · function

```
VideoFormatQuantizationMapPropertiesKHR & VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator =(VkVideoFormatQuantizationMapPropertiesKHR const & rhs)
```

Границы Ctags · строки 202814–202818

```
202816 Записывает в *this значение *reinterpret_cast<VideoFormatQuantizationMapPropertiesKHR const *>( &rhs )
202817 Возвращает *this
```

<a id="sym-1980656"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202820 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR const&() const
```

Границы Ctags · строки 202820–202823

```
202822 Возвращает *reinterpret_cast<const VkVideoFormatQuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980657"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202825 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR&()
```

Границы Ctags · строки 202825–202828

```
202827 Возвращает *reinterpret_cast<VkVideoFormatQuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980658"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202830 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR const*() const
```

Границы Ctags · строки 202830–202833

```
202832 Возвращает reinterpret_cast<const VkVideoFormatQuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980659"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202835 · function

```
VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator VkVideoFormatQuantizationMapPropertiesKHR*()
```

Границы Ctags · строки 202835–202838

```
202837 Возвращает reinterpret_cast<VkVideoFormatQuantizationMapPropertiesKHR *>( this )
```

<a id="sym-1980660"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202841 · function

```
std::tuple<StructureType const &,void * const &,Extent2D const &> VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, quantizationMapTexelSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202841–202844

```
202843 Возвращает std::tie( sType, pNext, quantizationMapTexelSize )
```

<a id="sym-1980661"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202848 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator <=>(VideoFormatQuantizationMapPropertiesKHR const &) const
```

Явное объявление · строки 202848–202848

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980662"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202850 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator ==(VideoFormatQuantizationMapPropertiesKHR const & rhs) const
```

AST · строки 202850–202857

```
202852 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
202853   Возвращает this->reflect() == rhs.reflect()
202854   Ветка препроцессора — # else
202855     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( quantizationMapTexelSize == rhs.quantizationMapTexelSize )
```

<a id="sym-1980663"></a>

## VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202859 · function

```
bool VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR::operator !=(VideoFormatQuantizationMapPropertiesKHR const & rhs) const
```

AST · строки 202859–202862

```
202861 Возвращает !operator==( rhs )
```

<a id="sym-1980664"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::VideoInlineQueryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202894 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::VideoInlineQueryInfoKHR(QueryPool queryPool_={},uint32_t firstQuery_={},uint32_t queryCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 202894–202903

```
202902 Пустое тело функции.
```

<a id="sym-1980665"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::VideoInlineQueryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202905 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::VideoInlineQueryInfoKHR(VideoInlineQueryInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980666"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::VideoInlineQueryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202907 · function

```
VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::VideoInlineQueryInfoKHR(VkVideoInlineQueryInfoKHR const & rhs)
```

AST · строки 202907–202910

```
202908 Инициализирует — : VideoInlineQueryInfoKHR( *reinterpret_cast<VideoInlineQueryInfoKHR const *>( &rhs ) )
202909 Пустое тело функции.
```

<a id="sym-1980667"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202912 · prototype

```
VideoInlineQueryInfoKHR & VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator =(VideoInlineQueryInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980668"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202915 · function

```
VideoInlineQueryInfoKHR & VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator =(VkVideoInlineQueryInfoKHR const & rhs)
```

Границы Ctags · строки 202915–202919

```
202917 Записывает в *this значение *reinterpret_cast<VideoInlineQueryInfoKHR const *>( &rhs )
202918 Возвращает *this
```

<a id="sym-1980669"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202922 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR & VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 202922–202926

```
202924 Записывает в pNext значение pNext_
202925 Возвращает *this
```

<a id="sym-1980670"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202928 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR && VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 202928–202932

```
202930 Записывает в pNext значение pNext_
202931 Возвращает std::move( *this )
```

<a id="sym-1980671"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202934 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR & VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryPool(QueryPool queryPool_)
```

Границы Ctags · строки 202934–202938

```
202936 Записывает в queryPool значение queryPool_
202937 Возвращает *this
```

<a id="sym-1980672"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202940 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR && VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryPool(QueryPool queryPool_)
```

Границы Ctags · строки 202940–202944

```
202942 Записывает в queryPool значение queryPool_
202943 Возвращает std::move( *this )
```

<a id="sym-1980673"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setFirstQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202946 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR & VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setFirstQuery(uint32_t firstQuery_)
```

Границы Ctags · строки 202946–202950

```
202948 Записывает в firstQuery значение firstQuery_
202949 Возвращает *this
```

<a id="sym-1980674"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setFirstQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202952 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR && VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setFirstQuery(uint32_t firstQuery_)
```

Границы Ctags · строки 202952–202956

```
202954 Записывает в firstQuery значение firstQuery_
202955 Возвращает std::move( *this )
```

<a id="sym-1980675"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202958 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR & VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryCount(uint32_t queryCount_)
```

Границы Ctags · строки 202958–202962

```
202960 Записывает в queryCount значение queryCount_
202961 Возвращает *this
```

<a id="sym-1980676"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202964 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoInlineQueryInfoKHR && VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::setQueryCount(uint32_t queryCount_)
```

Границы Ctags · строки 202964–202968

```
202966 Записывает в queryCount значение queryCount_
202967 Возвращает std::move( *this )
```

<a id="sym-1980677"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202971 · function

```
VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR const&() const
```

Границы Ctags · строки 202971–202974

```
202973 Возвращает *reinterpret_cast<const VkVideoInlineQueryInfoKHR *>( this )
```

<a id="sym-1980678"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202976 · function

```
VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR&()
```

Границы Ctags · строки 202976–202979

```
202978 Возвращает *reinterpret_cast<VkVideoInlineQueryInfoKHR *>( this )
```

<a id="sym-1980679"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202981 · function

```
VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR const*() const
```

Границы Ctags · строки 202981–202984

```
202983 Возвращает reinterpret_cast<const VkVideoInlineQueryInfoKHR *>( this )
```

<a id="sym-1980680"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202986 · function

```
VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator VkVideoInlineQueryInfoKHR*()
```

Границы Ctags · строки 202986–202989

```
202988 Возвращает reinterpret_cast<VkVideoInlineQueryInfoKHR *>( this )
```

<a id="sym-1980681"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202992 · function

```
std::tuple<StructureType const &,const void * const &,QueryPool const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queryPool, firstQuery, queryCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202992–202995

```
202994 Возвращает std::tie( sType, pNext, queryPool, firstQuery, queryCount )
```

<a id="sym-1980682"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 202999 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator <=>(VideoInlineQueryInfoKHR const &) const
```

Явное объявление · строки 202999–202999

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980683"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203001 · function

```
bool VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator ==(VideoInlineQueryInfoKHR const & rhs) const
```

AST · строки 203001–203009

```
203003 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
203004   Возвращает this->reflect() == rhs.reflect()
203005   Ветка препроцессора — # else
203006     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queryPool == rhs.queryPool ) && ( firstQuery == rhs.firstQuery ) && ( queryCount == rhs.queryCount )
```

<a id="sym-1980684"></a>

## VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203011 · function

```
bool VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR::operator !=(VideoInlineQueryInfoKHR const & rhs) const
```

AST · строки 203011–203014

```
203013 Возвращает !operator==( rhs )
```

<a id="sym-1980685"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203049 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR(uint32_t profileCount_={},const VideoProfileInfoKHR * pProfiles_={},const void * pNext_=nullptr)
```

AST · строки 203049–203054

```
203050 Инициализирует — : pNext{ pNext_ } , profileCount{ profileCount_ } , pProfiles{ pProfiles_ }
203053 Пустое тело функции.
```

<a id="sym-1980686"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203056 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR(VideoProfileListInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980687"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203058 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR(VkVideoProfileListInfoKHR const & rhs)
```

AST · строки 203058–203061

```
203059 Инициализирует — : VideoProfileListInfoKHR( *reinterpret_cast<VideoProfileListInfoKHR const *>( &rhs ) )
203060 Пустое тело функции.
```

<a id="sym-1980688"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203064 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::VideoProfileListInfoKHR(ArrayProxyNoTemporaries<const VideoProfileInfoKHR> const & profiles_,const void * pNext_=nullptr)
```

AST · строки 203064–203067

```
203065 Инициализирует — : pNext( pNext_ ), profileCount( static_cast<uint32_t>( profiles_.size() ) ), pProfiles( profiles_.data() )
203066 Пустое тело функции.
```

<a id="sym-1980689"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203070 · prototype

```
VideoProfileListInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator =(VideoProfileListInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980690"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203073 · function

```
VideoProfileListInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator =(VkVideoProfileListInfoKHR const & rhs)
```

Границы Ctags · строки 203073–203077

```
203075 Записывает в *this значение *reinterpret_cast<VideoProfileListInfoKHR const *>( &rhs )
203076 Возвращает *this
```

<a id="sym-1980691"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203080 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileListInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203080–203084

```
203082 Записывает в pNext значение pNext_
203083 Возвращает *this
```

<a id="sym-1980692"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203086 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileListInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203086–203090

```
203088 Записывает в pNext значение pNext_
203089 Возвращает std::move( *this )
```

<a id="sym-1980693"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setProfileCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203092 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileListInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setProfileCount(uint32_t profileCount_)
```

Границы Ctags · строки 203092–203096

```
203094 Записывает в profileCount значение profileCount_
203095 Возвращает *this
```

<a id="sym-1980694"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setProfileCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203098 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileListInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setProfileCount(uint32_t profileCount_)
```

Границы Ctags · строки 203098–203102

```
203100 Записывает в profileCount значение profileCount_
203101 Возвращает std::move( *this )
```

<a id="sym-1980695"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203104 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileListInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPProfiles(const VideoProfileInfoKHR * pProfiles_)
```

Границы Ctags · строки 203104–203108

```
203106 Записывает в pProfiles значение pProfiles_
203107 Возвращает *this
```

<a id="sym-1980696"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203110 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileListInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setPProfiles(const VideoProfileInfoKHR * pProfiles_)
```

Границы Ctags · строки 203110–203114

```
203112 Записывает в pProfiles значение pProfiles_
203113 Возвращает std::move( *this )
```

<a id="sym-1980697"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203117 · function

```
VideoProfileListInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::setProfiles(ArrayProxyNoTemporaries<const VideoProfileInfoKHR> const & profiles_)
```

Границы Ctags · строки 203117–203122

```
203119 Записывает в profileCount значение static_cast<uint32_t>( profiles_.size() )
203120 Записывает в pProfiles значение profiles_.data()
203121 Возвращает *this
```

<a id="sym-1980698"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203126 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR const&() const
```

Границы Ctags · строки 203126–203129

```
203128 Возвращает *reinterpret_cast<const VkVideoProfileListInfoKHR *>( this )
```

<a id="sym-1980699"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203131 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR&()
```

Границы Ctags · строки 203131–203134

```
203133 Возвращает *reinterpret_cast<VkVideoProfileListInfoKHR *>( this )
```

<a id="sym-1980700"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203136 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR const*() const
```

Границы Ctags · строки 203136–203139

```
203138 Возвращает reinterpret_cast<const VkVideoProfileListInfoKHR *>( this )
```

<a id="sym-1980701"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203141 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator VkVideoProfileListInfoKHR*()
```

Границы Ctags · строки 203141–203144

```
203143 Возвращает reinterpret_cast<VkVideoProfileListInfoKHR *>( this )
```

<a id="sym-1980702"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203147 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const VideoProfileInfoKHR * const &> VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, profileCount, pProfiles . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203147–203150

```
203149 Возвращает std::tie( sType, pNext, profileCount, pProfiles )
```

<a id="sym-1980703"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203154 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator <=>(VideoProfileListInfoKHR const &) const
```

Явное объявление · строки 203154–203154

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980704"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203156 · function

```
bool VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator ==(VideoProfileListInfoKHR const & rhs) const
```

AST · строки 203156–203163

```
203158 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
203159   Возвращает this->reflect() == rhs.reflect()
203160   Ветка препроцессора — # else
203161     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( profileCount == rhs.profileCount ) && ( pProfiles == rhs.pProfiles )
```

<a id="sym-1980705"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203165 · function

```
bool VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR::operator !=(VideoProfileListInfoKHR const & rhs) const
```

AST · строки 203165–203168

```
203167 Возвращает !operator==( rhs )
```

<a id="sym-1980706"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::VideoReferenceIntraRefreshInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203202 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::VideoReferenceIntraRefreshInfoKHR(uint32_t dirtyIntraRefreshRegions_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 203202–203206

```
203205 Пустое тело функции.
```

<a id="sym-1980707"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::VideoReferenceIntraRefreshInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203208 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::VideoReferenceIntraRefreshInfoKHR(VideoReferenceIntraRefreshInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980708"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::VideoReferenceIntraRefreshInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203210 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::VideoReferenceIntraRefreshInfoKHR(VkVideoReferenceIntraRefreshInfoKHR const & rhs)
```

AST · строки 203210–203213

```
203211 Инициализирует — : VideoReferenceIntraRefreshInfoKHR( *reinterpret_cast<VideoReferenceIntraRefreshInfoKHR const *>( &rhs ) )
203212 Пустое тело функции.
```

<a id="sym-1980709"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203215 · prototype

```
VideoReferenceIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator =(VideoReferenceIntraRefreshInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980710"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203218 · function

```
VideoReferenceIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator =(VkVideoReferenceIntraRefreshInfoKHR const & rhs)
```

Границы Ctags · строки 203218–203222

```
203220 Записывает в *this значение *reinterpret_cast<VideoReferenceIntraRefreshInfoKHR const *>( &rhs )
203221 Возвращает *this
```

<a id="sym-1980711"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203225 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203225–203229

```
203227 Записывает в pNext значение pNext_
203228 Возвращает *this
```

<a id="sym-1980712"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203231 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceIntraRefreshInfoKHR && VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203231–203235

```
203233 Записывает в pNext значение pNext_
203234 Возвращает std::move( *this )
```

<a id="sym-1980713"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setDirtyIntraRefreshRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203237 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceIntraRefreshInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setDirtyIntraRefreshRegions(uint32_t dirtyIntraRefreshRegions_)
```

Границы Ctags · строки 203237–203241

```
203239 Записывает в dirtyIntraRefreshRegions значение dirtyIntraRefreshRegions_
203240 Возвращает *this
```

<a id="sym-1980714"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setDirtyIntraRefreshRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203243 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceIntraRefreshInfoKHR && VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::setDirtyIntraRefreshRegions(uint32_t dirtyIntraRefreshRegions_)
```

Границы Ctags · строки 203243–203247

```
203245 Записывает в dirtyIntraRefreshRegions значение dirtyIntraRefreshRegions_
203246 Возвращает std::move( *this )
```

<a id="sym-1980715"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203250 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR const&() const
```

Границы Ctags · строки 203250–203253

```
203252 Возвращает *reinterpret_cast<const VkVideoReferenceIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980716"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203255 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR&()
```

Границы Ctags · строки 203255–203258

```
203257 Возвращает *reinterpret_cast<VkVideoReferenceIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980717"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203260 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR const*() const
```

Границы Ctags · строки 203260–203263

```
203262 Возвращает reinterpret_cast<const VkVideoReferenceIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980718"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203265 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator VkVideoReferenceIntraRefreshInfoKHR*()
```

Границы Ctags · строки 203265–203268

```
203267 Возвращает reinterpret_cast<VkVideoReferenceIntraRefreshInfoKHR *>( this )
```

<a id="sym-1980719"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203271 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dirtyIntraRefreshRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203271–203274

```
203273 Возвращает std::tie( sType, pNext, dirtyIntraRefreshRegions )
```

<a id="sym-1980720"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203278 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator <=>(VideoReferenceIntraRefreshInfoKHR const &) const
```

Явное объявление · строки 203278–203278

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980721"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203280 · function

```
bool VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator ==(VideoReferenceIntraRefreshInfoKHR const & rhs) const
```

AST · строки 203280–203287

```
203282 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
203283   Возвращает this->reflect() == rhs.reflect()
203284   Ветка препроцессора — # else
203285     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dirtyIntraRefreshRegions == rhs.dirtyIntraRefreshRegions )
```

<a id="sym-1980722"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203289 · function

```
bool VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR::operator !=(VideoReferenceIntraRefreshInfoKHR const & rhs) const
```

AST · строки 203289–203292

```
203291 Возвращает !operator==( rhs )
```

<a id="sym-1980723"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::VideoSessionCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203324 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::VideoSessionCreateInfoKHR(uint32_t queueFamilyIndex_={},VideoSessionCreateFlagsKHR flags_={},const VideoProfileInfoKHR * pVideoProfile_={},Format pictureFormat_=Format::eUndefined,Extent2D maxCodedExtent_={},Format referencePictureFormat_=Format::eUndefined,uint32_t maxDpbSlots_={},uint32_t maxActiveReferencePictures_={},const ExtensionProperties * pStdHeaderVersion_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 203324–203345

```
203344 Пустое тело функции.
```

<a id="sym-1980724"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::VideoSessionCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203347 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::VideoSessionCreateInfoKHR(VideoSessionCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980725"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::VideoSessionCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203349 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::VideoSessionCreateInfoKHR(VkVideoSessionCreateInfoKHR const & rhs)
```

AST · строки 203349–203352

```
203350 Инициализирует — : VideoSessionCreateInfoKHR( *reinterpret_cast<VideoSessionCreateInfoKHR const *>( &rhs ) )
203351 Пустое тело функции.
```

<a id="sym-1980726"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203354 · prototype

```
VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator =(VideoSessionCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980727"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203357 · function

```
VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator =(VkVideoSessionCreateInfoKHR const & rhs)
```

Границы Ctags · строки 203357–203361

```
203359 Записывает в *this значение *reinterpret_cast<VideoSessionCreateInfoKHR const *>( &rhs )
203360 Возвращает *this
```

<a id="sym-1980728"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203364 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203364–203368

```
203366 Записывает в pNext значение pNext_
203367 Возвращает *this
```

<a id="sym-1980729"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203370 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203370–203374

```
203372 Записывает в pNext значение pNext_
203373 Возвращает std::move( *this )
```

<a id="sym-1980730"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203376 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setQueueFamilyIndex(uint32_t queueFamilyIndex_)
```

Границы Ctags · строки 203376–203380

```
203378 Записывает в queueFamilyIndex значение queueFamilyIndex_
203379 Возвращает *this
```

<a id="sym-1980731"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203382 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setQueueFamilyIndex(uint32_t queueFamilyIndex_)
```

Границы Ctags · строки 203382–203386

```
203384 Записывает в queueFamilyIndex значение queueFamilyIndex_
203385 Возвращает std::move( *this )
```

<a id="sym-1980732"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203388 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setFlags(VideoSessionCreateFlagsKHR flags_)
```

Границы Ctags · строки 203388–203392

```
203390 Записывает в flags значение flags_
203391 Возвращает *this
```

<a id="sym-1980733"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203394 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setFlags(VideoSessionCreateFlagsKHR flags_)
```

Границы Ctags · строки 203394–203398

```
203396 Записывает в flags значение flags_
203397 Возвращает std::move( *this )
```

<a id="sym-1980734"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPVideoProfile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203400 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPVideoProfile(const VideoProfileInfoKHR * pVideoProfile_)
```

Границы Ctags · строки 203400–203404

```
203402 Записывает в pVideoProfile значение pVideoProfile_
203403 Возвращает *this
```

<a id="sym-1980735"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPVideoProfile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203406 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPVideoProfile(const VideoProfileInfoKHR * pVideoProfile_)
```

Границы Ctags · строки 203406–203410

```
203408 Записывает в pVideoProfile значение pVideoProfile_
203409 Возвращает std::move( *this )
```

<a id="sym-1980736"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPictureFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203412 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPictureFormat(Format pictureFormat_)
```

Границы Ctags · строки 203412–203416

```
203414 Записывает в pictureFormat значение pictureFormat_
203415 Возвращает *this
```

<a id="sym-1980737"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPictureFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203418 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPictureFormat(Format pictureFormat_)
```

Границы Ctags · строки 203418–203422

```
203420 Записывает в pictureFormat значение pictureFormat_
203421 Возвращает std::move( *this )
```

<a id="sym-1980738"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxCodedExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203424 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxCodedExtent(Extent2D const & maxCodedExtent_)
```

Границы Ctags · строки 203424–203428

```
203426 Записывает в maxCodedExtent значение maxCodedExtent_
203427 Возвращает *this
```

<a id="sym-1980739"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxCodedExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203430 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxCodedExtent(Extent2D const & maxCodedExtent_)
```

Границы Ctags · строки 203430–203434

```
203432 Записывает в maxCodedExtent значение maxCodedExtent_
203433 Возвращает std::move( *this )
```

<a id="sym-1980740"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setReferencePictureFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203436 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setReferencePictureFormat(Format referencePictureFormat_)
```

Границы Ctags · строки 203436–203440

```
203438 Записывает в referencePictureFormat значение referencePictureFormat_
203439 Возвращает *this
```

<a id="sym-1980741"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setReferencePictureFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203442 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setReferencePictureFormat(Format referencePictureFormat_)
```

Границы Ctags · строки 203442–203446

```
203444 Записывает в referencePictureFormat значение referencePictureFormat_
203445 Возвращает std::move( *this )
```

<a id="sym-1980742"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxDpbSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203448 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxDpbSlots(uint32_t maxDpbSlots_)
```

Границы Ctags · строки 203448–203452

```
203450 Записывает в maxDpbSlots значение maxDpbSlots_
203451 Возвращает *this
```

<a id="sym-1980743"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxDpbSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203454 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxDpbSlots(uint32_t maxDpbSlots_)
```

Границы Ctags · строки 203454–203458

```
203456 Записывает в maxDpbSlots значение maxDpbSlots_
203457 Возвращает std::move( *this )
```

<a id="sym-1980744"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxActiveReferencePictures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203460 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxActiveReferencePictures(uint32_t maxActiveReferencePictures_)
```

Границы Ctags · строки 203460–203464

```
203462 Записывает в maxActiveReferencePictures значение maxActiveReferencePictures_
203463 Возвращает *this
```

<a id="sym-1980745"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxActiveReferencePictures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203466 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setMaxActiveReferencePictures(uint32_t maxActiveReferencePictures_)
```

Границы Ctags · строки 203466–203470

```
203468 Записывает в maxActiveReferencePictures значение maxActiveReferencePictures_
203469 Возвращает std::move( *this )
```

<a id="sym-1980746"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPStdHeaderVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203472 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPStdHeaderVersion(const ExtensionProperties * pStdHeaderVersion_)
```

Границы Ctags · строки 203472–203476

```
203474 Записывает в pStdHeaderVersion значение pStdHeaderVersion_
203475 Возвращает *this
```

<a id="sym-1980747"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPStdHeaderVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203478 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::setPStdHeaderVersion(const ExtensionProperties * pStdHeaderVersion_)
```

Границы Ctags · строки 203478–203482

```
203480 Записывает в pStdHeaderVersion значение pStdHeaderVersion_
203481 Возвращает std::move( *this )
```

<a id="sym-1980748"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203485 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR const&() const
```

Границы Ctags · строки 203485–203488

```
203487 Возвращает *reinterpret_cast<const VkVideoSessionCreateInfoKHR *>( this )
```

<a id="sym-1980749"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203490 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR&()
```

Границы Ctags · строки 203490–203493

```
203492 Возвращает *reinterpret_cast<VkVideoSessionCreateInfoKHR *>( this )
```

<a id="sym-1980750"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203495 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR const*() const
```

Границы Ctags · строки 203495–203498

```
203497 Возвращает reinterpret_cast<const VkVideoSessionCreateInfoKHR *>( this )
```

<a id="sym-1980751"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203500 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator VkVideoSessionCreateInfoKHR*()
```

Границы Ctags · строки 203500–203503

```
203502 Возвращает reinterpret_cast<VkVideoSessionCreateInfoKHR *>( this )
```

<a id="sym-1980752"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203517 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queueFamilyIndex, flags, pVideoProfile, pictureFormat, maxCodedExtent, referencePictureFormat, maxDpbSlots, maxActiveReferencePictures, pStdHeaderVersion . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203517–203530

```
203519 Возвращает std::tie( sType, pNext, queueFamilyIndex, flags, pVideoProfile, pictureFormat, maxCodedExtent, referencePictureFormat, maxDpbSlots, maxActiveReferencePictures, pStdHeaderVersion )
```

<a id="sym-1980753"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203534 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator <=>(VideoSessionCreateInfoKHR const &) const
```

Явное объявление · строки 203534–203534

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980754"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203536 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator ==(VideoSessionCreateInfoKHR const & rhs) const
```

AST · строки 203536–203546

```
203538 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
203539   Возвращает this->reflect() == rhs.reflect()
203540   Ветка препроцессора — # else
203541     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queueFamilyIndex == rhs.queueFamilyIndex ) && ( flags == rhs.flags ) && ( pVideoProfile == rhs.pVideoProfile ) && ( pictureFormat == rhs.pictureFormat ) && ( maxCodedExtent == rhs.maxCodedExtent ) && ( referencePictureFormat == rhs.referencePictureFormat ) && ( maxDpbSlots == rhs.maxDpbSlots ) && ( maxActiveReferencePictures == rhs.maxActiveReferencePictures ) && ( pStdHeaderVersion == rhs.pStdHeaderVersion )
```

<a id="sym-1980755"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203548 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR::operator !=(VideoSessionCreateInfoKHR const & rhs) const
```

AST · строки 203548–203551

```
203550 Возвращает !operator==( rhs )
```

<a id="sym-1980756"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::VideoSessionMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203592 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::VideoSessionMemoryRequirementsKHR(uint32_t memoryBindIndex_={},MemoryRequirements memoryRequirements_={},void * pNext_=nullptr)
```

Границы Ctags · строки 203592–203599

```
203598 Пустое тело функции.
```

<a id="sym-1980757"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::VideoSessionMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203601 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::VideoSessionMemoryRequirementsKHR(VideoSessionMemoryRequirementsKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980758"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::VideoSessionMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203603 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::VideoSessionMemoryRequirementsKHR(VkVideoSessionMemoryRequirementsKHR const & rhs)
```

AST · строки 203603–203606

```
203604 Инициализирует — : VideoSessionMemoryRequirementsKHR( *reinterpret_cast<VideoSessionMemoryRequirementsKHR const *>( &rhs ) )
203605 Пустое тело функции.
```

<a id="sym-1980759"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203608 · prototype

```
VideoSessionMemoryRequirementsKHR & VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator =(VideoSessionMemoryRequirementsKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980760"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203611 · function

```
VideoSessionMemoryRequirementsKHR & VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator =(VkVideoSessionMemoryRequirementsKHR const & rhs)
```

Границы Ctags · строки 203611–203615

```
203613 Записывает в *this значение *reinterpret_cast<VideoSessionMemoryRequirementsKHR const *>( &rhs )
203614 Возвращает *this
```

<a id="sym-1980761"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203617 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR const&() const
```

Границы Ctags · строки 203617–203620

```
203619 Возвращает *reinterpret_cast<const VkVideoSessionMemoryRequirementsKHR *>( this )
```

<a id="sym-1980762"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203622 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR&()
```

Границы Ctags · строки 203622–203625

```
203624 Возвращает *reinterpret_cast<VkVideoSessionMemoryRequirementsKHR *>( this )
```

<a id="sym-1980763"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203627 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR const*() const
```

Границы Ctags · строки 203627–203630

```
203629 Возвращает reinterpret_cast<const VkVideoSessionMemoryRequirementsKHR *>( this )
```

<a id="sym-1980764"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203632 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator VkVideoSessionMemoryRequirementsKHR*()
```

Границы Ctags · строки 203632–203635

```
203634 Возвращает reinterpret_cast<VkVideoSessionMemoryRequirementsKHR *>( this )
```

<a id="sym-1980765"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203638 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,MemoryRequirements const &> VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryBindIndex, memoryRequirements . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203638–203641

```
203640 Возвращает std::tie( sType, pNext, memoryBindIndex, memoryRequirements )
```

<a id="sym-1980766"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203645 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator <=>(VideoSessionMemoryRequirementsKHR const &) const
```

Явное объявление · строки 203645–203645

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980767"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203647 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator ==(VideoSessionMemoryRequirementsKHR const & rhs) const
```

AST · строки 203647–203654

```
203649 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
203650   Возвращает this->reflect() == rhs.reflect()
203651   Ветка препроцессора — # else
203652     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryBindIndex == rhs.memoryBindIndex ) && ( memoryRequirements == rhs.memoryRequirements )
```

<a id="sym-1980768"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203656 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR::operator !=(VideoSessionMemoryRequirementsKHR const & rhs) const
```

AST · строки 203656–203659

```
203658 Возвращает !operator==( rhs )
```

<a id="sym-1980769"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::VideoSessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203693 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::VideoSessionParametersCreateInfoKHR(VideoSessionParametersCreateFlagsKHR flags_={},VideoSessionParametersKHR videoSessionParametersTemplate_={},VideoSessionKHR videoSession_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 203693–203702

```
203701 Пустое тело функции.
```

<a id="sym-1980770"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::VideoSessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203704 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::VideoSessionParametersCreateInfoKHR(VideoSessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980771"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::VideoSessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203706 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::VideoSessionParametersCreateInfoKHR(VkVideoSessionParametersCreateInfoKHR const & rhs)
```

AST · строки 203706–203709

```
203707 Инициализирует — : VideoSessionParametersCreateInfoKHR( *reinterpret_cast<VideoSessionParametersCreateInfoKHR const *>( &rhs ) )
203708 Пустое тело функции.
```

<a id="sym-1980772"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203711 · prototype

```
VideoSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator =(VideoSessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980773"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203714 · function

```
VideoSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator =(VkVideoSessionParametersCreateInfoKHR const & rhs)
```

Границы Ctags · строки 203714–203718

```
203716 Записывает в *this значение *reinterpret_cast<VideoSessionParametersCreateInfoKHR const *>( &rhs )
203717 Возвращает *this
```

<a id="sym-1980774"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203721 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203721–203725

```
203723 Записывает в pNext значение pNext_
203724 Возвращает *this
```

<a id="sym-1980775"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203727 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203727–203731

```
203729 Записывает в pNext значение pNext_
203730 Возвращает std::move( *this )
```

<a id="sym-1980776"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203733 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setFlags(VideoSessionParametersCreateFlagsKHR flags_)
```

Границы Ctags · строки 203733–203737

```
203735 Записывает в flags значение flags_
203736 Возвращает *this
```

<a id="sym-1980777"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203739 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setFlags(VideoSessionParametersCreateFlagsKHR flags_)
```

Границы Ctags · строки 203739–203743

```
203741 Записывает в flags значение flags_
203742 Возвращает std::move( *this )
```

<a id="sym-1980778"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSessionParametersTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203746 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSessionParametersTemplate(VideoSessionParametersKHR videoSessionParametersTemplate_)
```

AST · строки 203746–203751

```
203749 Записывает в videoSessionParametersTemplate значение videoSessionParametersTemplate_
203750 Возвращает *this
```

<a id="sym-1980779"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSessionParametersTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203754 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSessionParametersTemplate(VideoSessionParametersKHR videoSessionParametersTemplate_)
```

AST · строки 203754–203759

```
203757 Записывает в videoSessionParametersTemplate значение videoSessionParametersTemplate_
203758 Возвращает std::move( *this )
```

<a id="sym-1980780"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203761 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSession(VideoSessionKHR videoSession_)
```

Границы Ctags · строки 203761–203765

```
203763 Записывает в videoSession значение videoSession_
203764 Возвращает *this
```

<a id="sym-1980781"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203767 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::setVideoSession(VideoSessionKHR videoSession_)
```

Границы Ctags · строки 203767–203771

```
203769 Записывает в videoSession значение videoSession_
203770 Возвращает std::move( *this )
```

<a id="sym-1980782"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203774 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR const&() const
```

Границы Ctags · строки 203774–203777

```
203776 Возвращает *reinterpret_cast<const VkVideoSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980783"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203779 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR&()
```

Границы Ctags · строки 203779–203782

```
203781 Возвращает *reinterpret_cast<VkVideoSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980784"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203784 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR const*() const
```

Границы Ctags · строки 203784–203787

```
203786 Возвращает reinterpret_cast<const VkVideoSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980785"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203789 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator VkVideoSessionParametersCreateInfoKHR*()
```

Границы Ctags · строки 203789–203792

```
203791 Возвращает reinterpret_cast<VkVideoSessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1980786"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203800 · function

```
std::tuple<StructureType const &,const void * const &,VideoSessionParametersCreateFlagsKHR const &,VideoSessionParametersKHR const &,VideoSessionKHR const &> VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, videoSessionParametersTemplate, videoSession . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203800–203803

```
203802 Возвращает std::tie( sType, pNext, flags, videoSessionParametersTemplate, videoSession )
```

<a id="sym-1980787"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203807 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator <=>(VideoSessionParametersCreateInfoKHR const &) const
```

Явное объявление · строки 203807–203807

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980788"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203809 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator ==(VideoSessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 203809–203817

```
203811 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
203812   Возвращает this->reflect() == rhs.reflect()
203813   Ветка препроцессора — # else
203814     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( videoSessionParametersTemplate == rhs.videoSessionParametersTemplate ) && ( videoSession == rhs.videoSession )
```

<a id="sym-1980789"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203819 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR::operator !=(VideoSessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 203819–203822

```
203821 Возвращает !operator==( rhs )
```

<a id="sym-1980790"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::VideoSessionParametersUpdateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203857 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::VideoSessionParametersUpdateInfoKHR(uint32_t updateSequenceCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 203857–203861

```
203860 Пустое тело функции.
```

<a id="sym-1980791"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::VideoSessionParametersUpdateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203863 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::VideoSessionParametersUpdateInfoKHR(VideoSessionParametersUpdateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980792"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::VideoSessionParametersUpdateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203865 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::VideoSessionParametersUpdateInfoKHR(VkVideoSessionParametersUpdateInfoKHR const & rhs)
```

AST · строки 203865–203868

```
203866 Инициализирует — : VideoSessionParametersUpdateInfoKHR( *reinterpret_cast<VideoSessionParametersUpdateInfoKHR const *>( &rhs ) )
203867 Пустое тело функции.
```

<a id="sym-1980793"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203870 · prototype

```
VideoSessionParametersUpdateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator =(VideoSessionParametersUpdateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980794"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203873 · function

```
VideoSessionParametersUpdateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator =(VkVideoSessionParametersUpdateInfoKHR const & rhs)
```

Границы Ctags · строки 203873–203877

```
203875 Записывает в *this значение *reinterpret_cast<VideoSessionParametersUpdateInfoKHR const *>( &rhs )
203876 Возвращает *this
```

<a id="sym-1980795"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203880 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersUpdateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203880–203884

```
203882 Записывает в pNext значение pNext_
203883 Возвращает *this
```

<a id="sym-1980796"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203886 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersUpdateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 203886–203890

```
203888 Записывает в pNext значение pNext_
203889 Возвращает std::move( *this )
```

<a id="sym-1980797"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setUpdateSequenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203892 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersUpdateInfoKHR & VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setUpdateSequenceCount(uint32_t updateSequenceCount_)
```

Границы Ctags · строки 203892–203896

```
203894 Записывает в updateSequenceCount значение updateSequenceCount_
203895 Возвращает *this
```

<a id="sym-1980798"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setUpdateSequenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203898 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoSessionParametersUpdateInfoKHR && VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::setUpdateSequenceCount(uint32_t updateSequenceCount_)
```

Границы Ctags · строки 203898–203902

```
203900 Записывает в updateSequenceCount значение updateSequenceCount_
203901 Возвращает std::move( *this )
```

<a id="sym-1980799"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203905 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR const&() const
```

Границы Ctags · строки 203905–203908

```
203907 Возвращает *reinterpret_cast<const VkVideoSessionParametersUpdateInfoKHR *>( this )
```

<a id="sym-1980800"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203910 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR&()
```

Границы Ctags · строки 203910–203913

```
203912 Возвращает *reinterpret_cast<VkVideoSessionParametersUpdateInfoKHR *>( this )
```

<a id="sym-1980801"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203915 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR const*() const
```

Границы Ctags · строки 203915–203918

```
203917 Возвращает reinterpret_cast<const VkVideoSessionParametersUpdateInfoKHR *>( this )
```

<a id="sym-1980802"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203920 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator VkVideoSessionParametersUpdateInfoKHR*()
```

Границы Ctags · строки 203920–203923

```
203922 Возвращает reinterpret_cast<VkVideoSessionParametersUpdateInfoKHR *>( this )
```

<a id="sym-1980803"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203926 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, updateSequenceCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203926–203929

```
203928 Возвращает std::tie( sType, pNext, updateSequenceCount )
```

<a id="sym-1980804"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203933 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator <=>(VideoSessionParametersUpdateInfoKHR const &) const
```

Явное объявление · строки 203933–203933

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980805"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203935 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator ==(VideoSessionParametersUpdateInfoKHR const & rhs) const
```

AST · строки 203935–203942

```
203937 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
203938   Возвращает this->reflect() == rhs.reflect()
203939   Ветка препроцессора — # else
203940     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( updateSequenceCount == rhs.updateSequenceCount )
```

<a id="sym-1980806"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203944 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR::operator !=(VideoSessionParametersUpdateInfoKHR const & rhs) const
```

AST · строки 203944–203947

```
203946 Возвращает !operator==( rhs )
```

<a id="sym-1980807"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::WaylandSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203980 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::WaylandSurfaceCreateInfoKHR(WaylandSurfaceCreateFlagsKHR flags_={},struct wl_display * display_={},struct wl_surface * surface_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 203980–203989

```
203988 Пустое тело функции.
```

<a id="sym-1980808"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::WaylandSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203991 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::WaylandSurfaceCreateInfoKHR(WaylandSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980809"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::WaylandSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203993 · function

```
VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::WaylandSurfaceCreateInfoKHR(VkWaylandSurfaceCreateInfoKHR const & rhs)
```

AST · строки 203993–203996

```
203994 Инициализирует — : WaylandSurfaceCreateInfoKHR( *reinterpret_cast<WaylandSurfaceCreateInfoKHR const *>( &rhs ) )
203995 Пустое тело функции.
```

<a id="sym-1980810"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203998 · prototype

```
WaylandSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator =(WaylandSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980811"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204001 · function

```
WaylandSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator =(VkWaylandSurfaceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 204001–204005

```
204003 Записывает в *this значение *reinterpret_cast<WaylandSurfaceCreateInfoKHR const *>( &rhs )
204004 Возвращает *this
```

<a id="sym-1980812"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204008 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204008–204012

```
204010 Записывает в pNext значение pNext_
204011 Возвращает *this
```

<a id="sym-1980813"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204014 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204014–204018

```
204016 Записывает в pNext значение pNext_
204017 Возвращает std::move( *this )
```

<a id="sym-1980814"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204020 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setFlags(WaylandSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 204020–204024

```
204022 Записывает в flags значение flags_
204023 Возвращает *this
```

<a id="sym-1980815"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204026 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setFlags(WaylandSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 204026–204030

```
204028 Записывает в flags значение flags_
204029 Возвращает std::move( *this )
```

<a id="sym-1980816"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setDisplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204032 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setDisplay(struct wl_display * display_)
```

Границы Ctags · строки 204032–204036

```
204034 Записывает в display значение display_
204035 Возвращает *this
```

<a id="sym-1980817"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setDisplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204038 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setDisplay(struct wl_display * display_)
```

Границы Ctags · строки 204038–204042

```
204040 Записывает в display значение display_
204041 Возвращает std::move( *this )
```

<a id="sym-1980818"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204044 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setSurface(struct wl_surface * surface_)
```

Границы Ctags · строки 204044–204048

```
204046 Записывает в surface значение surface_
204047 Возвращает *this
```

<a id="sym-1980819"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204050 · function

```
VULKAN_HPP_CONSTEXPR_14 WaylandSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::setSurface(struct wl_surface * surface_)
```

Границы Ctags · строки 204050–204054

```
204052 Записывает в surface значение surface_
204053 Возвращает std::move( *this )
```

<a id="sym-1980820"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204057 · function

```
VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR const&() const
```

Границы Ctags · строки 204057–204060

```
204059 Возвращает *reinterpret_cast<const VkWaylandSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980821"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204062 · function

```
VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR&()
```

Границы Ctags · строки 204062–204065

```
204064 Возвращает *reinterpret_cast<VkWaylandSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980822"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204067 · function

```
VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR const*() const
```

Границы Ctags · строки 204067–204070

```
204069 Возвращает reinterpret_cast<const VkWaylandSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980823"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204072 · function

```
VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator VkWaylandSurfaceCreateInfoKHR*()
```

Границы Ctags · строки 204072–204075

```
204074 Возвращает reinterpret_cast<VkWaylandSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980824"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204079 · function

```
std::tuple<StructureType const &,const void * const &,WaylandSurfaceCreateFlagsKHR const &,struct wl_display * const &,struct wl_surface * const &> VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, display, surface . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204079–204082

```
204081 Возвращает std::tie( sType, pNext, flags, display, surface )
```

<a id="sym-1980825"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204086 · prototype

```
auto VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator <=>(WaylandSurfaceCreateInfoKHR const &) const
```

Явное объявление · строки 204086–204086

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980826"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204088 · function

```
bool VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator ==(WaylandSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 204088–204095

```
204090 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
204091   Возвращает this->reflect() == rhs.reflect()
204092   Ветка препроцессора — # else
204093     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( display == rhs.display ) && ( surface == rhs.surface )
```

<a id="sym-1980827"></a>

## VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204097 · function

```
bool VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR::operator !=(WaylandSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 204097–204100

```
204099 Возвращает !operator==( rhs )
```

<a id="sym-1980828"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204137 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR(uint32_t acquireCount_={},const DeviceMemory * pAcquireSyncs_={},const uint64_t * pAcquireKeys_={},const uint32_t * pAcquireTimeouts_={},uint32_t releaseCount_={},const DeviceMemory * pReleaseSyncs_={},const uint64_t * pReleaseKeys_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 204137–204154

```
204153 Пустое тело функции.
```

<a id="sym-1980829"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204156 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR(Win32KeyedMutexAcquireReleaseInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980830"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204158 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR(VkWin32KeyedMutexAcquireReleaseInfoKHR const & rhs)
```

AST · строки 204158–204161

```
204159 Инициализирует — : Win32KeyedMutexAcquireReleaseInfoKHR( *reinterpret_cast<Win32KeyedMutexAcquireReleaseInfoKHR const *>( &rhs ) )
204160 Пустое тело функции.
```

<a id="sym-1980831"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204164 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR(ArrayProxyNoTemporaries<const DeviceMemory> const & acquireSyncs_,ArrayProxyNoTemporaries<const uint64_t> const & acquireKeys_={},ArrayProxyNoTemporaries<const uint32_t> const & acquireTimeouts_={},ArrayProxyNoTemporaries<const DeviceMemory> const & releaseSyncs_={},ArrayProxyNoTemporaries<const uint64_t> const & releaseKeys_={},const void * pNext_=nullptr)
```

AST · строки 204164–204210

```
204170 Инициализирует — : pNext( pNext_ ) , acquireCount( static_cast<uint32_t>( acquireSyncs_.size() ) ) , pAcquireSyncs( acquireSyncs_.data() ) , pAcquireKeys( acquireKeys_.data() ) , pAcquireTimeouts( acquireTimeouts_.data() ) , releaseCount( static_cast<uint32_t>( releaseSyncs_.size() ) ) , pReleaseSyncs( releaseSyncs_.data() ) , pReleaseKeys( releaseKeys_.data() )
204179 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
204180   Вызывает VULKAN_HPP_ASSERT( acquireSyncs_.size() == acquireKeys_.size() )
204181   Вызывает VULKAN_HPP_ASSERT( acquireSyncs_.size() == acquireTimeouts_.size() )
204182   Вызывает VULKAN_HPP_ASSERT( acquireKeys_.size() == acquireTimeouts_.size() )
204183   Ветка препроцессора — # else
204184     Если ( acquireSyncs_.size() != acquireKeys_.size() )
204186       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR: acquireSyncs_.size() != acquireKeys_.size()" );
204189     Если ( acquireSyncs_.size() != acquireTimeouts_.size() )
204191       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR: acquireSyncs_.size() != acquireTimeouts_.size()" );
204194     Если ( acquireKeys_.size() != acquireTimeouts_.size() )
204196       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR: acquireKeys_.size() != acquireTimeouts_.size()" );
204201 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
204202   Вызывает VULKAN_HPP_ASSERT( releaseSyncs_.size() == releaseKeys_.size() )
204203   Ветка препроцессора — # else
204204     Если ( releaseSyncs_.size() != releaseKeys_.size() )
204206       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoKHR::Win32KeyedMutexAcquireReleaseInfoKHR: releaseSyncs_.size() != releaseKeys_.size()" );
```

<a id="sym-1980832"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204213 · prototype

```
Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator =(Win32KeyedMutexAcquireReleaseInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980833"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204216 · function

```
Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator =(VkWin32KeyedMutexAcquireReleaseInfoKHR const & rhs)
```

Границы Ctags · строки 204216–204220

```
204218 Записывает в *this значение *reinterpret_cast<Win32KeyedMutexAcquireReleaseInfoKHR const *>( &rhs )
204219 Возвращает *this
```

<a id="sym-1980834"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204223 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204223–204227

```
204225 Записывает в pNext значение pNext_
204226 Возвращает *this
```

<a id="sym-1980835"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204229 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204229–204233

```
204231 Записывает в pNext значение pNext_
204232 Возвращает std::move( *this )
```

<a id="sym-1980836"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204235 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireCount(uint32_t acquireCount_)
```

Границы Ctags · строки 204235–204239

```
204237 Записывает в acquireCount значение acquireCount_
204238 Возвращает *this
```

<a id="sym-1980837"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204241 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireCount(uint32_t acquireCount_)
```

Границы Ctags · строки 204241–204245

```
204243 Записывает в acquireCount значение acquireCount_
204244 Возвращает std::move( *this )
```

<a id="sym-1980838"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204247 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireSyncs(const DeviceMemory * pAcquireSyncs_)
```

Границы Ctags · строки 204247–204251

```
204249 Записывает в pAcquireSyncs значение pAcquireSyncs_
204250 Возвращает *this
```

<a id="sym-1980839"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204253 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireSyncs(const DeviceMemory * pAcquireSyncs_)
```

Границы Ctags · строки 204253–204257

```
204255 Записывает в pAcquireSyncs значение pAcquireSyncs_
204256 Возвращает std::move( *this )
```

<a id="sym-1980840"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204260 · function

```
Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireSyncs(ArrayProxyNoTemporaries<const DeviceMemory> const & acquireSyncs_)
```

Границы Ctags · строки 204260–204265

```
204262 Записывает в acquireCount значение static_cast<uint32_t>( acquireSyncs_.size() )
204263 Записывает в pAcquireSyncs значение acquireSyncs_.data()
204264 Возвращает *this
```

<a id="sym-1980841"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204268 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireKeys(const uint64_t * pAcquireKeys_)
```

Границы Ctags · строки 204268–204272

```
204270 Записывает в pAcquireKeys значение pAcquireKeys_
204271 Возвращает *this
```

<a id="sym-1980842"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204274 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireKeys(const uint64_t * pAcquireKeys_)
```

Границы Ctags · строки 204274–204278

```
204276 Записывает в pAcquireKeys значение pAcquireKeys_
204277 Возвращает std::move( *this )
```

<a id="sym-1980843"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204281 · function

```
Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireKeys(ArrayProxyNoTemporaries<const uint64_t> const & acquireKeys_)
```

Границы Ctags · строки 204281–204286

```
204283 Записывает в acquireCount значение static_cast<uint32_t>( acquireKeys_.size() )
204284 Записывает в pAcquireKeys значение acquireKeys_.data()
204285 Возвращает *this
```

<a id="sym-1980844"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireTimeouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204289 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireTimeouts(const uint32_t * pAcquireTimeouts_)
```

Границы Ctags · строки 204289–204293

```
204291 Записывает в pAcquireTimeouts значение pAcquireTimeouts_
204292 Возвращает *this
```

<a id="sym-1980845"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireTimeouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204295 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPAcquireTimeouts(const uint32_t * pAcquireTimeouts_)
```

Границы Ctags · строки 204295–204299

```
204297 Записывает в pAcquireTimeouts значение pAcquireTimeouts_
204298 Возвращает std::move( *this )
```

<a id="sym-1980846"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireTimeouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204302 · function

```
Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setAcquireTimeouts(ArrayProxyNoTemporaries<const uint32_t> const & acquireTimeouts_)
```

Границы Ctags · строки 204302–204307

```
204304 Записывает в acquireCount значение static_cast<uint32_t>( acquireTimeouts_.size() )
204305 Записывает в pAcquireTimeouts значение acquireTimeouts_.data()
204306 Возвращает *this
```

<a id="sym-1980847"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204310 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseCount(uint32_t releaseCount_)
```

Границы Ctags · строки 204310–204314

```
204312 Записывает в releaseCount значение releaseCount_
204313 Возвращает *this
```

<a id="sym-1980848"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204316 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseCount(uint32_t releaseCount_)
```

Границы Ctags · строки 204316–204320

```
204318 Записывает в releaseCount значение releaseCount_
204319 Возвращает std::move( *this )
```

<a id="sym-1980849"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204322 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseSyncs(const DeviceMemory * pReleaseSyncs_)
```

Границы Ctags · строки 204322–204326

```
204324 Записывает в pReleaseSyncs значение pReleaseSyncs_
204325 Возвращает *this
```

<a id="sym-1980850"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204328 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseSyncs(const DeviceMemory * pReleaseSyncs_)
```

Границы Ctags · строки 204328–204332

```
204330 Записывает в pReleaseSyncs значение pReleaseSyncs_
204331 Возвращает std::move( *this )
```

<a id="sym-1980851"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204335 · function

```
Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseSyncs(ArrayProxyNoTemporaries<const DeviceMemory> const & releaseSyncs_)
```

Границы Ctags · строки 204335–204340

```
204337 Записывает в releaseCount значение static_cast<uint32_t>( releaseSyncs_.size() )
204338 Записывает в pReleaseSyncs значение releaseSyncs_.data()
204339 Возвращает *this
```

<a id="sym-1980852"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204343 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseKeys(const uint64_t * pReleaseKeys_)
```

Границы Ctags · строки 204343–204347

```
204345 Записывает в pReleaseKeys значение pReleaseKeys_
204346 Возвращает *this
```

<a id="sym-1980853"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204349 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoKHR && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setPReleaseKeys(const uint64_t * pReleaseKeys_)
```

Границы Ctags · строки 204349–204353

```
204351 Записывает в pReleaseKeys значение pReleaseKeys_
204352 Возвращает std::move( *this )
```

<a id="sym-1980854"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204356 · function

```
Win32KeyedMutexAcquireReleaseInfoKHR & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::setReleaseKeys(ArrayProxyNoTemporaries<const uint64_t> const & releaseKeys_)
```

Границы Ctags · строки 204356–204361

```
204358 Записывает в releaseCount значение static_cast<uint32_t>( releaseKeys_.size() )
204359 Записывает в pReleaseKeys значение releaseKeys_.data()
204360 Возвращает *this
```

<a id="sym-1980855"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204365 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR const&() const
```

Границы Ctags · строки 204365–204368

```
204367 Возвращает *reinterpret_cast<const VkWin32KeyedMutexAcquireReleaseInfoKHR *>( this )
```

<a id="sym-1980856"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204370 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR&()
```

Границы Ctags · строки 204370–204373

```
204372 Возвращает *reinterpret_cast<VkWin32KeyedMutexAcquireReleaseInfoKHR *>( this )
```

<a id="sym-1980857"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204375 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR const*() const
```

Границы Ctags · строки 204375–204378

```
204377 Возвращает reinterpret_cast<const VkWin32KeyedMutexAcquireReleaseInfoKHR *>( this )
```

<a id="sym-1980858"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204380 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator VkWin32KeyedMutexAcquireReleaseInfoKHR*()
```

Границы Ctags · строки 204380–204383

```
204382 Возвращает reinterpret_cast<VkWin32KeyedMutexAcquireReleaseInfoKHR *>( this )
```

<a id="sym-1980859"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204395 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, acquireCount, pAcquireSyncs, pAcquireKeys, pAcquireTimeouts, releaseCount, pReleaseSyncs, pReleaseKeys . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204395–204398

```
204397 Возвращает std::tie( sType, pNext, acquireCount, pAcquireSyncs, pAcquireKeys, pAcquireTimeouts, releaseCount, pReleaseSyncs, pReleaseKeys )
```

<a id="sym-1980860"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204402 · prototype

```
auto VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator <=>(Win32KeyedMutexAcquireReleaseInfoKHR const &) const
```

Явное объявление · строки 204402–204402

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980861"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204404 · function

```
bool VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator ==(Win32KeyedMutexAcquireReleaseInfoKHR const & rhs) const
```

AST · строки 204404–204413

```
204406 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
204407   Возвращает this->reflect() == rhs.reflect()
204408   Ветка препроцессора — # else
204409     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( acquireCount == rhs.acquireCount ) && ( pAcquireSyncs == rhs.pAcquireSyncs ) && ( pAcquireKeys == rhs.pAcquireKeys ) && ( pAcquireTimeouts == rhs.pAcquireTimeouts ) && ( releaseCount == rhs.releaseCount ) && ( pReleaseSyncs == rhs.pReleaseSyncs ) && ( pReleaseKeys == rhs.pReleaseKeys )
```

<a id="sym-1980862"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204415 · function

```
bool VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR::operator !=(Win32KeyedMutexAcquireReleaseInfoKHR const & rhs) const
```

AST · строки 204415–204418

```
204417 Возвращает !operator==( rhs )
```

<a id="sym-1980863"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204459 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV(uint32_t acquireCount_={},const DeviceMemory * pAcquireSyncs_={},const uint64_t * pAcquireKeys_={},const uint32_t * pAcquireTimeoutMilliseconds_={},uint32_t releaseCount_={},const DeviceMemory * pReleaseSyncs_={},const uint64_t * pReleaseKeys_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 204459–204476

```
204475 Пустое тело функции.
```

<a id="sym-1980864"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204478 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV(Win32KeyedMutexAcquireReleaseInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980865"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204480 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV(VkWin32KeyedMutexAcquireReleaseInfoNV const & rhs)
```

AST · строки 204480–204483

```
204481 Инициализирует — : Win32KeyedMutexAcquireReleaseInfoNV( *reinterpret_cast<Win32KeyedMutexAcquireReleaseInfoNV const *>( &rhs ) )
204482 Пустое тело функции.
```

<a id="sym-1980866"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204486 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV(ArrayProxyNoTemporaries<const DeviceMemory> const & acquireSyncs_,ArrayProxyNoTemporaries<const uint64_t> const & acquireKeys_={},ArrayProxyNoTemporaries<const uint32_t> const & acquireTimeoutMilliseconds_={},ArrayProxyNoTemporaries<const DeviceMemory> const & releaseSyncs_={},ArrayProxyNoTemporaries<const uint64_t> const & releaseKeys_={},const void * pNext_=nullptr)
```

AST · строки 204486–204534

```
204492 Инициализирует — : pNext( pNext_ ) , acquireCount( static_cast<uint32_t>( acquireSyncs_.size() ) ) , pAcquireSyncs( acquireSyncs_.data() ) , pAcquireKeys( acquireKeys_.data() ) , pAcquireTimeoutMilliseconds( acquireTimeoutMilliseconds_.data() ) , releaseCount( static_cast<uint32_t>( releaseSyncs_.size() ) ) , pReleaseSyncs( releaseSyncs_.data() ) , pReleaseKeys( releaseKeys_.data() )
204501 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
204502   Вызывает VULKAN_HPP_ASSERT( acquireSyncs_.size() == acquireKeys_.size() )
204503   Вызывает VULKAN_HPP_ASSERT( acquireSyncs_.size() == acquireTimeoutMilliseconds_.size() )
204504   Вызывает VULKAN_HPP_ASSERT( acquireKeys_.size() == acquireTimeoutMilliseconds_.size() )
204505   Ветка препроцессора — # else
204506     Если ( acquireSyncs_.size() != acquireKeys_.size() )
204508       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV: acquireSyncs_.size() != acquireKeys_.size()" );
204511     Если ( acquireSyncs_.size() != acquireTimeoutMilliseconds_.size() )
204513       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV: acquireSyncs_.size() != acquireTimeoutMilliseconds_.size()" );
204517     Если ( acquireKeys_.size() != acquireTimeoutMilliseconds_.size() )
204519       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV: acquireKeys_.size() != acquireTimeoutMilliseconds_.size()" );
204525 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
204526   Вызывает VULKAN_HPP_ASSERT( releaseSyncs_.size() == releaseKeys_.size() )
204527   Ветка препроцессора — # else
204528     Если ( releaseSyncs_.size() != releaseKeys_.size() )
204530       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Win32KeyedMutexAcquireReleaseInfoNV::Win32KeyedMutexAcquireReleaseInfoNV: releaseSyncs_.size() != releaseKeys_.size()" );
```

<a id="sym-1980867"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204537 · prototype

```
Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator =(Win32KeyedMutexAcquireReleaseInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980868"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204540 · function

```
Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator =(VkWin32KeyedMutexAcquireReleaseInfoNV const & rhs)
```

Границы Ctags · строки 204540–204544

```
204542 Записывает в *this значение *reinterpret_cast<Win32KeyedMutexAcquireReleaseInfoNV const *>( &rhs )
204543 Возвращает *this
```

<a id="sym-1980869"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204547 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 204547–204551

```
204549 Записывает в pNext значение pNext_
204550 Возвращает *this
```

<a id="sym-1980870"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204553 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 204553–204557

```
204555 Записывает в pNext значение pNext_
204556 Возвращает std::move( *this )
```

<a id="sym-1980871"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204559 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireCount(uint32_t acquireCount_)
```

Границы Ctags · строки 204559–204563

```
204561 Записывает в acquireCount значение acquireCount_
204562 Возвращает *this
```

<a id="sym-1980872"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204565 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireCount(uint32_t acquireCount_)
```

Границы Ctags · строки 204565–204569

```
204567 Записывает в acquireCount значение acquireCount_
204568 Возвращает std::move( *this )
```

<a id="sym-1980873"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204571 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireSyncs(const DeviceMemory * pAcquireSyncs_)
```

Границы Ctags · строки 204571–204575

```
204573 Записывает в pAcquireSyncs значение pAcquireSyncs_
204574 Возвращает *this
```

<a id="sym-1980874"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204577 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireSyncs(const DeviceMemory * pAcquireSyncs_)
```

Границы Ctags · строки 204577–204581

```
204579 Записывает в pAcquireSyncs значение pAcquireSyncs_
204580 Возвращает std::move( *this )
```

<a id="sym-1980875"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204584 · function

```
Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireSyncs(ArrayProxyNoTemporaries<const DeviceMemory> const & acquireSyncs_)
```

Границы Ctags · строки 204584–204589

```
204586 Записывает в acquireCount значение static_cast<uint32_t>( acquireSyncs_.size() )
204587 Записывает в pAcquireSyncs значение acquireSyncs_.data()
204588 Возвращает *this
```

<a id="sym-1980876"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204592 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireKeys(const uint64_t * pAcquireKeys_)
```

Границы Ctags · строки 204592–204596

```
204594 Записывает в pAcquireKeys значение pAcquireKeys_
204595 Возвращает *this
```

<a id="sym-1980877"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204598 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireKeys(const uint64_t * pAcquireKeys_)
```

Границы Ctags · строки 204598–204602

```
204600 Записывает в pAcquireKeys значение pAcquireKeys_
204601 Возвращает std::move( *this )
```

<a id="sym-1980878"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204605 · function

```
Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireKeys(ArrayProxyNoTemporaries<const uint64_t> const & acquireKeys_)
```

Границы Ctags · строки 204605–204610

```
204607 Записывает в acquireCount значение static_cast<uint32_t>( acquireKeys_.size() )
204608 Записывает в pAcquireKeys значение acquireKeys_.data()
204609 Возвращает *this
```

<a id="sym-1980879"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireTimeoutMilliseconds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204613 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireTimeoutMilliseconds(const uint32_t * pAcquireTimeoutMilliseconds_)
```

Границы Ctags · строки 204613–204618

```
204616 Записывает в pAcquireTimeoutMilliseconds значение pAcquireTimeoutMilliseconds_
204617 Возвращает *this
```

<a id="sym-1980880"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireTimeoutMilliseconds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204620 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPAcquireTimeoutMilliseconds(const uint32_t * pAcquireTimeoutMilliseconds_)
```

Границы Ctags · строки 204620–204625

```
204623 Записывает в pAcquireTimeoutMilliseconds значение pAcquireTimeoutMilliseconds_
204624 Возвращает std::move( *this )
```

<a id="sym-1980881"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireTimeoutMilliseconds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204629 · function

```
Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setAcquireTimeoutMilliseconds(ArrayProxyNoTemporaries<const uint32_t> const & acquireTimeoutMilliseconds_)
```

AST · строки 204629–204634

```
204631 Записывает в acquireCount значение static_cast<uint32_t>( acquireTimeoutMilliseconds_.size() )
204632 Записывает в pAcquireTimeoutMilliseconds значение acquireTimeoutMilliseconds_.data()
204633 Возвращает *this
```

<a id="sym-1980882"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204637 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseCount(uint32_t releaseCount_)
```

Границы Ctags · строки 204637–204641

```
204639 Записывает в releaseCount значение releaseCount_
204640 Возвращает *this
```

<a id="sym-1980883"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204643 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseCount(uint32_t releaseCount_)
```

Границы Ctags · строки 204643–204647

```
204645 Записывает в releaseCount значение releaseCount_
204646 Возвращает std::move( *this )
```

<a id="sym-1980884"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204649 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseSyncs(const DeviceMemory * pReleaseSyncs_)
```

Границы Ctags · строки 204649–204653

```
204651 Записывает в pReleaseSyncs значение pReleaseSyncs_
204652 Возвращает *this
```

<a id="sym-1980885"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204655 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseSyncs(const DeviceMemory * pReleaseSyncs_)
```

Границы Ctags · строки 204655–204659

```
204657 Записывает в pReleaseSyncs значение pReleaseSyncs_
204658 Возвращает std::move( *this )
```

<a id="sym-1980886"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseSyncs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204662 · function

```
Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseSyncs(ArrayProxyNoTemporaries<const DeviceMemory> const & releaseSyncs_)
```

Границы Ctags · строки 204662–204667

```
204664 Записывает в releaseCount значение static_cast<uint32_t>( releaseSyncs_.size() )
204665 Записывает в pReleaseSyncs значение releaseSyncs_.data()
204666 Возвращает *this
```

<a id="sym-1980887"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204670 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseKeys(const uint64_t * pReleaseKeys_)
```

Границы Ctags · строки 204670–204674

```
204672 Записывает в pReleaseKeys значение pReleaseKeys_
204673 Возвращает *this
```

<a id="sym-1980888"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204676 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32KeyedMutexAcquireReleaseInfoNV && VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setPReleaseKeys(const uint64_t * pReleaseKeys_)
```

Границы Ctags · строки 204676–204680

```
204678 Записывает в pReleaseKeys значение pReleaseKeys_
204679 Возвращает std::move( *this )
```

<a id="sym-1980889"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204683 · function

```
Win32KeyedMutexAcquireReleaseInfoNV & VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::setReleaseKeys(ArrayProxyNoTemporaries<const uint64_t> const & releaseKeys_)
```

Границы Ctags · строки 204683–204688

```
204685 Записывает в releaseCount значение static_cast<uint32_t>( releaseKeys_.size() )
204686 Записывает в pReleaseKeys значение releaseKeys_.data()
204687 Возвращает *this
```

<a id="sym-1980890"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204692 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV const&() const
```

Границы Ctags · строки 204692–204695

```
204694 Возвращает *reinterpret_cast<const VkWin32KeyedMutexAcquireReleaseInfoNV *>( this )
```

<a id="sym-1980891"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204697 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV&()
```

Границы Ctags · строки 204697–204700

```
204699 Возвращает *reinterpret_cast<VkWin32KeyedMutexAcquireReleaseInfoNV *>( this )
```

<a id="sym-1980892"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204702 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV const*() const
```

Границы Ctags · строки 204702–204705

```
204704 Возвращает reinterpret_cast<const VkWin32KeyedMutexAcquireReleaseInfoNV *>( this )
```

<a id="sym-1980893"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204707 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator VkWin32KeyedMutexAcquireReleaseInfoNV*()
```

Границы Ctags · строки 204707–204710

```
204709 Возвращает reinterpret_cast<VkWin32KeyedMutexAcquireReleaseInfoNV *>( this )
```

<a id="sym-1980894"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204722 · function

```
VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, acquireCount, pAcquireSyncs, pAcquireKeys, pAcquireTimeoutMilliseconds, releaseCount, pReleaseSyncs, pReleaseKeys . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204722–204725

```
204724 Возвращает std::tie( sType, pNext, acquireCount, pAcquireSyncs, pAcquireKeys, pAcquireTimeoutMilliseconds, releaseCount, pReleaseSyncs, pReleaseKeys )
```

<a id="sym-1980895"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204729 · prototype

```
auto VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator <=>(Win32KeyedMutexAcquireReleaseInfoNV const &) const
```

Явное объявление · строки 204729–204729

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980896"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204731 · function

```
bool VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator ==(Win32KeyedMutexAcquireReleaseInfoNV const & rhs) const
```

AST · строки 204731–204740

```
204733 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
204734   Возвращает this->reflect() == rhs.reflect()
204735   Ветка препроцессора — # else
204736     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( acquireCount == rhs.acquireCount ) && ( pAcquireSyncs == rhs.pAcquireSyncs ) && ( pAcquireKeys == rhs.pAcquireKeys ) && ( pAcquireTimeoutMilliseconds == rhs.pAcquireTimeoutMilliseconds ) && ( releaseCount == rhs.releaseCount ) && ( pReleaseSyncs == rhs.pReleaseSyncs ) && ( pReleaseKeys == rhs.pReleaseKeys )
```

<a id="sym-1980897"></a>

## VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204742 · function

```
bool VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV::operator !=(Win32KeyedMutexAcquireReleaseInfoNV const & rhs) const
```

AST · строки 204742–204745

```
204744 Возвращает !operator==( rhs )
```

<a id="sym-1980898"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::Win32SurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204785 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::Win32SurfaceCreateInfoKHR(Win32SurfaceCreateFlagsKHR flags_={},HINSTANCE hinstance_={},HWND hwnd_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 204785–204794

```
204793 Пустое тело функции.
```

<a id="sym-1980899"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::Win32SurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204796 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::Win32SurfaceCreateInfoKHR(Win32SurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980900"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::Win32SurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204798 · function

```
VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::Win32SurfaceCreateInfoKHR(VkWin32SurfaceCreateInfoKHR const & rhs)
```

AST · строки 204798–204801

```
204799 Инициализирует — : Win32SurfaceCreateInfoKHR( *reinterpret_cast<Win32SurfaceCreateInfoKHR const *>( &rhs ) )
204800 Пустое тело функции.
```

<a id="sym-1980901"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204803 · prototype

```
Win32SurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator =(Win32SurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980902"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204806 · function

```
Win32SurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator =(VkWin32SurfaceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 204806–204810

```
204808 Записывает в *this значение *reinterpret_cast<Win32SurfaceCreateInfoKHR const *>( &rhs )
204809 Возвращает *this
```

<a id="sym-1980903"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204813 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204813–204817

```
204815 Записывает в pNext значение pNext_
204816 Возвращает *this
```

<a id="sym-1980904"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204819 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204819–204823

```
204821 Записывает в pNext значение pNext_
204822 Возвращает std::move( *this )
```

<a id="sym-1980905"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204825 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setFlags(Win32SurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 204825–204829

```
204827 Записывает в flags значение flags_
204828 Возвращает *this
```

<a id="sym-1980906"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204831 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setFlags(Win32SurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 204831–204835

```
204833 Записывает в flags значение flags_
204834 Возвращает std::move( *this )
```

<a id="sym-1980907"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHinstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204837 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHinstance(HINSTANCE hinstance_)
```

Границы Ctags · строки 204837–204841

```
204839 Записывает в hinstance значение hinstance_
204840 Возвращает *this
```

<a id="sym-1980908"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHinstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204843 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHinstance(HINSTANCE hinstance_)
```

Границы Ctags · строки 204843–204847

```
204845 Записывает в hinstance значение hinstance_
204846 Возвращает std::move( *this )
```

<a id="sym-1980909"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHwnd

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204849 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHwnd(HWND hwnd_)
```

Границы Ctags · строки 204849–204853

```
204851 Записывает в hwnd значение hwnd_
204852 Возвращает *this
```

<a id="sym-1980910"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHwnd

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204855 · function

```
VULKAN_HPP_CONSTEXPR_14 Win32SurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::setHwnd(HWND hwnd_)
```

Границы Ctags · строки 204855–204859

```
204857 Записывает в hwnd значение hwnd_
204858 Возвращает std::move( *this )
```

<a id="sym-1980911"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204862 · function

```
VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR const&() const
```

Границы Ctags · строки 204862–204865

```
204864 Возвращает *reinterpret_cast<const VkWin32SurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980912"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204867 · function

```
VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR&()
```

Границы Ctags · строки 204867–204870

```
204869 Возвращает *reinterpret_cast<VkWin32SurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980913"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204872 · function

```
VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR const*() const
```

Границы Ctags · строки 204872–204875

```
204874 Возвращает reinterpret_cast<const VkWin32SurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980914"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204877 · function

```
VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator VkWin32SurfaceCreateInfoKHR*()
```

Границы Ctags · строки 204877–204880

```
204879 Возвращает reinterpret_cast<VkWin32SurfaceCreateInfoKHR *>( this )
```

<a id="sym-1980915"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204884 · function

```
std::tuple<StructureType const &,const void * const &,Win32SurfaceCreateFlagsKHR const &,HINSTANCE const &,HWND const &> VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, hinstance, hwnd . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204884–204887

```
204886 Возвращает std::tie( sType, pNext, flags, hinstance, hwnd )
```

<a id="sym-1980916"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204891 · prototype

```
auto VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator <=>(Win32SurfaceCreateInfoKHR const &) const
```

Явное объявление · строки 204891–204891

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980917"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204893 · function

```
bool VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator ==(Win32SurfaceCreateInfoKHR const & rhs) const
```

AST · строки 204893–204900

```
204895 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
204896   Возвращает this->reflect() == rhs.reflect()
204897   Ветка препроцессора — # else
204898     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( hinstance == rhs.hinstance ) && ( hwnd == rhs.hwnd )
```

<a id="sym-1980918"></a>

## VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204902 · function

```
bool VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR::operator !=(Win32SurfaceCreateInfoKHR const & rhs) const
```

AST · строки 204902–204905

```
204904 Возвращает !operator==( rhs )
```

<a id="sym-1980919"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204941 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR(uint32_t accelerationStructureCount_={},const AccelerationStructureKHR * pAccelerationStructures_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 204941–204948

```
204947 Пустое тело функции.
```

<a id="sym-1980920"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204950 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR(WriteDescriptorSetAccelerationStructureKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980921"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204952 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR(VkWriteDescriptorSetAccelerationStructureKHR const & rhs)
```

AST · строки 204952–204955

```
204953 Инициализирует — : WriteDescriptorSetAccelerationStructureKHR( *reinterpret_cast<WriteDescriptorSetAccelerationStructureKHR const *>( &rhs ) )
204954 Пустое тело функции.
```

<a id="sym-1980922"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204958 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::WriteDescriptorSetAccelerationStructureKHR(ArrayProxyNoTemporaries<const AccelerationStructureKHR> const & accelerationStructures_,const void * pNext_=nullptr)
```

AST · строки 204958–204964

```
204960 Инициализирует — : pNext( pNext_ ) , accelerationStructureCount( static_cast<uint32_t>( accelerationStructures_.size() ) ) , pAccelerationStructures( accelerationStructures_.data() )
204963 Пустое тело функции.
```

<a id="sym-1980923"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204967 · prototype

```
WriteDescriptorSetAccelerationStructureKHR & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator =(WriteDescriptorSetAccelerationStructureKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980924"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204970 · function

```
WriteDescriptorSetAccelerationStructureKHR & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator =(VkWriteDescriptorSetAccelerationStructureKHR const & rhs)
```

Границы Ctags · строки 204970–204974

```
204972 Записывает в *this значение *reinterpret_cast<WriteDescriptorSetAccelerationStructureKHR const *>( &rhs )
204973 Возвращает *this
```

<a id="sym-1980925"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204977 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureKHR & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204977–204981

```
204979 Записывает в pNext значение pNext_
204980 Возвращает *this
```

<a id="sym-1980926"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204983 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureKHR && VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 204983–204987

```
204985 Записывает в pNext значение pNext_
204986 Возвращает std::move( *this )
```

<a id="sym-1980927"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204989 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureKHR & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setAccelerationStructureCount(uint32_t accelerationStructureCount_)
```

Границы Ctags · строки 204989–204994

```
204992 Записывает в accelerationStructureCount значение accelerationStructureCount_
204993 Возвращает *this
```

<a id="sym-1980928"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 204996 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureKHR && VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setAccelerationStructureCount(uint32_t accelerationStructureCount_)
```

Границы Ctags · строки 204996–205001

```
204999 Записывает в accelerationStructureCount значение accelerationStructureCount_
205000 Возвращает std::move( *this )
```

<a id="sym-1980929"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205004 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureKHR & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPAccelerationStructures(const AccelerationStructureKHR * pAccelerationStructures_)
```

AST · строки 205004–205009

```
205007 Записывает в pAccelerationStructures значение pAccelerationStructures_
205008 Возвращает *this
```

<a id="sym-1980930"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205012 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureKHR && VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setPAccelerationStructures(const AccelerationStructureKHR * pAccelerationStructures_)
```

AST · строки 205012–205017

```
205015 Записывает в pAccelerationStructures значение pAccelerationStructures_
205016 Возвращает std::move( *this )
```

<a id="sym-1980931"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205021 · function

```
WriteDescriptorSetAccelerationStructureKHR & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::setAccelerationStructures(ArrayProxyNoTemporaries<const AccelerationStructureKHR> const & accelerationStructures_)
```

AST · строки 205021–205026

```
205023 Записывает в accelerationStructureCount значение static_cast<uint32_t>( accelerationStructures_.size() )
205024 Записывает в pAccelerationStructures значение accelerationStructures_.data()
205025 Возвращает *this
```

<a id="sym-1980932"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205030 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR const&() const
```

Границы Ctags · строки 205030–205033

```
205032 Возвращает *reinterpret_cast<const VkWriteDescriptorSetAccelerationStructureKHR *>( this )
```

<a id="sym-1980933"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205035 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR&()
```

Границы Ctags · строки 205035–205038

```
205037 Возвращает *reinterpret_cast<VkWriteDescriptorSetAccelerationStructureKHR *>( this )
```

<a id="sym-1980934"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205040 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR const*() const
```

Границы Ctags · строки 205040–205043

```
205042 Возвращает reinterpret_cast<const VkWriteDescriptorSetAccelerationStructureKHR *>( this )
```

<a id="sym-1980935"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205045 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator VkWriteDescriptorSetAccelerationStructureKHR*()
```

Границы Ctags · строки 205045–205048

```
205047 Возвращает reinterpret_cast<VkWriteDescriptorSetAccelerationStructureKHR *>( this )
```

<a id="sym-1980936"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205051 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const AccelerationStructureKHR * const &> VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructureCount, pAccelerationStructures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205051–205054

```
205053 Возвращает std::tie( sType, pNext, accelerationStructureCount, pAccelerationStructures )
```

<a id="sym-1980937"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205058 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator <=>(WriteDescriptorSetAccelerationStructureKHR const &) const
```

Явное объявление · строки 205058–205058

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980938"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205060 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator ==(WriteDescriptorSetAccelerationStructureKHR const & rhs) const
```

AST · строки 205060–205068

```
205062 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
205063   Возвращает this->reflect() == rhs.reflect()
205064   Ветка препроцессора — # else
205065     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructureCount == rhs.accelerationStructureCount ) && ( pAccelerationStructures == rhs.pAccelerationStructures )
```

<a id="sym-1980939"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205070 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR::operator !=(WriteDescriptorSetAccelerationStructureKHR const & rhs) const
```

AST · строки 205070–205073

```
205072 Возвращает !operator==( rhs )
```

<a id="sym-1980940"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205107 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV(uint32_t accelerationStructureCount_={},const AccelerationStructureNV * pAccelerationStructures_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 205107–205114

```
205113 Пустое тело функции.
```

<a id="sym-1980941"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205116 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV(WriteDescriptorSetAccelerationStructureNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980942"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205118 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV(VkWriteDescriptorSetAccelerationStructureNV const & rhs)
```

AST · строки 205118–205121

```
205119 Инициализирует — : WriteDescriptorSetAccelerationStructureNV( *reinterpret_cast<WriteDescriptorSetAccelerationStructureNV const *>( &rhs ) )
205120 Пустое тело функции.
```

<a id="sym-1980943"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205124 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::WriteDescriptorSetAccelerationStructureNV(ArrayProxyNoTemporaries<const AccelerationStructureNV> const & accelerationStructures_,const void * pNext_=nullptr)
```

AST · строки 205124–205130

```
205126 Инициализирует — : pNext( pNext_ ) , accelerationStructureCount( static_cast<uint32_t>( accelerationStructures_.size() ) ) , pAccelerationStructures( accelerationStructures_.data() )
205129 Пустое тело функции.
```

<a id="sym-1980944"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205133 · prototype

```
WriteDescriptorSetAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator =(WriteDescriptorSetAccelerationStructureNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980945"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205136 · function

```
WriteDescriptorSetAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator =(VkWriteDescriptorSetAccelerationStructureNV const & rhs)
```

Границы Ctags · строки 205136–205140

```
205138 Записывает в *this значение *reinterpret_cast<WriteDescriptorSetAccelerationStructureNV const *>( &rhs )
205139 Возвращает *this
```

<a id="sym-1980946"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205143 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 205143–205147

```
205145 Записывает в pNext значение pNext_
205146 Возвращает *this
```

<a id="sym-1980947"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205149 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureNV && VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 205149–205153

```
205151 Записывает в pNext значение pNext_
205152 Возвращает std::move( *this )
```

<a id="sym-1980948"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205155 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setAccelerationStructureCount(uint32_t accelerationStructureCount_)
```

Границы Ctags · строки 205155–205160

```
205158 Записывает в accelerationStructureCount значение accelerationStructureCount_
205159 Возвращает *this
```

<a id="sym-1980949"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205162 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureNV && VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setAccelerationStructureCount(uint32_t accelerationStructureCount_)
```

Границы Ctags · строки 205162–205167

```
205165 Записывает в accelerationStructureCount значение accelerationStructureCount_
205166 Возвращает std::move( *this )
```

<a id="sym-1980950"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205169 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPAccelerationStructures(const AccelerationStructureNV * pAccelerationStructures_)
```

Границы Ctags · строки 205169–205174

```
205172 Записывает в pAccelerationStructures значение pAccelerationStructures_
205173 Возвращает *this
```

<a id="sym-1980951"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205177 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetAccelerationStructureNV && VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setPAccelerationStructures(const AccelerationStructureNV * pAccelerationStructures_)
```

AST · строки 205177–205182

```
205180 Записывает в pAccelerationStructures значение pAccelerationStructures_
205181 Возвращает std::move( *this )
```

<a id="sym-1980952"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205186 · function

```
WriteDescriptorSetAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::setAccelerationStructures(ArrayProxyNoTemporaries<const AccelerationStructureNV> const & accelerationStructures_)
```

AST · строки 205186–205191

```
205188 Записывает в accelerationStructureCount значение static_cast<uint32_t>( accelerationStructures_.size() )
205189 Записывает в pAccelerationStructures значение accelerationStructures_.data()
205190 Возвращает *this
```

<a id="sym-1980953"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205195 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV const&() const
```

Границы Ctags · строки 205195–205198

```
205197 Возвращает *reinterpret_cast<const VkWriteDescriptorSetAccelerationStructureNV *>( this )
```

<a id="sym-1980954"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205200 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV&()
```

Границы Ctags · строки 205200–205203

```
205202 Возвращает *reinterpret_cast<VkWriteDescriptorSetAccelerationStructureNV *>( this )
```

<a id="sym-1980955"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205205 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV const*() const
```

Границы Ctags · строки 205205–205208

```
205207 Возвращает reinterpret_cast<const VkWriteDescriptorSetAccelerationStructureNV *>( this )
```

<a id="sym-1980956"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205210 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator VkWriteDescriptorSetAccelerationStructureNV*()
```

Границы Ctags · строки 205210–205213

```
205212 Возвращает reinterpret_cast<VkWriteDescriptorSetAccelerationStructureNV *>( this )
```

<a id="sym-1980957"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205216 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const AccelerationStructureNV * const &> VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructureCount, pAccelerationStructures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205216–205219

```
205218 Возвращает std::tie( sType, pNext, accelerationStructureCount, pAccelerationStructures )
```

<a id="sym-1980958"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205223 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator <=>(WriteDescriptorSetAccelerationStructureNV const &) const
```

Явное объявление · строки 205223–205223

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980959"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205225 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator ==(WriteDescriptorSetAccelerationStructureNV const & rhs) const
```

AST · строки 205225–205233

```
205227 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
205228   Возвращает this->reflect() == rhs.reflect()
205229   Ветка препроцессора — # else
205230     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructureCount == rhs.accelerationStructureCount ) && ( pAccelerationStructures == rhs.pAccelerationStructures )
```

<a id="sym-1980960"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205235 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV::operator !=(WriteDescriptorSetAccelerationStructureNV const & rhs) const
```

AST · строки 205235–205238

```
205237 Возвращает !operator==( rhs )
```

<a id="sym-1980961"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205273 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock(uint32_t dataSize_={},const void * pData_={},const void * pNext_=nullptr)
```

AST · строки 205273–205278

```
205274 Инициализирует — : pNext{ pNext_ } , dataSize{ dataSize_ } , pData{ pData_ }
205277 Пустое тело функции.
```

<a id="sym-1980962"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205280 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock(WriteDescriptorSetInlineUniformBlock const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980963"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205282 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock(VkWriteDescriptorSetInlineUniformBlock const & rhs)
```

AST · строки 205282–205285

```
205283 Инициализирует — : WriteDescriptorSetInlineUniformBlock( *reinterpret_cast<WriteDescriptorSetInlineUniformBlock const *>( &rhs ) )
205284 Пустое тело функции.
```

<a id="sym-1980964"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205289 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::WriteDescriptorSetInlineUniformBlock(ArrayProxyNoTemporaries<const T> const & data_,const void * pNext_=nullptr)
```

AST · строки 205289–205292

```
205290 Инициализирует — : pNext( pNext_ ), dataSize( static_cast<uint32_t>( data_.size() * sizeof( T ) ) ), pData( data_.data() )
205291 Пустое тело функции.
```

<a id="sym-1980965"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205295 · prototype

```
WriteDescriptorSetInlineUniformBlock & VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator =(WriteDescriptorSetInlineUniformBlock const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980966"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205298 · function

```
WriteDescriptorSetInlineUniformBlock & VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator =(VkWriteDescriptorSetInlineUniformBlock const & rhs)
```

Границы Ctags · строки 205298–205302

```
205300 Записывает в *this значение *reinterpret_cast<WriteDescriptorSetInlineUniformBlock const *>( &rhs )
205301 Возвращает *this
```

<a id="sym-1980967"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205305 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetInlineUniformBlock & VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPNext(const void * pNext_)
```

Границы Ctags · строки 205305–205309

```
205307 Записывает в pNext значение pNext_
205308 Возвращает *this
```

<a id="sym-1980968"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205311 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetInlineUniformBlock && VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPNext(const void * pNext_)
```

Границы Ctags · строки 205311–205315

```
205313 Записывает в pNext значение pNext_
205314 Возвращает std::move( *this )
```

<a id="sym-1980969"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205317 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetInlineUniformBlock & VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setDataSize(uint32_t dataSize_)
```

Границы Ctags · строки 205317–205321

```
205319 Записывает в dataSize значение dataSize_
205320 Возвращает *this
```

<a id="sym-1980970"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205323 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetInlineUniformBlock && VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setDataSize(uint32_t dataSize_)
```

Границы Ctags · строки 205323–205327

```
205325 Записывает в dataSize значение dataSize_
205326 Возвращает std::move( *this )
```

<a id="sym-1980971"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205329 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetInlineUniformBlock & VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPData(const void * pData_)
```

Границы Ctags · строки 205329–205333

```
205331 Записывает в pData значение pData_
205332 Возвращает *this
```

<a id="sym-1980972"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205335 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetInlineUniformBlock && VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setPData(const void * pData_)
```

Границы Ctags · строки 205335–205339

```
205337 Записывает в pData значение pData_
205338 Возвращает std::move( *this )
```

<a id="sym-1980973"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205343 · function

```
WriteDescriptorSetInlineUniformBlock & VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::setData(ArrayProxyNoTemporaries<const T> const & data_)
```

Границы Ctags · строки 205343–205348

```
205345 Записывает в dataSize значение static_cast<uint32_t>( data_.size() * sizeof( T ) )
205346 Записывает в pData значение data_.data()
205347 Возвращает *this
```

<a id="sym-1980974"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205352 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock const&() const
```

Границы Ctags · строки 205352–205355

```
205354 Возвращает *reinterpret_cast<const VkWriteDescriptorSetInlineUniformBlock *>( this )
```

<a id="sym-1980975"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205357 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock&()
```

Границы Ctags · строки 205357–205360

```
205359 Возвращает *reinterpret_cast<VkWriteDescriptorSetInlineUniformBlock *>( this )
```

<a id="sym-1980976"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205362 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock const*() const
```

Границы Ctags · строки 205362–205365

```
205364 Возвращает reinterpret_cast<const VkWriteDescriptorSetInlineUniformBlock *>( this )
```

<a id="sym-1980977"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205367 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator VkWriteDescriptorSetInlineUniformBlock*()
```

Границы Ctags · строки 205367–205370

```
205369 Возвращает reinterpret_cast<VkWriteDescriptorSetInlineUniformBlock *>( this )
```

<a id="sym-1980978"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205373 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const void * const &> VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dataSize, pData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205373–205376

```
205375 Возвращает std::tie( sType, pNext, dataSize, pData )
```

<a id="sym-1980979"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205380 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator <=>(WriteDescriptorSetInlineUniformBlock const &) const
```

Явное объявление · строки 205380–205380

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1980980"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205382 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator ==(WriteDescriptorSetInlineUniformBlock const & rhs) const
```

AST · строки 205382–205389

```
205384 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
205385   Возвращает this->reflect() == rhs.reflect()
205386   Ветка препроцессора — # else
205387     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dataSize == rhs.dataSize ) && ( pData == rhs.pData )
```

<a id="sym-1980981"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205391 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock::operator !=(WriteDescriptorSetInlineUniformBlock const & rhs) const
```

AST · строки 205391–205394

```
205393 Возвращает !operator==( rhs )
```

<a id="sym-1980982"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205430 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV(uint32_t accelerationStructureCount_={},const DeviceAddress * pAccelerationStructures_={},void * pNext_=nullptr)
```

Границы Ctags · строки 205430–205437

```
205436 Пустое тело функции.
```

<a id="sym-1980983"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205440 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV(WriteDescriptorSetPartitionedAccelerationStructureNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980984"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205442 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV(VkWriteDescriptorSetPartitionedAccelerationStructureNV const & rhs)
```

AST · строки 205442–205445

```
205443 Инициализирует — : WriteDescriptorSetPartitionedAccelerationStructureNV( *reinterpret_cast<WriteDescriptorSetPartitionedAccelerationStructureNV const *>( &rhs ) )
205444 Пустое тело функции.
```

<a id="sym-1980985"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205448 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::WriteDescriptorSetPartitionedAccelerationStructureNV(ArrayProxyNoTemporaries<const DeviceAddress> const & accelerationStructures_,void * pNext_=nullptr)
```

AST · строки 205448–205454

```
205450 Инициализирует — : pNext( pNext_ ) , accelerationStructureCount( static_cast<uint32_t>( accelerationStructures_.size() ) ) , pAccelerationStructures( accelerationStructures_.data() )
205453 Пустое тело функции.
```

<a id="sym-1980986"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205458 · prototype

```
WriteDescriptorSetPartitionedAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator =(WriteDescriptorSetPartitionedAccelerationStructureNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1980987"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205461 · function

```
WriteDescriptorSetPartitionedAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator =(VkWriteDescriptorSetPartitionedAccelerationStructureNV const & rhs)
```

Границы Ctags · строки 205461–205465

```
205463 Записывает в *this значение *reinterpret_cast<WriteDescriptorSetPartitionedAccelerationStructureNV const *>( &rhs )
205464 Возвращает *this
```

<a id="sym-1980988"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205468 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetPartitionedAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPNext(void * pNext_)
```

Границы Ctags · строки 205468–205472

```
205470 Записывает в pNext значение pNext_
205471 Возвращает *this
```

<a id="sym-1980989"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205474 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetPartitionedAccelerationStructureNV && VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPNext(void * pNext_)
```

Границы Ctags · строки 205474–205478

```
205476 Записывает в pNext значение pNext_
205477 Возвращает std::move( *this )
```

<a id="sym-1980990"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205480 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetPartitionedAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setAccelerationStructureCount(uint32_t accelerationStructureCount_)
```

Границы Ctags · строки 205480–205485

```
205483 Записывает в accelerationStructureCount значение accelerationStructureCount_
205484 Возвращает *this
```

<a id="sym-1980991"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205487 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetPartitionedAccelerationStructureNV && VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setAccelerationStructureCount(uint32_t accelerationStructureCount_)
```

Границы Ctags · строки 205487–205492

```
205490 Записывает в accelerationStructureCount значение accelerationStructureCount_
205491 Возвращает std::move( *this )
```

<a id="sym-1980992"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205495 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetPartitionedAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPAccelerationStructures(const DeviceAddress * pAccelerationStructures_)
```

AST · строки 205495–205500

```
205498 Записывает в pAccelerationStructures значение pAccelerationStructures_
205499 Возвращает *this
```

<a id="sym-1980993"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205503 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSetPartitionedAccelerationStructureNV && VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setPAccelerationStructures(const DeviceAddress * pAccelerationStructures_)
```

AST · строки 205503–205508

```
205506 Записывает в pAccelerationStructures значение pAccelerationStructures_
205507 Возвращает std::move( *this )
```

<a id="sym-1980994"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setAccelerationStructures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205512 · function

```
WriteDescriptorSetPartitionedAccelerationStructureNV & VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::setAccelerationStructures(ArrayProxyNoTemporaries<const DeviceAddress> const & accelerationStructures_)
```

AST · строки 205512–205517

```
205514 Записывает в accelerationStructureCount значение static_cast<uint32_t>( accelerationStructures_.size() )
205515 Записывает в pAccelerationStructures значение accelerationStructures_.data()
205516 Возвращает *this
```

<a id="sym-1980995"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205521 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV const&() const
```

Границы Ctags · строки 205521–205524

```
205523 Возвращает *reinterpret_cast<const VkWriteDescriptorSetPartitionedAccelerationStructureNV *>( this )
```

<a id="sym-1980996"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205526 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV&()
```

Границы Ctags · строки 205526–205529

```
205528 Возвращает *reinterpret_cast<VkWriteDescriptorSetPartitionedAccelerationStructureNV *>( this )
```

<a id="sym-1980997"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205531 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV const*() const
```

Границы Ctags · строки 205531–205534

```
205533 Возвращает reinterpret_cast<const VkWriteDescriptorSetPartitionedAccelerationStructureNV *>( this )
```

<a id="sym-1980998"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205536 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator VkWriteDescriptorSetPartitionedAccelerationStructureNV*()
```

Границы Ctags · строки 205536–205539

```
205538 Возвращает reinterpret_cast<VkWriteDescriptorSetPartitionedAccelerationStructureNV *>( this )
```

<a id="sym-1980999"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205542 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,const DeviceAddress * const &> VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructureCount, pAccelerationStructures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205542–205545

```
205544 Возвращает std::tie( sType, pNext, accelerationStructureCount, pAccelerationStructures )
```

<a id="sym-1981000"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 205549 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV::operator <=>(WriteDescriptorSetPartitionedAccelerationStructureNV const &) const
```

Явное объявление · строки 205549–205549

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

