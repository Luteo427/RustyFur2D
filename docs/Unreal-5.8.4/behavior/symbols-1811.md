# Записи 1810001–1811000

[По модулям](README.md) · [Предыдущий том](symbols-1810.md) · [Следующий том](symbols-1812.md)

<a id="sym-1810001"></a>

## faiss::max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 637 · function

```
simd16uint16 faiss::max(const simd16uint16 & av,const simd16uint16 & bv)
```

AST · строки 637–640

```
638 Возвращает simd16uint16{ detail::simdlib::binary_func(av.data, bv.data).call<&vmaxq_u16>()}
```

<a id="sym-1810002"></a>

## faiss::combine2x2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 645 · function

```
simd16uint16 faiss::combine2x2(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 645–649

```
646 Возвращает simd16uint16{uint16x8x2_t{ vaddq_u16(a.data.val[0], a.data.val[1]), vaddq_u16(b.data.val[0], b.data.val[1])}}
```

<a id="sym-1810003"></a>

## faiss::cmp_ge32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 653 · function

```
uint32_t faiss::cmp_ge32(const simd16uint16 & d0,const simd16uint16 & d1,const simd16uint16 & thr)
```

AST · строки 653–658

```
657 Возвращает detail::simdlib::cmp_xe32<&vcgeq_u16>(d0.data, d1.data, thr.data)
```

<a id="sym-1810004"></a>

## faiss::cmp_le32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 660 · function

```
uint32_t faiss::cmp_le32(const simd16uint16 & d0,const simd16uint16 & d1,const simd16uint16 & thr)
```

AST · строки 660–665

```
664 Возвращает detail::simdlib::cmp_xe32<&vcleq_u16>(d0.data, d1.data, thr.data)
```

<a id="sym-1810005"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 668 · function

```
simd16uint16 faiss::hadd(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 668–671

```
669 Возвращает simd16uint16{ detail::simdlib::binary_func(a.data, b.data).call<&vpaddq_u16>()}
```

<a id="sym-1810006"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 684 · function

```
void faiss::cmplt_min_max_fast(const simd16uint16 candidateValues,const simd16uint16 candidateIndices,const simd16uint16 currentValues,const simd16uint16 currentIndices,simd16uint16 & minValues,simd16uint16 & minIndices,simd16uint16 & maxValues,simd16uint16 & maxIndices)
```

AST · строки 684–719

```
693 Объявляет — const uint16x8x2_t comparison = detail::simdlib::binary_func( candidateValues.data, currentValues.data) .call<&vcltq_u16>();
698 Записывает в minValues значение min(candidateValues, currentValues)
699 Записывает в minIndices.data значение uint16x8x2_t{ vbslq_u16( comparison.val[0], candidateIndices.data.val[0], currentIndices.data.val[0]), vbslq_u16( comparison.val[1], candidateIndices.data.val[1], currentIndices.data.val[1])}
709 Записывает в maxValues значение max(candidateValues, currentValues)
710 Записывает в maxIndices.data значение uint16x8x2_t{ vbslq_u16( comparison.val[0], currentIndices.data.val[0], candidateIndices.data.val[0]), vbslq_u16( comparison.val[1], currentIndices.data.val[1], candidateIndices.data.val[1])}
```

<a id="sym-1810007"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 725 · prototype

```
faiss::simd32uint8::simd32uint8()
```

Явное объявление · строки 725–725

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1810008"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 727 · function

```
faiss::simd32uint8::simd32uint8(int x)
```

AST · строки 727–727

```
727 Инициализирует — : data{vdupq_n_u8(x), vdupq_n_u8(x)}
727 Пустое тело функции.
```

<a id="sym-1810009"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 729 · function

```
faiss::simd32uint8::simd32uint8(uint8_t x)
```

AST · строки 729–729

```
729 Инициализирует — : data{vdupq_n_u8(x), vdupq_n_u8(x)}
729 Пустое тело функции.
```

<a id="sym-1810010"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 731 · function

```
faiss::simd32uint8::simd32uint8(const uint8x16x2_t & v)
```

AST · строки 731–731

```
731 Инициализирует — : data{v}
731 Пустое тело функции.
```

<a id="sym-1810011"></a>

## faiss::simd32uint8::create

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 766 · function

```
simd32uint8 faiss::simd32uint8::create()
```

AST · строки 766–772

```
767 Объявляет — constexpr uint8_t ds[32] = {_0, _1, _2, _3, _4, _5, _6, _7, _8, _9, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _30, _31};
771 Возвращает simd32uint8{ds}
```

<a id="sym-1810012"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 779 · function

```
faiss::simd32uint8::simd32uint8(const T & x)
```

AST · строки 779–780

```
780 Инициализирует — : data{detail::simdlib::reinterpret_u8(x.data)}
780 Пустое тело функции.
```

<a id="sym-1810013"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 782 · function

```
faiss::simd32uint8::simd32uint8(const uint8_t * x)
```

AST · строки 782–783

```
783 Инициализирует — : data{vld1q_u8(x), vld1q_u8(x + 16)}
783 Пустое тело функции.
```

<a id="sym-1810014"></a>

## faiss::simd32uint8::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 785 · function

```
void faiss::simd32uint8::clear()
```

AST · строки 785–788

```
786 Вызывает detail::simdlib::set1(data, static_cast<uint8_t>(0)) .call<&detail::simdlib::vdupq_n_u8>()
```

<a id="sym-1810015"></a>

## faiss::simd32uint8::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 790 · function

```
void faiss::simd32uint8::storeu(uint8_t * ptr) const
```

AST · строки 790–793

```
791 Вызывает vst1q_u8(ptr, data.val[0])
792 Вызывает vst1q_u8(ptr + 16, data.val[1])
```

<a id="sym-1810016"></a>

## faiss::simd32uint8::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 795 · function

```
void faiss::simd32uint8::loadu(const uint8_t * ptr)
```

AST · строки 795–798

```
796 Записывает в data.val[0] значение vld1q_u8(ptr)
797 Записывает в data.val[1] значение vld1q_u8(ptr + 16)
```

<a id="sym-1810017"></a>

## faiss::simd32uint8::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 800 · function

```
void faiss::simd32uint8::store(uint8_t * ptr) const
```

Передаёт управление storeu с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 800–802

```
801 Вызывает storeu(ptr)
```

<a id="sym-1810018"></a>

## faiss::simd32uint8::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 804 · function

```
void faiss::simd32uint8::bin(char bits[257]) const
```

AST · строки 804–811

```
805 Объявляет — uint8_t bytes[32];
806 Вызывает store(bytes)
807 Вызывает detail::simdlib::bin( const_cast<const char (&)[32]>( reinterpret_cast<char (&)[32]>(bytes)), bits)
```

<a id="sym-1810019"></a>

## faiss::simd32uint8::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 813 · function

```
std::string faiss::simd32uint8::bin() const
```

Возвращает результат detail::simdlib::bin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–815

```
814 Возвращает detail::simdlib::bin(*this)
```

<a id="sym-1810020"></a>

## faiss::simd32uint8::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 817 · function

```
std::string faiss::simd32uint8::elements_to_string(const char * fmt) const
```

AST · строки 817–819

```
818 Возвращает detail::simdlib::elements_to_string<uint8_t, 32u>(fmt, *this)
```

<a id="sym-1810021"></a>

## faiss::simd32uint8::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 821 · function

```
std::string faiss::simd32uint8::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–823

```
822 Возвращает elements_to_string("%02x,")
```

<a id="sym-1810022"></a>

## faiss::simd32uint8::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 825 · function

```
std::string faiss::simd32uint8::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–827

```
826 Возвращает elements_to_string("%3d,")
```

<a id="sym-1810023"></a>

## faiss::simd32uint8::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 829 · function

```
void faiss::simd32uint8::set1(uint8_t x)
```

AST · строки 829–831

```
830 Вызывает detail::simdlib::set1(data, x).call<&detail::simdlib::vdupq_n_u8>()
```

<a id="sym-1810024"></a>

## faiss::simd32uint8::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 838 · function

```
simd32uint8 faiss::simd32uint8::operator &(const T & other) const
```

AST · строки 838–843

```
839 Возвращает simd32uint8{ detail::simdlib::binary_func( data, detail::simdlib::reinterpret_u8(other.data)) .template call<&vandq_u8>()}
```

<a id="sym-1810025"></a>

## faiss::simd32uint8::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 845 · function

```
simd32uint8 faiss::simd32uint8::operator +(const simd32uint8 & other) const
```

AST · строки 845–848

```
846 Возвращает simd32uint8{detail::simdlib::binary_func(data, other.data) .call<&vaddq_u8>()}
```

<a id="sym-1810026"></a>

## faiss::simd32uint8::lookup_2_lanes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 851 · function

```
simd32uint8 faiss::simd32uint8::lookup_2_lanes(const simd32uint8 & idx) const
```

AST · строки 851–854

```
852 Возвращает simd32uint8{detail::simdlib::binary_func(data, idx.data) .call<&vqtbl1q_u8>()}
```

<a id="sym-1810027"></a>

## faiss::simd32uint8::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 856 · function

```
simd32uint8 faiss::simd32uint8::operator +=(const simd32uint8 & other)
```

AST · строки 856–859

```
857 Записывает в *this значение *this + other
858 Возвращает *this
```

<a id="sym-1810028"></a>

## faiss::simd32uint8::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 862 · function

```
uint8_t faiss::simd32uint8::operator [](int i) const
```

AST · строки 862–867

```
863 Объявляет — uint8_t tab[16];
864 Объявляет — const bool high = i >= 16;
865 Вызывает vst1q_u8(tab, data.val[high])
866 Возвращает tab[i - high * 16]
```

<a id="sym-1810029"></a>

## faiss::simd32uint8::is_same_as

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 871 · function

```
bool faiss::simd32uint8::is_same_as(T other) const
```

AST · строки 871–877

```
872 Объявляет — const auto o = detail::simdlib::reinterpret_u8(other.data);
873 Объявляет — const auto equals = detail::simdlib::binary_func(data, o) .template call<&vceqq_u8>();
875 Объявляет — const auto equal = vandq_u8(equals.val[0], equals.val[1]);
876 Возвращает vminvq_u8(equal) == 0xffu
```

<a id="sym-1810030"></a>

## faiss::uint16_to_uint8_saturate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 882 · function

```
simd32uint8 faiss::uint16_to_uint8_saturate(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 882–888

```
885 Возвращает simd32uint8{uint8x16x2_t{ vqmovn_high_u16(vqmovn_u16(a.data.val[0]), b.data.val[0]), vqmovn_high_u16(vqmovn_u16(a.data.val[1]), b.data.val[1])}}
```

<a id="sym-1810031"></a>

## faiss::get_MSBs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 891 · function

```
uint32_t faiss::get_MSBs(const simd32uint8 & a)
```

AST · строки 891–895

```
892 Объявляет — using detail::simdlib::vmovmask_u8;
893 Возвращает vmovmask_u8(a.data.val[0]) | static_cast<uint32_t>(vmovmask_u8(a.data.val[1])) << 16u
```

<a id="sym-1810032"></a>

## faiss::blendv

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 898 · function

```
simd32uint8 faiss::blendv(const simd32uint8 & a,const simd32uint8 & b,const simd32uint8 & mask)
```

AST · строки 898–909

```
902 Объявляет — const auto msb = vdupq_n_u8(0x80);
903 Объявляет — const uint8x16x2_t msb_mask = { vtstq_u8(mask.data.val[0], msb), vtstq_u8(mask.data.val[1], msb)};
905 Объявляет — const uint8x16x2_t selected = { vbslq_u8(msb_mask.val[0], b.data.val[0], a.data.val[0]), vbslq_u8(msb_mask.val[1], b.data.val[1], a.data.val[1])};
908 Возвращает simd32uint8{selected}
```

<a id="sym-1810033"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 915 · prototype

```
faiss::simd8uint32::simd8uint32()
```

Явное объявление · строки 915–915

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1810034"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 917 · function

```
faiss::simd8uint32::simd8uint32(uint32_t x)
```

AST · строки 917–917

```
917 Инициализирует — : data{vdupq_n_u32(x), vdupq_n_u32(x)}
917 Пустое тело функции.
```

<a id="sym-1810035"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 919 · function

```
faiss::simd8uint32::simd8uint32(const uint32x4x2_t & v)
```

AST · строки 919–919

```
919 Инициализирует — : data{v}
919 Пустое тело функции.
```

<a id="sym-1810036"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 926 · function

```
faiss::simd8uint32::simd8uint32(const T & x)
```

AST · строки 926–927

```
927 Инициализирует — : data{detail::simdlib::reinterpret_u32(x.data)}
927 Пустое тело функции.
```

<a id="sym-1810037"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 929 · function

```
faiss::simd8uint32::simd8uint32(const uint8_t * x)
```

AST · строки 929–929

```
929 Инициализирует — : simd8uint32(simd32uint8(x))
929 Пустое тело функции.
```

<a id="sym-1810038"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 931 · function

```
faiss::simd8uint32::simd8uint32(uint32_t u0,uint32_t u1,uint32_t u2,uint32_t u3,uint32_t u4,uint32_t u5,uint32_t u6,uint32_t u7)
```

AST · строки 931–943

```
940 Объявляет — uint32_t temp[8] = {u0, u1, u2, u3, u4, u5, u6, u7};
941 Записывает в data.val[0] значение vld1q_u32(temp)
942 Записывает в data.val[1] значение vld1q_u32(temp + 4)
```

<a id="sym-1810039"></a>

## faiss::simd8uint32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 945 · function

```
simd8uint32 faiss::simd8uint32::operator +(simd8uint32 other) const
```

AST · строки 945–948

```
946 Возвращает simd8uint32{detail::simdlib::binary_func(data, other.data) .call<&vaddq_u32>()}
```

<a id="sym-1810040"></a>

## faiss::simd8uint32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 950 · function

```
simd8uint32 faiss::simd8uint32::operator -(simd8uint32 other) const
```

AST · строки 950–953

```
951 Возвращает simd8uint32{detail::simdlib::binary_func(data, other.data) .call<&vsubq_u32>()}
```

<a id="sym-1810041"></a>

## faiss::simd8uint32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 955 · function

```
simd8uint32 & faiss::simd8uint32::operator +=(const simd8uint32 & other)
```

Границы Ctags · строки 955–959

```
956 Записывает в data.val[0] значение vaddq_u32(data.val[0], other.data.val[0])
957 Записывает в data.val[1] значение vaddq_u32(data.val[1], other.data.val[1])
958 Возвращает *this
```

<a id="sym-1810042"></a>

## faiss::simd8uint32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 961 · function

```
simd8uint32 faiss::simd8uint32::operator ==(simd8uint32 other) const
```

AST · строки 961–964

```
962 Возвращает simd8uint32{detail::simdlib::binary_func(data, other.data) .call<&vceqq_u32>()}
```

<a id="sym-1810043"></a>

## faiss::simd8uint32::operator ~

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 966 · function

```
simd8uint32 faiss::simd8uint32::operator ~() const
```

AST · строки 966–969

```
967 Возвращает simd8uint32{ detail::simdlib::unary_func(data).call<&vmvnq_u32>()}
```

<a id="sym-1810044"></a>

## faiss::simd8uint32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 971 · function

```
simd8uint32 faiss::simd8uint32::operator !=(simd8uint32 other) const
```

AST · строки 971–973

```
972 Возвращает ~(*this == other)
```

<a id="sym-1810045"></a>

## faiss::simd8uint32::is_same_as

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 977 · function

```
bool faiss::simd8uint32::is_same_as(T other) const
```

AST · строки 977–983

```
978 Объявляет — const auto o = detail::simdlib::reinterpret_u32(other.data);
979 Объявляет — const auto equals = detail::simdlib::binary_func(data, o) .template call<&vceqq_u32>();
981 Объявляет — const auto equal = vandq_u32(equals.val[0], equals.val[1]);
982 Возвращает vminvq_u32(equal) == 0xffffffffu
```

<a id="sym-1810046"></a>

## faiss::simd8uint32::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 985 · function

```
void faiss::simd8uint32::clear()
```

AST · строки 985–988

```
986 Вызывает detail::simdlib::set1(data, static_cast<uint32_t>(0)) .call<&vdupq_n_u32>()
```

<a id="sym-1810047"></a>

## faiss::simd8uint32::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 990 · function

```
void faiss::simd8uint32::storeu(uint32_t * ptr) const
```

AST · строки 990–993

```
991 Вызывает vst1q_u32(ptr, data.val[0])
992 Вызывает vst1q_u32(ptr + 4, data.val[1])
```

<a id="sym-1810048"></a>

## faiss::simd8uint32::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 995 · function

```
void faiss::simd8uint32::loadu(const uint32_t * ptr)
```

AST · строки 995–998

```
996 Записывает в data.val[0] значение vld1q_u32(ptr)
997 Записывает в data.val[1] значение vld1q_u32(ptr + 4)
```

<a id="sym-1810049"></a>

## faiss::simd8uint32::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1000 · function

```
void faiss::simd8uint32::store(uint32_t * ptr) const
```

Передаёт управление storeu с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 1000–1002

```
1001 Вызывает storeu(ptr)
```

<a id="sym-1810050"></a>

## faiss::simd8uint32::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1004 · function

```
void faiss::simd8uint32::bin(char bits[257]) const
```

AST · строки 1004–1006

```
1005 Вызывает detail::simdlib::bin<uint32_t, 8u>(*this, bits)
```

<a id="sym-1810051"></a>

## faiss::simd8uint32::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1008 · function

```
std::string faiss::simd8uint32::bin() const
```

Возвращает результат detail::simdlib::bin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1010

```
1009 Возвращает detail::simdlib::bin(*this)
```

<a id="sym-1810052"></a>

## faiss::simd8uint32::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1012 · function

```
std::string faiss::simd8uint32::elements_to_string(const char * fmt) const
```

AST · строки 1012–1014

```
1013 Возвращает detail::simdlib::elements_to_string<uint32_t, 8u>(fmt, *this)
```

<a id="sym-1810053"></a>

## faiss::simd8uint32::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1016 · function

```
std::string faiss::simd8uint32::hex() const
```

Возвращает результат elements_to_string с аргументами "%08x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1018

```
1017 Возвращает elements_to_string("%08x,")
```

<a id="sym-1810054"></a>

## faiss::simd8uint32::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1020 · function

```
std::string faiss::simd8uint32::dec() const
```

Возвращает результат elements_to_string с аргументами "%10d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1020–1022

```
1021 Возвращает elements_to_string("%10d,")
```

<a id="sym-1810055"></a>

## faiss::simd8uint32::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1024 · function

```
void faiss::simd8uint32::set1(uint32_t x)
```

AST · строки 1024–1026

```
1025 Вызывает detail::simdlib::set1(data, x).call<&vdupq_n_u32>()
```

<a id="sym-1810056"></a>

## faiss::simd8uint32::unzip

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1028 · function

```
simd8uint32 faiss::simd8uint32::unzip() const
```

AST · строки 1028–1032

```
1029 Возвращает simd8uint32{uint32x4x2_t{ vuzp1q_u32(data.val[0], data.val[1]), vuzp2q_u32(data.val[0], data.val[1])}}
```

<a id="sym-1810057"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1046 · function

```
void faiss::cmplt_min_max_fast(const simd8uint32 candidateValues,const simd8uint32 candidateIndices,const simd8uint32 currentValues,const simd8uint32 currentIndices,simd8uint32 & minValues,simd8uint32 & minIndices,simd8uint32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 1046–1085

```
1055 Объявляет — const uint32x4x2_t comparison = detail::simdlib::binary_func( candidateValues.data, currentValues.data) .call<&vcltq_u32>();
1060 Записывает в minValues.data значение detail::simdlib::binary_func( candidateValues.data, currentValues.data) .call<&vminq_u32>()
1063 Записывает в minIndices.data значение uint32x4x2_t{ vbslq_u32( comparison.val[0], candidateIndices.data.val[0], currentIndices.data.val[0]), vbslq_u32( comparison.val[1], candidateIndices.data.val[1], currentIndices.data.val[1])}
1073 Записывает в maxValues.data значение detail::simdlib::binary_func( candidateValues.data, currentValues.data) .call<&vmaxq_u32>()
1076 Записывает в maxIndices.data значение uint32x4x2_t{ vbslq_u32( comparison.val[0], currentIndices.data.val[0], candidateIndices.data.val[0]), vbslq_u32( comparison.val[1], currentIndices.data.val[1], candidateIndices.data.val[1])}
```

<a id="sym-1810058"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1090 · prototype

```
faiss::simd8float32::simd8float32()
```

Явное объявление · строки 1090–1090

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1810059"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1092 · function

```
faiss::simd8float32::simd8float32(float x)
```

AST · строки 1092–1092

```
1092 Инициализирует — : data{vdupq_n_f32(x), vdupq_n_f32(x)}
1092 Пустое тело функции.
```

<a id="sym-1810060"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1094 · function

```
faiss::simd8float32::simd8float32(const float32x4x2_t & v)
```

AST · строки 1094–1094

```
1094 Инициализирует — : data{v}
1094 Пустое тело функции.
```

<a id="sym-1810061"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1101 · function

```
faiss::simd8float32::simd8float32(const T & x)
```

AST · строки 1101–1102

```
1102 Инициализирует — : data{detail::simdlib::reinterpret_f32(x.data)}
1102 Пустое тело функции.
```

<a id="sym-1810062"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1104 · function

```
faiss::simd8float32::simd8float32(const float * x)
```

AST · строки 1104–1105

```
1105 Инициализирует — : data{vld1q_f32(x), vld1q_f32(x + 4)}
1105 Пустое тело функции.
```

<a id="sym-1810063"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1107 · function

```
faiss::simd8float32::simd8float32(float f0,float f1,float f2,float f3,float f4,float f5,float f6,float f7)
```

AST · строки 1107–1119

```
1116 Объявляет — float temp[8] = {f0, f1, f2, f3, f4, f5, f6, f7};
1117 Записывает в data.val[0] значение vld1q_f32(temp)
1118 Записывает в data.val[1] значение vld1q_f32(temp + 4)
```

<a id="sym-1810064"></a>

## faiss::simd8float32::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1121 · function

```
void faiss::simd8float32::clear()
```

AST · строки 1121–1123

```
1122 Вызывает detail::simdlib::set1(data, 0.f).call<&vdupq_n_f32>()
```

<a id="sym-1810065"></a>

## faiss::simd8float32::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1125 · function

```
void faiss::simd8float32::storeu(float * ptr) const
```

AST · строки 1125–1128

```
1126 Вызывает vst1q_f32(ptr, data.val[0])
1127 Вызывает vst1q_f32(ptr + 4, data.val[1])
```

<a id="sym-1810066"></a>

## faiss::simd8float32::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1130 · function

```
void faiss::simd8float32::loadu(const float * ptr)
```

AST · строки 1130–1133

```
1131 Записывает в data.val[0] значение vld1q_f32(ptr)
1132 Записывает в data.val[1] значение vld1q_f32(ptr + 4)
```

<a id="sym-1810067"></a>

## faiss::simd8float32::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1135 · function

```
void faiss::simd8float32::store(float * ptr) const
```

Передаёт управление storeu с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 1135–1137

```
1136 Вызывает storeu(ptr)
```

<a id="sym-1810068"></a>

## faiss::simd8float32::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1139 · function

```
void faiss::simd8float32::bin(char bits[257]) const
```

AST · строки 1139–1141

```
1140 Вызывает detail::simdlib::bin<float, 8u>(*this, bits)
```

<a id="sym-1810069"></a>

## faiss::simd8float32::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1143 · function

```
std::string faiss::simd8float32::bin() const
```

Возвращает результат detail::simdlib::bin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1145

```
1144 Возвращает detail::simdlib::bin(*this)
```

<a id="sym-1810070"></a>

## faiss::simd8float32::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1147 · function

```
simd8float32 faiss::simd8float32::operator *(const simd8float32 & other) const
```

AST · строки 1147–1150

```
1148 Возвращает simd8float32{detail::simdlib::binary_func(data, other.data) .call<&vmulq_f32>()}
```

<a id="sym-1810071"></a>

## faiss::simd8float32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1152 · function

```
simd8float32 faiss::simd8float32::operator +(const simd8float32 & other) const
```

AST · строки 1152–1155

```
1153 Возвращает simd8float32{detail::simdlib::binary_func(data, other.data) .call<&vaddq_f32>()}
```

<a id="sym-1810072"></a>

## faiss::simd8float32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1157 · function

```
simd8float32 faiss::simd8float32::operator -(const simd8float32 & other) const
```

AST · строки 1157–1160

```
1158 Возвращает simd8float32{detail::simdlib::binary_func(data, other.data) .call<&vsubq_f32>()}
```

<a id="sym-1810073"></a>

## faiss::simd8float32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1162 · function

```
simd8float32 & faiss::simd8float32::operator +=(const simd8float32 & other)
```

Границы Ctags · строки 1162–1168

```
1165 Записывает в data.val[0] значение vaddq_f32(data.val[0], other.data.val[0])
1166 Записывает в data.val[1] значение vaddq_f32(data.val[1], other.data.val[1])
1167 Возвращает *this
```

<a id="sym-1810074"></a>

## faiss::simd8float32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1170 · function

```
simd8uint32 faiss::simd8float32::operator ==(simd8float32 other) const
```

AST · строки 1170–1174

```
1171 Возвращает simd8uint32{ detail::simdlib::binary_func<::uint32x4x2_t>(data, other.data) .call<&vceqq_f32>()}
```

<a id="sym-1810075"></a>

## faiss::simd8float32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1176 · function

```
simd8uint32 faiss::simd8float32::operator !=(simd8float32 other) const
```

AST · строки 1176–1178

```
1177 Возвращает ~(*this == other)
```

<a id="sym-1810076"></a>

## faiss::simd8float32::is_same_as

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1182 · function

```
bool faiss::simd8float32::is_same_as(T other) const
```

AST · строки 1182–1189

```
1183 Объявляет — const auto o = detail::simdlib::reinterpret_f32(other.data);
1184 Объявляет — const auto equals = detail::simdlib::binary_func<::uint32x4x2_t>(data, o) .template call<&vceqq_f32>();
1187 Объявляет — const auto equal = vandq_u32(equals.val[0], equals.val[1]);
1188 Возвращает vminvq_u32(equal) == 0xffffffffu
```

<a id="sym-1810077"></a>

## faiss::simd8float32::tostring

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1191 · function

```
std::string faiss::simd8float32::tostring() const
```

AST · строки 1191–1193

```
1192 Возвращает detail::simdlib::elements_to_string<float, 8u>("%g,", *this)
```

<a id="sym-1810078"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1197 · function

```
simd8float32 faiss::hadd(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 1197–1200

```
1198 Возвращает simd8float32{ detail::simdlib::binary_func(a.data, b.data).call<&vpaddq_f32>()}
```

<a id="sym-1810079"></a>

## faiss::unpacklo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1202 · function

```
simd8float32 faiss::unpacklo(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 1202–1205

```
1203 Возвращает simd8float32{ detail::simdlib::binary_func(a.data, b.data).call<&vzip1q_f32>()}
```

<a id="sym-1810080"></a>

## faiss::unpackhi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1207 · function

```
simd8float32 faiss::unpackhi(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 1207–1210

```
1208 Возвращает simd8float32{ detail::simdlib::binary_func(a.data, b.data).call<&vzip2q_f32>()}
```

<a id="sym-1810081"></a>

## faiss::fmadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1213 · function

```
simd8float32 faiss::fmadd(const simd8float32 & a,const simd8float32 & b,const simd8float32 & c)
```

AST · строки 1213–1220

```
1217 Возвращает simd8float32{float32x4x2_t{ vfmaq_f32(c.data.val[0], a.data.val[0], b.data.val[0]), vfmaq_f32(c.data.val[1], a.data.val[1], b.data.val[1])}}
```

<a id="sym-1810082"></a>

## faiss::cmplt_and_blend_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1253 · function

```
void faiss::cmplt_and_blend_inplace(const simd8float32 candidateValues,const simd8uint32 candidateIndices,simd8float32 & lowestValues,simd8uint32 & lowestIndices)
```

AST · строки 1253–1280

```
1258 Объявляет — const auto comparison = detail::simdlib::binary_func<::uint32x4x2_t>( candidateValues.data, lowestValues.data) .call<&vcltq_f32>();
1262 Записывает в lowestValues.data значение float32x4x2_t{ vbslq_f32( comparison.val[0], candidateValues.data.val[0], lowestValues.data.val[0]), vbslq_f32( comparison.val[1], candidateValues.data.val[1], lowestValues.data.val[1])}
1271 Записывает в lowestIndices.data значение uint32x4x2_t{ vbslq_u32( comparison.val[0], candidateIndices.data.val[0], lowestIndices.data.val[0]), vbslq_u32( comparison.val[1], candidateIndices.data.val[1], lowestIndices.data.val[1])}
```

<a id="sym-1810083"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1293 · function

```
void faiss::cmplt_min_max_fast(const simd8float32 candidateValues,const simd8uint32 candidateIndices,const simd8float32 currentValues,const simd8uint32 currentIndices,simd8float32 & minValues,simd8uint32 & minIndices,simd8float32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 1293–1332

```
1302 Объявляет — const uint32x4x2_t comparison = detail::simdlib::binary_func<::uint32x4x2_t>( candidateValues.data, currentValues.data) .call<&vcltq_f32>();
1307 Записывает в minValues.data значение detail::simdlib::binary_func( candidateValues.data, currentValues.data) .call<&vminq_f32>()
1310 Записывает в minIndices.data значение uint32x4x2_t{ vbslq_u32( comparison.val[0], candidateIndices.data.val[0], currentIndices.data.val[0]), vbslq_u32( comparison.val[1], candidateIndices.data.val[1], currentIndices.data.val[1])}
1320 Записывает в maxValues.data значение detail::simdlib::binary_func( candidateValues.data, currentValues.data) .call<&vmaxq_f32>()
1323 Записывает в maxIndices.data значение uint32x4x2_t{ vbslq_u32( comparison.val[0], currentIndices.data.val[0], candidateIndices.data.val[0]), vbslq_u32( comparison.val[1], currentIndices.data.val[1], candidateIndices.data.val[1])}
```

<a id="sym-1810084"></a>

## faiss::__anon602057960211::geteven

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1337 · function

```
simd8float32 faiss::__anon602057960211::geteven(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 1337–1340

```
1338 Возвращает simd8float32{ detail::simdlib::binary_func(a.data, b.data).call<&vuzp1q_f32>()}
```

<a id="sym-1810085"></a>

## faiss::__anon602057960211::getodd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1343 · function

```
simd8float32 faiss::__anon602057960211::getodd(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 1343–1346

```
1344 Возвращает simd8float32{ detail::simdlib::binary_func(a.data, b.data).call<&vuzp2q_f32>()}
```

<a id="sym-1810086"></a>

## faiss::__anon602057960211::getlow128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1350 · function

```
simd8float32 faiss::__anon602057960211::getlow128(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 1350–1352

```
1351 Возвращает simd8float32{float32x4x2_t{a.data.val[0], b.data.val[0]}}
```

<a id="sym-1810087"></a>

## faiss::__anon602057960211::gethigh128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 1354 · function

```
simd8float32 faiss::__anon602057960211::gethigh128(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 1354–1356

```
1355 Возвращает simd8float32{float32x4x2_t{a.data.val[1], b.data.val[1]}}
```

<a id="sym-1810088"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 25 · function

```
faiss::simd256bit::simd256bit()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1810089"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 27 · function

```
faiss::simd256bit::simd256bit(const void * x)
```

Передаёт управление memcpy с аргументами u8, x, 32. Сам вызов записан как отдельная инструкция.

AST · строки 27–29

```
28 Вызывает memcpy(u8, x, 32)
```

<a id="sym-1810090"></a>

## faiss::simd256bit::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 31 · function

```
void faiss::simd256bit::clear()
```

Передаёт управление memset с аргументами u8, 0, 32. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает memset(u8, 0, 32)
```

<a id="sym-1810091"></a>

## faiss::simd256bit::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 35 · function

```
void faiss::simd256bit::storeu(void * ptr) const
```

Передаёт управление memcpy с аргументами ptr, u8, 32. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает memcpy(ptr, u8, 32)
```

<a id="sym-1810092"></a>

## faiss::simd256bit::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 39 · function

```
void faiss::simd256bit::loadu(const void * ptr)
```

Передаёт управление memcpy с аргументами u8, ptr, 32. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает memcpy(u8, ptr, 32)
```

<a id="sym-1810093"></a>

## faiss::simd256bit::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 43 · function

```
void faiss::simd256bit::store(void * ptr) const
```

Передаёт управление storeu с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
44 Вызывает storeu(ptr)
```

<a id="sym-1810094"></a>

## faiss::simd256bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 47 · function

```
void faiss::simd256bit::bin(char bits[257]) const
```

AST · строки 47–53

```
48 Объявляет — const char* bytes = (char*)this->u8;
49 Цикл — for (int i = 0; i < 256; i++)
50   Записывает в bits[i] значение '0' + ((bytes[i / 8] >> (i % 8)) & 1)
52 Записывает в bits[256] значение 0
```

<a id="sym-1810095"></a>

## faiss::simd256bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 55 · function

```
std::string faiss::simd256bit::bin() const
```

AST · строки 55–59

```
56 Объявляет — char bits[257];
57 Вызывает bin(bits)
58 Возвращает std::string(bits)
```

<a id="sym-1810096"></a>

## faiss::simd256bit::is_same_as

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 62 · function

```
bool faiss::simd256bit::is_same_as(simd256bit other) const
```

AST · строки 62–70

```
63 Цикл — for (size_t i = 0; i < 8; i++)
64   Если (u32[i] != other.u32[i])
65     Возвращает false
69 Возвращает true
```

<a id="sym-1810097"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 75 · function

```
faiss::simd16uint16::simd16uint16()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1810098"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 77 · function

```
faiss::simd16uint16::simd16uint16(int x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 77–79

```
78 Вызывает set1(x)
```

<a id="sym-1810099"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 81 · function

```
faiss::simd16uint16::simd16uint16(uint16_t x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 81–83

```
82 Вызывает set1(x)
```

<a id="sym-1810100"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 85 · function

```
faiss::simd16uint16::simd16uint16(const simd256bit & x)
```

AST · строки 85–85

```
85 Инициализирует — : simd256bit(x)
85 Пустое тело функции.
```

<a id="sym-1810101"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 87 · function

```
faiss::simd16uint16::simd16uint16(const uint16_t * x)
```

AST · строки 87–87

```
87 Инициализирует — : simd256bit((const void*)x)
87 Пустое тело функции.
```

<a id="sym-1810102"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 89 · function

```
faiss::simd16uint16::simd16uint16(uint16_t u0,uint16_t u1,uint16_t u2,uint16_t u3,uint16_t u4,uint16_t u5,uint16_t u6,uint16_t u7,uint16_t u8,uint16_t u9,uint16_t u10,uint16_t u11,uint16_t u12,uint16_t u13,uint16_t u14,uint16_t u15)
```

AST · строки 89–122

```
106 Записывает в this->u16[0] значение u0
107 Записывает в this->u16[1] значение u1
108 Записывает в this->u16[2] значение u2
109 Записывает в this->u16[3] значение u3
110 Записывает в this->u16[4] значение u4
111 Записывает в this->u16[5] значение u5
112 Записывает в this->u16[6] значение u6
113 Записывает в this->u16[7] значение u7
114 Записывает в this->u16[8] значение u8
115 Записывает в this->u16[9] значение u9
116 Записывает в this->u16[10] значение u10
117 Записывает в this->u16[11] значение u11
118 Записывает в this->u16[12] значение u12
119 Записывает в this->u16[13] значение u13
120 Записывает в this->u16[14] значение u14
121 Записывает в this->u16[15] значение u15
```

<a id="sym-1810103"></a>

## faiss::simd16uint16::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 124 · function

```
std::string faiss::simd16uint16::elements_to_string(const char * fmt) const
```

AST · строки 124–132

```
125 Объявляет — char res[1000], *ptr = res;
126 Цикл — for (int i = 0; i < 16; i++)
127   Обновляет ptr операцией += с sprintf(ptr, fmt, u16[i])
130 Записывает в ptr[-1] значение 0
131 Возвращает std::string(res)
```

<a id="sym-1810104"></a>

## faiss::simd16uint16::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 134 · function

```
std::string faiss::simd16uint16::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает elements_to_string("%02x,")
```

<a id="sym-1810105"></a>

## faiss::simd16uint16::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 138 · function

```
std::string faiss::simd16uint16::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает elements_to_string("%3d,")
```

<a id="sym-1810106"></a>

## faiss::simd16uint16::unary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 143 · function

```
simd16uint16 faiss::simd16uint16::unary_func(const simd16uint16 & a,F && f)
```

AST · строки 143–149

```
144 Объявляет — simd16uint16 c;
145 Цикл — for (int j = 0; j < 16; j++)
146   Записывает в c.u16[j] значение f(a.u16[j])
148 Возвращает c
```

<a id="sym-1810107"></a>

## faiss::simd16uint16::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 152 · function

```
simd16uint16 faiss::simd16uint16::binary_func(const simd16uint16 & a,const simd16uint16 & b,F && f)
```

AST · строки 152–161

```
156 Объявляет — simd16uint16 c;
157 Цикл — for (int j = 0; j < 16; j++)
158   Записывает в c.u16[j] значение f(a.u16[j], b.u16[j])
160 Возвращает c
```

<a id="sym-1810108"></a>

## faiss::simd16uint16::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 163 · function

```
void faiss::simd16uint16::set1(uint16_t x)
```

AST · строки 163–167

```
164 Цикл — for (int i = 0; i < 16; i++)
165   Записывает в u16[i] значение x
```

<a id="sym-1810109"></a>

## faiss::simd16uint16::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 169 · function

```
simd16uint16 faiss::simd16uint16::operator *(const simd16uint16 & other) const
```

AST · строки 169–172

```
170 Возвращает binary_func( *this, other, [](uint16_t a, uint16_t b) { return a * b; })
```

<a id="sym-1810110"></a>

## faiss::simd16uint16::operator *::__anon16d0b9f30202

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 171 · function

```
faiss::simd16uint16::operator *::__anon16d0b9f30202(uint16_t a, uint16_t b)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает a * b
```

<a id="sym-1810111"></a>

## faiss::simd16uint16::operator >>

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 175 · function

```
simd16uint16 faiss::simd16uint16::operator >>(const int shift) const
```

AST · строки 175–177

```
176 Возвращает unary_func(*this, [shift](uint16_t a) { return a >> shift; })
```

<a id="sym-1810112"></a>

## faiss::simd16uint16::operator >>::__anon16d0b9f30302

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 176 · function

```
faiss::simd16uint16::operator >>::__anon16d0b9f30302(uint16_t a)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [shift]
176 Возвращает a >> shift
```

<a id="sym-1810113"></a>

## faiss::simd16uint16::operator <<

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 180 · function

```
simd16uint16 faiss::simd16uint16::operator <<(const int shift) const
```

AST · строки 180–182

```
181 Возвращает unary_func(*this, [shift](uint16_t a) { return a << shift; })
```

<a id="sym-1810114"></a>

## faiss::simd16uint16::operator <<::__anon16d0b9f30402

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 181 · function

```
faiss::simd16uint16::operator <<::__anon16d0b9f30402(uint16_t a)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [shift]
181 Возвращает a << shift
```

<a id="sym-1810115"></a>

## faiss::simd16uint16::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 184 · function

```
simd16uint16 faiss::simd16uint16::operator +=(const simd16uint16 & other)
```

AST · строки 184–187

```
185 Записывает в *this значение *this + other
186 Возвращает *this
```

<a id="sym-1810116"></a>

## faiss::simd16uint16::operator -=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 189 · function

```
simd16uint16 faiss::simd16uint16::operator -=(const simd16uint16 & other)
```

AST · строки 189–192

```
190 Записывает в *this значение *this - other
191 Возвращает *this
```

<a id="sym-1810117"></a>

## faiss::simd16uint16::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 194 · function

```
simd16uint16 faiss::simd16uint16::operator +(const simd16uint16 & other) const
```

AST · строки 194–197

```
195 Возвращает binary_func( *this, other, [](uint16_t a, uint16_t b) { return a + b; })
```

<a id="sym-1810118"></a>

## faiss::simd16uint16::operator +::__anon16d0b9f30502

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 196 · function

```
faiss::simd16uint16::operator +::__anon16d0b9f30502(uint16_t a, uint16_t b)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает a + b
```

<a id="sym-1810119"></a>

## faiss::simd16uint16::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 199 · function

```
simd16uint16 faiss::simd16uint16::operator -(const simd16uint16 & other) const
```

AST · строки 199–202

```
200 Возвращает binary_func( *this, other, [](uint16_t a, uint16_t b) { return a - b; })
```

<a id="sym-1810120"></a>

## faiss::simd16uint16::operator -::__anon16d0b9f30602

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 201 · function

```
faiss::simd16uint16::operator -::__anon16d0b9f30602(uint16_t a, uint16_t b)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — []
201 Возвращает a - b
```

<a id="sym-1810121"></a>

## faiss::simd16uint16::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 204 · function

```
simd16uint16 faiss::simd16uint16::operator &(const simd256bit & other) const
```

AST · строки 204–209

```
205 Возвращает binary_func( *this, simd16uint16(other), [](uint16_t a, uint16_t b) { return a & b; })
```

<a id="sym-1810122"></a>

## faiss::simd16uint16::operator &::__anon16d0b9f30702

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 206 · function

```
faiss::simd16uint16::operator &::__anon16d0b9f30702(uint16_t a, uint16_t b)
```

Лямбда AST · строки 206–208

```
206 Захват лямбды — []
207 Возвращает a & b
```

<a id="sym-1810123"></a>

## faiss::simd16uint16::operator |

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 211 · function

```
simd16uint16 faiss::simd16uint16::operator |(const simd256bit & other) const
```

AST · строки 211–216

```
212 Возвращает binary_func( *this, simd16uint16(other), [](uint16_t a, uint16_t b) { return a | b; })
```

<a id="sym-1810124"></a>

## faiss::simd16uint16::operator |::__anon16d0b9f30802

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 213 · function

```
faiss::simd16uint16::operator |::__anon16d0b9f30802(uint16_t a, uint16_t b)
```

Лямбда AST · строки 213–215

```
213 Захват лямбды — []
214 Возвращает a | b
```

<a id="sym-1810125"></a>

## faiss::simd16uint16::operator ^

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 218 · function

```
simd16uint16 faiss::simd16uint16::operator ^(const simd256bit & other) const
```

AST · строки 218–223

```
219 Возвращает binary_func( *this, simd16uint16(other), [](uint16_t a, uint16_t b) { return a ^ b; })
```

<a id="sym-1810126"></a>

## faiss::simd16uint16::operator ^::__anon16d0b9f30902

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 220 · function

```
faiss::simd16uint16::operator ^::__anon16d0b9f30902(uint16_t a, uint16_t b)
```

Лямбда AST · строки 220–222

```
220 Захват лямбды — []
221 Возвращает a ^ b
```

<a id="sym-1810127"></a>

## faiss::simd16uint16::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 226 · function

```
simd16uint16 faiss::simd16uint16::operator ==(const simd16uint16 & other) const
```

AST · строки 226–230

```
227 Возвращает binary_func(*this, other, [](uint16_t a, uint16_t b) { return a == b ? 0xffff : 0; })
```

<a id="sym-1810128"></a>

## faiss::simd16uint16::operator ==::__anon16d0b9f30a02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 227 · function

```
faiss::simd16uint16::operator ==::__anon16d0b9f30a02(uint16_t a, uint16_t b)
```

Лямбда AST · строки 227–229

```
227 Захват лямбды — []
228 Возвращает a == b ? 0xffff : 0
```

<a id="sym-1810129"></a>

## faiss::simd16uint16::operator ~

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 232 · function

```
simd16uint16 faiss::simd16uint16::operator ~() const
```

AST · строки 232–234

```
233 Возвращает unary_func(*this, [](uint16_t a) { return ~a; })
```

<a id="sym-1810130"></a>

## faiss::simd16uint16::operator ~::__anon16d0b9f30b02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 233 · function

```
faiss::simd16uint16::operator ~::__anon16d0b9f30b02(uint16_t a)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает ~a
```

<a id="sym-1810131"></a>

## faiss::simd16uint16::get_scalar_0

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 237 · function

```
uint16_t faiss::simd16uint16::get_scalar_0() const
```

Возвращает результат индексирования u16 значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа u16.

AST · строки 237–239

```
238 Возвращает u16[0]
```

<a id="sym-1810132"></a>

## faiss::simd16uint16::ge_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 243 · function

```
uint32_t faiss::simd16uint16::ge_mask(const simd16uint16 & thresh) const
```

AST · строки 243–251

```
244 Объявляет — uint32_t gem = 0;
245 Цикл — for (int j = 0; j < 16; j++)
246   Если (u16[j] >= thresh.u16[j])
247     Обновляет gem операцией |= с 3 << (j * 2)
250 Возвращает gem
```

<a id="sym-1810133"></a>

## faiss::simd16uint16::le_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 253 · function

```
uint32_t faiss::simd16uint16::le_mask(const simd16uint16 & thresh) const
```

Возвращает результат thresh.ge_mask с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–255

```
254 Возвращает thresh.ge_mask(*this)
```

<a id="sym-1810134"></a>

## faiss::simd16uint16::gt_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 257 · function

```
uint32_t faiss::simd16uint16::gt_mask(const simd16uint16 & thresh) const
```

AST · строки 257–259

```
258 Возвращает ~le_mask(thresh)
```

<a id="sym-1810135"></a>

## faiss::simd16uint16::all_gt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 261 · function

```
bool faiss::simd16uint16::all_gt(const simd16uint16 & thresh) const
```

AST · строки 261–263

```
262 Возвращает le_mask(thresh) == 0
```

<a id="sym-1810136"></a>

## faiss::simd16uint16::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 266 · function

```
uint16_t faiss::simd16uint16::operator [](int i) const
```

Возвращает результат индексирования u16 значением i. Проверка допустимости индекса внутри оператора [] зависит от типа u16.

AST · строки 266–268

```
267 Возвращает u16[i]
```

<a id="sym-1810137"></a>

## faiss::simd16uint16::accu_min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 270 · function

```
void faiss::simd16uint16::accu_min(const simd16uint16 & incoming)
```

AST · строки 270–276

```
271 Цикл — for (int j = 0; j < 16; j++)
272   Если (incoming.u16[j] < u16[j])
273     Записывает в u16[j] значение incoming.u16[j]
```

<a id="sym-1810138"></a>

## faiss::simd16uint16::accu_max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 278 · function

```
void faiss::simd16uint16::accu_max(const simd16uint16 & incoming)
```

AST · строки 278–284

```
279 Цикл — for (int j = 0; j < 16; j++)
280   Если (incoming.u16[j] > u16[j])
281     Записывает в u16[j] значение incoming.u16[j]
```

<a id="sym-1810139"></a>

## faiss::min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 288 · function

```
simd16uint16 faiss::min(const simd16uint16 & av,const simd16uint16 & bv)
```

AST · строки 288–291

```
289 Возвращает simd16uint16::binary_func( av, bv, [](uint16_t a, uint16_t b) { return std::min(a, b); })
```

<a id="sym-1810140"></a>

## faiss::min::__anon16d0b9f30c02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 290 · function

```
faiss::min::__anon16d0b9f30c02(uint16_t a, uint16_t b)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — []
290 Возвращает std::min(a, b)
```

<a id="sym-1810141"></a>

## faiss::max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 293 · function

```
simd16uint16 faiss::max(const simd16uint16 & av,const simd16uint16 & bv)
```

AST · строки 293–296

```
294 Возвращает simd16uint16::binary_func( av, bv, [](uint16_t a, uint16_t b) { return std::max(a, b); })
```

<a id="sym-1810142"></a>

## faiss::max::__anon16d0b9f30d02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 295 · function

```
faiss::max::__anon16d0b9f30d02(uint16_t a, uint16_t b)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает std::max(a, b)
```

<a id="sym-1810143"></a>

## faiss::combine2x2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 301 · function

```
simd16uint16 faiss::combine2x2(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 301–308

```
302 Объявляет — simd16uint16 c;
303 Цикл — for (int j = 0; j < 8; j++)
304   Записывает в c.u16[j] значение a.u16[j] + a.u16[j + 8]
305   Записывает в c.u16[j + 8] значение b.u16[j] + b.u16[j + 8]
307 Возвращает c
```

<a id="sym-1810144"></a>

## faiss::cmp_ge32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 312 · function

```
uint32_t faiss::cmp_ge32(const simd16uint16 & d0,const simd16uint16 & d1,const simd16uint16 & thr)
```

AST · строки 312–326

```
316 Объявляет — uint32_t gem = 0;
317 Цикл — for (int j = 0; j < 16; j++)
318   Если (d0.u16[j] >= thr.u16[j])
319     Обновляет gem операцией |= с 1 << j
321   Если (d1.u16[j] >= thr.u16[j])
322     Обновляет gem операцией |= с 1 << (j + 16)
325 Возвращает gem
```

<a id="sym-1810145"></a>

## faiss::cmp_le32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 328 · function

```
uint32_t faiss::cmp_le32(const simd16uint16 & d0,const simd16uint16 & d1,const simd16uint16 & thr)
```

AST · строки 328–342

```
332 Объявляет — uint32_t gem = 0;
333 Цикл — for (int j = 0; j < 16; j++)
334   Если (d0.u16[j] <= thr.u16[j])
335     Обновляет gem операцией |= с 1 << j
337   Если (d1.u16[j] <= thr.u16[j])
338     Обновляет gem операцией |= с 1 << (j + 16)
341 Возвращает gem
```

<a id="sym-1810146"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 345 · function

```
simd16uint16 faiss::hadd(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 345–366

```
346 Объявляет — simd16uint16 c;
347 Записывает в c.u16[0] значение a.u16[0] + a.u16[1]
348 Записывает в c.u16[1] значение a.u16[2] + a.u16[3]
349 Записывает в c.u16[2] значение a.u16[4] + a.u16[5]
350 Записывает в c.u16[3] значение a.u16[6] + a.u16[7]
351 Записывает в c.u16[4] значение b.u16[0] + b.u16[1]
352 Записывает в c.u16[5] значение b.u16[2] + b.u16[3]
353 Записывает в c.u16[6] значение b.u16[4] + b.u16[5]
354 Записывает в c.u16[7] значение b.u16[6] + b.u16[7]
356 Записывает в c.u16[8] значение a.u16[8] + a.u16[9]
357 Записывает в c.u16[9] значение a.u16[10] + a.u16[11]
358 Записывает в c.u16[10] значение a.u16[12] + a.u16[13]
359 Записывает в c.u16[11] значение a.u16[14] + a.u16[15]
360 Записывает в c.u16[12] значение b.u16[8] + b.u16[9]
361 Записывает в c.u16[13] значение b.u16[10] + b.u16[11]
362 Записывает в c.u16[14] значение b.u16[12] + b.u16[13]
363 Записывает в c.u16[15] значение b.u16[14] + b.u16[15]
365 Возвращает c
```

<a id="sym-1810147"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 379 · function

```
void faiss::cmplt_min_max_fast(const simd16uint16 candidateValues,const simd16uint16 candidateIndices,const simd16uint16 currentValues,const simd16uint16 currentIndices,simd16uint16 & minValues,simd16uint16 & minIndices,simd16uint16 & maxValues,simd16uint16 & maxIndices)
```

AST · строки 379–398

```
388 Цикл — for (size_t i = 0; i < 16; i++)
389   Объявляет — bool flag = (candidateValues.u16[i] < currentValues.u16[i]);
390   Записывает в minValues.u16[i] значение flag ? candidateValues.u16[i] : currentValues.u16[i]
391   Записывает в minIndices.u16[i] значение flag ? candidateIndices.u16[i] : currentIndices.u16[i]
393   Записывает в maxValues.u16[i] значение !flag ? candidateValues.u16[i] : currentValues.u16[i]
395   Записывает в maxIndices.u16[i] значение !flag ? candidateIndices.u16[i] : currentIndices.u16[i]
```

<a id="sym-1810148"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 402 · function

```
faiss::simd32uint8::simd32uint8()
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-1810149"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 404 · function

```
faiss::simd32uint8::simd32uint8(int x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 404–406

```
405 Вызывает set1(x)
```

<a id="sym-1810150"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 408 · function

```
faiss::simd32uint8::simd32uint8(uint8_t x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 408–410

```
409 Вызывает set1(x)
```

<a id="sym-1810151"></a>

## faiss::simd32uint8::create

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 444 · function

```
simd32uint8 faiss::simd32uint8::create()
```

AST · строки 444–479

```
445 Объявляет — simd32uint8 ret;
446 Записывает в ret.u8[0] значение _0
447 Записывает в ret.u8[1] значение _1
448 Записывает в ret.u8[2] значение _2
449 Записывает в ret.u8[3] значение _3
450 Записывает в ret.u8[4] значение _4
451 Записывает в ret.u8[5] значение _5
452 Записывает в ret.u8[6] значение _6
453 Записывает в ret.u8[7] значение _7
454 Записывает в ret.u8[8] значение _8
455 Записывает в ret.u8[9] значение _9
456 Записывает в ret.u8[10] значение _10
457 Записывает в ret.u8[11] значение _11
458 Записывает в ret.u8[12] значение _12
459 Записывает в ret.u8[13] значение _13
460 Записывает в ret.u8[14] значение _14
461 Записывает в ret.u8[15] значение _15
462 Записывает в ret.u8[16] значение _16
463 Записывает в ret.u8[17] значение _17
464 Записывает в ret.u8[18] значение _18
465 Записывает в ret.u8[19] значение _19
466 Записывает в ret.u8[20] значение _20
467 Записывает в ret.u8[21] значение _21
468 Записывает в ret.u8[22] значение _22
469 Записывает в ret.u8[23] значение _23
470 Записывает в ret.u8[24] значение _24
471 Записывает в ret.u8[25] значение _25
472 Записывает в ret.u8[26] значение _26
473 Записывает в ret.u8[27] значение _27
474 Записывает в ret.u8[28] значение _28
475 Записывает в ret.u8[29] значение _29
476 Записывает в ret.u8[30] значение _30
477 Записывает в ret.u8[31] значение _31
478 Возвращает ret
```

<a id="sym-1810152"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 481 · function

```
faiss::simd32uint8::simd32uint8(const simd256bit & x)
```

AST · строки 481–481

```
481 Инициализирует — : simd256bit(x)
481 Пустое тело функции.
```

<a id="sym-1810153"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 483 · function

```
faiss::simd32uint8::simd32uint8(const uint8_t * x)
```

AST · строки 483–483

```
483 Инициализирует — : simd256bit((const void*)x)
483 Пустое тело функции.
```

<a id="sym-1810154"></a>

## faiss::simd32uint8::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 485 · function

```
std::string faiss::simd32uint8::elements_to_string(const char * fmt) const
```

AST · строки 485–493

```
486 Объявляет — char res[1000], *ptr = res;
487 Цикл — for (int i = 0; i < 32; i++)
488   Обновляет ptr операцией += с sprintf(ptr, fmt, u8[i])
491 Записывает в ptr[-1] значение 0
492 Возвращает std::string(res)
```

<a id="sym-1810155"></a>

## faiss::simd32uint8::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 495 · function

```
std::string faiss::simd32uint8::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–497

```
496 Возвращает elements_to_string("%02x,")
```

<a id="sym-1810156"></a>

## faiss::simd32uint8::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 499 · function

```
std::string faiss::simd32uint8::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–501

```
500 Возвращает elements_to_string("%3d,")
```

<a id="sym-1810157"></a>

## faiss::simd32uint8::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 503 · function

```
void faiss::simd32uint8::set1(uint8_t x)
```

AST · строки 503–507

```
504 Цикл — for (int j = 0; j < 32; j++)
505   Записывает в u8[j] значение x
```

<a id="sym-1810158"></a>

## faiss::simd32uint8::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 510 · function

```
simd32uint8 faiss::simd32uint8::binary_func(const simd32uint8 & a,const simd32uint8 & b,F && f)
```

AST · строки 510–519

```
514 Объявляет — simd32uint8 c;
515 Цикл — for (int j = 0; j < 32; j++)
516   Записывает в c.u8[j] значение f(a.u8[j], b.u8[j])
518 Возвращает c
```

<a id="sym-1810159"></a>

## faiss::simd32uint8::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 521 · function

```
simd32uint8 faiss::simd32uint8::operator &(const simd256bit & other) const
```

AST · строки 521–525

```
522 Возвращает binary_func(*this, simd32uint8(other), [](uint8_t a, uint8_t b) { return a & b; })
```

<a id="sym-1810160"></a>

## faiss::simd32uint8::operator &::__anon16d0b9f30e02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 522 · function

```
faiss::simd32uint8::operator &::__anon16d0b9f30e02(uint8_t a, uint8_t b)
```

Лямбда AST · строки 522–524

```
522 Захват лямбды — []
523 Возвращает a & b
```

<a id="sym-1810161"></a>

## faiss::simd32uint8::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 527 · function

```
simd32uint8 faiss::simd32uint8::operator +(const simd32uint8 & other) const
```

AST · строки 527–530

```
528 Возвращает binary_func( *this, other, [](uint8_t a, uint8_t b) { return a + b; })
```

<a id="sym-1810162"></a>

## faiss::simd32uint8::operator +::__anon16d0b9f30f02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 529 · function

```
faiss::simd32uint8::operator +::__anon16d0b9f30f02(uint8_t a, uint8_t b)
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — []
529 Возвращает a + b
```

<a id="sym-1810163"></a>

## faiss::simd32uint8::lookup_2_lanes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 533 · function

```
simd32uint8 faiss::simd32uint8::lookup_2_lanes(const simd32uint8 & idx) const
```

AST · строки 533–587

```
534 Объявляет — simd32uint8 c;
555 Цикл — for (int j = 0; j < 16; j = j + 2)
557   Если (idx.u8[j] & 0x80)
558     Записывает в c.u8[j] значение 0
559   Иначе
560     Объявляет — uint8_t i = idx.u8[j] & 15;
561     Записывает в c.u8[j] значение u8[i]
564   Если (idx.u8[j + 1] & 0x80)
565     Записывает в c.u8[j + 1] значение 0
566   Иначе
567     Объявляет — uint8_t i = idx.u8[j + 1] & 15;
568     Записывает в c.u8[j + 1] значение u8[i]
572   Если (idx.u8[j + 16] & 0x80)
573     Записывает в c.u8[j + 16] значение 0
574   Иначе
575     Объявляет — uint8_t i = idx.u8[j + 16] & 15;
576     Записывает в c.u8[j + 16] значение u8[i + 16]
579   Если (idx.u8[j + 17] & 0x80)
580     Записывает в c.u8[j + 17] значение 0
581   Иначе
582     Объявляет — uint8_t i = idx.u8[j + 17] & 15;
583     Записывает в c.u8[j + 17] значение u8[i + 16]
586 Возвращает c
```

<a id="sym-1810164"></a>

## faiss::simd32uint8::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 592 · function

```
simd32uint8 faiss::simd32uint8::operator +=(const simd32uint8 & other)
```

AST · строки 592–595

```
593 Записывает в *this значение *this + other
594 Возвращает *this
```

<a id="sym-1810165"></a>

## faiss::simd32uint8::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 598 · function

```
uint8_t faiss::simd32uint8::operator [](int i) const
```

Возвращает результат индексирования u8 значением i. Проверка допустимости индекса внутри оператора [] зависит от типа u8.

AST · строки 598–600

```
599 Возвращает u8[i]
```

<a id="sym-1810166"></a>

## faiss::uint16_to_uint8_saturate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 605 · function

```
simd32uint8 faiss::uint16_to_uint8_saturate(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 605–619

```
608 Объявляет — simd32uint8 c;
610 Объявляет — auto saturate_16_to_8 = [](uint16_t x) { return x >= 256 ? 0xff : x; };
612 Цикл — for (int i = 0; i < 8; i++)
613   Записывает в c.u8[i] значение saturate_16_to_8(a.u16[i])
614   Записывает в c.u8[8 + i] значение saturate_16_to_8(b.u16[i])
615   Записывает в c.u8[16 + i] значение saturate_16_to_8(a.u16[8 + i])
616   Записывает в c.u8[24 + i] значение saturate_16_to_8(b.u16[8 + i])
618 Возвращает c
```

<a id="sym-1810167"></a>

## faiss::uint16_to_uint8_saturate::__anon16d0b9f31002

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 610 · function

```
faiss::uint16_to_uint8_saturate::__anon16d0b9f31002(uint16_t x)
```

Лямбда AST · строки 610–610

```
610 Захват лямбды — []
610 Возвращает x >= 256 ? 0xff : x
```

<a id="sym-1810168"></a>

## faiss::get_MSBs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 622 · function

```
uint32_t faiss::get_MSBs(const simd32uint8 & a)
```

AST · строки 622–630

```
623 Объявляет — uint32_t res = 0;
624 Цикл — for (int i = 0; i < 32; i++)
625   Если (a.u8[i] & 0x80)
626     Обновляет res операцией |= с 1 << i
629 Возвращает res
```

<a id="sym-1810169"></a>

## faiss::blendv

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 633 · function

```
simd32uint8 faiss::blendv(const simd32uint8 & a,const simd32uint8 & b,const simd32uint8 & mask)
```

AST · строки 633–646

```
637 Объявляет — simd32uint8 c;
638 Цикл — for (int i = 0; i < 32; i++)
639   Если (mask.u8[i] & 0x80)
640     Записывает в c.u8[i] значение b.u8[i]
641   Иначе
642     Записывает в c.u8[i] значение a.u8[i]
645 Возвращает c
```

<a id="sym-1810170"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 650 · function

```
faiss::simd8uint32::simd8uint32()
```

AST · строки 650–650

```
650 Пустое тело функции.
```

<a id="sym-1810171"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 652 · function

```
faiss::simd8uint32::simd8uint32(uint32_t x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 652–654

```
653 Вызывает set1(x)
```

<a id="sym-1810172"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 656 · function

```
faiss::simd8uint32::simd8uint32(const simd256bit & x)
```

AST · строки 656–656

```
656 Инициализирует — : simd256bit(x)
656 Пустое тело функции.
```

<a id="sym-1810173"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 658 · function

```
faiss::simd8uint32::simd8uint32(const uint32_t * x)
```

AST · строки 658–658

```
658 Инициализирует — : simd256bit((const void*)x)
658 Пустое тело функции.
```

<a id="sym-1810174"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 660 · function

```
faiss::simd8uint32::simd8uint32(uint32_t u0,uint32_t u1,uint32_t u2,uint32_t u3,uint32_t u4,uint32_t u5,uint32_t u6,uint32_t u7)
```

AST · строки 660–677

```
669 Записывает в u32[0] значение u0
670 Записывает в u32[1] значение u1
671 Записывает в u32[2] значение u2
672 Записывает в u32[3] значение u3
673 Записывает в u32[4] значение u4
674 Записывает в u32[5] значение u5
675 Записывает в u32[6] значение u6
676 Записывает в u32[7] значение u7
```

<a id="sym-1810175"></a>

## faiss::simd8uint32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 679 · function

```
simd8uint32 faiss::simd8uint32::operator +(simd8uint32 other) const
```

AST · строки 679–685

```
680 Объявляет — simd8uint32 result;
681 Цикл — for (int i = 0; i < 8; i++)
682   Записывает в result.u32[i] значение u32[i] + other.u32[i]
684 Возвращает result
```

<a id="sym-1810176"></a>

## faiss::simd8uint32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 687 · function

```
simd8uint32 faiss::simd8uint32::operator -(simd8uint32 other) const
```

AST · строки 687–693

```
688 Объявляет — simd8uint32 result;
689 Цикл — for (int i = 0; i < 8; i++)
690   Записывает в result.u32[i] значение u32[i] - other.u32[i]
692 Возвращает result
```

<a id="sym-1810177"></a>

## faiss::simd8uint32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 695 · function

```
simd8uint32 & faiss::simd8uint32::operator +=(const simd8uint32 & other)
```

Границы Ctags · строки 695–700

```
696 Цикл — for (int i = 0; i < 8; i++)
697   Обновляет u32[i] операцией += с other.u32[i]
699 Возвращает *this
```

<a id="sym-1810178"></a>

## faiss::simd8uint32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 702 · function

```
bool faiss::simd8uint32::operator ==(simd8uint32 other) const
```

AST · строки 702–710

```
703 Цикл — for (size_t i = 0; i < 8; i++)
704   Если (u32[i] != other.u32[i])
705     Возвращает false
709 Возвращает true
```

<a id="sym-1810179"></a>

## faiss::simd8uint32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 712 · function

```
bool faiss::simd8uint32::operator !=(simd8uint32 other) const
```

AST · строки 712–714

```
713 Возвращает !(*this == other)
```

<a id="sym-1810180"></a>

## faiss::simd8uint32::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 716 · function

```
std::string faiss::simd8uint32::elements_to_string(const char * fmt) const
```

AST · строки 716–724

```
717 Объявляет — char res[1000], *ptr = res;
718 Цикл — for (int i = 0; i < 8; i++)
719   Обновляет ptr операцией += с sprintf(ptr, fmt, u32[i])
722 Записывает в ptr[-1] значение 0
723 Возвращает std::string(res)
```

<a id="sym-1810181"></a>

## faiss::simd8uint32::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 726 · function

```
std::string faiss::simd8uint32::hex() const
```

Возвращает результат elements_to_string с аргументами "%08x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–728

```
727 Возвращает elements_to_string("%08x,")
```

<a id="sym-1810182"></a>

## faiss::simd8uint32::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 730 · function

```
std::string faiss::simd8uint32::dec() const
```

Возвращает результат elements_to_string с аргументами "%10d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–732

```
731 Возвращает elements_to_string("%10d,")
```

<a id="sym-1810183"></a>

## faiss::simd8uint32::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 734 · function

```
void faiss::simd8uint32::set1(uint32_t x)
```

AST · строки 734–738

```
735 Цикл — for (int i = 0; i < 8; i++)
736   Записывает в u32[i] значение x
```

<a id="sym-1810184"></a>

## faiss::simd8uint32::unzip

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 740 · function

```
simd8uint32 faiss::simd8uint32::unzip() const
```

AST · строки 740–744

```
741 Объявляет — const uint32_t ret[] = { u32[0], u32[2], u32[4], u32[6], u32[1], u32[3], u32[5], u32[7]};
743 Возвращает simd8uint32{ret}
```

<a id="sym-1810185"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 758 · function

```
void faiss::cmplt_min_max_fast(const simd8uint32 candidateValues,const simd8uint32 candidateIndices,const simd8uint32 currentValues,const simd8uint32 currentIndices,simd8uint32 & minValues,simd8uint32 & minIndices,simd8uint32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 758–777

```
767 Цикл — for (size_t i = 0; i < 8; i++)
768   Объявляет — bool flag = (candidateValues.u32[i] < currentValues.u32[i]);
769   Записывает в minValues.u32[i] значение flag ? candidateValues.u32[i] : currentValues.u32[i]
770   Записывает в minIndices.u32[i] значение flag ? candidateIndices.u32[i] : currentIndices.u32[i]
772   Записывает в maxValues.u32[i] значение !flag ? candidateValues.u32[i] : currentValues.u32[i]
774   Записывает в maxIndices.u32[i] значение !flag ? candidateIndices.u32[i] : currentIndices.u32[i]
```

<a id="sym-1810186"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 780 · function

```
faiss::simd8float32::simd8float32()
```

AST · строки 780–780

```
780 Пустое тело функции.
```

<a id="sym-1810187"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 782 · function

```
faiss::simd8float32::simd8float32(const simd256bit & x)
```

AST · строки 782–782

```
782 Инициализирует — : simd256bit(x)
782 Пустое тело функции.
```

<a id="sym-1810188"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 784 · function

```
faiss::simd8float32::simd8float32(float x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 784–786

```
785 Вызывает set1(x)
```

<a id="sym-1810189"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 788 · function

```
faiss::simd8float32::simd8float32(const float * x)
```

AST · строки 788–790

```
789 Вызывает loadu((void*)x)
```

<a id="sym-1810190"></a>

## faiss::simd8float32::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 792 · function

```
void faiss::simd8float32::set1(float x)
```

AST · строки 792–796

```
793 Цикл — for (int i = 0; i < 8; i++)
794   Записывает в f32[i] значение x
```

<a id="sym-1810191"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 798 · function

```
faiss::simd8float32::simd8float32(float f0,float f1,float f2,float f3,float f4,float f5,float f6,float f7)
```

AST · строки 798–815

```
807 Записывает в f32[0] значение f0
808 Записывает в f32[1] значение f1
809 Записывает в f32[2] значение f2
810 Записывает в f32[3] значение f3
811 Записывает в f32[4] значение f4
812 Записывает в f32[5] значение f5
813 Записывает в f32[6] значение f6
814 Записывает в f32[7] значение f7
```

<a id="sym-1810192"></a>

## faiss::simd8float32::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 818 · function

```
simd8float32 faiss::simd8float32::binary_func(const simd8float32 & a,const simd8float32 & b,F && f)
```

AST · строки 818–827

```
822 Объявляет — simd8float32 c;
823 Цикл — for (int j = 0; j < 8; j++)
824   Записывает в c.f32[j] значение f(a.f32[j], b.f32[j])
826 Возвращает c
```

<a id="sym-1810193"></a>

## faiss::simd8float32::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 829 · function

```
simd8float32 faiss::simd8float32::operator *(const simd8float32 & other) const
```

AST · строки 829–832

```
830 Возвращает binary_func( *this, other, [](float a, float b) { return a * b; })
```

<a id="sym-1810194"></a>

## faiss::simd8float32::operator *::__anon16d0b9f31102

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 831 · function

```
faiss::simd8float32::operator *::__anon16d0b9f31102(float a, float b)
```

Лямбда AST · строки 831–831

```
831 Захват лямбды — []
831 Возвращает a * b
```

<a id="sym-1810195"></a>

## faiss::simd8float32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 834 · function

```
simd8float32 faiss::simd8float32::operator +(const simd8float32 & other) const
```

AST · строки 834–837

```
835 Возвращает binary_func( *this, other, [](float a, float b) { return a + b; })
```

<a id="sym-1810196"></a>

## faiss::simd8float32::operator +::__anon16d0b9f31202

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 836 · function

```
faiss::simd8float32::operator +::__anon16d0b9f31202(float a, float b)
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — []
836 Возвращает a + b
```

<a id="sym-1810197"></a>

## faiss::simd8float32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 839 · function

```
simd8float32 faiss::simd8float32::operator -(const simd8float32 & other) const
```

AST · строки 839–842

```
840 Возвращает binary_func( *this, other, [](float a, float b) { return a - b; })
```

<a id="sym-1810198"></a>

## faiss::simd8float32::operator -::__anon16d0b9f31302

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 841 · function

```
faiss::simd8float32::operator -::__anon16d0b9f31302(float a, float b)
```

Лямбда AST · строки 841–841

```
841 Захват лямбды — []
841 Возвращает a - b
```

<a id="sym-1810199"></a>

## faiss::simd8float32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 844 · function

```
simd8float32 & faiss::simd8float32::operator +=(const simd8float32 & other)
```

Границы Ctags · строки 844–850

```
845 Цикл — for (size_t i = 0; i < 8; i++)
846   Обновляет f32[i] операцией += с other.f32[i]
849 Возвращает *this
```

<a id="sym-1810200"></a>

## faiss::simd8float32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 852 · function

```
bool faiss::simd8float32::operator ==(simd8float32 other) const
```

AST · строки 852–860

```
853 Цикл — for (size_t i = 0; i < 8; i++)
854   Если (f32[i] != other.f32[i])
855     Возвращает false
859 Возвращает true
```

<a id="sym-1810201"></a>

## faiss::simd8float32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 862 · function

```
bool faiss::simd8float32::operator !=(simd8float32 other) const
```

AST · строки 862–864

```
863 Возвращает !(*this == other)
```

<a id="sym-1810202"></a>

## faiss::simd8float32::tostring

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 866 · function

```
std::string faiss::simd8float32::tostring() const
```

AST · строки 866–874

```
867 Объявляет — char res[1000], *ptr = res;
868 Цикл — for (int i = 0; i < 8; i++)
869   Обновляет ptr операцией += с sprintf(ptr, "%g,", f32[i])
872 Записывает в ptr[-1] значение 0
873 Возвращает std::string(res)
```

<a id="sym-1810203"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 878 · function

```
simd8float32 faiss::hadd(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 878–891

```
879 Объявляет — simd8float32 c;
880 Записывает в c.f32[0] значение a.f32[0] + a.f32[1]
881 Записывает в c.f32[1] значение a.f32[2] + a.f32[3]
882 Записывает в c.f32[2] значение b.f32[0] + b.f32[1]
883 Записывает в c.f32[3] значение b.f32[2] + b.f32[3]
885 Записывает в c.f32[4] значение a.f32[4] + a.f32[5]
886 Записывает в c.f32[5] значение a.f32[6] + a.f32[7]
887 Записывает в c.f32[6] значение b.f32[4] + b.f32[5]
888 Записывает в c.f32[7] значение b.f32[6] + b.f32[7]
890 Возвращает c
```

<a id="sym-1810204"></a>

## faiss::unpacklo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 893 · function

```
simd8float32 faiss::unpacklo(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 893–906

```
894 Объявляет — simd8float32 c;
895 Записывает в c.f32[0] значение a.f32[0]
896 Записывает в c.f32[1] значение b.f32[0]
897 Записывает в c.f32[2] значение a.f32[1]
898 Записывает в c.f32[3] значение b.f32[1]
900 Записывает в c.f32[4] значение a.f32[4]
901 Записывает в c.f32[5] значение b.f32[4]
902 Записывает в c.f32[6] значение a.f32[5]
903 Записывает в c.f32[7] значение b.f32[5]
905 Возвращает c
```

<a id="sym-1810205"></a>

## faiss::unpackhi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 908 · function

```
simd8float32 faiss::unpackhi(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 908–921

```
909 Объявляет — simd8float32 c;
910 Записывает в c.f32[0] значение a.f32[2]
911 Записывает в c.f32[1] значение b.f32[2]
912 Записывает в c.f32[2] значение a.f32[3]
913 Записывает в c.f32[3] значение b.f32[3]
915 Записывает в c.f32[4] значение a.f32[6]
916 Записывает в c.f32[5] значение b.f32[6]
917 Записывает в c.f32[6] значение a.f32[7]
918 Записывает в c.f32[7] значение b.f32[7]
920 Возвращает c
```

<a id="sym-1810206"></a>

## faiss::fmadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 924 · function

```
simd8float32 faiss::fmadd(const simd8float32 & a,const simd8float32 & b,const simd8float32 & c)
```

AST · строки 924–933

```
928 Объявляет — simd8float32 res;
929 Цикл — for (int i = 0; i < 8; i++)
930   Записывает в res.f32[i] значение a.f32[i] * b.f32[i] + c.f32[i]
932 Возвращает res
```

<a id="sym-1810207"></a>

## faiss::__anon16d0b9f31411::geteven

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 938 · function

```
simd8float32 faiss::__anon16d0b9f31411::geteven(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 938–952

```
939 Объявляет — simd8float32 c;
941 Записывает в c.f32[0] значение a.f32[0]
942 Записывает в c.f32[1] значение a.f32[2]
943 Записывает в c.f32[2] значение b.f32[0]
944 Записывает в c.f32[3] значение b.f32[2]
946 Записывает в c.f32[4] значение a.f32[4]
947 Записывает в c.f32[5] значение a.f32[6]
948 Записывает в c.f32[6] значение b.f32[4]
949 Записывает в c.f32[7] значение b.f32[6]
951 Возвращает c
```

<a id="sym-1810208"></a>

## faiss::__anon16d0b9f31411::getodd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 955 · function

```
simd8float32 faiss::__anon16d0b9f31411::getodd(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 955–969

```
956 Объявляет — simd8float32 c;
958 Записывает в c.f32[0] значение a.f32[1]
959 Записывает в c.f32[1] значение a.f32[3]
960 Записывает в c.f32[2] значение b.f32[1]
961 Записывает в c.f32[3] значение b.f32[3]
963 Записывает в c.f32[4] значение a.f32[5]
964 Записывает в c.f32[5] значение a.f32[7]
965 Записывает в c.f32[6] значение b.f32[5]
966 Записывает в c.f32[7] значение b.f32[7]
968 Возвращает c
```

<a id="sym-1810209"></a>

## faiss::__anon16d0b9f31411::getlow128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 973 · function

```
simd8float32 faiss::__anon16d0b9f31411::getlow128(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 973–987

```
974 Объявляет — simd8float32 c;
976 Записывает в c.f32[0] значение a.f32[0]
977 Записывает в c.f32[1] значение a.f32[1]
978 Записывает в c.f32[2] значение a.f32[2]
979 Записывает в c.f32[3] значение a.f32[3]
981 Записывает в c.f32[4] значение b.f32[0]
982 Записывает в c.f32[5] значение b.f32[1]
983 Записывает в c.f32[6] значение b.f32[2]
984 Записывает в c.f32[7] значение b.f32[3]
986 Возвращает c
```

<a id="sym-1810210"></a>

## faiss::__anon16d0b9f31411::gethigh128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 989 · function

```
simd8float32 faiss::__anon16d0b9f31411::gethigh128(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 989–1003

```
990 Объявляет — simd8float32 c;
992 Записывает в c.f32[0] значение a.f32[4]
993 Записывает в c.f32[1] значение a.f32[5]
994 Записывает в c.f32[2] значение a.f32[6]
995 Записывает в c.f32[3] значение a.f32[7]
997 Записывает в c.f32[4] значение b.f32[4]
998 Записывает в c.f32[5] значение b.f32[5]
999 Записывает в c.f32[6] значение b.f32[6]
1000 Записывает в c.f32[7] значение b.f32[7]
1002 Возвращает c
```

<a id="sym-1810211"></a>

## faiss::__anon16d0b9f31411::cmplt_and_blend_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 1036 · function

```
void faiss::__anon16d0b9f31411::cmplt_and_blend_inplace(const simd8float32 candidateValues,const simd8uint32 candidateIndices,simd8float32 & lowestValues,simd8uint32 & lowestIndices)
```

AST · строки 1036–1048

```
1041 Цикл — for (size_t j = 0; j < 8; j++)
1042   Объявляет — bool comparison = (candidateValues.f32[j] < lowestValues.f32[j]);
1043   Если (comparison)
1044     Записывает в lowestValues.f32[j] значение candidateValues.f32[j]
1045     Записывает в lowestIndices.u32[j] значение candidateIndices.u32[j]
```

<a id="sym-1810212"></a>

## faiss::__anon16d0b9f31411::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_ppc64.h, строка 1061 · function

```
void faiss::__anon16d0b9f31411::cmplt_min_max_fast(const simd8float32 candidateValues,const simd8uint32 candidateIndices,const simd8float32 currentValues,const simd8uint32 currentIndices,simd8float32 & minValues,simd8uint32 & minIndices,simd8float32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 1061–1080

```
1070 Цикл — for (size_t i = 0; i < 8; i++)
1071   Объявляет — bool flag = (candidateValues.f32[i] < currentValues.f32[i]);
1072   Записывает в minValues.f32[i] значение flag ? candidateValues.f32[i] : currentValues.f32[i]
1073   Записывает в minIndices.u32[i] значение flag ? candidateIndices.u32[i] : currentIndices.u32[i]
1075   Записывает в maxValues.f32[i] значение !flag ? candidateValues.f32[i] : currentValues.f32[i]
1077   Записывает в maxIndices.u32[i] значение !flag ? candidateIndices.u32[i] : currentIndices.u32[i]
```

<a id="sym-1810213"></a>

## faiss::fvec_argsort

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 21 · prototype

```
void faiss::fvec_argsort(size_t n,const float * vals,size_t * perm)
```

Комментарий исходника

```
Indirect sort of a floating-point array

@param n     size of the array
@param vals  array to sort, size n
@param perm  output: permutation of [0..n-1], st.
             vals[perm[i + 1]] >= vals[perm[i]]
```

<a id="sym-1810214"></a>

## faiss::fvec_argsort_parallel

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 24 · prototype

```
void faiss::fvec_argsort_parallel(size_t n,const float * vals,size_t * perm)
```

Комментарий исходника

```
Same as fvec_argsort, parallelized
```

<a id="sym-1810215"></a>

## faiss::bucket_sort

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 37 · prototype

```
void faiss::bucket_sort(size_t nval,const uint64_t * vals,uint64_t nbucket,int64_t * lims,int64_t * perm,int nt=0)
```

Комментарий исходника

```
Bucket sort of a list of values

@param vals     values to sort, size nval, max value nbucket - 1
@param lims     output limits of buckets, size nbucket + 1
@param perm     output buckets, the elements of bucket
                i are in perm[lims[i]:lims[i + 1]]
@param nt       number of threads (0 = pure sequential code)
```

<a id="sym-1810216"></a>

## faiss::matrix_bucket_sort_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 54 · prototype

```
void faiss::matrix_bucket_sort_inplace(size_t nrow,size_t ncol,int32_t * vals,int32_t nbucket,int64_t * lims,int nt=0)
```

Комментарий исходника

```
in-place bucket sort (with attention to memory=>int32)
on input the values are in a nrow * col matrix
we want to store the row numbers in the output.

@param vals     positive values to sort, size nrow * ncol,
                max value nbucket - 1
@param lims     output limits of buckets, size nbucket + 1
@param nt       number of threads (0 = pure sequential code)
```

<a id="sym-1810217"></a>

## faiss::matrix_bucket_sort_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 63 · prototype

```
void faiss::matrix_bucket_sort_inplace(size_t nrow,size_t ncol,int64_t * vals,int64_t nbucket,int64_t * lims,int nt=0)
```

Комментарий исходника

```
same with int64 elements
```

<a id="sym-1810218"></a>

## faiss::hashtable_int64_to_int64_init

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 82 · prototype

```
void faiss::hashtable_int64_to_int64_init(int log2_capacity,int64_t * tab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810219"></a>

## faiss::hashtable_int64_to_int64_add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 84 · prototype

```
void faiss::hashtable_int64_to_int64_add(int log2_capacity,int64_t * tab,size_t n,const int64_t * keys,const int64_t * vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810220"></a>

## faiss::hashtable_int64_to_int64_lookup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/sorting.h, строка 91 · prototype

```
void faiss::hashtable_int64_to_int64_lookup(int log2_capacity,const int64_t * tab,size_t n,const int64_t * keys,int64_t * vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810221"></a>

## faiss::transpose_8x2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/transpose/transpose-avx2-inl.h, строка 20 · function

```
void faiss::transpose_8x2(const __m256 i0,const __m256 i1,__m256 & o0,__m256 & o1)
```

AST · строки 20–38

```
30 Объявляет — const __m256 r0 = _mm256_permute2f128_ps(i0, i1, _MM_SHUFFLE(0, 2, 0, 0));
32 Объявляет — const __m256 r1 = _mm256_permute2f128_ps(i0, i1, _MM_SHUFFLE(0, 3, 0, 1));
35 Записывает в o0 значение _mm256_shuffle_ps(r0, r1, _MM_SHUFFLE(2, 0, 2, 0))
37 Записывает в o1 значение _mm256_shuffle_ps(r0, r1, _MM_SHUFFLE(3, 1, 3, 1))
```

<a id="sym-1810222"></a>

## faiss::transpose_8x4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/transpose/transpose-avx2-inl.h, строка 41 · function

```
void faiss::transpose_8x4(const __m256 i0,const __m256 i1,const __m256 i2,const __m256 i3,__m256 & o0,__m256 & o1,__m256 & o2,__m256 & o3)
```

AST · строки 41–82

```
57 Объявляет — const __m256 r0 = _mm256_permute2f128_ps(i0, i2, _MM_SHUFFLE(0, 2, 0, 0));
59 Объявляет — const __m256 r1 = _mm256_permute2f128_ps(i1, i3, _MM_SHUFFLE(0, 2, 0, 0));
61 Объявляет — const __m256 r2 = _mm256_permute2f128_ps(i0, i2, _MM_SHUFFLE(0, 3, 0, 1));
63 Объявляет — const __m256 r3 = _mm256_permute2f128_ps(i1, i3, _MM_SHUFFLE(0, 3, 0, 1));
66 Объявляет — const __m256 t0 = _mm256_shuffle_ps(r0, r2, _MM_SHUFFLE(2, 0, 2, 0));
68 Объявляет — const __m256 t1 = _mm256_shuffle_ps(r0, r2, _MM_SHUFFLE(3, 1, 3, 1));
70 Объявляет — const __m256 t2 = _mm256_shuffle_ps(r1, r3, _MM_SHUFFLE(2, 0, 2, 0));
72 Объявляет — const __m256 t3 = _mm256_shuffle_ps(r1, r3, _MM_SHUFFLE(3, 1, 3, 1));
75 Записывает в o0 значение _mm256_shuffle_ps(t0, t2, _MM_SHUFFLE(2, 0, 2, 0))
77 Записывает в o1 значение _mm256_shuffle_ps(t1, t3, _MM_SHUFFLE(2, 0, 2, 0))
79 Записывает в o2 значение _mm256_shuffle_ps(t0, t2, _MM_SHUFFLE(3, 1, 3, 1))
81 Записывает в o3 значение _mm256_shuffle_ps(t1, t3, _MM_SHUFFLE(3, 1, 3, 1))
```

<a id="sym-1810223"></a>

## faiss::transpose_8x8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/transpose/transpose-avx2-inl.h, строка 84 · function

```
void faiss::transpose_8x8(const __m256 i0,const __m256 i1,const __m256 i2,const __m256 i3,const __m256 i4,const __m256 i5,const __m256 i6,const __m256 i7,__m256 & o0,__m256 & o1,__m256 & o2,__m256 & o3,__m256 & o4,__m256 & o5,__m256 & o6,__m256 & o7)
```

AST · строки 84–161

```
112 Объявляет — const __m256 r0 = _mm256_unpacklo_ps(i0, i1);
114 Объявляет — const __m256 r1 = _mm256_unpackhi_ps(i0, i1);
116 Объявляет — const __m256 r2 = _mm256_unpacklo_ps(i2, i3);
118 Объявляет — const __m256 r3 = _mm256_unpackhi_ps(i2, i3);
120 Объявляет — const __m256 r4 = _mm256_unpacklo_ps(i4, i5);
122 Объявляет — const __m256 r5 = _mm256_unpackhi_ps(i4, i5);
124 Объявляет — const __m256 r6 = _mm256_unpacklo_ps(i6, i7);
126 Объявляет — const __m256 r7 = _mm256_unpackhi_ps(i6, i7);
129 Объявляет — const __m256 rr0 = _mm256_shuffle_ps(r0, r2, _MM_SHUFFLE(1, 0, 1, 0));
131 Объявляет — const __m256 rr1 = _mm256_shuffle_ps(r0, r2, _MM_SHUFFLE(3, 2, 3, 2));
133 Объявляет — const __m256 rr2 = _mm256_shuffle_ps(r1, r3, _MM_SHUFFLE(1, 0, 1, 0));
135 Объявляет — const __m256 rr3 = _mm256_shuffle_ps(r1, r3, _MM_SHUFFLE(3, 2, 3, 2));
137 Объявляет — const __m256 rr4 = _mm256_shuffle_ps(r4, r6, _MM_SHUFFLE(1, 0, 1, 0));
139 Объявляет — const __m256 rr5 = _mm256_shuffle_ps(r4, r6, _MM_SHUFFLE(3, 2, 3, 2));
141 Объявляет — const __m256 rr6 = _mm256_shuffle_ps(r5, r7, _MM_SHUFFLE(1, 0, 1, 0));
143 Объявляет — const __m256 rr7 = _mm256_shuffle_ps(r5, r7, _MM_SHUFFLE(3, 2, 3, 2));
146 Записывает в o0 значение _mm256_permute2f128_ps(rr0, rr4, 0x20)
148 Записывает в o1 значение _mm256_permute2f128_ps(rr1, rr5, 0x20)
150 Записывает в o2 значение _mm256_permute2f128_ps(rr2, rr6, 0x20)
152 Записывает в o3 значение _mm256_permute2f128_ps(rr3, rr7, 0x20)
154 Записывает в o4 значение _mm256_permute2f128_ps(rr0, rr4, 0x31)
156 Записывает в o5 значение _mm256_permute2f128_ps(rr1, rr5, 0x31)
158 Записывает в o6 значение _mm256_permute2f128_ps(rr2, rr6, 0x31)
160 Записывает в o7 значение _mm256_permute2f128_ps(rr3, rr7, 0x31)
```

<a id="sym-1810224"></a>

## faiss::transpose_16x2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/transpose/transpose-avx512-inl.h, строка 20 · function

```
void faiss::transpose_16x2(const __m512 i0,const __m512 i1,__m512 & o0,__m512 & o1)
```

AST · строки 20–38

```
30 Объявляет — const __m512 r0 = _mm512_shuffle_f32x4(i0, i1, _MM_SHUFFLE(2, 0, 2, 0));
32 Объявляет — const __m512 r1 = _mm512_shuffle_f32x4(i0, i1, _MM_SHUFFLE(3, 1, 3, 1));
35 Записывает в o0 значение _mm512_shuffle_ps(r0, r1, _MM_SHUFFLE(2, 0, 2, 0))
37 Записывает в o1 значение _mm512_shuffle_ps(r0, r1, _MM_SHUFFLE(3, 1, 3, 1))
```

<a id="sym-1810225"></a>

## faiss::transpose_16x4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/transpose/transpose-avx512-inl.h, строка 41 · function

```
void faiss::transpose_16x4(const __m512 i0,const __m512 i1,const __m512 i2,const __m512 i3,__m512 & o0,__m512 & o1,__m512 & o2,__m512 & o3)
```

AST · строки 41–87

```
57 Объявляет — const __m512 r0 = _mm512_shuffle_f32x4(i0, i1, _MM_SHUFFLE(2, 0, 2, 0));
59 Объявляет — const __m512 r1 = _mm512_shuffle_f32x4(i0, i1, _MM_SHUFFLE(3, 1, 3, 1));
61 Объявляет — const __m512 r2 = _mm512_shuffle_f32x4(i2, i3, _MM_SHUFFLE(2, 0, 2, 0));
63 Объявляет — const __m512 r3 = _mm512_shuffle_f32x4(i2, i3, _MM_SHUFFLE(3, 1, 3, 1));
66 Объявляет — const __m512 t0 = _mm512_shuffle_ps(r0, r1, _MM_SHUFFLE(2, 0, 2, 0));
68 Объявляет — const __m512 t1 = _mm512_shuffle_ps(r0, r1, _MM_SHUFFLE(3, 1, 3, 1));
70 Объявляет — const __m512 t2 = _mm512_shuffle_ps(r2, r3, _MM_SHUFFLE(2, 0, 2, 0));
72 Объявляет — const __m512 t3 = _mm512_shuffle_ps(r2, r3, _MM_SHUFFLE(3, 1, 3, 1));
74 Объявляет — const __m512i idx0 = _mm512_set_epi32( 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
76 Объявляет — const __m512i idx1 = _mm512_set_epi32( 31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
80 Записывает в o0 значение _mm512_permutex2var_ps(t0, idx0, t2)
82 Записывает в o1 значение _mm512_permutex2var_ps(t1, idx0, t3)
84 Записывает в o2 значение _mm512_permutex2var_ps(t0, idx1, t2)
86 Записывает в o3 значение _mm512_permutex2var_ps(t1, idx1, t3)
```

<a id="sym-1810226"></a>

## faiss::transpose_16x8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/transpose/transpose-avx512-inl.h, строка 90 · function

```
void faiss::transpose_16x8(const __m512 i0,const __m512 i1,const __m512 i2,const __m512 i3,const __m512 i4,const __m512 i5,const __m512 i6,const __m512 i7,__m512 & o0,__m512 & o1,__m512 & o2,__m512 & o3,__m512 & o4,__m512 & o5,__m512 & o6,__m512 & o7)
```

AST · строки 90–172

```
118 Объявляет — const __m512 r0 = _mm512_unpacklo_ps(i0, i1);
120 Объявляет — const __m512 r1 = _mm512_unpackhi_ps(i0, i1);
122 Объявляет — const __m512 r2 = _mm512_unpacklo_ps(i2, i3);
124 Объявляет — const __m512 r3 = _mm512_unpackhi_ps(i2, i3);
126 Объявляет — const __m512 r4 = _mm512_unpacklo_ps(i4, i5);
128 Объявляет — const __m512 r5 = _mm512_unpackhi_ps(i4, i5);
130 Объявляет — const __m512 r6 = _mm512_unpacklo_ps(i6, i7);
132 Объявляет — const __m512 r7 = _mm512_unpackhi_ps(i6, i7);
135 Объявляет — const __m512 t0 = _mm512_shuffle_ps(r0, r2, _MM_SHUFFLE(1, 0, 1, 0));
137 Объявляет — const __m512 t1 = _mm512_shuffle_ps(r0, r2, _MM_SHUFFLE(3, 2, 3, 2));
139 Объявляет — const __m512 t2 = _mm512_shuffle_ps(r1, r3, _MM_SHUFFLE(1, 0, 1, 0));
141 Объявляет — const __m512 t3 = _mm512_shuffle_ps(r1, r3, _MM_SHUFFLE(3, 2, 3, 2));
143 Объявляет — const __m512 t4 = _mm512_shuffle_ps(r4, r6, _MM_SHUFFLE(1, 0, 1, 0));
145 Объявляет — const __m512 t5 = _mm512_shuffle_ps(r4, r6, _MM_SHUFFLE(3, 2, 3, 2));
147 Объявляет — const __m512 t6 = _mm512_shuffle_ps(r5, r7, _MM_SHUFFLE(1, 0, 1, 0));
149 Объявляет — const __m512 t7 = _mm512_shuffle_ps(r5, r7, _MM_SHUFFLE(3, 2, 3, 2));
151 Объявляет — const __m512i idx0 = _mm512_set_epi32( 27, 19, 26, 18, 25, 17, 24, 16, 11, 3, 10, 2, 9, 1, 8, 0);
153 Объявляет — const __m512i idx1 = _mm512_set_epi32( 31, 23, 30, 22, 29, 21, 28, 20, 15, 7, 14, 6, 13, 5, 12, 4);
157 Записывает в o0 значение _mm512_permutex2var_ps(t0, idx0, t4)
159 Записывает в o1 значение _mm512_permutex2var_ps(t1, idx0, t5)
161 Записывает в o2 значение _mm512_permutex2var_ps(t2, idx0, t6)
163 Записывает в o3 значение _mm512_permutex2var_ps(t3, idx0, t7)
165 Записывает в o4 значение _mm512_permutex2var_ps(t0, idx1, t4)
167 Записывает в o5 значение _mm512_permutex2var_ps(t1, idx1, t5)
169 Записывает в o6 значение _mm512_permutex2var_ps(t2, idx1, t6)
171 Записывает в o7 значение _mm512_permutex2var_ps(t3, idx1, t7)
```

<a id="sym-1810227"></a>

## faiss::get_compile_options

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 34 · prototype

```
std::string faiss::get_compile_options()
```

Комментарий исходника

```
get compile options
```

<a id="sym-1810228"></a>

## faiss::get_version

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 41 · prototype

```
std::string faiss::get_version()
```

Комментарий исходника

```
Expose Faiss version as a string
```

<a id="sym-1810229"></a>

## faiss::getmillisecs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 44 · prototype

```
double faiss::getmillisecs()
```

Комментарий исходника

```
ms elapsed since some arbitrary epoch
```

<a id="sym-1810230"></a>

## faiss::get_mem_usage_kb

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 47 · prototype

```
size_t faiss::get_mem_usage_kb()
```

Комментарий исходника

```
get current RSS usage in kB
```

<a id="sym-1810231"></a>

## faiss::get_cycles

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 49 · prototype

```
uint64_t faiss::get_cycles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810232"></a>

## faiss::reflection

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 56 · prototype

```
void faiss::reflection(const float * u,float * x,size_t n,size_t d,size_t nu)
```

Комментарий исходника

```
perform a reflection (not an efficient implementation, just for test )
```

<a id="sym-1810233"></a>

## faiss::matrix_qr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 61 · prototype

```
void faiss::matrix_qr(int m,int n,float * a)
```

Комментарий исходника

```
compute the Q of the QR decomposition for m > n
@param a   size n * m: input matrix and output Q
```

<a id="sym-1810234"></a>

## faiss::ranklist_handle_ties

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 64 · prototype

```
void faiss::ranklist_handle_ties(int k,int64_t * idx,const float * dis)
```

Комментарий исходника

```
distances are supposed to be sorted. Sorts indices with same distance
```

<a id="sym-1810235"></a>

## faiss::ranklist_intersection_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 69 · prototype

```
size_t faiss::ranklist_intersection_size(size_t k1,const int64_t * v1,size_t k2,const int64_t * v2)
```

Комментарий исходника

```
count the number of common elements between v1 and v2
algorithm = sorting + bisection to avoid double-counting duplicates
```

<a id="sym-1810236"></a>

## faiss::merge_result_table_with

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 83 · prototype

```
size_t faiss::merge_result_table_with(size_t n,size_t k,int64_t * I0,float * D0,const int64_t * I1,const float * D1,bool keep_min=true,int64_t translation=0)
```

Комментарий исходника

```
merge a result table into another one

@param I0, D0       first result table, size (n, k)
@param I1, D1       second result table, size (n, k)
@param keep_min     if true, keep min values, otherwise keep max
@param translation  add this value to all I1's indexes
@return             nb of values that were taken from the second table
```

<a id="sym-1810237"></a>

## faiss::imbalance_factor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 95 · prototype

```
double faiss::imbalance_factor(int64_t n,int k,const int64_t * assign)
```

Комментарий исходника

```
a balanced assignment has a IF of 1, a completely unbalanced assignment has
an IF = k.
```

<a id="sym-1810238"></a>

## faiss::imbalance_factor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 98 · prototype

```
double faiss::imbalance_factor(int k,const int64_t * hist)
```

Комментарий исходника

```
same, takes a histogram as input
```

<a id="sym-1810239"></a>

## faiss::ivec_hist

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 101 · prototype

```
int faiss::ivec_hist(size_t n,const int * v,int vmax,int * hist)
```

Комментарий исходника

```
compute histogram on v
```

<a id="sym-1810240"></a>

## faiss::bincode_hist

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 108 · prototype

```
void faiss::bincode_hist(size_t n,size_t nbits,const uint8_t * codes,int * hist)
```

Комментарий исходника

```
Compute histogram of bits on a code array

@param codes   size(n, nbits / 8)
@param hist    size(nbits): nb of 1s in the array of codes
```

<a id="sym-1810241"></a>

## faiss::ivec_checksum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 111 · prototype

```
uint64_t faiss::ivec_checksum(size_t n,const int32_t * a)
```

Комментарий исходника

```
compute a checksum on a table.
```

<a id="sym-1810242"></a>

## faiss::bvec_checksum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 114 · prototype

```
uint64_t faiss::bvec_checksum(size_t n,const uint8_t * a)
```

Комментарий исходника

```
compute a checksum on a table.
```

<a id="sym-1810243"></a>

## faiss::bvecs_checksum

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 123 · prototype

```
void faiss::bvecs_checksum(size_t n,size_t d,const uint8_t * a,uint64_t * cs)
```

Комментарий исходника

```
compute checksums for the rows of a matrix

@param n   number of rows
@param d   size per row
@param a   matrix to handle, size n * d
@param cs  output checksums, size n
```

<a id="sym-1810244"></a>

## faiss::fvecs_maybe_subsample

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 134 · prototype

```
const float * faiss::fvecs_maybe_subsample(size_t d,size_t * n,size_t nmax,const float * x,bool verbose=false,int64_t seed=1234)
```

Комментарий исходника

```
random subsamples a set of vectors if there are too many of them

@param d      dimension of the vectors
@param n      on input: nb of input vectors, output: nb of output vectors
@param nmax   max nb of vectors to keep
@param x      input array, size *n-by-d
@param seed   random seed to use for sampling
@return       x or an array allocated with new [] with *n vectors
```

<a id="sym-1810245"></a>

## faiss::binary_to_real

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 148 · prototype

```
void faiss::binary_to_real(size_t d,const uint8_t * x_in,float * x_out)
```

Комментарий исходника

```
Convert binary vector to +1/-1 valued float vector.

@param d      dimension of the vector (multiple of 8)
@param x_in   input binary vector (uint8_t table of size d / 8)
@param x_out  output float vector (float table of size d)
```

<a id="sym-1810246"></a>

## faiss::real_to_binary

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 157 · prototype

```
void faiss::real_to_binary(size_t d,const float * x_in,uint8_t * x_out)
```

Комментарий исходника

```
Convert float vector to binary vector. Components > 0 are converted to 1,
others to 0.

@param d      dimension of the vector (multiple of 8)
@param x_in   input float vector (float table of size d)
@param x_out  output binary vector (uint8_t table of size d / 8)
```

<a id="sym-1810247"></a>

## faiss::hash_bytes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 160 · prototype

```
uint64_t faiss::hash_bytes(const uint8_t * bytes,int64_t n)
```

Комментарий исходника

```
A reasonable hashing function
```

<a id="sym-1810248"></a>

## faiss::check_openmp

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 163 · prototype

```
bool faiss::check_openmp()
```

Комментарий исходника

```
Whether OpenMP annotations were respected.
```

<a id="sym-1810249"></a>

## faiss::CombinerRangeKNN::CombinerRangeKNN

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 175 · function

```
faiss::CombinerRangeKNN::CombinerRangeKNN(int64_t nq,size_t k,T r2,bool keep_max)
```

AST · строки 175–176

```
176 Инициализирует — : nq(nq), k(k), r2(r2), keep_max(keep_max)
176 Пустое тело функции.
```

<a id="sym-1810250"></a>

## faiss::CombinerRangeKNN::compute_sizes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 192 · prototype

```
void faiss::CombinerRangeKNN::compute_sizes(int64_t * L_res)
```

Комментарий исходника

```
Phase 1: compute sizes into limits array (of size nq + 1)
```

<a id="sym-1810251"></a>

## faiss::CombinerRangeKNN::write_result

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 196 · prototype

```
void faiss::CombinerRangeKNN::write_result(T * D_res,int64_t * I_res)
```

Комментарий исходника

```
Phase 2: caller allocates D_res and I_res (size L_res[nq])
Phase 3: fill in D_res and I_res
```

<a id="sym-1810252"></a>

## faiss::CodeSet::CodeSet

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 203 · function

```
faiss::CodeSet::CodeSet(size_t d)
```

AST · строки 203–203

```
203 Инициализирует — : d(d)
203 Пустое тело функции.
```

<a id="sym-1810253"></a>

## faiss::CodeSet::insert

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/utils.h, строка 204 · prototype

```
void faiss::CodeSet::insert(size_t n,const uint8_t * codes,bool * inserted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810254"></a>

## omp_get_max_threads

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 18 · function

```
int omp_get_max_threads(void)
```

AST · строки 18–18

```
18 Возвращает 1
```

<a id="sym-1810255"></a>

## omp_get_num_threads

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 19 · function

```
int omp_get_num_threads(void)
```

AST · строки 19–19

```
19 Возвращает 1
```

<a id="sym-1810256"></a>

## omp_get_thread_num

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 20 · function

```
int omp_get_thread_num(void)
```

AST · строки 20–20

```
20 Возвращает 0
```

<a id="sym-1810257"></a>

## omp_in_parallel

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 21 · function

```
int omp_in_parallel(void)
```

AST · строки 21–21

```
21 Возвращает 0
```

<a id="sym-1810258"></a>

## omp_get_nested

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 22 · function

```
int omp_get_nested(void)
```

AST · строки 22–22

```
22 Возвращает 0
```

<a id="sym-1810259"></a>

## omp_set_nested

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 23 · function

```
void omp_set_nested(int val)
```

AST · строки 23–23

```
23 Операция — (void)val
```

<a id="sym-1810260"></a>

## omp_set_num_threads

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 24 · function

```
void omp_set_num_threads(int num)
```

AST · строки 24–24

```
24 Операция — (void)num
```

<a id="sym-1810261"></a>

## omp_init_lock

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 25 · function

```
void omp_init_lock(omp_lock_t * lock)
```

AST · строки 25–25

```
25 Операция — (void)lock
```

<a id="sym-1810262"></a>

## omp_destroy_lock

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 26 · function

```
void omp_destroy_lock(omp_lock_t * lock)
```

AST · строки 26–26

```
26 Операция — (void)lock
```

<a id="sym-1810263"></a>

## omp_set_lock

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 27 · function

```
void omp_set_lock(omp_lock_t * lock)
```

AST · строки 27–27

```
27 Операция — (void)lock
```

<a id="sym-1810264"></a>

## omp_unset_lock

Source/ThirdParty/FAISS/omp_stub/omp.h, строка 28 · function

```
void omp_unset_lock(omp_lock_t * lock)
```

AST · строки 28–28

```
28 Операция — (void)lock
```

<a id="sym-1810265"></a>

## FbxSetMallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 52 · prototype

```
FBXSDK_DLL void FbxSetMallocHandler(FbxMallocProc pHandler)
```

Комментарий исходника

```
Set the global memory allocation function used internally by the FBX SDK.
\param pHandler Function pointer that implements the necessary procedure to allocate memory in the system.
```

<a id="sym-1810266"></a>

## FbxSetCallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 56 · prototype

```
FBXSDK_DLL void FbxSetCallocHandler(FbxCallocProc pHandler)
```

Комментарий исходника

```
Set the global zero'd memory allocation function used internally by the FBX SDK.
\param pHandler Function pointer that implements the necessary procedure to allocate zero'd memory in the system.
```

<a id="sym-1810267"></a>

## FbxSetReallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 60 · prototype

```
FBXSDK_DLL void FbxSetReallocHandler(FbxReallocProc pHandler)
```

Комментарий исходника

```
Set the global memory re-allocation function used internally by the FBX SDK.
\param pHandler Function pointer that implements the necessary procedure to re-allocate memory in the system.
```

<a id="sym-1810268"></a>

## FbxSetFreeHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 64 · prototype

```
FBXSDK_DLL void FbxSetFreeHandler(FbxFreeProc pHandler)
```

Комментарий исходника

```
Set the global memory freeing function used internally by the FBX SDK.
\param pHandler Function pointer that implements the necessary procedure to free memory in the system.
```

<a id="sym-1810269"></a>

## FbxGetMallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 68 · prototype

```
FBXSDK_DLL FbxMallocProc FbxGetMallocHandler()
```

Комментарий исходника

```
Get the global memory allocation function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal malloc
```

<a id="sym-1810270"></a>

## FbxGetCallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 72 · prototype

```
FBXSDK_DLL FbxCallocProc FbxGetCallocHandler()
```

Комментарий исходника

```
Get the global zero'd memory allocation function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal calloc
```

<a id="sym-1810271"></a>

## FbxGetReallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 76 · prototype

```
FBXSDK_DLL FbxReallocProc FbxGetReallocHandler()
```

Комментарий исходника

```
Get the global memory re-allocation function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal realloc
```

<a id="sym-1810272"></a>

## FbxGetFreeHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 80 · prototype

```
FBXSDK_DLL FbxFreeProc FbxGetFreeHandler()
```

Комментарий исходника

```
Get the global memory freeing function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal free
```

<a id="sym-1810273"></a>

## FbxGetDefaultMallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 84 · prototype

```
FBXSDK_DLL FbxMallocProc FbxGetDefaultMallocHandler()
```

Комментарий исходника

```
Get the default global memory allocation function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal malloc
```

<a id="sym-1810274"></a>

## FbxGetDefaultCallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 88 · prototype

```
FBXSDK_DLL FbxCallocProc FbxGetDefaultCallocHandler()
```

Комментарий исходника

```
Get the default global zero'd memory allocation function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal calloc
```

<a id="sym-1810275"></a>

## FbxGetDefaultReallocHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 92 · prototype

```
FBXSDK_DLL FbxReallocProc FbxGetDefaultReallocHandler()
```

Комментарий исходника

```
Get the default global memory re-allocation function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal realloc
```

<a id="sym-1810276"></a>

## FbxGetDefaultFreeHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 96 · prototype

```
FBXSDK_DLL FbxFreeProc FbxGetDefaultFreeHandler()
```

Комментарий исходника

```
Get the default global memory freeing function used internally by the FBX SDK.
\return pHandler Function pointer on FBX's internal free
```

<a id="sym-1810277"></a>

## FbxAllocSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 102 · prototype

```
FBXSDK_DLL size_t FbxAllocSize(size_t pNbItems,size_t pItemSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810278"></a>

## FbxMalloc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 103 · prototype

```
FBXSDK_DLL void * FbxMalloc(size_t pSize)
```

[Одноимённые определения макроса](macros.md#macro-571)

<a id="sym-1810279"></a>

## FbxCalloc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 104 · prototype

```
FBXSDK_DLL void * FbxCalloc(size_t pCount,size_t pSize)
```

[Одноимённые определения макроса](macros.md#macro-569)

<a id="sym-1810280"></a>

## FbxRealloc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 105 · prototype

```
FBXSDK_DLL void * FbxRealloc(void * pData,size_t pSize)
```

[Одноимённые определения макроса](macros.md#macro-572)

<a id="sym-1810281"></a>

## FbxFree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 106 · prototype

```
FBXSDK_DLL void FbxFree(void * pData)
```

[Одноимённые определения макроса](macros.md#macro-570)

Употребления имени в той же области · [строка 346](symbols-1811.md#sym-1810397) · [строка 355](symbols-1811.md#sym-1810398) · [строка 411](symbols-1811.md#sym-1810400) · [строка 553](symbols-1811.md#sym-1810522)

<a id="sym-1810282"></a>

## FbxStrDup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 107 · prototype

```
FBXSDK_DLL char * FbxStrDup(const char * pString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810283"></a>

## FbxStrDupWC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 108 · prototype

```
FBXSDK_DLL wchar_t * FbxStrDupWC(const wchar_t * pString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810284"></a>

## FbxMallocDebug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 112 · prototype

```
FBXSDK_DLL void * FbxMallocDebug(size_t pSize,int pBlock,const char * pFile,int pLine)
```

Комментарий исходника

```
These versions of allocators use the default system mallocs, and on Windows we also pass the debugging parameters.
If you define FBXSDK_ALLOC_DEBUG in your project, the FBX SDK will use these debug versions everywhere.
```

<a id="sym-1810285"></a>

## FbxCallocDebug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 113 · prototype

```
FBXSDK_DLL void * FbxCallocDebug(size_t pCount,size_t pSize,int pBlock,const char * pFile,int pLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810286"></a>

## FbxReallocDebug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 114 · prototype

```
FBXSDK_DLL void * FbxReallocDebug(void * pData,size_t pSize,int pBlock,const char * pFile,int pLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810287"></a>

## FbxFreeDebug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 115 · prototype

```
FBXSDK_DLL void FbxFreeDebug(void * pData,int pBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810288"></a>

## FbxDeletionPolicyDefault::DeleteIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 131 · function

```
void FbxDeletionPolicyDefault::DeleteIt(Type ** pPtr)
```

AST · строки 131–138

```
133 Если ( *pPtr )
135   Операция — delete *pPtr
136   Записывает в *pPtr значение NULL
```

<a id="sym-1810289"></a>

## FbxDeletionPolicyArray::DeleteIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 146 · function

```
void FbxDeletionPolicyArray::DeleteIt(Type ** pPtr)
```

AST с фрагментами · строки 146–153

```
148 Если (*pPtr)
150   Операция — delete[] *pPtr
151   Записывает в *pPtr значение NULL
```

<a id="sym-1810290"></a>

## FbxDelete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 157 · prototype

```
void FbxDelete(T * p)
```

Комментарий исходника

```
! Deletion policy for pointer template classes that uses the FbxDelete() function.
```

<a id="sym-1810291"></a>

## FbxDelete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 158 · prototype

```
void FbxDelete(const T * p)
```

Комментарий исходника

```
! Deletion policy for pointer template classes that uses the FbxDelete() function.
```

<a id="sym-1810292"></a>

## FbxDeletionPolicyDelete::DeleteIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 163 · function

```
void FbxDeletionPolicyDelete::DeleteIt(Type ** mPtr)
```

AST · строки 163–170

```
165 Если ( *mPtr )
167   Вызывает FbxDelete(*mPtr)
168   Записывает в *mPtr значение NULL
```

<a id="sym-1810293"></a>

## FbxDeletionPolicyFree::DeleteIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 178 · function

```
void FbxDeletionPolicyFree::DeleteIt(Type ** pPtr)
```

AST · строки 178–185

```
180 Если ( *pPtr )
182   Вызывает FbxFree(*pPtr)
183   Записывает в *pPtr значение NULL
```

<a id="sym-1810294"></a>

## FbxDeletionPolicyObject::DeleteIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 193 · function

```
void FbxDeletionPolicyObject::DeleteIt(Type ** pPtr)
```

AST · строки 193–200

```
195 Если ( *pPtr )
197   Вызывает (*pPtr)->Destroy()
198   Записывает в *pPtr значение NULL
```

<a id="sym-1810295"></a>

## FbxAutoPtr::FbxAutoPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 210 · function

```
FbxAutoPtr::FbxAutoPtr(Type * pPtr=0)
```

AST · строки 210–210

```
210 Инициализирует — : mPtr(pPtr)
210 Пустое тело функции.
```

<a id="sym-1810296"></a>

## FbxAutoPtr::~FbxAutoPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 213 · function

```
FbxAutoPtr::~FbxAutoPtr()
```

Передаёт управление Policy::DeleteIt с аргументами &mPtr. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает Policy::DeleteIt(&mPtr)
```

<a id="sym-1810297"></a>

## FbxAutoPtr::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 216 · function

```
Type * FbxAutoPtr::Get() const
```

AST · строки 216–216

```
216 Возвращает mPtr
```

<a id="sym-1810298"></a>

## FbxAutoPtr::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 219 · function

```
Type * FbxAutoPtr::operator ->() const
```

AST · строки 219–219

```
219 Возвращает mPtr
```

<a id="sym-1810299"></a>

## FbxAutoPtr::operator Type*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 222 · function

```
FbxAutoPtr::operator Type*() const
```

Границы Ctags · строки 222–222

```
222 Возвращает mPtr
```

<a id="sym-1810300"></a>

## FbxAutoPtr::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 225 · function

```
Type & FbxAutoPtr::operator *() const
```

Границы Ctags · строки 225–225

```
225 Возвращает *mPtr
```

<a id="sym-1810301"></a>

## FbxAutoPtr::operator !

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 228 · function

```
bool FbxAutoPtr::operator !() const
```

Результат определяет оператор == для левого операнда mPtr и правого операнда 0.

AST · строки 228–228

```
228 Возвращает mPtr == 0
```

<a id="sym-1810302"></a>

## FbxAutoPtr::operator bool

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 231 · function

```
FbxAutoPtr::operator bool() const
```

Результат определяет оператор != для левого операнда mPtr и правого операнда 0.

Границы Ctags · строки 231–231

```
231 Возвращает mPtr != 0
```

<a id="sym-1810303"></a>

## FbxAutoPtr::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 234 · function

```
void FbxAutoPtr::Reset(Type * pPtr=0)
```

AST · строки 234–238

```
236 Вызывает FBX_ASSERT(pPtr == 0 || pPtr != mPtr)
237 Вызывает FbxAutoPtr<Type, Policy>(pPtr).Swap(*this)
```

<a id="sym-1810304"></a>

## FbxAutoPtr::Swap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 241 · function

```
void FbxAutoPtr::Swap(FbxAutoPtr & pOther)
```

AST · строки 241–246

```
243 Объявляет — Type* TmpPtr = pOther.mPtr;
244 Записывает в pOther.mPtr значение mPtr
245 Записывает в mPtr значение TmpPtr
```

<a id="sym-1810305"></a>

## FbxAutoPtr::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 249 · function

```
Type * FbxAutoPtr::Release()
```

AST · строки 249–254

```
251 Объявляет — Type* TmpPtr = mPtr;
252 Записывает в mPtr значение NULL
253 Возвращает TmpPtr
```

<a id="sym-1810306"></a>

## FbxAutoPtr::FbxAutoPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 261 · prototype

```
FbxAutoPtr::FbxAutoPtr(const FbxAutoPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810307"></a>

## FbxAutoPtr::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 262 · prototype

```
FbxAutoPtr & FbxAutoPtr::operator =(const FbxAutoPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810308"></a>

## FbxAutoFreePtr::FbxAutoFreePtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 273 · function

```
FbxAutoFreePtr::FbxAutoFreePtr(Type * pPtr=0)
```

AST · строки 273–273

```
273 Инициализирует — : FbxAutoPtr<Type, FbxDeletionPolicyFree<Type> >(pPtr)
273 Пустое тело функции.
```

<a id="sym-1810309"></a>

## FbxAutoDeletePtr::FbxAutoDeletePtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 281 · function

```
FbxAutoDeletePtr::FbxAutoDeletePtr(Type * pPtr=0)
```

AST · строки 281–281

```
281 Инициализирует — : FbxAutoPtr<Type, FbxDeletionPolicyDelete<Type> >(pPtr)
281 Пустое тело функции.
```

<a id="sym-1810310"></a>

## FbxAutoDestroyPtr::FbxAutoDestroyPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 289 · function

```
FbxAutoDestroyPtr::FbxAutoDestroyPtr(Type * pPtr=0)
```

AST · строки 289–289

```
289 Инициализирует — : FbxAutoPtr<Type, FbxDeletionPolicyObject<Type> >(pPtr)
289 Пустое тело функции.
```

<a id="sym-1810311"></a>

## RefCount::RefCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 299 · function

```
RefCount::RefCount()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–299

```
299 Вызывает Init()
```

<a id="sym-1810312"></a>

## RefCount::~RefCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 300 · function

```
RefCount::~RefCount()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 300–300

```
300 Вызывает Init()
```

<a id="sym-1810313"></a>

## RefCount::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 302 · function

```
void RefCount::Init()
```

Выполняет присваивание count из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–302

```
302 Записывает в count значение 0
```

<a id="sym-1810314"></a>

## RefCount::IncRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 303 · function

```
void RefCount::IncRef()
```

AST · строки 303–303

```
303 Операция — count++
```

<a id="sym-1810315"></a>

## RefCount::DecRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 304 · function

```
int RefCount::DecRef()
```

AST · строки 304–304

```
304 Операция — count--
304 Если (count < 0)
304   Записывает в count значение 0
304 Возвращает count
```

<a id="sym-1810316"></a>

## FbxSharedPtr::FbxSharedPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 314 · function

```
FbxSharedPtr::FbxSharedPtr()
```

AST · строки 314–317

```
314 Инициализирует — : mPtr(0), mRef(0)
317 Пустое тело функции.
```

<a id="sym-1810317"></a>

## FbxSharedPtr::FbxSharedPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 320 · function

```
FbxSharedPtr::FbxSharedPtr(Type * pPtr)
```

AST · строки 320–330

```
320 Инициализирует — : mPtr(pPtr), mRef(0)
324 Если (pPtr != 0)
326   Записывает в mRef значение (RefCount*)FbxMalloc(sizeof(RefCount))
327   Вызывает mRef->Init()
328   Вызывает mRef->IncRef()
```

<a id="sym-1810318"></a>

## FbxSharedPtr::FbxSharedPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 333 · function

```
FbxSharedPtr::FbxSharedPtr(const FbxSharedPtr & pSPtr)
```

AST · строки 333–339

```
333 Инициализирует — : mPtr(pSPtr.mPtr), mRef(pSPtr.mRef)
337 Если (pSPtr.mPtr != 0 && mRef != 0)
338   Вызывает mRef->IncRef()
```

<a id="sym-1810319"></a>

## FbxSharedPtr::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 342 · function

```
FbxSharedPtr & FbxSharedPtr::operator =(const FbxSharedPtr & pSPtr)
```

Границы Ctags · строки 342–357

```
344 Если (this != &pSPtr)
346   Вызывает Reset()
348   Если (pSPtr.mPtr)
350     Записывает в mPtr значение pSPtr.mPtr
351     Записывает в mRef значение pSPtr.mRef
352     Вызывает FBX_ASSERT(mRef != NULL)
353     Вызывает mRef->IncRef()
356 Возвращает *this
```

<a id="sym-1810320"></a>

## FbxSharedPtr::~FbxSharedPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 360 · function

```
FbxSharedPtr::~FbxSharedPtr()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 360–360

```
360 Вызывает Destroy()
```

<a id="sym-1810321"></a>

## FbxSharedPtr::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 362 · function

```
void FbxSharedPtr::Destroy()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–362

```
362 Вызывает Reset()
```

<a id="sym-1810322"></a>

## FbxSharedPtr::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 365 · function

```
Type * FbxSharedPtr::Get() const
```

AST · строки 365–365

```
365 Возвращает mPtr
```

<a id="sym-1810323"></a>

## FbxSharedPtr::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 368 · function

```
Type * FbxSharedPtr::operator ->() const
```

AST · строки 368–368

```
368 Возвращает mPtr
```

<a id="sym-1810324"></a>

## FbxSharedPtr::operator Type*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 371 · function

```
FbxSharedPtr::operator Type*() const
```

Границы Ctags · строки 371–371

```
371 Возвращает mPtr
```

<a id="sym-1810325"></a>

## FbxSharedPtr::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 374 · function

```
Type & FbxSharedPtr::operator *() const
```

Границы Ctags · строки 374–374

```
374 Возвращает *mPtr
```

<a id="sym-1810326"></a>

## FbxSharedPtr::operator !

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 377 · function

```
bool FbxSharedPtr::operator !() const
```

Результат определяет оператор == для левого операнда mPtr и правого операнда 0.

AST · строки 377–377

```
377 Возвращает mPtr == 0
```

<a id="sym-1810327"></a>

## FbxSharedPtr::operator bool

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 380 · function

```
FbxSharedPtr::operator bool() const
```

Результат определяет оператор != для левого операнда mPtr и правого операнда 0.

Границы Ctags · строки 380–380

```
380 Возвращает mPtr != 0
```

<a id="sym-1810328"></a>

## FbxSharedPtr::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 388 · function

```
void FbxSharedPtr::Reset()
```

AST · строки 388–400

```
390 Если (mRef)
392   Вызывает FBX_ASSERT(mPtr != 0)
393   Если (mRef->DecRef() == 0)
395     Вызывает Policy::DeleteIt(&mPtr)
396     Вызывает FbxFree(mRef)
397     Записывает в mRef значение NULL
```

<a id="sym-1810329"></a>

## FbxSharedFreePtr::FbxSharedFreePtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 412 · function

```
FbxSharedFreePtr::FbxSharedFreePtr(Type * pPtr=0)
```

AST · строки 412–412

```
412 Инициализирует — : FbxSharedPtr<Type, FbxDeletionPolicyFree<Type> >(pPtr)
412 Пустое тело функции.
```

<a id="sym-1810330"></a>

## FbxSharedDeletePtr::FbxSharedDeletePtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 420 · function

```
FbxSharedDeletePtr::FbxSharedDeletePtr(Type * pPtr=0)
```

AST · строки 420–420

```
420 Инициализирует — : FbxSharedPtr<Type, FbxDeletionPolicyDelete<Type> >(pPtr)
420 Пустое тело функции.
```

<a id="sym-1810331"></a>

## FbxSharedDestroyPtr::FbxSharedDestroyPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxalloc.h, строка 428 · function

```
FbxSharedDestroyPtr::FbxSharedDestroyPtr(Type * pPtr=0)
```

AST · строки 428–428

```
428 Инициализирует — : FbxSharedPtr<Type, FbxDeletionPolicyObject<Type> >(pPtr)
428 Пустое тело функции.
```

<a id="sym-1810332"></a>

## FbxAssertSetProc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxdebug.h, строка 41 · prototype

```
FBXSDK_DLL void FbxAssertSetProc(FbxAssertProc pAssertProc)
```

Комментарий исходника

```
Change the procedure used when assertion occurs.
\param pAssertProc The procedure to be called when assertions occurs.
```

<a id="sym-1810333"></a>

## FbxAssertSetDefaultProc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxdebug.h, строка 44 · prototype

```
FBXSDK_DLL void FbxAssertSetDefaultProc()
```

Комментарий исходника

```
! Change the procedure back to the default one.
```

<a id="sym-1810334"></a>

## _FbxAssert

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxdebug.h, строка 51 · prototype

```
FBXSDK_DLL void _FbxAssert(const char * pFileName,const char * pFunctionName,const unsigned int pLineNumber,bool pFormat,const char * pMessage,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810335"></a>

## _FbxTrace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxdebug.h, строка 52 · prototype

```
FBXSDK_DLL void _FbxTrace(const char * pMessage,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810336"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 42 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(bool)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810337"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 43 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(char)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810338"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 44 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810339"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 45 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(short)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810340"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 46 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810341"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 47 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(int)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810342"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 48 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810343"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 49 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(long)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810344"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 50 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810345"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 51 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(float)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810346"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 52 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(double)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810347"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 53 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(long double)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810348"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 54 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(long long)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810349"></a>

## FBXSDK_DEFINE_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 55 · prototype

```
FBXSDK_DEFINE_SIMPLE_TYPE(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-537)

<a id="sym-1810350"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 59 · function

```
T * FbxNew()
```

AST · строки 59–63

```
61 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
62 Возвращает new(p)T()
```

<a id="sym-1810351"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 65 · function

```
T * FbxNew(T1 & p1)
```

AST · строки 65–69

```
67 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
68 Возвращает new(p)T(p1)
```

<a id="sym-1810352"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 71 · function

```
T * FbxNew(const T1 & p1)
```

AST · строки 71–75

```
73 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
74 Возвращает new(p)T(p1)
```

<a id="sym-1810353"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 77 · function

```
T * FbxNew(T1 & p1,T2 & p2)
```

AST · строки 77–81

```
79 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
80 Возвращает new(p)T(p1, p2)
```

<a id="sym-1810354"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 83 · function

```
T * FbxNew(T1 & p1,const T2 & p2)
```

AST · строки 83–87

```
85 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
86 Возвращает new(p)T(p1, p2)
```

<a id="sym-1810355"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 89 · function

```
T * FbxNew(const T1 & p1,T2 & p2)
```

AST · строки 89–93

```
91 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
92 Возвращает new(p)T(p1, p2)
```

<a id="sym-1810356"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 95 · function

```
T * FbxNew(const T1 & p1,const T2 & p2)
```

AST · строки 95–99

```
97 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
98 Возвращает new(p)T(p1, p2)
```

<a id="sym-1810357"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 101 · function

```
T * FbxNew(T1 & p1,T2 & p2,T3 & p3)
```

AST · строки 101–105

```
103 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
104 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810358"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 107 · function

```
T * FbxNew(T1 & p1,T2 & p2,const T3 & p3)
```

AST · строки 107–111

```
109 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
110 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810359"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 113 · function

```
T * FbxNew(T1 & p1,const T2 & p2,T3 & p3)
```

AST · строки 113–117

```
115 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
116 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810360"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 119 · function

```
T * FbxNew(T1 & p1,const T2 & p2,const T3 & p3)
```

AST · строки 119–123

```
121 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
122 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810361"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 125 · function

```
T * FbxNew(const T1 & p1,T2 & p2,T3 & p3)
```

AST · строки 125–129

```
127 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
128 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810362"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 131 · function

```
T * FbxNew(const T1 & p1,T2 & p2,const T3 & p3)
```

AST · строки 131–135

```
133 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
134 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810363"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 137 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,T3 & p3)
```

AST · строки 137–141

```
139 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
140 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810364"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 143 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3)
```

AST · строки 143–147

```
145 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
146 Возвращает new(p)T(p1, p2, p3)
```

<a id="sym-1810365"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 149 · function

```
T * FbxNew(T1 & p1,T2 & p2,T3 & p3,T4 & p4)
```

AST · строки 149–153

```
151 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
152 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810366"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 155 · function

```
T * FbxNew(T1 & p1,T2 & p2,T3 & p3,const T4 & p4)
```

AST · строки 155–159

```
157 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
158 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810367"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 161 · function

```
T * FbxNew(T1 & p1,T2 & p2,const T3 & p3,T4 & p4)
```

AST · строки 161–165

```
163 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
164 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810368"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 167 · function

```
T * FbxNew(T1 & p1,T2 & p2,const T3 & p3,const T4 & p4)
```

AST · строки 167–171

```
169 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
170 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810369"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 173 · function

```
T * FbxNew(T1 & p1,const T2 & p2,T3 & p3,T4 & p4)
```

AST · строки 173–177

```
175 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
176 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810370"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 179 · function

```
T * FbxNew(T1 & p1,const T2 & p2,T3 & p3,const T4 & p4)
```

AST · строки 179–183

```
181 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
182 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810371"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 185 · function

```
T * FbxNew(T1 & p1,const T2 & p2,const T3 & p3,T4 & p4)
```

AST · строки 185–189

```
187 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
188 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810372"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 191 · function

```
T * FbxNew(T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4)
```

AST · строки 191–195

```
193 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
194 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810373"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 197 · function

```
T * FbxNew(const T1 & p1,T2 & p2,T3 & p3,T4 & p4)
```

AST · строки 197–201

```
199 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
200 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810374"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 203 · function

```
T * FbxNew(const T1 & p1,T2 & p2,T3 & p3,const T4 & p4)
```

AST · строки 203–207

```
205 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
206 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810375"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 209 · function

```
T * FbxNew(const T1 & p1,T2 & p2,const T3 & p3,T4 & p4)
```

AST · строки 209–213

```
211 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
212 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810376"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 215 · function

```
T * FbxNew(const T1 & p1,T2 & p2,const T3 & p3,const T4 & p4)
```

AST · строки 215–219

```
217 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
218 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810377"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 221 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,T3 & p3,T4 & p4)
```

AST · строки 221–225

```
223 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
224 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810378"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 227 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,T3 & p3,const T4 & p4)
```

AST · строки 227–231

```
229 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
230 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810379"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 233 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,T4 & p4)
```

AST · строки 233–237

```
235 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
236 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810380"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 239 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4)
```

AST · строки 239–243

```
241 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
242 Возвращает new(p)T(p1, p2, p3, p4)
```

<a id="sym-1810381"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 245 · function

```
T * FbxNew(T1 & p1,T2 & p2,T3 & p3,T4 & p4,T5 & p5)
```

AST · строки 245–249

```
247 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
248 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810382"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 251 · function

```
T * FbxNew(const T1 & p1,T2 & p2,T3 & p3,T4 & p4,T5 & p5)
```

AST · строки 251–255

```
253 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
254 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810383"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 257 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,T3 & p3,T4 & p4,T5 & p5)
```

AST · строки 257–261

```
259 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
260 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810384"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 263 · function

```
T * FbxNew(const T1 & p1,T2 & p2,const T3 & p3,T4 & p4,T5 & p5)
```

AST · строки 263–267

```
265 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
266 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810385"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 269 · function

```
T * FbxNew(const T1 & p1,T2 & p2,T3 & p3,const T4 & p4,T5 & p5)
```

AST · строки 269–273

```
271 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
272 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810386"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 275 · function

```
T * FbxNew(const T1 & p1,T2 & p2,T3 & p3,T4 & p4,const T5 & p5)
```

AST · строки 275–279

```
277 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
278 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810387"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 281 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,T4 & p4,T5 & p5)
```

AST · строки 281–285

```
283 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
284 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810388"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 287 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,T3 & p3,const T4 & p4,T5 & p5)
```

AST · строки 287–291

```
289 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
290 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810389"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 293 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,T3 & p3,T4 & p4,const T5 & p5)
```

AST · строки 293–297

```
295 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
296 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810390"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 299 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4,T5 & p5)
```

AST · строки 299–303

```
301 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
302 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810391"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 305 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,T4 & p4,const T5 & p5)
```

AST · строки 305–309

```
307 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
308 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810392"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 311 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4,const T5 & p5)
```

AST · строки 311–315

```
313 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
314 Возвращает new(p)T(p1,p2,p3,p4,p5)
```

<a id="sym-1810393"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 317 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4,const T5 & p5,const T6 & p6)
```

AST · строки 317–321

```
319 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
320 Возвращает new(p)T(p1,p2,p3,p4,p5,p6)
```

<a id="sym-1810394"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 323 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4,const T5 & p5,const T6 & p6,const T7 & p7)
```

AST · строки 323–327

```
325 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
326 Возвращает new(p)T(p1,p2,p3,p4,p5,p6,p7)
```

<a id="sym-1810395"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 329 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4,const T5 & p5,const T6 & p6,const T7 & p7,const T8 & p8)
```

AST · строки 329–333

```
331 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
332 Возвращает new(p)T(p1,p2,p3,p4,p5,p6,p7,p8)
```

<a id="sym-1810396"></a>

## FbxNew

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 335 · function

```
T * FbxNew(const T1 & p1,const T2 & p2,const T3 & p3,const T4 & p4,const T5 & p5,const T6 & p6,const T7 & p7,const T8 & p8,const T9 & p9)
```

AST · строки 335–339

```
337 Объявляет — T* p = (T*)FbxMalloc(sizeof(T));
338 Возвращает new(p)T(p1,p2,p3,p4,p5,p6,p7,p8,p9)
```

<a id="sym-1810397"></a>

## FbxDelete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 341 · function

```
void FbxDelete(T * p)
```

AST · строки 341–348

```
343 Если ( p )
345   Вызывает ((T*)p)->~T()
346   Вызывает FbxFree(p)
```

<a id="sym-1810398"></a>

## FbxDelete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 350 · function

```
void FbxDelete(const T * p)
```

AST · строки 350–357

```
352 Если ( p )
354   Вызывает ((T*)p)->~T()
355   Вызывает FbxFree(const_cast<T*>(p))
```

<a id="sym-1810399"></a>

## FbxNewArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 366 · function

```
T * FbxNewArray(const int n)
```

AST · строки 366–388

```
368 Объявляет — const size_t lSize = FbxAllocSize((size_t)n, sizeof(T));
369 Если ( FBXSDK_IS_SIMPLE_TYPE(T) )
371   Возвращает (T*)FbxMalloc(lSize)
373 Иначе
378   Объявляет — void* const pTmp = FbxMalloc(lSize + MALLOC_HEADER_SIZE);
379   Записывает в *static_cast<int*>(pTmp) значение n
380   Объявляет — T* const p = reinterpret_cast<T*>(static_cast<char*>(pTmp) + MALLOC_HEADER_SIZE);
382   Цикл — for( int i = 0; i < n; ++i )
384     Операция — new(p+i)T
386   Возвращает p
```

<a id="sym-1810400"></a>

## FbxDeleteArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxnew.h, строка 390 · function

```
void FbxDeleteArray(T * p)
```

AST · строки 390–418

```
392 Если ( p )
394   Если ( !FBXSDK_IS_SIMPLE_TYPE(T) )
397     Ветка препроцессора — #ifndef USING_LIBSTDCPP
398       Операция — typedef typename std::remove_const<T>::type TMutable;
399       Объявляет — TMutable* const pMutable = const_cast<TMutable*>(p);
401       Объявляет — void* const pTmp = reinterpret_cast<char*>(pMutable) - MALLOC_HEADER_SIZE;
402       Объявляет — const int n = *static_cast<int*>(pTmp);
403       Ветка препроцессора — #else
404         Объявляет — void* const pTmp = (char*)(p) - MALLOC_HEADER_SIZE;
405         Объявляет — const int n = *(int*)(pTmp);
407     Цикл — for( int i = 0; i < n; ++i )
409       Вызывает p[i].~T()
411     Вызывает FbxFree(pTmp)
413   Иначе
415     Вызывает FbxFree((void*)p)
```

<a id="sym-1810401"></a>

## FBXSDK_sprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 24 · function

```
int FBXSDK_sprintf(char * dst,size_t dstsize,const char * format,...)
```

AST · строки 24–24

```
24 Объявляет — va_list vl;
24 Вызывает va_start(vl, format)
24 Объявляет — int ret = vsprintf_s(dst, dstsize, format, vl);
24 Вызывает va_end(vl)
24 Возвращает ret
```

<a id="sym-1810402"></a>

## FBXSDK_snprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 25 · function

```
int FBXSDK_snprintf(char * dst,size_t dstsize,const char * format,...)
```

AST · строки 25–25

```
25 Объявляет — va_list vl;
25 Вызывает va_start(vl, format)
25 Объявляет — int ret = vsnprintf_s(dst, dstsize, _TRUNCATE, format, vl);
25 Вызывает va_end(vl)
25 Возвращает ret
```

<a id="sym-1810403"></a>

## FBXSDK_vsprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 26 · function

```
int FBXSDK_vsprintf(char * dst,size_t dstsize,const char * format,va_list vl)
```

Возвращает результат vsprintf_s с аргументами dst, dstsize, format, vl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает vsprintf_s(dst, dstsize, format, vl)
```

<a id="sym-1810404"></a>

## FBXSDK_vsnprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 27 · function

```
int FBXSDK_vsnprintf(char * dst,size_t dstsize,const char * format,va_list vl)
```

Возвращает результат vsnprintf_s с аргументами dst, dstsize, _TRUNCATE, format, vl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает vsnprintf_s(dst, dstsize, _TRUNCATE, format, vl)
```

<a id="sym-1810405"></a>

## FBXSDK_getpid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 40 · function

```
int FBXSDK_getpid()
```

AST · строки 40–40

```
40 Возвращает 0
```

<a id="sym-1810406"></a>

## FBXSDK_getcwd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 41 · function

```
char * FBXSDK_getcwd(char *,int)
```

AST · строки 41–41

```
41 Возвращает NULL
```

<a id="sym-1810407"></a>

## FBXSDK_sprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 50 · function

```
int FBXSDK_sprintf(char * dst,size_t dstsize,const char * format,...)
```

AST · строки 50–50

```
50 Объявляет — va_list vl;
50 Вызывает va_start(vl, format)
50 Объявляет — int ret = vsprintf(dst, format, vl);
50 Вызывает va_end(vl)
50 Возвращает ret
```

<a id="sym-1810408"></a>

## FBXSDK_snprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 51 · function

```
int FBXSDK_snprintf(char * dst,size_t dstsize,const char * format,...)
```

AST · строки 51–51

```
51 Объявляет — va_list vl;
51 Вызывает va_start(vl, format)
51 Объявляет — int ret = vsnprintf(dst, dstsize, format, vl);
51 Вызывает va_end(vl)
51 Возвращает ret
```

<a id="sym-1810409"></a>

## FBXSDK_vsprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 52 · function

```
int FBXSDK_vsprintf(char * dst,size_t dstsize,const char * format,va_list vl)
```

Возвращает результат vsprintf с аргументами dst, format, vl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает vsprintf(dst, format, vl)
```

<a id="sym-1810410"></a>

## FBXSDK_vsnprintf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxstdcompliant.h, строка 53 · function

```
int FBXSDK_vsnprintf(char * dst,size_t dstsize,const char * format,va_list vl)
```

Возвращает результат vsnprintf с аргументами dst, dstsize, format, vl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает vsnprintf(dst, dstsize, format, vl)
```

<a id="sym-1810411"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 162 · function

```
FbxChar FbxMin(const FbxChar)
```

AST · строки 162–162

```
162 Возвращает FBXSDK_CHAR_MIN
```

<a id="sym-1810412"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 163 · function

```
FbxUChar FbxMin(const FbxUChar)
```

AST · строки 163–163

```
163 Возвращает FBXSDK_UCHAR_MIN
```

<a id="sym-1810413"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 164 · function

```
FbxShort FbxMin(const FbxShort)
```

AST · строки 164–164

```
164 Возвращает FBXSDK_SHORT_MIN
```

<a id="sym-1810414"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 165 · function

```
FbxUShort FbxMin(const FbxUShort)
```

AST · строки 165–165

```
165 Возвращает FBXSDK_USHORT_MIN
```

<a id="sym-1810415"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 166 · function

```
FbxInt FbxMin(const FbxInt)
```

AST · строки 166–166

```
166 Возвращает FBXSDK_INT_MIN
```

<a id="sym-1810416"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 167 · function

```
FbxUInt FbxMin(const FbxUInt)
```

AST · строки 167–167

```
167 Возвращает FBXSDK_UINT_MIN
```

<a id="sym-1810417"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 168 · function

```
FbxLongLong FbxMin(const FbxLongLong)
```

AST · строки 168–168

```
168 Возвращает FBXSDK_LONGLONG_MIN
```

<a id="sym-1810418"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 169 · function

```
FbxULongLong FbxMin(const FbxULongLong)
```

AST · строки 169–169

```
169 Возвращает FBXSDK_ULONGLONG_MIN
```

<a id="sym-1810419"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 170 · function

```
FbxFloat FbxMin(const FbxFloat)
```

AST · строки 170–170

```
170 Возвращает FBXSDK_FLOAT_MIN
```

<a id="sym-1810420"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 171 · function

```
FbxDouble FbxMin(const FbxDouble)
```

AST · строки 171–171

```
171 Возвращает FBXSDK_DOUBLE_MIN
```

<a id="sym-1810421"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 173 · function

```
FbxChar FbxMax(const FbxChar)
```

AST · строки 173–173

```
173 Возвращает FBXSDK_CHAR_MAX
```

<a id="sym-1810422"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 174 · function

```
FbxUChar FbxMax(const FbxUChar)
```

AST · строки 174–174

```
174 Возвращает FBXSDK_UCHAR_MAX
```

<a id="sym-1810423"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 175 · function

```
FbxShort FbxMax(const FbxShort)
```

AST · строки 175–175

```
175 Возвращает FBXSDK_SHORT_MAX
```

<a id="sym-1810424"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 176 · function

```
FbxUShort FbxMax(const FbxUShort)
```

AST · строки 176–176

```
176 Возвращает FBXSDK_USHORT_MAX
```

<a id="sym-1810425"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 177 · function

```
FbxInt FbxMax(const FbxInt)
```

AST · строки 177–177

```
177 Возвращает FBXSDK_INT_MAX
```

<a id="sym-1810426"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 178 · function

```
FbxUInt FbxMax(const FbxUInt)
```

AST · строки 178–178

```
178 Возвращает FBXSDK_UINT_MAX
```

<a id="sym-1810427"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 179 · function

```
FbxLongLong FbxMax(const FbxLongLong)
```

AST · строки 179–179

```
179 Возвращает FBXSDK_LONGLONG_MAX
```

<a id="sym-1810428"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 180 · function

```
FbxULongLong FbxMax(const FbxULongLong)
```

AST · строки 180–180

```
180 Возвращает FBXSDK_ULONGLONG_MAX
```

<a id="sym-1810429"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 181 · function

```
FbxFloat FbxMax(const FbxFloat)
```

AST · строки 181–181

```
181 Возвращает FBXSDK_FLOAT_MAX
```

<a id="sym-1810430"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 182 · function

```
FbxDouble FbxMax(const FbxDouble)
```

AST · строки 182–182

```
182 Возвращает FBXSDK_DOUBLE_MAX
```

<a id="sym-1810431"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 185 · function

```
FbxLong FbxMin(const FbxLong)
```

AST · строки 185–185

```
185 Возвращает FBXSDK_LONG_MIN
```

<a id="sym-1810432"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 186 · function

```
FbxULong FbxMin(const FbxULong)
```

AST · строки 186–186

```
186 Возвращает FBXSDK_ULONG_MIN
```

<a id="sym-1810433"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 187 · function

```
FbxLong FbxMax(const FbxLong)
```

AST · строки 187–187

```
187 Возвращает FBXSDK_LONG_MAX
```

<a id="sym-1810434"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 188 · function

```
FbxULong FbxMax(const FbxULong)
```

AST · строки 188–188

```
188 Возвращает FBXSDK_ULONG_MAX
```

<a id="sym-1810435"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 191 · function

```
T FbxMin(const T)
```

Границы Ctags · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1810436"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 192 · function

```
T FbxMax(const T)
```

Границы Ctags · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1810437"></a>

## FbxMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 194 · function

```
T FbxMin(const T x,const T y)
```

AST · строки 194–194

```
194 Возвращает (x < y) ? x : y
```

<a id="sym-1810438"></a>

## FbxMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 195 · function

```
T FbxMax(const T x,const T y)
```

AST · строки 195–195

```
195 Возвращает (x > y) ? x : y
```

<a id="sym-1810439"></a>

## FbxVectorTemplate2::FbxVectorTemplate2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 202 · function

```
FbxVectorTemplate2::FbxVectorTemplate2()
```

AST · строки 202–202

```
202 Записывает в *this значение T(0)
```

<a id="sym-1810440"></a>

## FbxVectorTemplate2::FbxVectorTemplate2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 203 · function

```
FbxVectorTemplate2::FbxVectorTemplate2(T pValue)
```

AST · строки 203–203

```
203 Записывает в *this значение pValue
```

<a id="sym-1810441"></a>

## FbxVectorTemplate2::FbxVectorTemplate2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 204 · function

```
FbxVectorTemplate2::FbxVectorTemplate2(T pData0,T pData1)
```

AST · строки 204–204

```
204 Записывает в mData[0] значение pData0
204 Записывает в mData[1] значение pData1
```

<a id="sym-1810442"></a>

## FbxVectorTemplate2::~FbxVectorTemplate2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 205 · function

```
FbxVectorTemplate2::~FbxVectorTemplate2()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1810443"></a>

## FbxVectorTemplate2::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 206 · function

```
T & FbxVectorTemplate2::operator [](int pIndex)
```

Возвращает результат индексирования mData значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 206–206

```
206 Возвращает mData[pIndex]
```

<a id="sym-1810444"></a>

## FbxVectorTemplate2::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 207 · function

```
const T & FbxVectorTemplate2::operator [](int pIndex) const
```

Возвращает результат индексирования mData значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 207–207

```
207 Возвращает mData[pIndex]
```

<a id="sym-1810445"></a>

## FbxVectorTemplate2::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 208 · function

```
FbxVectorTemplate2<T> & FbxVectorTemplate2::operator =(const T & pValue)
```

Границы Ctags · строки 208–208

```
208 Записывает в mData[0] значение pValue
208 Записывает в mData[1] значение pValue
208 Возвращает *this
```

<a id="sym-1810446"></a>

## FbxVectorTemplate2::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 209 · function

```
FbxVectorTemplate2<T> & FbxVectorTemplate2::operator =(const FbxVectorTemplate2<T> & pVector)
```

Границы Ctags · строки 209–209

```
209 Записывает в mData[0] значение pVector.mData[0]
209 Записывает в mData[1] значение pVector.mData[1]
209 Возвращает *this
```

<a id="sym-1810447"></a>

## FbxVectorTemplate2::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 210 · function

```
bool FbxVectorTemplate2::operator ==(const FbxVectorTemplate2<T> & pVector) const
```

AST · строки 210–210

```
210 Возвращает ((mData[0] == pVector.mData[0]) && (mData[1] == pVector.mData[1]))
```

<a id="sym-1810448"></a>

## FbxVectorTemplate2::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 211 · function

```
bool FbxVectorTemplate2::operator !=(const FbxVectorTemplate2<T> & pVector) const
```

AST · строки 211–211

```
211 Возвращает !operator==( pVector )
```

<a id="sym-1810449"></a>

## FbxVectorTemplate2::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 212 · function

```
T * FbxVectorTemplate2::Buffer()
```

AST · строки 212–212

```
212 Возвращает mData
```

<a id="sym-1810450"></a>

## FbxVectorTemplate2::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 213 · function

```
const T * FbxVectorTemplate2::Buffer() const
```

AST · строки 213–213

```
213 Возвращает mData
```

<a id="sym-1810451"></a>

## FbxVectorTemplate3::FbxVectorTemplate3

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 220 · function

```
FbxVectorTemplate3::FbxVectorTemplate3()
```

AST · строки 220–220

```
220 Записывает в *this значение T(0)
```

<a id="sym-1810452"></a>

## FbxVectorTemplate3::FbxVectorTemplate3

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 221 · function

```
FbxVectorTemplate3::FbxVectorTemplate3(T pValue)
```

AST · строки 221–221

```
221 Записывает в *this значение pValue
```

<a id="sym-1810453"></a>

## FbxVectorTemplate3::FbxVectorTemplate3

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 222 · function

```
FbxVectorTemplate3::FbxVectorTemplate3(T pData0,T pData1,T pData2)
```

AST · строки 222–222

```
222 Записывает в mData[0] значение pData0
222 Записывает в mData[1] значение pData1
222 Записывает в mData[2] значение pData2
```

<a id="sym-1810454"></a>

## FbxVectorTemplate3::~FbxVectorTemplate3

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 223 · function

```
FbxVectorTemplate3::~FbxVectorTemplate3()
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1810455"></a>

## FbxVectorTemplate3::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 224 · function

```
T & FbxVectorTemplate3::operator [](int pIndex)
```

Возвращает результат индексирования mData значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 224–224

```
224 Возвращает mData[pIndex]
```

<a id="sym-1810456"></a>

## FbxVectorTemplate3::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 225 · function

```
const T & FbxVectorTemplate3::operator [](int pIndex) const
```

Возвращает результат индексирования mData значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 225–225

```
225 Возвращает mData[pIndex]
```

<a id="sym-1810457"></a>

## FbxVectorTemplate3::operator FbxVectorTemplate2<T>&

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 226 · function

```
FbxVectorTemplate3::operator FbxVectorTemplate2<T>&() const
```

Границы Ctags · строки 226–226

```
226 Возвращает *((FbxVectorTemplate2<T>*)this)
```

<a id="sym-1810458"></a>

## FbxVectorTemplate3::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 227 · function

```
FbxVectorTemplate3<T> & FbxVectorTemplate3::operator =(T const & pValue)
```

Границы Ctags · строки 227–227

```
227 Записывает в mData[0] значение pValue
227 Записывает в mData[1] значение pValue
227 Записывает в mData[2] значение pValue
227 Возвращает *this
```

<a id="sym-1810459"></a>

## FbxVectorTemplate3::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 228 · function

```
FbxVectorTemplate3<T> & FbxVectorTemplate3::operator =(const FbxVectorTemplate2<T> & pVector)
```

Границы Ctags · строки 228–228

```
228 Записывает в mData[0] значение pVector.mData[0]
228 Записывает в mData[1] значение pVector.mData[1]
228 Возвращает *this
```

<a id="sym-1810460"></a>

## FbxVectorTemplate3::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 229 · function

```
FbxVectorTemplate3<T> & FbxVectorTemplate3::operator =(const FbxVectorTemplate3<T> & pVector)
```

Границы Ctags · строки 229–229

```
229 Записывает в mData[0] значение pVector.mData[0]
229 Записывает в mData[1] значение pVector.mData[1]
229 Записывает в mData[2] значение pVector.mData[2]
229 Возвращает *this
```

<a id="sym-1810461"></a>

## FbxVectorTemplate3::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 230 · function

```
bool FbxVectorTemplate3::operator ==(const FbxVectorTemplate3<T> & pVector) const
```

AST · строки 230–230

```
230 Возвращает ((mData[0] == pVector.mData[0]) && (mData[1] == pVector.mData[1]) && (mData[2] == pVector.mData[2]))
```

<a id="sym-1810462"></a>

## FbxVectorTemplate3::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 231 · function

```
bool FbxVectorTemplate3::operator !=(const FbxVectorTemplate3<T> & pVector) const
```

AST · строки 231–231

```
231 Возвращает !operator==(pVector)
```

<a id="sym-1810463"></a>

## FbxVectorTemplate3::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 232 · function

```
T * FbxVectorTemplate3::Buffer()
```

AST · строки 232–232

```
232 Возвращает mData
```

<a id="sym-1810464"></a>

## FbxVectorTemplate3::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 233 · function

```
const T * FbxVectorTemplate3::Buffer() const
```

AST · строки 233–233

```
233 Возвращает mData
```

<a id="sym-1810465"></a>

## FbxVectorTemplate4::FbxVectorTemplate4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 240 · function

```
FbxVectorTemplate4::FbxVectorTemplate4()
```

AST · строки 240–240

```
240 Записывает в *this значение T(0)
```

<a id="sym-1810466"></a>

## FbxVectorTemplate4::FbxVectorTemplate4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 241 · function

```
FbxVectorTemplate4::FbxVectorTemplate4(T pValue)
```

AST · строки 241–241

```
241 Записывает в *this значение pValue
```

<a id="sym-1810467"></a>

## FbxVectorTemplate4::FbxVectorTemplate4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 242 · function

```
FbxVectorTemplate4::FbxVectorTemplate4(T pData0,T pData1,T pData2,T pData3)
```

AST · строки 242–242

```
242 Записывает в mData[0] значение pData0
242 Записывает в mData[1] значение pData1
242 Записывает в mData[2] значение pData2
242 Записывает в mData[3] значение pData3
```

<a id="sym-1810468"></a>

## FbxVectorTemplate4::~FbxVectorTemplate4

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 243 · function

```
FbxVectorTemplate4::~FbxVectorTemplate4()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1810469"></a>

## FbxVectorTemplate4::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 244 · function

```
T & FbxVectorTemplate4::operator [](int pIndex)
```

Возвращает результат индексирования mData значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 244–244

```
244 Возвращает mData[pIndex]
```

<a id="sym-1810470"></a>

## FbxVectorTemplate4::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 245 · function

```
const T & FbxVectorTemplate4::operator [](int pIndex) const
```

Возвращает результат индексирования mData значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 245–245

```
245 Возвращает mData[pIndex]
```

<a id="sym-1810471"></a>

## FbxVectorTemplate4::operator FbxVectorTemplate3<T>&

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 246 · function

```
FbxVectorTemplate4::operator FbxVectorTemplate3<T>&() const
```

Границы Ctags · строки 246–246

```
246 Возвращает *((FbxVectorTemplate3<T>*)this)
```

<a id="sym-1810472"></a>

## FbxVectorTemplate4::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 247 · function

```
FbxVectorTemplate4<T> & FbxVectorTemplate4::operator =(const T & pValue)
```

Границы Ctags · строки 247–247

```
247 Записывает в mData[0] значение pValue
247 Записывает в mData[1] значение pValue
247 Записывает в mData[2] значение pValue
247 Записывает в mData[3] значение pValue
247 Возвращает *this
```

<a id="sym-1810473"></a>

## FbxVectorTemplate4::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 248 · function

```
FbxVectorTemplate4<T> & FbxVectorTemplate4::operator =(const FbxVectorTemplate3<T> & pValue)
```

Границы Ctags · строки 248–248

```
248 Записывает в mData[0] значение pValue[0]
248 Записывает в mData[1] значение pValue[1]
248 Записывает в mData[2] значение pValue[2]
248 Возвращает *this
```

<a id="sym-1810474"></a>

## FbxVectorTemplate4::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 249 · function

```
FbxVectorTemplate4<T> & FbxVectorTemplate4::operator =(const FbxVectorTemplate4<T> & pVector)
```

Границы Ctags · строки 249–249

```
249 Записывает в mData[0] значение pVector.mData[0]
249 Записывает в mData[1] значение pVector.mData[1]
249 Записывает в mData[2] значение pVector.mData[2]
249 Записывает в mData[3] значение pVector.mData[3]
249 Возвращает *this
```

<a id="sym-1810475"></a>

## FbxVectorTemplate4::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 250 · function

```
bool FbxVectorTemplate4::operator ==(const FbxVectorTemplate4<T> & pVector) const
```

AST · строки 250–250

```
250 Возвращает ((mData[0] == pVector.mData[0]) && (mData[1] == pVector.mData[1]) && (mData[2] == pVector.mData[2]) && (mData[3] == pVector.mData[3]))
```

<a id="sym-1810476"></a>

## FbxVectorTemplate4::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 251 · function

```
bool FbxVectorTemplate4::operator !=(const FbxVectorTemplate4<T> & pVector) const
```

AST · строки 251–251

```
251 Возвращает !operator==( pVector )
```

<a id="sym-1810477"></a>

## FbxVectorTemplate4::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 252 · function

```
T * FbxVectorTemplate4::Buffer()
```

AST · строки 252–252

```
252 Возвращает mData
```

<a id="sym-1810478"></a>

## FbxVectorTemplate4::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/arch/fbxtypes.h, строка 253 · function

```
const T * FbxVectorTemplate4::Buffer() const
```

AST · строки 253–253

```
253 Возвращает mData
```

<a id="sym-1810479"></a>

## FbxArray::FbxArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 55 · function

```
FbxArray::FbxArray()
```

AST · строки 55–55

```
55 Инициализирует — : mData(NULL)
55 Пустое тело функции.
```

<a id="sym-1810480"></a>

## FbxArray::FbxArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 58 · function

```
FbxArray::FbxArray(const int pCapacity)
```

AST · строки 58–58

```
58 Инициализирует — : mData(NULL)
58 Если ( pCapacity > 0 )
58   Вызывает Reserve(pCapacity)
```

<a id="sym-1810481"></a>

## FbxArray::FbxArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 61 · function

```
FbxArray::FbxArray(const FbxArray & pArray)
```

AST · строки 61–61

```
61 Инициализирует — : mData(NULL)
61 Записывает в *this значение pArray
```

<a id="sym-1810482"></a>

## FbxArray::~FbxArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 65 · function

```
FbxArray::~FbxArray()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает Clear()
```

<a id="sym-1810483"></a>

## FbxArray::InsertAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 73 · function

```
int FbxArray::InsertAt(const int pIndex,const T & pElement,bool pCompact=false)
```

AST · строки 73–102

```
75 Вызывает FBX_ASSERT_RETURN_VALUE(pIndex >= 0, -1)
76 Объявляет — int lIndex = FbxMin(pIndex, GetSize());
77 Если ( GetSize() >= GetCapacity() )
79   Объявляет — T lElement = pElement;
80   Объявляет — int lNewCapacity = FbxMax(pCompact ? GetCapacity() + 1 : GetCapacity() * 2, 1);
81   Вызывает Allocate(lNewCapacity)
82   Вызывает FBX_ASSERT_RETURN_VALUE(mData, -1)
83   Записывает в mData->mCapacity значение lNewCapacity
84   Возвращает InsertAt(pIndex, lElement)
87 Если ( lIndex < GetSize() )
90   Если ( (&pElement >= &GetArray()[lIndex]) && (&pElement < &GetArray()[GetSize()]) )
92     Объявляет — T lElement = pElement;
93     Возвращает InsertAt(pIndex, lElement)
95   Вызывает memmove(&GetArray()[lIndex + 1], &GetArray()[lIndex], (GetSize() - lIndex) * sizeof(T))
98 Вызывает memcpy(&GetArray()[lIndex], &pElement, sizeof(T))
99 Операция — mData->mSize++
101 Возвращает lIndex
```

<a id="sym-1810484"></a>

## FbxArray::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 107 · function

```
int FbxArray::Add(const T & pElement)
```

AST · строки 107–110

```
109 Возвращает InsertAt(GetSize(), pElement)
```

<a id="sym-1810485"></a>

## FbxArray::AddUnique

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 115 · function

```
int FbxArray::AddUnique(const T & pElement)
```

AST · строки 115–119

```
117 Объявляет — int lIndex = Find(pElement);
118 Возвращает ( lIndex == -1 ) ? Add(pElement) : lIndex
```

<a id="sym-1810486"></a>

## FbxArray::AddCompact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 124 · function

```
int FbxArray::AddCompact(const T & pElement)
```

AST · строки 124–127

```
126 Возвращает InsertAt(GetSize(), pElement, true)
```

<a id="sym-1810487"></a>

## FbxArray::Size

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 132 · function

```
int FbxArray::Size() const
```

Возвращает результат GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает GetSize()
```

<a id="sym-1810488"></a>

## FbxArray::Capacity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 137 · function

```
int FbxArray::Capacity() const
```

Возвращает результат GetCapacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает GetCapacity()
```

<a id="sym-1810489"></a>

## FbxArray::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 143 · function

```
FBX_ARRAY_INLINE T & FbxArray::operator [](const int pIndex) const
```

Границы Ctags · строки 143–161

```
145 Если (pIndex < 0)
147   Вызывает FBX_THROW("Index is out of range!")
150 Если (pIndex >= GetSize())
152   Если (pIndex < GetCapacity())
154     Вызывает FBX_THROW("Index is out of range, but not outside of capacity! Call SetAt() to use reserved memory.")
157   Вызывает FBX_THROW("Index is out of range!")
160 Возвращает GetArray()[pIndex]
```

<a id="sym-1810490"></a>

## FbxArray::GetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 167 · function

```
T FbxArray::GetAt(const int pIndex) const
```

AST · строки 167–170

```
169 Возвращает operator[](pIndex)
```

<a id="sym-1810491"></a>

## FbxArray::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 175 · function

```
T FbxArray::GetFirst() const
```

Возвращает результат GetAt с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает GetAt(0)
```

<a id="sym-1810492"></a>

## FbxArray::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 183 · function

```
T FbxArray::GetLast() const
```

AST · строки 183–186

```
185 Возвращает GetAt(GetSize() - 1)
```

<a id="sym-1810493"></a>

## FbxArray::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 192 · function

```
int FbxArray::Find(const T & pElement,const int pStartIndex=0) const
```

AST · строки 192–204

```
194 Объявляет — const int size = GetSize();
196 Вызывает FBX_ASSERT_RETURN_VALUE(pStartIndex >= 0, -1)
197 Вызывает FBX_ASSERT_RETURN_VALUE(size >= 0, -1)
199 Цикл — for (int i = pStartIndex; i < size; ++i)
201   Если (operator[](i) == pElement)
201     Возвращает i
203 Возвращает -1
```

<a id="sym-1810494"></a>

## FbxArray::FindReverse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 210 · function

```
int FbxArray::FindReverse(const T & pElement,const int pStartIndex=FBXSDK_INT_MAX) const
```

AST · строки 210–221

```
212 Объявляет — const int size = GetSize();
214 Вызывает FBX_ASSERT_RETURN_VALUE(size > 0, -1)
216 Цикл — for (int i = FbxMin(pStartIndex, size - 1); i >= 0; --i)
218   Если (operator[](i) == pElement)
218     Возвращает i
220 Возвращает -1
```

<a id="sym-1810495"></a>

## FbxArray::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 227 · function

```
bool FbxArray::Reserve(const int pCapacity)
```

AST · строки 227–240

```
229 Вызывает FBX_ASSERT_RETURN_VALUE(pCapacity > 0, false)
230 Если ( pCapacity > GetCapacity() )
232   Вызывает Allocate(pCapacity)
233   Вызывает FBX_ASSERT_RETURN_VALUE(mData, false)
234   Записывает в mData->mCapacity значение pCapacity
237   Вызывает memset(&GetArray()[GetSize()], 0, (GetCapacity() - GetSize()) * sizeof(T))
239 Возвращает true
```

<a id="sym-1810496"></a>

## FbxArray::SetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 247 · function

```
void FbxArray::SetAt(const int pIndex,const T & pElement)
```

AST · строки 247–254

```
249 Вызывает FBX_ASSERT_RETURN(pIndex >= 0 && pIndex < GetCapacity())
250 Если ( pIndex >= GetSize() )
250   Записывает в mData->mSize значение pIndex + 1
252 Объявляет — T* const array = GetArray();
253 Если (array)
253   Вызывает memcpy(&array[pIndex], &pElement, sizeof(T))
```

<a id="sym-1810497"></a>

## FbxArray::SetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 259 · function

```
void FbxArray::SetFirst(const T & pElement)
```

Передаёт управление SetAt с аргументами 0, pElement. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает SetAt(0, pElement)
```

<a id="sym-1810498"></a>

## FbxArray::SetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 267 · function

```
void FbxArray::SetLast(const T & pElement)
```

AST · строки 267–270

```
269 Вызывает SetAt(GetSize() - 1, pElement)
```

<a id="sym-1810499"></a>

## FbxArray::RemoveAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 276 · function

```
FBX_ARRAY_INLINE T FbxArray::RemoveAt(const int pIndex)
```

AST · строки 276–292

```
278 Объявляет — const int size = GetSize();
279 Объявляет — const int index = pIndex + 1;
280 Если (index < 0 || index > size)
282   Вызывает FBX_THROW("Index is out of range!")
285 Объявляет — T lElement = GetAt(pIndex);
286 Если (index < size)
288   Вызывает memmove(&GetArray()[pIndex], &GetArray()[index], (size - pIndex - 1) * sizeof(T))
290 Операция — mData->mSize--
291 Возвращает lElement
```

<a id="sym-1810500"></a>

## FbxArray::RemoveFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 297 · function

```
T FbxArray::RemoveFirst()
```

Возвращает результат RemoveAt с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает RemoveAt(0)
```

<a id="sym-1810501"></a>

## FbxArray::RemoveLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 305 · function

```
T FbxArray::RemoveLast()
```

AST · строки 305–308

```
307 Возвращает RemoveAt(GetSize() - 1)
```

<a id="sym-1810502"></a>

## FbxArray::RemoveIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 313 · function

```
bool FbxArray::RemoveIt(const T & pElement)
```

AST · строки 313–322

```
315 Объявляет — int Index = Find(pElement);
316 Если ( Index >= 0 )
318   Вызывает RemoveAt(Index)
319   Возвращает true
321 Возвращает false
```

<a id="sym-1810503"></a>

## FbxArray::RemoveRange

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 329 · function

```
void FbxArray::RemoveRange(const int pIndex,const int pCount)
```

AST · строки 329–355

```
331 Объявляет — const int size = GetSize();
332 Если (size == 0)
335   Завершает вызов без значения
337 Вызывает FBX_ASSERT(GetArray() != NULL)
338 Вызывает FBX_ASSERT_RETURN(pCount > 0)
339 Вызывает FBX_ASSERT_RETURN(pIndex >= 0)
341 Объявляет — size_t lastItem = pIndex + pCount;
342 Вызывает FBX_ASSERT_RETURN(lastItem >= 0)
343 Вызывает FBX_ASSERT_RETURN(lastItem <= (size_t)size)
344 Вызывает FBX_ASSERT_RETURN(lastItem < FBXSDK_INT_MAX)
346 Если (lastItem < (size_t)size)
348   Вызывает memmove(&GetArray()[pIndex], &GetArray()[pIndex + pCount], (size - pIndex - pCount) * (unsigned)sizeof(T))
351 Если (mData)
353   Обновляет mData->mSize операцией -= с pCount
```

<a id="sym-1810504"></a>

## FbxArray::Resize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 361 · function

```
bool FbxArray::Resize(const int pSize)
```

AST · строки 361–386

```
363 Если ( pSize == GetSize() && GetSize() == GetCapacity() )
363   Возвращает true
365 Если ( pSize == 0 )
367   Вызывает Clear()
368   Возвращает true
371 Вызывает FBX_ASSERT_RETURN_VALUE(pSize > 0, false)
372 Если ( pSize != GetCapacity() )
374   Вызывает Allocate(pSize)
375   Вызывает FBX_ASSERT_RETURN_VALUE(mData, false)
378 Если ( pSize > GetCapacity() )
380   Вызывает memset(&GetArray()[GetSize()], 0, (pSize - GetSize()) * sizeof(T))
383 Записывает в mData->mSize значение pSize
384 Записывает в mData->mCapacity значение pSize
385 Возвращает true
```

<a id="sym-1810505"></a>

## FbxArray::Grow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 391 · function

```
bool FbxArray::Grow(const int pSize)
```

AST · строки 391–403

```
393 Объявляет — const int size = GetSize();
396 Объявляет — FbxLongLong newSize = static_cast<FbxLongLong>(size) + static_cast<FbxLongLong>(pSize);
397 Если (newSize > INT_MAX)
399   Возвращает false
402 Возвращает Resize(size + pSize)
```

<a id="sym-1810506"></a>

## FbxArray::Shrink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 408 · function

```
bool FbxArray::Shrink(const int pSize)
```

AST · строки 408–420

```
410 Объявляет — const int size = GetSize();
413 Объявляет — FbxLongLong newSize = static_cast<FbxLongLong>(size) - static_cast<FbxLongLong>(pSize);
414 Если (pSize < 0 || newSize < 0 || newSize > size)
416   Возвращает false
419 Возвращает Resize(size - pSize)
```

<a id="sym-1810507"></a>

## FbxArray::Compact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 424 · function

```
bool FbxArray::Compact()
```

AST · строки 424–427

```
426 Возвращает Resize(GetSize())
```

<a id="sym-1810508"></a>

## FbxArray::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 431 · function

```
void FbxArray::Clear()
```

AST · строки 431–438

```
433 Если ( mData != NULL )
435   Вызывает FbxFree(mData)
436   Записывает в mData значение NULL
```

<a id="sym-1810509"></a>

## FbxArray::Sort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 442 · function

```
void FbxArray::Sort(CompareFunc pCompareFunc)
```

AST · строки 442–445

```
444 Вызывает qsort(GetArray(), GetSize(), sizeof(T), pCompareFunc)
```

<a id="sym-1810510"></a>

## FbxArray::GetArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 448 · function

```
T * FbxArray::GetArray() const
```

AST · строки 448–448

```
448 Возвращает mData ? &mData->mArray[0] : NULL
```

<a id="sym-1810511"></a>

## FbxArray::operator T*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 451 · function

```
FbxArray::operator T*() const
```

Возвращает результат GetArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 451–451

```
451 Возвращает GetArray()
```

<a id="sym-1810512"></a>

## FbxArray::AddArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 455 · function

```
void FbxArray::AddArray(const FbxArray<T> & pOther)
```

AST · строки 455–461

```
457 Если ( Grow(pOther.GetSize()) )
459   Вызывает memcpy(&GetArray()[GetSize() - pOther.GetSize()], pOther.GetArray(), pOther.GetSize() * sizeof(T))
```

<a id="sym-1810513"></a>

## FbxArray::AddArrayNoDuplicate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 465 · function

```
void FbxArray::AddArrayNoDuplicate(const FbxArray<T> & pOther)
```

AST · строки 465–471

```
467 Цикл — for( int i = 0, c = pOther.GetSize(); i < c; ++i )
469   Вызывает AddUnique(pOther[i])
```

<a id="sym-1810514"></a>

## FbxArray::RemoveArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 475 · function

```
void FbxArray::RemoveArray(const FbxArray<T> & pOther)
```

AST · строки 475–481

```
477 Цикл — for( int i = 0, c = pOther.GetSize(); i < c; ++i )
479   Вызывает RemoveIt(pOther[i])
```

<a id="sym-1810515"></a>

## FbxArray::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 485 · function

```
FbxArray<T> & FbxArray::operator =(const FbxArray<T> & pOther)
```

Границы Ctags · строки 485–495

```
487 Если ( this != &pOther )
489   Если ( Resize(pOther.GetSize()) )
491     Вызывает memcpy(GetArray(), pOther.GetArray(), pOther.GetSize() * sizeof(T))
494 Возвращает *this
```

<a id="sym-1810516"></a>

## FbxArray::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 499 · function

```
bool FbxArray::operator ==(const FbxArray<T> & pOther) const
```

AST · строки 499–504

```
501 Если ( this == &pOther )
501   Возвращает true
502 Если ( GetSize() != pOther.GetSize() )
502   Возвращает false
503 Возвращает memcmp(GetArray(), pOther.GetArray(), sizeof(T) * GetSize()) == 0
```

<a id="sym-1810517"></a>

## FbxArray::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 510 · function

```
int FbxArray::GetCount() const
```

Выбирает возвращаемое выражение по условию mData. При истинном условии вычисляется mData->mSize, при ложном — 0.

AST · строки 510–510

```
510 Возвращает mData ? mData->mSize : 0
```

<a id="sym-1810518"></a>

## FbxArray::Allocate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 513 · function

```
void FbxArray::Allocate(const int pCapacity)
```

AST · строки 513–530

```
515 Объявляет — tData* lOldData = mData;
516 Объявляет — tData* lData = (tData*)FbxRealloc(mData, (size_t)Alignment + FbxAllocSize(pCapacity, sizeof(T)));
517 Если (lData)
519   Записывает в mData значение lData
520   Если (!lOldData)
522     Записывает в mData->mSize значение 0
523     Записывает в mData->mCapacity значение 0
526 Иначе
528   Записывает в mData значение NULL
```

<a id="sym-1810519"></a>

## FbxArray::GetSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 532 · function

```
int FbxArray::GetSize() const
```

Выбирает возвращаемое выражение по условию mData. При истинном условии вычисляется mData->mSize, при ложном — 0.

AST · строки 532–532

```
532 Возвращает mData ? mData->mSize : 0
```

<a id="sym-1810520"></a>

## FbxArray::GetCapacity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 533 · function

```
int FbxArray::GetCapacity() const
```

Выбирает возвращаемое выражение по условию mData. При истинном условии вычисляется mData->mCapacity, при ложном — 0.

AST · строки 533–533

```
533 Возвращает mData ? mData->mCapacity : 0
```

<a id="sym-1810521"></a>

## FbxArray::FBXSDK_IS_SIMPLE_TYPE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 538 · prototype

```
FBX_ASSERT_STATIC (||__is_enum (T)||(__has_trivial_constructor (T)&& __has_trivial_destructor (T))||!FBXSDK_IS_INCOMPATIBLE_WITH_ARRAY (T)) FbxArray::FBXSDK_IS_SIMPLE_TYPE(T)
```

[Одноимённые определения макроса](macros.md#macro-544)

Комментарий исходника

```
Previously class FbxArray is for pointers. Somehow, it's used to store other types. Here's a compile-time checking for known incompatible classes.
If it happens you find new incompatible ones, declare them with macro FBXSDK_INCOMPATIBLE_WITH_ARRAY. Also see file fbxstring.h.
```

<a id="sym-1810522"></a>

## FbxArrayFree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 549 · function

```
void FbxArrayFree(FbxArray<T> & pArray)
```

AST · строки 549–556

```
551 Цикл — for( int i = 0, c = pArray.Size(); i < c; ++i )
553   Вызывает FbxFree(pArray[i])
555 Вызывает pArray.Clear()
```

<a id="sym-1810523"></a>

## FbxArrayDelete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 559 · function

```
void FbxArrayDelete(FbxArray<T> & pArray)
```

AST · строки 559–566

```
561 Цикл — for( int i = 0, c = pArray.Size(); i < c; ++i )
563   Вызывает FbxDelete(pArray[i])
565 Вызывает pArray.Clear()
```

<a id="sym-1810524"></a>

## FbxArrayDestroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 569 · function

```
void FbxArrayDestroy(FbxArray<T> & pArray)
```

AST · строки 569–576

```
571 Цикл — for( int i = 0, c = pArray.Size(); i < c; ++i )
573   Вызывает (pArray[i])->Destroy()
575 Вызывает pArray.Clear()
```

<a id="sym-1810525"></a>

## FBXSDK_INCOMPATIBLE_WITH_ARRAY_TEMPLATE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxarray.h, строка 579 · prototype

```
FBXSDK_INCOMPATIBLE_WITH_ARRAY_TEMPLATE(FbxArray<T>)
```

[Одноимённые определения макроса](macros.md#macro-542)

Комментарий исходника

```
! Make sure to break build if someone try to make FbxArray<FbxArray<T>>, which is not supported.
```

<a id="sym-1810526"></a>

## FbxBitSet::FbxBitSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 33 · prototype

```
FbxBitSet::FbxBitSet(const FbxUInt pInitialSize=0)
```

Комментарий исходника

```
Constructor.
\param pInitialSize Initial bit array size in bit count (not in byte count!).
```

<a id="sym-1810527"></a>

## FbxBitSet::~FbxBitSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 36 · prototype

```
FbxBitSet::~FbxBitSet()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1810528"></a>

## FbxBitSet::SetBit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 41 · prototype

```
void FbxBitSet::SetBit(const FbxUInt pBitIndex)
```

Комментарий исходника

```
Set the bit at the specified bit index to true regardless of its current value.
\param pBitIndex The bit index in the array in the range of [0, FBXSDK_UINT_MAX-1].
```

<a id="sym-1810529"></a>

## FbxBitSet::SetAllBits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 46 · prototype

```
void FbxBitSet::SetAllBits(const bool pValue)
```

Комментарий исходника

```
Set all the bits to the specified value regardless of their current value.
\param pValue The boolean value to set to all bits.
```

<a id="sym-1810530"></a>

## FbxBitSet::UnsetBit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 51 · prototype

```
void FbxBitSet::UnsetBit(const FbxUInt pBitIndex)
```

Комментарий исходника

```
Set the bit at the specified bit index to false regardless of its current value.
\param pBitIndex The bit index in the array in the range of [0, FBXSDK_UINT_MAX-1].
```

<a id="sym-1810531"></a>

## FbxBitSet::GetBit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 57 · prototype

```
bool FbxBitSet::GetBit(const FbxUInt pBitIndex) const
```

Комментарий исходника

```
Get the bit boolean value at the specified bit index.
\param pBitIndex The bit index in the array in the range of [0, FBXSDK_UINT_MAX-1].
\return True if the bit is set, false otherwise.
```

<a id="sym-1810532"></a>

## FbxBitSet::GetFirstSetBitIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 62 · prototype

```
FbxUInt FbxBitSet::GetFirstSetBitIndex() const
```

Комментарий исходника

```
Get the bit index of the first bit that is currently set.
\return The bit index of the first set bit, FBXSDK_UINT_MAX if none found.
```

<a id="sym-1810533"></a>

## FbxBitSet::GetLastSetBitIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 67 · prototype

```
FbxUInt FbxBitSet::GetLastSetBitIndex() const
```

Комментарий исходника

```
Get the bit index of the last bit that is currently set.
\return The bit index of the last set bit, FBXSDK_UINT_MAX if none found.
```

<a id="sym-1810534"></a>

## FbxBitSet::GetNextSetBitIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 73 · prototype

```
FbxUInt FbxBitSet::GetNextSetBitIndex(const FbxUInt pBitIndex) const
```

Комментарий исходника

```
Get the bit index of the next set bit after the specified bit index.
\param pBitIndex The start bit index in the array in the range of [0, FBXSDK_UINT_MAX-1].
\return The bit index of the next set bit, FBXSDK_UINT_MAX if none found.
```

<a id="sym-1810535"></a>

## FbxBitSet::GetPreviousSetBitIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 79 · prototype

```
FbxUInt FbxBitSet::GetPreviousSetBitIndex(const FbxUInt pBitIndex) const
```

Комментарий исходника

```
Get the bit index of the previous set bit before the specified bit index.
\param pBitIndex The start bit index in the array in the range of [0, FBXSDK_UINT_MAX-1].
\return The bit index of the previous set bit, FBXSDK_UINT_MAX if none found.
```

<a id="sym-1810536"></a>

## FbxBitSet::Grow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxbitset.h, строка 82 · prototype

```
void FbxBitSet::Grow(const FbxUInt pNewSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810537"></a>

## FbxCharPtrSet::FbxCharPtrSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 27 · prototype

```
FbxCharPtrSet::FbxCharPtrSet(int pItemPerBlock=20)
```

Комментарий исходника

```
Class constructor
\param pItemPerBlock Number of item per block. Default is 20.
```

<a id="sym-1810538"></a>

## FbxCharPtrSet::~FbxCharPtrSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 30 · prototype

```
FbxCharPtrSet::~FbxCharPtrSet()
```

Комментарий исходника

```
! Class destructor
```

<a id="sym-1810539"></a>

## FbxCharPtrSet::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 35 · prototype

```
void FbxCharPtrSet::Add(const char * pReference,FbxHandle pItem)
```

Комментарий исходника

```
Add a new item.
\param pReference char pointer reference to the item.
\param pItem FbxHandle to the item.
```

<a id="sym-1810540"></a>

## FbxCharPtrSet::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 40 · prototype

```
bool FbxCharPtrSet::Remove(const char * pReference)
```

Комментарий исходника

```
Removes an item.
\param pReference char reference to the item.
\return true if successful.
```

<a id="sym-1810541"></a>

## FbxCharPtrSet::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 46 · prototype

```
FbxHandle FbxCharPtrSet::Get(const char * pReference,int * PIndex=NULL)
```

Комментарий исходника

```
Get an item's reference.
\param pReference char reference to the item.
\param PIndex index to the item.
\return FbxHandle to the item, NULL if fails.
```

<a id="sym-1810542"></a>

## FbxCharPtrSet::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 51 · prototype

```
FbxHandle & FbxCharPtrSet::operator [](int pIndex)
```

Комментарий исходника

```
Get an item's reference from index.
\param pIndex index to the item.
\return FbxHandle to the item, NULL if fails.
```

<a id="sym-1810543"></a>

## FbxCharPtrSet::GetFromIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 57 · prototype

```
FbxHandle FbxCharPtrSet::GetFromIndex(int pIndex,const char ** pReference=NULL)
```

Комментарий исходника

```
Get an item's reference from index.
\param pIndex index to the item.
\param pReference char reference to the item.
\return FbxHandle to the item, NULL if fails.
```

<a id="sym-1810544"></a>

## FbxCharPtrSet::RemoveFromIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 61 · prototype

```
void FbxCharPtrSet::RemoveFromIndex(int pIndex)
```

Комментарий исходника

```
Removes an item by index.
\param pIndex index to the item.
```

<a id="sym-1810545"></a>

## FbxCharPtrSet::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 65 · function

```
int FbxCharPtrSet::GetCount() const
```

AST · строки 65–65

```
65 Возвращает mCharPtrSetCount
```

<a id="sym-1810546"></a>

## FbxCharPtrSet::Sort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 68 · prototype

```
void FbxCharPtrSet::Sort()
```

Комментарий исходника

```
! Sorts the array.
```

<a id="sym-1810547"></a>

## FbxCharPtrSet::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 71 · prototype

```
void FbxCharPtrSet::Clear()
```

Комментарий исходника

```
! Clears the array.
```

<a id="sym-1810548"></a>

## FbxCharPtrSet::SetCaseSensitive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 79 · function

```
void FbxCharPtrSet::SetCaseSensitive(bool pIsCaseSensitive)
```

Выполняет присваивание mIsCaseSensitive из pIsCaseSensitive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в mIsCaseSensitive значение pIsCaseSensitive
```

<a id="sym-1810549"></a>

## FbxCharPtrSet::FindEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcharptrset.h, строка 82 · prototype

```
CharPtrSet * FbxCharPtrSet::FindEqual(const char * pReference) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1810550"></a>

## FbxBaseAllocator::FbxBaseAllocator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 37 · function

```
FbxBaseAllocator::FbxBaseAllocator(const size_t pRecordSize)
```

AST · строки 37–40

```
37 Инициализирует — : mRecordSize(pRecordSize)
39 Пустое тело функции.
```

<a id="sym-1810551"></a>

## FbxBaseAllocator::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 49 · function

```
void FbxBaseAllocator::Reserve(const size_t)
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1810552"></a>

## FbxBaseAllocator::AllocateRecords

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 59 · function

```
void * FbxBaseAllocator::AllocateRecords(const size_t pRecordCount=1)
```

AST · строки 59–62

```
61 Возвращает FbxMalloc(FbxAllocSize(pRecordCount, mRecordSize))
```

<a id="sym-1810553"></a>

## FbxBaseAllocator::FreeMemory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 67 · function

```
void FbxBaseAllocator::FreeMemory(void * pRecord)
```

Передаёт управление FbxFree с аргументами pRecord. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает FbxFree(pRecord)
```

<a id="sym-1810554"></a>

## FbxBaseAllocator::GetRecordSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 74 · function

```
size_t FbxBaseAllocator::GetRecordSize() const
```

AST · строки 74–77

```
76 Возвращает mRecordSize
```

<a id="sym-1810555"></a>

## FbxHungryAllocator::FbxHungryAllocator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 90 · function

```
FbxHungryAllocator::FbxHungryAllocator(size_t pRecordSize)
```

AST · строки 90–95

```
90 Инициализирует — : mRecordSize(pRecordSize), mRecordPoolSize(0), mData(NULL)
94 Пустое тело функции.
```

<a id="sym-1810556"></a>

## FbxHungryAllocator::FbxHungryAllocator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 97 · function

```
FbxHungryAllocator::FbxHungryAllocator(const FbxHungryAllocator & pOther)
```

AST · строки 97–102

```
97 Инициализирует — : mRecordSize(pOther.mRecordSize), mRecordPoolSize(pOther.mRecordPoolSize), mData(NULL)
101 Пустое тело функции.
```

<a id="sym-1810557"></a>

## FbxHungryAllocator::~FbxHungryAllocator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 104 · function

```
FbxHungryAllocator::~FbxHungryAllocator()
```

AST · строки 104–114

```
106 Объявляет — MemoryBlock* lCurrent = mData;
107 Объявляет — MemoryBlock* lNext = lCurrent ? lCurrent->mNextBlock : 0;
108 Цикл с условием — while (lCurrent)
110   Вызывает FbxDelete(lCurrent)
111   Записывает в lCurrent значение lNext
112   Записывает в lNext значение lCurrent ? lCurrent->mNextBlock : 0
```

<a id="sym-1810558"></a>

## FbxHungryAllocator::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 116 · function

```
void FbxHungryAllocator::Reserve(const size_t pRecordCount)
```

AST · строки 116–122

```
118 Объявляет — MemoryBlock* lMem = FbxNew< MemoryBlock >(pRecordCount* mRecordSize);
119 Записывает в lMem->mNextBlock значение mData
120 Записывает в mData значение lMem
121 Обновляет mRecordPoolSize операцией += с pRecordCount
```

<a id="sym-1810559"></a>

## FbxHungryAllocator::AllocateRecords

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 124 · function

```
void * FbxHungryAllocator::AllocateRecords(const size_t pRecordCount=1)
```

AST · строки 124–145

```
126 Объявляет — MemoryBlock* lBlock = mData;
127 Объявляет — void* lRecord = NULL;
129 Цикл с условием — while( (lBlock != NULL) && ((lRecord = lBlock->GetChunk(pRecordCount * mRecordSize)) == NULL) )
131   Записывает в lBlock значение lBlock->mNextBlock
134 Если ( lRecord == NULL )
136   Объявляет — size_t lNumRecordToAllocate = mRecordPoolSize / 8 == 0 ? 2 : mRecordPoolSize / 8;
137   Если ( lNumRecordToAllocate < pRecordCount )
139     Записывает в lNumRecordToAllocate значение pRecordCount
141   Вызывает Reserve(lNumRecordToAllocate)
142   Записывает в lRecord значение AllocateRecords(pRecordCount)
144 Возвращает lRecord
```

<a id="sym-1810560"></a>

## FbxHungryAllocator::FreeMemory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 147 · function

```
void FbxHungryAllocator::FreeMemory(void *)
```

AST · строки 147–150

```
148 Пустое тело функции.
```

<a id="sym-1810561"></a>

## FbxHungryAllocator::GetRecordSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 152 · function

```
size_t FbxHungryAllocator::GetRecordSize() const
```

AST · строки 152–155

```
154 Возвращает mRecordSize
```

<a id="sym-1810562"></a>

## FbxHungryAllocator::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 157 · function

```
FbxHungryAllocator & FbxHungryAllocator::operator =(const FbxHungryAllocator & pOther)
```

Границы Ctags · строки 157–172

```
159 Если ( this != &pOther )
164   Если ( mRecordSize < pOther.mRecordSize )
166     Записывает в mRecordPoolSize значение 0
169   Записывает в mRecordSize значение pOther.mRecordSize
171 Возвращает (*this)
```

<a id="sym-1810563"></a>

## FbxHungryAllocator::MemoryBlock::MemoryBlock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 178 · function

```
FbxHungryAllocator::MemoryBlock::MemoryBlock(size_t pSize)
```

AST · строки 178–187

```
178 Инициализирует — : mNextBlock(NULL), mData(NULL), mFreeData(NULL), mEnd(NULL)
184 Записывает в mData значение FbxMalloc(pSize)
185 Записывает в mFreeData значение mData
186 Записывает в mEnd значение reinterpret_cast<char*>(mData) + pSize
```

<a id="sym-1810564"></a>

## FbxHungryAllocator::MemoryBlock::~MemoryBlock

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 189 · function

```
FbxHungryAllocator::MemoryBlock::~MemoryBlock()
```

Передаёт управление FbxFree с аргументами mData. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает FbxFree(mData)
```

<a id="sym-1810565"></a>

## FbxHungryAllocator::MemoryBlock::GetChunk

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxcontainerallocators.h, строка 194 · function

```
void * FbxHungryAllocator::MemoryBlock::GetChunk(const size_t pSize)
```

AST · строки 194–203

```
196 Если ( reinterpret_cast<char*>(mFreeData) + pSize < mEnd )
198   Объявляет — void* lChunk = mFreeData;
199   Записывает в mFreeData значение reinterpret_cast<char*>(mFreeData) + pSize
200   Возвращает lChunk
202 Возвращает NULL
```

<a id="sym-1810566"></a>

## FbxDynamicArray::FbxDynamicArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 30 · function

```
FbxDynamicArray::FbxDynamicArray()
```

AST · строки 30–36

```
30 Инициализирует — : mArray(NULL), mCapacity(0), mSize(0), mAllocator(sizeof(Type))
35 Пустое тело функции.
```

<a id="sym-1810567"></a>

## FbxDynamicArray::FbxDynamicArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 40 · function

```
FbxDynamicArray::FbxDynamicArray(const size_t pInitialSize)
```

AST · строки 40–47

```
40 Инициализирует — : mArray(NULL), mCapacity(0), mSize(0), mAllocator(sizeof(Type))
46 Вызывает Reserve(pInitialSize)
```

<a id="sym-1810568"></a>

## FbxDynamicArray::FbxDynamicArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 54 · function

```
FbxDynamicArray::FbxDynamicArray(const FbxDynamicArray & pArray)
```

AST · строки 54–63

```
54 Инициализирует — : mArray(NULL), mCapacity(0), mSize(0), mAllocator(sizeof(Type))
60 Вызывает Reserve(pArray.mCapacity)
61 Вызывает CopyArray(mArray, pArray.mArray, pArray.mSize)
62 Записывает в mSize значение pArray.mSize
```

<a id="sym-1810569"></a>

## FbxDynamicArray::~FbxDynamicArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 66 · function

```
FbxDynamicArray::~FbxDynamicArray()
```

AST · строки 66–73

```
68 Цикл — for( size_t i = 0; i < mSize; ++i )
70   Вызывает mArray[i].~Type()
72 Вызывает mAllocator.FreeMemory(mArray)
```

<a id="sym-1810570"></a>

## FbxDynamicArray::Capacity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 76 · function

```
size_t FbxDynamicArray::Capacity() const
```

AST · строки 76–79

```
78 Возвращает mCapacity
```

<a id="sym-1810571"></a>

## FbxDynamicArray::Size

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 82 · function

```
size_t FbxDynamicArray::Size() const
```

AST · строки 82–85

```
84 Возвращает mSize
```

<a id="sym-1810572"></a>

## FbxDynamicArray::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 89 · function

```
void FbxDynamicArray::Reserve(const size_t pCount)
```

AST · строки 89–100

```
91 Если ( pCount > mCapacity )
94   Объявляет — Type* lNewArray = (Type*)mAllocator.AllocateRecords(pCount);
95   Вызывает MoveArray(lNewArray, mArray, mSize)
96   Вызывает mAllocator.FreeMemory(mArray)
97   Записывает в mArray значение lNewArray
98   Записывает в mCapacity значение pCount
```

<a id="sym-1810573"></a>

## FbxDynamicArray::PushBack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 105 · function

```
void FbxDynamicArray::PushBack(const Type & pItem,const size_t pNCopies=1)
```

AST · строки 105–119

```
107 Если ( mSize + pNCopies > mCapacity )
109   Объявляет — size_t lNewSize = mCapacity + mCapacity / 2;
110   Если ( mSize + pNCopies > lNewSize )
112     Записывает в lNewSize значение mSize + pNCopies
114   Вызывает Reserve(lNewSize)
116 Вызывает FBX_ASSERT(mSize + pNCopies <= mCapacity)
117 Вызывает Fill(mArray + mSize, pItem, pNCopies)
118 Обновляет mSize операцией += с pNCopies
```

<a id="sym-1810574"></a>

## FbxDynamicArray::Insert

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 125 · function

```
void FbxDynamicArray::Insert(const size_t pIndex,const Type & pItem,const size_t pNCopies=1)
```

AST · строки 125–161

```
127 Вызывает FBX_ASSERT(pIndex >= 0)
128 Вызывает FBX_ASSERT(pIndex <= mSize)
129 Объявляет — Type lValue = pItem;
130 Если ( pNCopies == 0 )
133 Иначе
133   Если ( pIndex >= mSize )
135     Вызывает PushBack(pItem, pNCopies)
137   Иначе
137     Если ( mSize + pNCopies > mCapacity )
139       Объявляет — size_t lNewSize = mCapacity + mCapacity / 2;
140       Если ( mSize + pNCopies > lNewSize )
142         Записывает в lNewSize значение mSize + pNCopies
145       Объявляет — Type* lNewArray = (Type*)mAllocator.AllocateRecords(lNewSize);
146       Вызывает MoveArray(lNewArray, mArray, pIndex)
147       Вызывает Fill(lNewArray + pIndex, pItem, pNCopies)
148       Вызывает MoveArray(lNewArray + pIndex + pNCopies, mArray + pIndex, mSize - pIndex)
149       Вызывает mAllocator.FreeMemory(mArray)
150       Записывает в mArray значение lNewArray
151       Обновляет mSize операцией += с pNCopies
152       Записывает в mCapacity значение lNewSize
154     Иначе
157       Вызывает MoveArrayBackwards(mArray + pIndex + pNCopies, mArray + pIndex, mSize - pIndex)
158       Вызывает Fill(mArray + pIndex, pItem, pNCopies)
159       Обновляет mSize операцией += с pNCopies
```

<a id="sym-1810575"></a>

## FbxDynamicArray::PopBack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 165 · function

```
void FbxDynamicArray::PopBack(size_t pNElements=1)
```

AST · строки 165–173

```
167 Вызывает FBX_ASSERT(pNElements <= mSize)
168 Цикл — for( size_t i = mSize - pNElements; i < mSize; ++i )
170   Вызывает mArray[i].~Type()
172 Обновляет mSize операцией -= с pNElements
```

<a id="sym-1810576"></a>

## FbxDynamicArray::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 178 · function

```
void FbxDynamicArray::Remove(const size_t pIndex,size_t pNElements=1)
```

AST · строки 178–196

```
180 Вызывает FBX_ASSERT(pIndex >= 0)
181 Вызывает FBX_ASSERT(pIndex <= mSize)
182 Вызывает FBX_ASSERT(pIndex + pNElements <= mSize)
183 Если ( pIndex + pNElements >= mSize )
185   Вызывает PopBack(pNElements)
187 Иначе
189   Цикл — for( size_t i = pIndex; i < pIndex + pNElements; ++i )
191     Вызывает mArray[i].~Type()
193   Вызывает MoveOverlappingArray(&mArray[pIndex], &mArray[pIndex + pNElements], mSize - pIndex - pNElements)
194   Обновляет mSize операцией -= с pNElements
```

<a id="sym-1810577"></a>

## FbxDynamicArray::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 200 · function

```
Type & FbxDynamicArray::operator [](const size_t pIndex)
```

Возвращает результат индексирования mArray значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mArray.

Границы Ctags · строки 200–203

```
202 Возвращает mArray[pIndex]
```

<a id="sym-1810578"></a>

## FbxDynamicArray::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 207 · function

```
const Type & FbxDynamicArray::operator [](const size_t pIndex) const
```

Возвращает результат индексирования mArray значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mArray.

Границы Ctags · строки 207–210

```
209 Возвращает mArray[pIndex]
```

<a id="sym-1810579"></a>

## FbxDynamicArray::First

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 214 · function

```
Type & FbxDynamicArray::First()
```

Границы Ctags · строки 214–217

```
216 Возвращает operator[](0)
```

<a id="sym-1810580"></a>

## FbxDynamicArray::First

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 221 · function

```
const Type & FbxDynamicArray::First() const
```

Границы Ctags · строки 221–224

```
223 Возвращает operator[](0)
```

<a id="sym-1810581"></a>

## FbxDynamicArray::Last

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 228 · function

```
Type & FbxDynamicArray::Last()
```

Границы Ctags · строки 228–231

```
230 Возвращает operator[](mSize-1)
```

<a id="sym-1810582"></a>

## FbxDynamicArray::Last

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 235 · function

```
const Type & FbxDynamicArray::Last() const
```

Границы Ctags · строки 235–238

```
237 Возвращает operator[](mSize-1)
```

<a id="sym-1810583"></a>

## FbxDynamicArray::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 244 · function

```
size_t FbxDynamicArray::Find(const Type & pItem,const size_t pStartIndex=0) const
```

AST · строки 244–251

```
246 Цикл — for( size_t i = pStartIndex; i < mSize; ++i )
248   Если ( operator[](i) == pItem )
248     Возвращает i
250 Возвращает -1
```

<a id="sym-1810584"></a>

## FbxDynamicArray::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 255 · function

```
FbxDynamicArray & FbxDynamicArray::operator =(const FbxDynamicArray & pArray)
```

Границы Ctags · строки 255–261

```
257 Вызывает Reserve(pArray.mCapacity)
258 Вызывает CopyArray(mArray, pArray.mArray, pArray.mSize)
259 Записывает в mSize значение pArray.mSize
260 Возвращает *this
```

<a id="sym-1810585"></a>

## FbxDynamicArray::CopyArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 268 · function

```
void FbxDynamicArray::CopyArray(Type * pDest,const Type * pSrc,size_t pCount)
```

AST · строки 268–274

```
270 Цикл — for( int i = 0; i < int(pCount); i++ )
272   Операция — new(&(pDest[i])) Type(pSrc[i])
```

<a id="sym-1810586"></a>

## FbxDynamicArray::MoveArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 276 · function

```
void FbxDynamicArray::MoveArray(Type * pDest,const Type * pSrc,size_t pCount)
```

AST · строки 276–287

```
278 Цикл — for( int i = 0; i < int(pCount); i++ )
280   Операция — new(&(pDest[i])) Type(pSrc[i])
283 Цикл — for( int i = 0; i < int(pCount); i++ )
285   Вызывает pSrc[i].~Type()
```

<a id="sym-1810587"></a>

## FbxDynamicArray::MoveOverlappingArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 289 · function

```
void FbxDynamicArray::MoveOverlappingArray(Type * pDest,const Type * pSrc,size_t pCount)
```

AST · строки 289–296

```
291 Цикл — for( int i = 0; i < int(pCount); i++ )
293   Операция — new(&(pDest[i])) Type(pSrc[i])
294   Вызывает pSrc[i].~Type()
```

<a id="sym-1810588"></a>

## FbxDynamicArray::MoveArrayBackwards

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 298 · function

```
void FbxDynamicArray::MoveArrayBackwards(Type * pDest,const Type * pSrc,size_t pCount)
```

AST · строки 298–305

```
300 Цикл — for( int i = 0; i < int(pCount); ++i )
302   Операция — new(&(pDest[pCount-1-i])) Type(pSrc[pCount-1-i])
303   Вызывает pSrc[pCount-1-i].~Type()
```

<a id="sym-1810589"></a>

## FbxDynamicArray::Fill

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxdynamicarray.h, строка 307 · function

```
void FbxDynamicArray::Fill(Type * pDest,const Type & pItem,size_t pCount)
```

AST · строки 307–313

```
309 Цикл — for( int i = 0; i < int(pCount); i++ )
311   Операция — new(&(pDest[i])) Type(pItem)
```

<a id="sym-1810590"></a>

## FbxFile::FbxFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 33 · prototype

```
FbxFile::FbxFile()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается FbxFile(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1810591"></a>

## FbxFile::~FbxFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 34 · prototype

```
FbxFile::~FbxFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810592"></a>

## FbxFile::Open

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 42 · prototype

```
bool FbxFile::Open(const char * pFileName_UTF8,const EMode pMode=eCreateReadWrite,const bool pBinary=true)
```

Комментарий исходника

```
Opens a file on disk using the specified read/write mode.
\param pFileName_UTF8 Filename in UTF8 (compatible with ASCII)
\param pMode Mode in which to open the file, e.g. eReadOnly, eCreateReadWrite, etc.
\param pBinary Whether the file is to be opened in binary or text mode.
\return True if opening is successful.
```

<a id="sym-1810593"></a>

## FbxFile::Open

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 50 · prototype

```
bool FbxFile::Open(FbxStream * pStream,void * pStreamData,const char * pMode)
```

Комментарий исходника

```
Opens a file from a data stream using the specified read/write mode.
\param pStream Stream instance with which the file will be read/written
\param pStreamData User-defined data to pass as a parameter to the stream's Open() method.
\param pMode Deprecated/Unused.
\return True if opening is successful.
```

<a id="sym-1810594"></a>

## FbxFile::Close

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 55 · prototype

```
bool FbxFile::Close()
```

Комментарий исходника

```
Closes a file, freeing its handle.
\return True if closing is successful.
```

<a id="sym-1810595"></a>

## FbxFile::Seek

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 61 · prototype

```
void FbxFile::Seek(const FbxInt64 pOffset,const ESeekPos pSeekPos=eBegin)
```

Комментарий исходника

```
Seek to a specific position in the file, starting from either beginning, current position or end
\param pOffset Offset to seek to (advance the file position cursor) starting from pSeekPos
\param pSeekPos Starting position from which to seek to.  Beginning, current position or end.
```

<a id="sym-1810596"></a>

## FbxFile::Tell

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 66 · prototype

```
FbxInt64 FbxFile::Tell() const
```

Комментарий исходника

```
Returns the position at which the file cursor currently is.  For example, will be ==0 for beginning and ==FileSize for end.
\return The position at which the file cursor currently is.
```

<a id="sym-1810597"></a>

## FbxFile::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 73 · prototype

```
size_t FbxFile::Read(void * pDstBuf,const size_t pSize)
```

Комментарий исходника

```
Read a part of the file into a buffer
\param pDstBuf Pre-allocated buffer in which to read data
\param pSize Size of the data chunk to be read in bytes
\return Number of bytes read.
```

<a id="sym-1810598"></a>

## FbxFile::ReadString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 81 · prototype

```
char * FbxFile::ReadString(char * pDstBuf,const size_t pDstSize,bool pStopAtFirstWhiteSpace=false)
```

Комментарий исходника

```
Read a part of the file as a string into a buffer
\param pDstBuf Pre-allocated buffer in which to read the string
\param pDstSize Size of the data chunk to be read in characters
\param pStopAtFirstWhiteSpace If true, will stop reading at first white space, otherwise it will stop at the first line feed (\n)
\return Pointer on the data read.  Equivalent to parameter pDstBuf
```

<a id="sym-1810599"></a>

## FbxFile::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 88 · prototype

```
size_t FbxFile::Write(const void * pSrcBuf,const size_t pSize)
```

Комментарий исходника

```
Write a buffer to an opened file
\param pSrcBuf Pre-allocated buffer from which to write data
\param pSize Size of the data chunk to be written in bytes
\return Number of bytes written.
```

<a id="sym-1810600"></a>

## FbxFile::WriteFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 95 · prototype

```
bool FbxFile::WriteFormat(const char * pFormat,...)
```

Комментарий исходника

```
Write a formatted string to an opened file
\param pFormat Pre-allocated format buffer from which to write data
\param ... Variable number of arguments describing the values in the previous parameter. 
\return True if data was successfully written
```

<a id="sym-1810601"></a>

## FbxFile::Truncate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 105 · prototype

```
bool FbxFile::Truncate(const FbxInt64 pSize)
```

Комментарий исходника

```
Modify the size of a file. Null characters ('\0') are appended if the file is extended. 
If the file is truncated, all data from the end of the shortened file to the original length of the file is lost.
Please note that this function considers the current file cursor as the beginning of the file.
It is therefore required to use Seek(0) prior to calling it if we want the size specified by the
pSize parameter to be absolute.
\param pSize New desired file size
\return True if file was successfully truncated
```

<a id="sym-1810602"></a>

## FbxFile::EndOfFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 110 · prototype

```
bool FbxFile::EndOfFile() const
```

Комментарий исходника

```
Checks whether the current file cursor position is at the end of file.
\return True if the cursor is at the end of file, false otherwise.
```

<a id="sym-1810603"></a>

## FbxFile::GetSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 115 · prototype

```
FbxInt64 FbxFile::GetSize()
```

Комментарий исходника

```
Gets the size of the currently opened file.
\return File size
```

<a id="sym-1810604"></a>

## FbxFile::GetMemoryFileInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 121 · prototype

```
void FbxFile::GetMemoryFileInfo(void ** pMemPtr,size_t & pSize)
```

Комментарий исходника

```
Unused function in this default implementation.  Must be implemented by memory files.       
\param pMemPtr Unused
\param pSize Unused
```

<a id="sym-1810605"></a>

## FbxFile::IsOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 126 · prototype

```
bool FbxFile::IsOpen() const
```

Комментарий исходника

```
Checks whether the file is currently opened.
\return True if file is opened, false otherwise
```

<a id="sym-1810606"></a>

## FbxFile::IsStream

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 131 · prototype

```
bool FbxFile::IsStream() const
```

Комментарий исходника

```
Checks whether the file is currently opened with a user-provided streaming interface instead of just the file name
\return True if file has been opened with a stream interface, false otherwise
```

<a id="sym-1810607"></a>

## FbxFile::GetFilePathName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 136 · prototype

```
const char * FbxFile::GetFilePathName() const
```

Комментарий исходника

```
Returns the full file path name, as provided when opening it.
\return File full path
```

<a id="sym-1810608"></a>

## FbxFile::GetFileMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 141 · prototype

```
EMode FbxFile::GetFileMode() const
```

Комментарий исходника

```
Returns the mode with which the file was opened, when calling the Open() method.
\return Mode with which the file was opened
```

<a id="sym-1810609"></a>

## FbxFile::GetLastError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 146 · prototype

```
int FbxFile::GetLastError()
```

Комментарий исходника

```
Returns last encountered error when performing any operation on the file.
\return Last error code
```

<a id="sym-1810610"></a>

## FbxFile::ClearError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 150 · prototype

```
void FbxFile::ClearError()
```

Комментарий исходника

```
Resets the current error code and the end of file indicator of the opened file
```

<a id="sym-1810611"></a>

## FbxFileUtils::Delete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 168 · prototype

```
bool FbxFileUtils::Delete(const char * pFileName_UTF8)
```

Комментарий исходника

```
Delete a file from disk.
\param pFileName_UTF8 The file to be deleted.
\return True if delete is successful.
```

<a id="sym-1810612"></a>

## FbxFileUtils::Rename

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 175 · prototype

```
bool FbxFileUtils::Rename(const char * pFileName_UTF8,const char * pNewName_UTF8)
```

Комментарий исходника

```
Rename a file on disk.
\param pFileName_UTF8 The file to be renamed.
\param pNewName_UTF8 The new file name upon rename.
\return True if rename is successful.
```

<a id="sym-1810613"></a>

## FbxFileUtils::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 182 · prototype

```
bool FbxFileUtils::Copy(const char * pDestination_UTF8,const char * pSource_UTF8)
```

Комментарий исходника

```
Copy one file's content to another file (if the destination file not exist, it will be created).
\param pDestination_UTF8 The destination file path
\param pSource_UTF8 The source file path
\return Return true if copy is successfully.
```

<a id="sym-1810614"></a>

## FbxFileUtils::Size

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 185 · prototype

```
FbxInt64 FbxFileUtils::Size(const char * pFilePath_UTF8)
```

Комментарий исходника

```
! Get given file's size.
```

<a id="sym-1810615"></a>

## FbxFileUtils::Exist

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 191 · prototype

```
bool FbxFileUtils::Exist(const char * pFilePath_UTF8)
```

Комментарий исходника

```
Find if the specified file exist.
\param pFilePath_UTF8 The file path to test against.
\return Returns true if the file exist.
```

<a id="sym-1810616"></a>

## FbxFileUtils::IsReadOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 197 · prototype

```
bool FbxFileUtils::IsReadOnly(const char * pFilePath_UTF8)
```

Комментарий исходника

```
Find if the specified file is in read-only mode.
\param pFilePath_UTF8 The file path to test against.
\return Returns true if the file is in read-only mode.
```

<a id="sym-1810617"></a>

## FbxFileUtils::GetLastDate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 201 · prototype

```
FbxLong FbxFileUtils::GetLastDate(const char * pPath_UTF8)
```

Комментарий исходника

```
We return a KLong that in fact is a cast of a time_t.
! Get given file's last date.
```

<a id="sym-1810618"></a>

## FbxFileUtils::SetLastDate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 204 · prototype

```
bool FbxFileUtils::SetLastDate(const char * pPath_UTF8,FbxLong pTime)
```

Комментарий исходника

```
! Set the given file's last date as the given date.
```

<a id="sym-1810619"></a>

## FbxFileUtils::FGets

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 211 · prototype

```
char * FbxFileUtils::FGets(char * pStr,int pSize,FILE * pStream)
```

Комментарий исходника

```
Get some content of a file.
\param pStr The content get from file.
\param pSize The size of content.
\param pStream The opened stream of file.
```

<a id="sym-1810620"></a>

## FbxSwab

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfile.h, строка 214 · function

```
const T FbxSwab(const T x)
```

AST · строки 214–253

```
216 Выбор ветви — switch( sizeof(x) )
218   Ветка 2
220     Объявляет — FbxUInt8 t[2];
221     Записывает в t[0] значение ((FbxUInt8*)&x)[1]
222     Записывает в t[1] значение ((FbxUInt8*)&x)[0]
223     Возвращает *(T*)&t
226   Ветка 4
228     Объявляет — FbxUInt8 t[4];
229     Записывает в t[0] значение ((FbxUInt8*)&x)[3]
230     Записывает в t[1] значение ((FbxUInt8*)&x)[2]
231     Записывает в t[2] значение ((FbxUInt8*)&x)[1]
232     Записывает в t[3] значение ((FbxUInt8*)&x)[0]
233     Возвращает *(T*)&t
236   Ветка 8
238     Объявляет — FbxUInt8 t[8];
239     Записывает в t[0] значение ((FbxUInt8*)&x)[7]
240     Записывает в t[1] значение ((FbxUInt8*)&x)[6]
241     Записывает в t[2] значение ((FbxUInt8*)&x)[5]
242     Записывает в t[3] значение ((FbxUInt8*)&x)[4]
243     Записывает в t[4] значение ((FbxUInt8*)&x)[3]
244     Записывает в t[5] значение ((FbxUInt8*)&x)[2]
245     Записывает в t[6] значение ((FbxUInt8*)&x)[1]
246     Записывает в t[7] значение ((FbxUInt8*)&x)[0]
247     Возвращает *(T*)&t
250   Ветка default
251     Возвращает x
```

<a id="sym-1810621"></a>

## FbxFolder::Open

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 38 · prototype

```
bool FbxFolder::Open(const char * pFolderPath_UTF8)
```

Комментарий исходника

```
Open the specified folder for browsing its content.
\param pFolderPath_UTF8 The folder path to open.
\return True if the folder path was successfully open, false otherwise.
```

<a id="sym-1810622"></a>

## FbxFolder::Next

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 42 · prototype

```
bool FbxFolder::Next()
```

Комментарий исходника

```
Get the next item in the folder.
\return True if another item was found after the current one.
```

<a id="sym-1810623"></a>

## FbxFolder::GetEntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 46 · prototype

```
EEntryType FbxFolder::GetEntryType() const
```

Комментарий исходника

```
Get the type of the current entry in the folder.
\return The entry type.
```

<a id="sym-1810624"></a>

## FbxFolder::GetEntryName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 50 · prototype

```
FbxString FbxFolder::GetEntryName() const
```

Комментарий исходника

```
Retrieve the name of the current entry in the folder.
\return The name of the current entry.
```

<a id="sym-1810625"></a>

## FbxFolder::GetEntryExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 54 · prototype

```
char * FbxFolder::GetEntryExtension() const
```

Комментарий исходника

```
Retrieve the extension name of the current entry.
\return The extension name of the current entry.
```

<a id="sym-1810626"></a>

## FbxFolder::Close

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 57 · prototype

```
void FbxFolder::Close()
```

Комментарий исходника

```
Close the folder when done browsing its content.
```

<a id="sym-1810627"></a>

## FbxFolder::IsOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 61 · prototype

```
bool FbxFolder::IsOpen() const
```

Комментарий исходника

```
Find out if the folder was successfully opened the last time Open was called.
\return True if the folder is currently open.
```

<a id="sym-1810628"></a>

## FbxFolder::FbxFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 67 · prototype

```
FbxFolder::FbxFolder()
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается FbxFolder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1810629"></a>

## FbxFolder::~FbxFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxfolder.h, строка 68 · prototype

```
FbxFolder::~FbxFolder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810630"></a>

## FbxNoOpDestruct::DoIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 23 · function

```
void FbxNoOpDestruct::DoIt(T &)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1810631"></a>

## FbxPtrDestruct::DoIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 24 · function

```
void FbxPtrDestruct::DoIt(T & v)
```

AST · строки 24–24

```
24 Вызывает FbxDelete(v)
24 Записывает в v значение NULL
```

<a id="sym-1810632"></a>

## FbxDefaultComparator::CompareIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 27 · function

```
bool FbxDefaultComparator::CompareIt(const T & t1,const T & t2)
```

Результат определяет оператор == для левого операнда t1 и правого операнда t2.

AST · строки 27–27

```
27 Возвращает t1 == t2
```

<a id="sym-1810633"></a>

## FbxHashMap::ListItem::ListItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 61 · function

```
FbxHashMap::ListItem::ListItem()
```

AST · строки 61–65

```
62 Инициализирует — : mNext(NULL)
64 Пустое тело функции.
```

<a id="sym-1810634"></a>

## FbxHashMap::ListItem::~ListItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 67 · function

```
FbxHashMap::ListItem::~ListItem()
```

Передаёт управление Destruct::DoIt с аргументами mValue. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Destruct::DoIt(mValue)
```

<a id="sym-1810635"></a>

## FbxHashMap::Iterator::Iterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 87 · function

```
FbxHashMap::Iterator::Iterator(const Iterator & pOther)
```

AST · строки 87–94

```
88 Инициализирует — : mMap( pOther.mMap ), mBucketIndex( pOther.mBucketIndex ), mCurrentItem( pOther.mCurrentItem )
92 Пустое тело функции.
```

<a id="sym-1810636"></a>

## FbxHashMap::Iterator::~Iterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 99 · function

```
FbxHashMap::Iterator::~Iterator()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1810637"></a>

## FbxHashMap::Iterator::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 105 · function

```
KeyValuePair FbxHashMap::Iterator::operator *() const
```

AST · строки 105–119

```
107 Объявляет — KeyValuePair lItem;
109 Если ( mCurrentItem )
111   Записывает в lItem.mFirst значение mCurrentItem->mKey
112   Записывает в lItem.mSecond значение mCurrentItem->mValue
113   Возвращает lItem
116 Вызывает FBX_ASSERT_NOW("Accessing out of bounds iterator")
118 Возвращает lItem
```

<a id="sym-1810638"></a>

## FbxHashMap::Iterator::Next

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 125 · function

```
void FbxHashMap::Iterator::Next()
```

AST · строки 125–153

```
127 Если ( !mCurrentItem )
128   Завершает вызов без значения
130 Если ( mCurrentItem->mNext )
132   Записывает в mCurrentItem значение mCurrentItem->mNext
133   Завершает вызов без значения
135 Иначе
137   Операция — mBucketIndex++
138   Цикл — for( ; mBucketIndex < mMap->mBuckets.GetCount(); ++mBucketIndex )
140     Если ( mMap->mBuckets[ mBucketIndex ] )
142       Записывает в mCurrentItem значение mMap->mBuckets[ mBucketIndex ]
143       Завершает вызов без значения
147   Если ( mBucketIndex >= mMap->mBuckets.GetCount() )
149     Записывает в *this значение mMap->End()
150     Завершает вызов без значения
```

<a id="sym-1810639"></a>

## FbxHashMap::Iterator::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 162 · function

```
bool FbxHashMap::Iterator::operator ==(const Iterator & pOther) const
```

AST · строки 162–167

```
164 Возвращает mCurrentItem == pOther.mCurrentItem && mBucketIndex == pOther.mBucketIndex && mMap == pOther.mMap
```

<a id="sym-1810640"></a>

## FbxHashMap::Iterator::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 173 · function

```
bool FbxHashMap::Iterator::operator !=(const Iterator & pOther) const
```

AST · строки 173–176

```
175 Возвращает !(*this == pOther)
```

<a id="sym-1810641"></a>

## FbxHashMap::Iterator::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 183 · function

```
Iterator & FbxHashMap::Iterator::operator =(const Iterator & pOther)
```

Границы Ctags · строки 183–189

```
185 Записывает в this->mBucketIndex значение pOther.mBucketIndex
186 Записывает в this->mMap значение pOther.mMap
187 Записывает в this->mCurrentItem значение pOther.mCurrentItem
188 Возвращает *this
```

<a id="sym-1810642"></a>

## FbxHashMap::Iterator::Iterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 197 · function

```
FbxHashMap::Iterator::Iterator(const FbxHashMap * pMap,int pBucketIndex,ListItemType * pCurrentItem)
```

AST · строки 197–204

```
198 Инициализирует — : mMap( pMap ), mBucketIndex(pBucketIndex), mCurrentItem(pCurrentItem)
202 Пустое тело функции.
```

<a id="sym-1810643"></a>

## FbxHashMap::FbxHashMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 213 · function

```
FbxHashMap::FbxHashMap(int pBucketSize)
```

Передаёт управление mBuckets.Resize с аргументами  pBucketSize . Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает mBuckets.Resize( pBucketSize )
```

<a id="sym-1810644"></a>

## FbxHashMap::FbxHashMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 221 · function

```
FbxHashMap::FbxHashMap()
```

Передаёт управление mBuckets.Resize с аргументами 30. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает mBuckets.Resize(30)
```

<a id="sym-1810645"></a>

## FbxHashMap::~FbxHashMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 229 · function

```
FbxHashMap::~FbxHashMap()
```

AST · строки 229–233

```
231 Вызывает Clear()
232 Вызывает mBuckets.Clear()
```

<a id="sym-1810646"></a>

## FbxHashMap::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 238 · function

```
void FbxHashMap::Clear()
```

AST · строки 238–256

```
240 Цикл — for( int i = 0; i < mBuckets.GetCount(); ++i)
242   Если ( mBuckets[i] )
244     Объявляет — ListItem* lNext = mBuckets[i]->mNext;
245     Цикл с условием — while( lNext )
247       Объявляет — ListItem* lNextNext = lNext->mNext;
248       Вызывает FbxDelete(lNext)
249       Записывает в lNext значение lNextNext
252     Вызывает FbxDelete(mBuckets[i])
253     Записывает в mBuckets[i] значение NULL
```

<a id="sym-1810647"></a>

## FbxHashMap::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 264 · function

```
const Iterator FbxHashMap::Find(const KeyType & pKey) const
```

AST · строки 264–280

```
266 Объявляет — unsigned int lIndex = mHashFunctor(pKey);
267 Записывает в lIndex значение lIndex % mBuckets.GetCount()
268 Объявляет — ListItem* lItem = mBuckets[lIndex];
269 Цикл с условием — while( lItem )
271   Если ( Comparator::CompareIt( lItem->mKey, pKey ) )
273     Объявляет — Iterator lIt( this, lIndex, lItem );
274     Возвращает lIt
276   Записывает в lItem значение lItem->mNext
279 Возвращает End()
```

<a id="sym-1810648"></a>

## FbxHashMap::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 287 · function

```
VALUE FbxHashMap::Remove(const KEY & pKey)
```

AST · строки 287–315

```
289 Объявляет — unsigned int lIndex = mHashFunctor(pKey);
290 Записывает в lIndex значение lIndex % mBuckets.GetCount()
291 Объявляет — ListItem* lItem = mBuckets.GetAt(lIndex);
292 Объявляет — ListItem* lLastItem = NULL;
294 Цикл с условием — while( lItem )
296   Если ( lItem->mKey == pKey )
298     Если ( lLastItem )
299       Записывает в lLastItem->mNext значение lItem->mNext
301     Если ( mBuckets.GetAt(lIndex) == lItem )
302       Вызывает mBuckets.SetAt(lIndex, lItem->mNext )
304     Объявляет — VALUE lValue = lItem->mValue;
305     Вызывает FbxDelete(lItem)
307     Возвращает lValue
310   Записывает в lLastItem значение lItem
311   Записывает в lItem значение lItem->mNext
314 Возвращает VALUE()
```

<a id="sym-1810649"></a>

## FbxHashMap::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 324 · function

```
ValueType & FbxHashMap::operator [](const KeyType & pKey)
```

Границы Ctags · строки 324–349

```
326 Объявляет — unsigned int lIndex = 0;
327 Объявляет — Iterator lIt = InternalFind( pKey, lIndex);
328 Если ( lIt != End() )
330   Возвращает lIt.mCurrentItem->mValue
333 Записывает в lIndex значение lIndex % mBuckets.GetCount()
334 Объявляет — ListItem* lItem = FbxNew< ListItem >();
335 Записывает в lItem->mNext значение NULL
336 Записывает в lItem->mKey значение pKey
338 Если ( !mBuckets.GetAt(lIndex) )
340   Вызывает mBuckets.SetAt(lIndex, lItem)
342 Иначе
344   Записывает в lItem->mNext значение mBuckets.GetAt(lIndex)
345   Вызывает mBuckets.SetAt(lIndex, lItem)
348 Возвращает lItem->mValue
```

<a id="sym-1810650"></a>

## FbxHashMap::Start

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 354 · function

```
Iterator FbxHashMap::Start() const
```

AST · строки 354–366

```
356 Цикл — for( int i = 0; i < mBuckets.GetCount(); ++i )
358   Если ( mBuckets[i] )
360     Объявляет — Iterator lIt( this, i, mBuckets[i] );
361     Возвращает lIt
365 Возвращает End()
```

<a id="sym-1810651"></a>

## FbxHashMap::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 372 · function

```
Iterator FbxHashMap::End() const
```

AST · строки 372–376

```
374 Объявляет — Iterator lIt( this, 0, NULL );
375 Возвращает lIt
```

<a id="sym-1810652"></a>

## FbxHashMap::InternalFind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 381 · function

```
const Iterator FbxHashMap::InternalFind(const KeyType & pKey,unsigned int & pOutCalculatedIndex) const
```

AST · строки 381–397

```
383 Записывает в pOutCalculatedIndex значение mHashFunctor(pKey)
384 Объявляет — unsigned int lIndex = pOutCalculatedIndex % mBuckets.GetCount();
385 Объявляет — ListItem* lItem = mBuckets[lIndex];
386 Цикл с условием — while( lItem )
388   Если ( Comparator::CompareIt( lItem->mKey, pKey ) )
390     Объявляет — Iterator lIt( this, lIndex, lItem );
391     Возвращает lIt
393   Записывает в lItem значение lItem->mNext
396 Возвращает End()
```

<a id="sym-1810653"></a>

## FbxHashMap::FbxHashMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxhashmap.h, строка 401 · function

```
FbxHashMap::FbxHashMap(const FbxHashMap & pOther)
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1810654"></a>

## FbxListNode::FbxListNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 34 · function

```
FbxListNode::FbxListNode(T * pData=0)
```

AST · строки 34–34

```
34 Инициализирует — :mNext(0),mPrev(0),mData(pData)
34 Пустое тело функции.
```

<a id="sym-1810655"></a>

## FbxListNode::~FbxListNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 35 · function

```
FbxListNode::~FbxListNode()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает Disconnect()
```

<a id="sym-1810656"></a>

## FbxListNode::Disconnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 37 · function

```
void FbxListNode::Disconnect()
```

AST · строки 37–46

```
39 Если ( mPrev != 0 )
40   Записывает в mPrev->mNext значение mNext
42 Если ( mNext != 0 )
43   Записывает в mNext->mPrev значение mPrev
45 Записывает в mPrev значение mNext = 0
```

<a id="sym-1810657"></a>

## FbxIntrusiveList::FbxIntrusiveList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 70 · function

```
FbxIntrusiveList::FbxIntrusiveList()
```

AST · строки 70–73

```
70 Инициализирует — :mHead(0)
72 Записывает в mHead.mNext значение mHead.mPrev = &mHead
```

<a id="sym-1810658"></a>

## FbxIntrusiveList::~FbxIntrusiveList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 74 · function

```
FbxIntrusiveList::~FbxIntrusiveList()
```

AST · строки 74–78

```
76 Цикл с условием — while(!Empty())
77   Вызывает Begin().Get()->Disconnect()
```

<a id="sym-1810659"></a>

## FbxIntrusiveList::Empty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 81 · function

```
bool FbxIntrusiveList::Empty() const
```

AST · строки 81–84

```
83 Возвращает ((mHead.mNext==&mHead)&&(mHead.mPrev==&mHead))
```

<a id="sym-1810660"></a>

## FbxIntrusiveList::PushBack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 87 · function

```
void FbxIntrusiveList::PushBack(T & pElement)
```

AST · строки 87–107

```
89 Объявляет — NodeT* pNode = &pElement.GetListNode(NodeIndex);
90 Записывает в pNode->mData значение &pElement
92 Если (Empty())
94   Записывает в pNode->mNext значение &mHead
95   Записывает в pNode->mPrev значение &mHead
96   Записывает в mHead.mNext значение pNode
97   Записывает в mHead.mPrev значение pNode
99 Иначе
101   Записывает в pNode->mNext значение &mHead
102   Записывает в pNode->mPrev значение mHead.mPrev
104   Записывает в pNode->mPrev->mNext значение pNode
105   Записывает в mHead.mPrev значение pNode
```

<a id="sym-1810661"></a>

## FbxIntrusiveList::PushFront

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 109 · function

```
void FbxIntrusiveList::PushFront(T & pElement)
```

AST · строки 109–129

```
111 Объявляет — NodeT* pNode = &pElement.GetListNode(NodeIndex);
112 Записывает в pNode->mData значение &pElement
114 Если (Empty())
116   Записывает в pNode->mNext значение &mHead
117   Записывает в pNode->mPrev значение &mHead
118   Записывает в mHead.mNext значение pNode
119   Записывает в mHead.mPrev значение pNode
121 Иначе
123   Записывает в pNode->mNext значение mHead.mNext
124   Записывает в pNode->mPrev значение &mHead
126   Записывает в pNode->mNext->mPrev значение pNode
127   Записывает в mHead.mNext значение pNode
```

<a id="sym-1810662"></a>

## FbxIntrusiveList::PopFront

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 131 · function

```
void FbxIntrusiveList::PopFront()
```

AST · строки 131–135

```
133 Объявляет — iterator begin = Begin();
134 Вызывает Erase(begin)
```

<a id="sym-1810663"></a>

## FbxIntrusiveList::PopBack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 137 · function

```
void FbxIntrusiveList::PopBack()
```

AST · строки 137–140

```
139 Вызывает Erase(--(End()))
```

<a id="sym-1810664"></a>

## FbxIntrusiveList::IntrusiveListIterator::IntrusiveListIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 146 · function

```
FbxIntrusiveList::IntrusiveListIterator::IntrusiveListIterator(NodeT * ptr=0)
```

AST · строки 146–146

```
146 Инициализирует — :mPtr(ptr)
146 Пустое тело функции.
```

<a id="sym-1810665"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 149 · function

```
IntrusiveListIterator & FbxIntrusiveList::IntrusiveListIterator::operator ++()
```

Границы Ctags · строки 149–152

```
151 Записывает в mPtr значение mPtr->mNext
151 Возвращает (*this)
```

<a id="sym-1810666"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 154 · function

```
const IntrusiveListIterator FbxIntrusiveList::IntrusiveListIterator::operator ++(int)
```

AST · строки 154–159

```
156 Объявляет — IntrusiveListIterator temp = *this;
157 Операция — ++*this
158 Возвращает (temp)
```

<a id="sym-1810667"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 161 · function

```
IntrusiveListIterator & FbxIntrusiveList::IntrusiveListIterator::operator --()
```

Границы Ctags · строки 161–164

```
163 Записывает в mPtr значение mPtr->mPrev
163 Возвращает *this
```

<a id="sym-1810668"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 166 · function

```
const IntrusiveListIterator FbxIntrusiveList::IntrusiveListIterator::operator --(int)
```

AST · строки 166–171

```
168 Объявляет — IntrusiveListIterator temp = *this;
169 Операция — --*this
170 Возвращает (temp)
```

<a id="sym-1810669"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 172 · function

```
IntrusiveListIterator & FbxIntrusiveList::IntrusiveListIterator::operator =(const IntrusiveListIterator & other)
```

Границы Ctags · строки 172–172

```
172 Записывает в mPtr значение other.mPtr
172 Возвращает *this
```

<a id="sym-1810670"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 174 · function

```
reference FbxIntrusiveList::IntrusiveListIterator::operator *() const
```

AST · строки 174–174

```
174 Возвращает *(mPtr->mData)
```

<a id="sym-1810671"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 175 · function

```
pointer FbxIntrusiveList::IntrusiveListIterator::operator ->() const
```

AST · строки 175–175

```
175 Возвращает (&**this)
```

<a id="sym-1810672"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 176 · function

```
bool FbxIntrusiveList::IntrusiveListIterator::operator ==(const IntrusiveListIterator & other) const
```

Результат определяет оператор == для левого операнда mPtr и правого операнда other.mPtr.

AST · строки 176–176

```
176 Возвращает mPtr==other.mPtr
```

<a id="sym-1810673"></a>

## FbxIntrusiveList::IntrusiveListIterator::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 177 · function

```
bool FbxIntrusiveList::IntrusiveListIterator::operator !=(const IntrusiveListIterator & other) const
```

AST · строки 177–177

```
177 Возвращает !(*this == other)
```

<a id="sym-1810674"></a>

## FbxIntrusiveList::IntrusiveListIterator::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 179 · function

```
NodeT * FbxIntrusiveList::IntrusiveListIterator::Get() const
```

AST · строки 179–179

```
179 Возвращает mPtr
```

<a id="sym-1810675"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::IntrusiveListConstIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 188 · function

```
FbxIntrusiveList::IntrusiveListConstIterator::IntrusiveListConstIterator(const NodeT * ptr=0)
```

AST · строки 188–188

```
188 Инициализирует — :mPtr(ptr)
188 Пустое тело функции.
```

<a id="sym-1810676"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 191 · function

```
IntrusiveListConstIterator & FbxIntrusiveList::IntrusiveListConstIterator::operator ++()
```

Границы Ctags · строки 191–194

```
193 Записывает в mPtr значение mPtr->mNext
193 Возвращает (*this)
```

<a id="sym-1810677"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 196 · function

```
const IntrusiveListConstIterator FbxIntrusiveList::IntrusiveListConstIterator::operator ++(int)
```

AST · строки 196–201

```
198 Объявляет — IntrusiveListConstIterator temp = *this;
199 Операция — ++*this
200 Возвращает (temp)
```

<a id="sym-1810678"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 203 · function

```
IntrusiveListConstIterator & FbxIntrusiveList::IntrusiveListConstIterator::operator --()
```

Границы Ctags · строки 203–206

```
205 Записывает в mPtr значение mPtr->mPrev
205 Возвращает *this
```

<a id="sym-1810679"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 208 · function

```
const IntrusiveListConstIterator FbxIntrusiveList::IntrusiveListConstIterator::operator --(int)
```

AST · строки 208–213

```
210 Объявляет — IntrusiveListConstIterator temp = *this;
211 Операция — --*this
212 Возвращает (temp)
```

<a id="sym-1810680"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 214 · function

```
IntrusiveListConstIterator & FbxIntrusiveList::IntrusiveListConstIterator::operator =(const IntrusiveListConstIterator & other)
```

Границы Ctags · строки 214–214

```
214 Записывает в mPtr значение other.mPtr
214 Возвращает *this
```

<a id="sym-1810681"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 216 · function

```
const_reference FbxIntrusiveList::IntrusiveListConstIterator::operator *() const
```

AST · строки 216–216

```
216 Возвращает *(mPtr->mData)
```

<a id="sym-1810682"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 217 · function

```
const_pointer FbxIntrusiveList::IntrusiveListConstIterator::operator ->() const
```

AST · строки 217–217

```
217 Возвращает (&**this)
```

<a id="sym-1810683"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 218 · function

```
bool FbxIntrusiveList::IntrusiveListConstIterator::operator ==(const IntrusiveListConstIterator & other) const
```

Результат определяет оператор == для левого операнда mPtr и правого операнда other.mPtr.

AST · строки 218–218

```
218 Возвращает mPtr==other.mPtr
```

<a id="sym-1810684"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 219 · function

```
bool FbxIntrusiveList::IntrusiveListConstIterator::operator !=(const IntrusiveListConstIterator & other) const
```

AST · строки 219–219

```
219 Возвращает !(*this == other)
```

<a id="sym-1810685"></a>

## FbxIntrusiveList::IntrusiveListConstIterator::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 221 · function

```
const NodeT * FbxIntrusiveList::IntrusiveListConstIterator::Get() const
```

AST · строки 221–221

```
221 Возвращает mPtr
```

<a id="sym-1810686"></a>

## FbxIntrusiveList::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 232 · function

```
iterator FbxIntrusiveList::Begin()
```

Возвращает результат iterator с аргументами mHead.mNext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает iterator(mHead.mNext)
```

<a id="sym-1810687"></a>

## FbxIntrusiveList::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 233 · function

```
const_iterator FbxIntrusiveList::Begin() const
```

Возвращает результат const_iterator с аргументами mHead.mNext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает const_iterator(mHead.mNext)
```

<a id="sym-1810688"></a>

## FbxIntrusiveList::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 234 · function

```
iterator FbxIntrusiveList::End()
```

Возвращает результат iterator с аргументами &mHead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает iterator(&mHead)
```

<a id="sym-1810689"></a>

## FbxIntrusiveList::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 235 · function

```
const_iterator FbxIntrusiveList::End() const
```

Возвращает результат const_iterator с аргументами &mHead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает const_iterator(&mHead)
```

<a id="sym-1810690"></a>

## FbxIntrusiveList::Front

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 240 · function

```
reference FbxIntrusiveList::Front()
```

AST · строки 240–240

```
240 Возвращает (*Begin())
```

<a id="sym-1810691"></a>

## FbxIntrusiveList::Front

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 241 · function

```
const_reference FbxIntrusiveList::Front() const
```

AST · строки 241–241

```
241 Возвращает (*Begin())
```

<a id="sym-1810692"></a>

## FbxIntrusiveList::Back

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 242 · function

```
reference FbxIntrusiveList::Back()
```

AST · строки 242–242

```
242 Возвращает (*(--End()))
```

<a id="sym-1810693"></a>

## FbxIntrusiveList::Back

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 243 · function

```
const_reference FbxIntrusiveList::Back() const
```

AST · строки 243–243

```
243 Возвращает (*(--End()))
```

<a id="sym-1810694"></a>

## FbxIntrusiveList::Erase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 245 · function

```
iterator & FbxIntrusiveList::Erase(iterator & it)
```

Границы Ctags · строки 245–249

```
247 Вызывает it.Get()->Disconnect()
248 Возвращает (++it)
```

<a id="sym-1810695"></a>

## FbxIntrusiveList::FbxIntrusiveList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 254 · prototype

```
FbxIntrusiveList::FbxIntrusiveList(const FbxIntrusiveList &)
```

Комментарий исходника

```
Not copyable
```

<a id="sym-1810696"></a>

## FbxIntrusiveList::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxintrusivelist.h, строка 255 · function

```
FbxIntrusiveList & FbxIntrusiveList::operator =(const FbxIntrusiveList & Right)
```

Границы Ctags · строки 255–255

```
255 Возвращает (*this)
```

<a id="sym-1810697"></a>

## FbxLessCompare::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 60 · function

```
int FbxLessCompare::operator ()(const Type & pLeft,const Type & pRight) const
```

AST · строки 60–63

```
62 Возвращает (pLeft < pRight) ? -1 : ((pRight < pLeft) ? 1 : 0)
```

<a id="sym-1810698"></a>

## FbxMap::KeyValuePair::KeyValuePair

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 84 · function

```
FbxMap::KeyValuePair::KeyValuePair(const Key & pFirst,const Type & pSecond)
```

AST · строки 84–84

```
84 Инициализирует — : FbxPair<const Key, Type>(pFirst, pSecond)
84 Пустое тело функции.
```

<a id="sym-1810699"></a>

## FbxMap::KeyValuePair::GetKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 85 · function

```
ConstKeyType & FbxMap::KeyValuePair::GetKey() const
```

Границы Ctags · строки 85–85

```
85 Возвращает this->mFirst
```

<a id="sym-1810700"></a>

## FbxMap::KeyValuePair::GetKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 86 · function

```
KeyType & FbxMap::KeyValuePair::GetKey()
```

Границы Ctags · строки 86–86

```
86 Возвращает this->mFirst
```

<a id="sym-1810701"></a>

## FbxMap::KeyValuePair::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 87 · function

```
ConstValueType & FbxMap::KeyValuePair::GetValue() const
```

Границы Ctags · строки 87–87

```
87 Возвращает this->mSecond
```

<a id="sym-1810702"></a>

## FbxMap::KeyValuePair::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 88 · function

```
ValueType & FbxMap::KeyValuePair::GetValue()
```

Границы Ctags · строки 88–88

```
88 Возвращает this->mSecond
```

<a id="sym-1810703"></a>

## FbxMap::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 104 · function

```
void FbxMap::Reserve(unsigned int pRecordCount)
```

Передаёт управление mTree.Reserve с аргументами pRecordCount. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает mTree.Reserve(pRecordCount)
```

<a id="sym-1810704"></a>

## FbxMap::GetSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 110 · function

```
int FbxMap::GetSize() const
```

Возвращает результат mTree.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает mTree.GetSize()
```

<a id="sym-1810705"></a>

## FbxMap::Insert

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 119 · function

```
FbxPair<RecordType *,bool> FbxMap::Insert(const KeyType & pKey,const ValueType & pValue)
```

AST · строки 119–122

```
121 Возвращает mTree.Insert(KeyValuePair(pKey, pValue))
```

<a id="sym-1810706"></a>

## FbxMap::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 127 · function

```
bool FbxMap::Remove(const KeyType & pKey)
```

Возвращает результат mTree.Remove с аргументами pKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает mTree.Remove(pKey)
```

<a id="sym-1810707"></a>

## FbxMap::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 133 · function

```
void FbxMap::Clear()
```

Передаёт управление mTree.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает mTree.Clear()
```

<a id="sym-1810708"></a>

## FbxMap::Empty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 139 · function

```
bool FbxMap::Empty() const
```

Возвращает результат mTree.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает mTree.Empty()
```

<a id="sym-1810709"></a>

## FbxMap::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 145 · function

```
Iterator FbxMap::Begin()
```

AST · строки 145–148

```
147 Возвращает Iterator(Minimum())
```

<a id="sym-1810710"></a>

## FbxMap::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 151 · function

```
Iterator FbxMap::End()
```

Возвращает результат Iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает Iterator()
```

<a id="sym-1810711"></a>

## FbxMap::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 157 · function

```
ConstIterator FbxMap::Begin() const
```

AST · строки 157–160

```
159 Возвращает ConstIterator(Minimum())
```

<a id="sym-1810712"></a>

## FbxMap::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 163 · function

```
ConstIterator FbxMap::End() const
```

Возвращает результат ConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает ConstIterator()
```

<a id="sym-1810713"></a>

## FbxMap::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 171 · function

```
const RecordType * FbxMap::Find(const KeyType & pKey) const
```

Возвращает результат mTree.Find с аргументами pKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает mTree.Find(pKey)
```

<a id="sym-1810714"></a>

## FbxMap::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 179 · function

```
RecordType * FbxMap::Find(const KeyType & pKey)
```

Возвращает результат mTree.Find с аргументами pKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает mTree.Find(pKey)
```

<a id="sym-1810715"></a>

## FbxMap::UpperBound

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 187 · function

```
const RecordType * FbxMap::UpperBound(const KeyType & pKey) const
```

Возвращает результат mTree.UpperBound с аргументами pKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает mTree.UpperBound(pKey)
```

<a id="sym-1810716"></a>

## FbxMap::UpperBound

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 195 · function

```
RecordType * FbxMap::UpperBound(const KeyType & pKey)
```

Возвращает результат mTree.UpperBound с аргументами pKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает mTree.UpperBound(pKey)
```

<a id="sym-1810717"></a>

## FbxMap::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 204 · function

```
ValueType & FbxMap::operator [](const KeyType & pKey)
```

Границы Ctags · строки 204–214

```
206 Объявляет — RecordType* lRecord = Find(pKey);
208 Если ( !lRecord )
210   Записывает в lRecord значение Insert(pKey, ValueType()).mFirst
213 Возвращает lRecord->GetValue()
```

<a id="sym-1810718"></a>

## FbxMap::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 217 · function

```
const RecordType * FbxMap::Minimum() const
```

Возвращает результат mTree.Minimum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает mTree.Minimum()
```

<a id="sym-1810719"></a>

## FbxMap::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 223 · function

```
RecordType * FbxMap::Minimum()
```

Возвращает результат mTree.Minimum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает mTree.Minimum()
```

<a id="sym-1810720"></a>

## FbxMap::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 229 · function

```
const RecordType * FbxMap::Maximum() const
```

Возвращает результат mTree.Maximum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает mTree.Maximum()
```

<a id="sym-1810721"></a>

## FbxMap::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 235 · function

```
RecordType * FbxMap::Maximum()
```

Возвращает результат mTree.Maximum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает mTree.Maximum()
```

<a id="sym-1810722"></a>

## FbxMap::FbxMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 244 · function

```
FbxMap::FbxMap()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1810723"></a>

## FbxMap::FbxMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 245 · function

```
FbxMap::FbxMap(const FbxMap & pMap)
```

AST · строки 245–245

```
245 Инициализирует — : mTree(pMap.mTree)
245 Пустое тело функции.
```

<a id="sym-1810724"></a>

## FbxMap::~FbxMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 246 · function

```
FbxMap::~FbxMap()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–246

```
246 Вызывает Clear()
```

<a id="sym-1810725"></a>

## FbxSimpleMap::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 263 · function

```
void FbxSimpleMap::Add(const Key & pKey,const Type & pValue)
```

Передаёт управление mMap.Insert с аргументами pKey, pValue. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает mMap.Insert(pKey, pValue)
```

<a id="sym-1810726"></a>

## FbxSimpleMap::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 271 · function

```
Iterator FbxSimpleMap::Find(const Key & pKey) const
```

AST · строки 271–274

```
273 Возвращает (Iterator)mMap.Find(pKey)
```

<a id="sym-1810727"></a>

## FbxSimpleMap::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 279 · function

```
Iterator FbxSimpleMap::Find(const Type & pValue) const
```

AST · строки 279–291

```
281 Объявляет — Iterator lIterator = GetFirst();
282 Цикл с условием — while( lIterator )
284   Если ( lIterator->GetValue() == pValue )
286     Возвращает lIterator
288   Записывает в lIterator значение GetNext(lIterator)
290 Возвращает 0
```

<a id="sym-1810728"></a>

## FbxSimpleMap::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 295 · function

```
void FbxSimpleMap::Remove(Iterator pIterator)
```

AST · строки 295–298

```
297 Если ( pIterator )
297   Вызывает mMap.Remove(pIterator->GetKey())
```

<a id="sym-1810729"></a>

## FbxSimpleMap::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 302 · function

```
Iterator FbxSimpleMap::GetFirst() const
```

AST · строки 302–305

```
304 Возвращает (Iterator)mMap.Minimum()
```

<a id="sym-1810730"></a>

## FbxSimpleMap::GetNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 310 · function

```
Iterator FbxSimpleMap::GetNext(Iterator pIterator) const
```

AST · строки 310–313

```
312 Возвращает (Iterator)pIterator ? pIterator->Successor() : 0
```

<a id="sym-1810731"></a>

## FbxSimpleMap::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 316 · function

```
void FbxSimpleMap::Clear()
```

Передаёт управление mMap.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает mMap.Clear()
```

<a id="sym-1810732"></a>

## FbxSimpleMap::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 323 · function

```
void FbxSimpleMap::Reserve(int pSize)
```

Передаёт управление mMap.Reserve с аргументами pSize. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает mMap.Reserve(pSize)
```

<a id="sym-1810733"></a>

## FbxSimpleMap::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 330 · function

```
int FbxSimpleMap::GetCount() const
```

Возвращает результат mMap.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает mMap.GetSize()
```

<a id="sym-1810734"></a>

## FbxSimpleMap::FbxSimpleMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 339 · function

```
FbxSimpleMap::FbxSimpleMap()
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-1810735"></a>

## FbxObjectMap::FbxObjectMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 352 · function

```
FbxObjectMap::FbxObjectMap()
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-1810736"></a>

## FbxObjectMap::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 358 · function

```
FbxObject * FbxObjectMap::Get(typename FbxSimpleMap<Type,FbxObject *,Compare>::Iterator pIterator)
```

AST · строки 358–361

```
360 Возвращает pIterator ? pIterator->GetValue() : 0
```

<a id="sym-1810737"></a>

## FbxObjectStringMap::FbxObjectStringMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 370 · function

```
FbxObjectStringMap::FbxObjectStringMap()
```

AST · строки 370–370

```
370 Пустое тело функции.
```

<a id="sym-1810738"></a>

## FbxMapFree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 374 · function

```
void FbxMapFree(FbxMap<K,V,C,A> & pMap)
```

AST · строки 374–381

```
376 Цикл — for( typename FbxMap<K, V, C, A>::Iterator i = pMap.Begin(); i != pMap.End(); ++i )
378   Вызывает FbxFree(i->GetValue())
380 Вызывает pMap.Clear()
```

<a id="sym-1810739"></a>

## FbxMapDelete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 384 · function

```
void FbxMapDelete(FbxMap<K,V,C,A> & pMap)
```

AST · строки 384–391

```
386 Цикл — for( typename FbxMap<K, V, C, A>::Iterator i = pMap.Begin(); i != pMap.End(); ++i )
388   Вызывает FbxDelete(i->GetValue())
390 Вызывает pMap.Clear()
```

<a id="sym-1810740"></a>

## FbxMapDestroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmap.h, строка 394 · function

```
void FbxMapDestroy(FbxMap<K,V,C,A> & pMap)
```

AST · строки 394–401

```
396 Цикл — for( typename FbxMap<K, V, C, A>::Iterator i = pMap.Begin(); i != pMap.End(); ++i )
398   Вызывает i->GetValue()->Destroy()
400 Вызывает pMap.Clear()
```

<a id="sym-1810741"></a>

## FbxMemoryPool::FbxMemoryPool

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmemorypool.h, строка 32 · prototype

```
FbxMemoryPool::FbxMemoryPool(size_t pBlockSize,FbxInt64 pBlockCount=0,bool pResizable=true,bool pConcurrent=true)
```

Комментарий исходника

```
Memory pool constructor.
\param pBlockSize		The size of one memory block.
\param pBlockCount	The count of block that should be pre-allocated.
\param pResizable		Whether memory pool can grow if no block are availalbe upon calling Allocate.
\param pConcurrent	Whether the pool supports concurrent allocation and release operations.
\remark				All memory blocks must be released before the memory pool is destroyed, otherwise a memory leak will occur.
```

<a id="sym-1810742"></a>

## FbxMemoryPool::~FbxMemoryPool

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmemorypool.h, строка 35 · prototype

```
FbxMemoryPool::~FbxMemoryPool()
```

Комментарий исходника

```
Memory pool destructor. Upon destruction, all memory blocks of the pool will be de-allocated.
```

<a id="sym-1810743"></a>

## FbxMemoryPool::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmemorypool.h, строка 39 · prototype

```
void FbxMemoryPool::Reset()
```

Комментарий исходника

```
Free memory of all memory blocks from this memory pool, also effectively resetting the block count to zero.
\remark The block size and alignment/resize/concurrent support will remain unchanged.
```

<a id="sym-1810744"></a>

## FbxMemoryPool::Allocate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmemorypool.h, строка 43 · prototype

```
void * FbxMemoryPool::Allocate()
```

Комментарий исходника

```
Allocate or lock a memory block for usage.
\return An memory block pointer that can be NULL if the memory pool cannot grow in size and no blocks are available.
```

<a id="sym-1810745"></a>

## FbxMemoryPool::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmemorypool.h, строка 47 · prototype

```
void FbxMemoryPool::Release(void * pMemBlock)
```

Комментарий исходника

```
Dispose or unlock a memory block.
\param pMemBlock A pointer to the memory block to release. This will not free the block's memory, instead simply putting it back in the available stack.
```

<a id="sym-1810746"></a>

## FbxMemoryPool::Pop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmemorypool.h, строка 54 · prototype

```
void * FbxMemoryPool::Pop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810747"></a>

## FbxMultiMap::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 37 · prototype

```
bool FbxMultiMap::Add(FbxHandle pKey,FbxHandle pItem)
```

Комментарий исходника

```
If can't find the matching item,append a item at the end of the array.
If find the matching item ,insert the new item before the matching item. 
\param pKey The value of Key in new item, also is the character for matching.
\param pItem The value of Item in new item.
\return If add successfully return true,otherwise return false.
```

<a id="sym-1810748"></a>

## FbxMultiMap::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 43 · prototype

```
bool FbxMultiMap::Remove(FbxHandle pKey)
```

Комментарий исходника

```
Remove the first matching item, whose reference is the same as given.
\param pKey The given reference.
\return If remove successfully return true,otherwise return false.
```

<a id="sym-1810749"></a>

## FbxMultiMap::RemoveItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 49 · prototype

```
bool FbxMultiMap::RemoveItem(FbxHandle pItem)
```

Комментарий исходника

```
Remove all the matching item, whose item is the same as given.
\param pItem The given item.
\return If remove successfully return true,otherwise return false.
```

<a id="sym-1810750"></a>

## FbxMultiMap::SetItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 56 · prototype

```
bool FbxMultiMap::SetItem(FbxHandle pKey,FbxHandle pItem)
```

Комментарий исходника

```
Set first matching item with the given parameter.
\param pKey The character for matching.
\param pItem  The value of Item that the matching item will be set.
\return If set successfully return true,otherwise return false.
```

<a id="sym-1810751"></a>

## FbxMultiMap::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 64 · prototype

```
FbxHandle FbxMultiMap::Get(FbxHandle pKey,int * pIndex=NULL)
```

Комментарий исходника

```
Get first matching item with the given parameter.
\param pKey The character for matching.
\param pIndex The pointer to the index of the matching item.
\return The value of Item in the matching item.
\remarks If there are multiple elements that match the character, the index returned is unspecified.
```

<a id="sym-1810752"></a>

## FbxMultiMap::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 67 · prototype

```
void FbxMultiMap::Clear()
```

Комментарий исходника

```
! Delete the array.
```

<a id="sym-1810753"></a>

## FbxMultiMap::GetFromIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 74 · prototype

```
FbxHandle FbxMultiMap::GetFromIndex(int pIndex,FbxHandle * pKey=NULL)
```

Комментарий исходника

```
Get the item of the given index.
\param pIndex The index for matching.
\param pKey The pointer to the Key of the matching item.
\return The value of Item in the matching item.
```

<a id="sym-1810754"></a>

## FbxMultiMap::RemoveFromIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 80 · prototype

```
bool FbxMultiMap::RemoveFromIndex(int pIndex)
```

Комментарий исходника

```
Remove the item of the given index
\param pIndex The given index.
\return If remove successfully return true,otherwise return false.
```

<a id="sym-1810755"></a>

## FbxMultiMap::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 84 · function

```
int FbxMultiMap::GetCount() const
```

AST · строки 84–84

```
84 Возвращает mSetCount
```

<a id="sym-1810756"></a>

## FbxMultiMap::Swap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 87 · prototype

```
void FbxMultiMap::Swap()
```

Комментарий исходника

```
Swap the value of Key and Item in every item of array, and sort the new array with the value of Key.
```

<a id="sym-1810757"></a>

## FbxMultiMap::Sort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 90 · prototype

```
void FbxMultiMap::Sort()
```

Комментарий исходника

```
Sort the array according the value of Key in each item.
```

<a id="sym-1810758"></a>

## FbxMultiMap::FbxMultiMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 96 · prototype

```
FbxMultiMap::FbxMultiMap(int pItemPerBlock=20)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810759"></a>

## FbxMultiMap::FbxMultiMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 97 · prototype

```
FbxMultiMap::FbxMultiMap(const FbxMultiMap & pOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810760"></a>

## FbxMultiMap::~FbxMultiMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 98 · prototype

```
FbxMultiMap::~FbxMultiMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810761"></a>

## FbxMultiMap::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 100 · prototype

```
FbxMultiMap & FbxMultiMap::operator =(const FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810762"></a>

## FbxMultiMap::FindEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxmultimap.h, строка 103 · prototype

```
Pair * FbxMultiMap::FindEqual(FbxHandle pKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1810763"></a>

## FbxPair::FbxPair

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxpair.h, строка 26 · function

```
FbxPair::FbxPair()
```

AST · строки 26–26

```
26 Инициализирует — : mFirst(), mSecond()
26 Пустое тело функции.
```

<a id="sym-1810764"></a>

## FbxPair::FbxPair

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxpair.h, строка 31 · function

```
FbxPair::FbxPair(const First & pFirst,const Second & pSecond)
```

AST · строки 31–31

```
31 Инициализирует — : mFirst(pFirst), mSecond(pSecond)
31 Пустое тело функции.
```

<a id="sym-1810765"></a>

## FbxPair::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxpair.h, строка 35 · function

```
FbxPair<First,Second> & FbxPair::operator =(const FbxPair<First,Second> & pOther)
```

Границы Ctags · строки 35–40

```
37 Записывает в mFirst значение pOther.mFirst
38 Записывает в mSecond значение pOther.mSecond
39 Возвращает *this
```

<a id="sym-1810766"></a>

## FbxPair::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxpair.h, строка 44 · function

```
bool FbxPair::operator ==(const FbxPair<First,Second> & pOther)
```

AST · строки 44–47

```
46 Возвращает mFirst == pOther.mFirst && mSecond == pOther.mSecond
```

<a id="sym-1810767"></a>

## FbxPair::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxpair.h, строка 51 · function

```
bool FbxPair::operator !=(const FbxPair<First,Second> & pOther)
```

AST · строки 51–54

```
53 Возвращает !operator==(pOther)
```

<a id="sym-1810768"></a>

## FbxRedBlackIterator::FbxRedBlackIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 33 · function

```
FbxRedBlackIterator::FbxRedBlackIterator()
```

AST · строки 33–33

```
33 Инициализирует — : mRecord(0)
33 Пустое тело функции.
```

<a id="sym-1810769"></a>

## FbxRedBlackIterator::FbxRedBlackIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 34 · function

```
FbxRedBlackIterator::FbxRedBlackIterator(RecordType * pRecord)
```

AST · строки 34–34

```
34 Инициализирует — : mRecord(pRecord)
34 Пустое тело функции.
```

<a id="sym-1810770"></a>

## FbxRedBlackIterator::FbxRedBlackIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 35 · function

```
FbxRedBlackIterator::FbxRedBlackIterator(const FbxRedBlackIterator<RecordType> & pV)
```

AST · строки 35–35

```
35 Инициализирует — : mRecord(pV.mRecord)
35 Пустое тело функции.
```

<a id="sym-1810771"></a>

## FbxRedBlackIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 37 · function

```
FbxRedBlackIterator & FbxRedBlackIterator::operator ++()
```

Границы Ctags · строки 37–42

```
39 Вызывает FBX_ASSERT( mRecord != NULL )
40 Записывает в mRecord значение mRecord->Successor()
41 Возвращает *this
```

<a id="sym-1810772"></a>

## FbxRedBlackIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 44 · function

```
const FbxRedBlackIterator FbxRedBlackIterator::operator ++(int)
```

AST с фрагментами · строки 44–49

```
46 Объявляет — FbxRedBlackIterator t(*this);
47 Фрагмент с неоднозначным синтаксисом — operator++()
47 Операция — ;
48 Возвращает t
```

<a id="sym-1810773"></a>

## FbxRedBlackIterator::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 51 · function

```
FbxRedBlackIterator & FbxRedBlackIterator::operator +=(int pCount)
```

Границы Ctags · строки 51–60

```
53 Вызывает FBX_ASSERT( mRecord != NULL )
54 Цикл — for( int i = 0; i < pCount; ++i )
56   Если ( !mRecord )
56     Выходит из ближайшего цикла или switch — break;
57   Записывает в mRecord значение mRecord->Successor()
59 Возвращает *this
```

<a id="sym-1810774"></a>

## FbxRedBlackIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 62 · function

```
FbxRedBlackIterator & FbxRedBlackIterator::operator --()
```

Границы Ctags · строки 62–67

```
64 Вызывает FBX_ASSERT( mRecord )
65 Записывает в mRecord значение mRecord->Predecessor()
66 Возвращает *this
```

<a id="sym-1810775"></a>

## FbxRedBlackIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 69 · function

```
const FbxRedBlackIterator FbxRedBlackIterator::operator --(int)
```

AST с фрагментами · строки 69–74

```
71 Объявляет — FbxRedBlackIterator t(*this);
72 Фрагмент с неоднозначным синтаксисом — operator--()
72 Операция — ;
73 Возвращает t
```

<a id="sym-1810776"></a>

## FbxRedBlackIterator::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 76 · function

```
FbxRedBlackIterator & FbxRedBlackIterator::operator -=(int pCount)
```

Границы Ctags · строки 76–85

```
78 Вызывает FBX_ASSERT( mRecord != NULL )
79 Цикл — for( int i = 0; i < pCount; ++i )
81   Если ( !mRecord )
81     Выходит из ближайшего цикла или switch — break;
82   Записывает в mRecord значение mRecord->Predecessor()
84 Возвращает *this
```

<a id="sym-1810777"></a>

## FbxRedBlackIterator::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 87 · function

```
const RecordType & FbxRedBlackIterator::operator *() const
```

Границы Ctags · строки 87–92

```
89 Вызывает FBX_ASSERT( mRecord )
91 Возвращает *mRecord
```

<a id="sym-1810778"></a>

## FbxRedBlackIterator::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 94 · function

```
RecordType & FbxRedBlackIterator::operator *()
```

Границы Ctags · строки 94–99

```
96 Вызывает FBX_ASSERT( mRecord )
98 Возвращает *mRecord
```

<a id="sym-1810779"></a>

## FbxRedBlackIterator::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 101 · function

```
const RecordType * FbxRedBlackIterator::operator ->() const
```

AST · строки 101–106

```
103 Вызывает FBX_ASSERT( mRecord )
105 Возвращает mRecord
```

<a id="sym-1810780"></a>

## FbxRedBlackIterator::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 108 · function

```
RecordType * FbxRedBlackIterator::operator ->()
```

AST · строки 108–113

```
110 Вызывает FBX_ASSERT( mRecord )
112 Возвращает mRecord
```

<a id="sym-1810781"></a>

## FbxRedBlackIterator::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 115 · function

```
bool FbxRedBlackIterator::operator ==(const FbxRedBlackIterator & pOther) const
```

Результат определяет оператор == для левого операнда mRecord и правого операнда pOther.mRecord.

AST · строки 115–118

```
117 Возвращает mRecord == pOther.mRecord
```

<a id="sym-1810782"></a>

## FbxRedBlackIterator::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 120 · function

```
bool FbxRedBlackIterator::operator !=(const FbxRedBlackIterator & pOther) const
```

Результат определяет оператор != для левого операнда mRecord и правого операнда pOther.mRecord.

AST · строки 120–123

```
122 Возвращает mRecord != pOther.mRecord
```

<a id="sym-1810783"></a>

## FbxRedBlackConstIterator::FbxRedBlackConstIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 134 · function

```
FbxRedBlackConstIterator::FbxRedBlackConstIterator()
```

AST · строки 134–134

```
134 Инициализирует — : mRecord(0)
134 Пустое тело функции.
```

<a id="sym-1810784"></a>

## FbxRedBlackConstIterator::FbxRedBlackConstIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 135 · function

```
FbxRedBlackConstIterator::FbxRedBlackConstIterator(const RecordType * pRecord)
```

AST · строки 135–135

```
135 Инициализирует — : mRecord(pRecord)
135 Пустое тело функции.
```

<a id="sym-1810785"></a>

## FbxRedBlackConstIterator::FbxRedBlackConstIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 136 · function

```
FbxRedBlackConstIterator::FbxRedBlackConstIterator(const FbxRedBlackIterator<RecordType> & pV)
```

AST · строки 136–136

```
136 Инициализирует — : mRecord(pV.mRecord)
136 Пустое тело функции.
```

<a id="sym-1810786"></a>

## FbxRedBlackConstIterator::FbxRedBlackConstIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 137 · function

```
FbxRedBlackConstIterator::FbxRedBlackConstIterator(const FbxRedBlackConstIterator<RecordType> & pV)
```

AST · строки 137–137

```
137 Инициализирует — : mRecord(pV.mRecord)
137 Пустое тело функции.
```

<a id="sym-1810787"></a>

## FbxRedBlackConstIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 139 · function

```
FbxRedBlackConstIterator & FbxRedBlackConstIterator::operator ++()
```

Границы Ctags · строки 139–144

```
141 Вызывает FBX_ASSERT( mRecord != NULL )
142 Записывает в mRecord значение mRecord->Successor()
143 Возвращает *this
```

<a id="sym-1810788"></a>

## FbxRedBlackConstIterator::operator ++

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 146 · function

```
const FbxRedBlackConstIterator FbxRedBlackConstIterator::operator ++(int)
```

AST с фрагментами · строки 146–151

```
148 Объявляет — FbxRedBlackConstIterator t(*this);
149 Фрагмент с неоднозначным синтаксисом — operator++()
149 Операция — ;
150 Возвращает t
```

<a id="sym-1810789"></a>

## FbxRedBlackConstIterator::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 153 · function

```
FbxRedBlackConstIterator & FbxRedBlackConstIterator::operator +=(int pCount)
```

Границы Ctags · строки 153–162

```
155 Вызывает FBX_ASSERT( mRecord != NULL )
156 Цикл — for( int i = 0; i < pCount; ++i )
158   Если ( !mRecord )
158     Выходит из ближайшего цикла или switch — break;
159   Записывает в mRecord значение mRecord->Successor()
161 Возвращает *this
```

<a id="sym-1810790"></a>

## FbxRedBlackConstIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 164 · function

```
FbxRedBlackConstIterator & FbxRedBlackConstIterator::operator --()
```

Границы Ctags · строки 164–169

```
166 Вызывает FBX_ASSERT( mRecord )
167 Записывает в mRecord значение mRecord->Predecessor()
168 Возвращает *this
```

<a id="sym-1810791"></a>

## FbxRedBlackConstIterator::operator --

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 171 · function

```
const FbxRedBlackConstIterator FbxRedBlackConstIterator::operator --(int)
```

AST с фрагментами · строки 171–176

```
173 Объявляет — FbxRedBlackConstIterator t(*this);
174 Фрагмент с неоднозначным синтаксисом — operator--()
174 Операция — ;
175 Возвращает t
```

<a id="sym-1810792"></a>

## FbxRedBlackConstIterator::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 178 · function

```
FbxRedBlackConstIterator & FbxRedBlackConstIterator::operator -=(int pCount)
```

Границы Ctags · строки 178–187

```
180 Вызывает FBX_ASSERT( mRecord != NULL )
181 Цикл — for( int i = 0; i < pCount; ++i )
183   Если ( !mRecord )
183     Выходит из ближайшего цикла или switch — break;
184   Записывает в mRecord значение mRecord->Predecessor()
186 Возвращает *this
```

<a id="sym-1810793"></a>

## FbxRedBlackConstIterator::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 189 · function

```
const RecordType & FbxRedBlackConstIterator::operator *() const
```

Границы Ctags · строки 189–194

```
191 Вызывает FBX_ASSERT( mRecord )
193 Возвращает *mRecord
```

<a id="sym-1810794"></a>

## FbxRedBlackConstIterator::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 196 · function

```
const RecordType & FbxRedBlackConstIterator::operator *()
```

Границы Ctags · строки 196–201

```
198 Вызывает FBX_ASSERT( mRecord )
200 Возвращает *mRecord
```

<a id="sym-1810795"></a>

## FbxRedBlackConstIterator::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 203 · function

```
const RecordType * FbxRedBlackConstIterator::operator ->() const
```

AST · строки 203–208

```
205 Вызывает FBX_ASSERT( mRecord )
207 Возвращает mRecord
```

<a id="sym-1810796"></a>

## FbxRedBlackConstIterator::operator ->

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 210 · function

```
const RecordType * FbxRedBlackConstIterator::operator ->()
```

AST · строки 210–215

```
212 Вызывает FBX_ASSERT( mRecord )
214 Возвращает mRecord
```

<a id="sym-1810797"></a>

## FbxRedBlackConstIterator::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 217 · function

```
bool FbxRedBlackConstIterator::operator ==(const FbxRedBlackConstIterator & pOther) const
```

Результат определяет оператор == для левого операнда mRecord и правого операнда pOther.mRecord.

AST · строки 217–220

```
219 Возвращает mRecord == pOther.mRecord
```

<a id="sym-1810798"></a>

## FbxRedBlackConstIterator::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 222 · function

```
bool FbxRedBlackConstIterator::operator !=(const FbxRedBlackConstIterator & pOther) const
```

Результат определяет оператор != для левого операнда mRecord и правого операнда pOther.mRecord.

AST · строки 222–225

```
224 Возвращает mRecord != pOther.mRecord
```

<a id="sym-1810799"></a>

## FbxRedBlackTree::RecordType::GetKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 251 · function

```
ConstKeyType & FbxRedBlackTree::RecordType::GetKey() const
```

Возвращает результат mData.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 251–251

```
251 Возвращает mData.GetKey()
```

<a id="sym-1810800"></a>

## FbxRedBlackTree::RecordType::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 252 · function

```
ConstValueType & FbxRedBlackTree::RecordType::GetValue() const
```

Возвращает результат mData.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–252

```
252 Возвращает mData.GetValue()
```

<a id="sym-1810801"></a>

## FbxRedBlackTree::RecordType::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 253 · function

```
ValueType & FbxRedBlackTree::RecordType::GetValue()
```

Возвращает результат mData.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 253–253

```
253 Возвращает mData.GetValue()
```

<a id="sym-1810802"></a>

## FbxRedBlackTree::RecordType::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 255 · function

```
const RecordType * FbxRedBlackTree::RecordType::Minimum() const
```

AST · строки 255–266

```
257 Объявляет — const RecordType* lParent = 0;
258 Объявляет — const RecordType* lNode = this;
259 Цикл с условием — while (lNode != 0)
261   Записывает в lParent значение lNode
262   Записывает в lNode значение lNode->mLeftChild
265 Возвращает lParent
```

<a id="sym-1810803"></a>

## FbxRedBlackTree::RecordType::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 268 · function

```
RecordType * FbxRedBlackTree::RecordType::Minimum()
```

AST · строки 268–279

```
270 Объявляет — RecordType* lParent = 0;
271 Объявляет — RecordType* lNode = this;
272 Цикл с условием — while (lNode != 0)
274   Записывает в lParent значение lNode
275   Записывает в lNode значение lNode->mLeftChild
278 Возвращает lParent
```

<a id="sym-1810804"></a>

## FbxRedBlackTree::RecordType::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 281 · function

```
const RecordType * FbxRedBlackTree::RecordType::Maximum() const
```

AST · строки 281–292

```
283 Объявляет — const RecordType* lParent = 0;
284 Объявляет — const RecordType* lNode = this;
285 Цикл с условием — while (lNode != 0)
287   Записывает в lParent значение lNode
288   Записывает в lNode значение lNode->mRightChild
291 Возвращает lParent
```

<a id="sym-1810805"></a>

## FbxRedBlackTree::RecordType::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 294 · function

```
RecordType * FbxRedBlackTree::RecordType::Maximum()
```

AST · строки 294–305

```
296 Объявляет — RecordType* lParent = 0;
297 Объявляет — RecordType* lNode = this;
298 Цикл с условием — while (lNode != 0)
300   Записывает в lParent значение lNode
301   Записывает в lNode значение lNode->mRightChild
304 Возвращает lParent
```

<a id="sym-1810806"></a>

## FbxRedBlackTree::RecordType::Predecessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 307 · function

```
const RecordType * FbxRedBlackTree::RecordType::Predecessor() const
```

AST · строки 307–326

```
309 Если (mLeftChild)
311   Возвращает mLeftChild->Maximum()
313 Иначе
315   Объявляет — const RecordType* lParent = mParent;
316   Объявляет — const RecordType* lNode = this;
318   Цикл с условием — while (lParent && lParent->mLeftChild == lNode)
320     Записывает в lNode значение lParent
321     Записывает в lParent значение lParent->mParent
324   Возвращает lParent
```

<a id="sym-1810807"></a>

## FbxRedBlackTree::RecordType::Predecessor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 328 · function

```
RecordType * FbxRedBlackTree::RecordType::Predecessor()
```

AST · строки 328–347

```
330 Если (mLeftChild)
332   Возвращает mLeftChild->Maximum()
334 Иначе
336   Объявляет — RecordType* lParent = mParent;
337   Объявляет — RecordType* lNode = this;
339   Цикл с условием — while (lParent && lParent->mLeftChild == lNode)
341     Записывает в lNode значение lParent
342     Записывает в lParent значение lParent->mParent
345   Возвращает lParent
```

<a id="sym-1810808"></a>

## FbxRedBlackTree::RecordType::Successor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 349 · function

```
const RecordType * FbxRedBlackTree::RecordType::Successor() const
```

AST · строки 349–368

```
351 Если (mRightChild)
353   Возвращает mRightChild->Minimum()
355 Иначе
357   Объявляет — const RecordType* lParent = mParent;
358   Объявляет — const RecordType* lNode = this;
360   Цикл с условием — while (lParent && lParent->mRightChild == lNode)
362     Записывает в lNode значение lParent
363     Записывает в lParent значение lParent->mParent
366   Возвращает lParent
```

<a id="sym-1810809"></a>

## FbxRedBlackTree::RecordType::Successor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 370 · function

```
RecordType * FbxRedBlackTree::RecordType::Successor()
```

AST · строки 370–389

```
372 Если (mRightChild)
374   Возвращает mRightChild->Minimum()
376 Иначе
378   Объявляет — RecordType* lParent = mParent;
379   Объявляет — RecordType* lNode = this;
381   Цикл с условием — while (lParent && lParent->mRightChild == lNode)
383     Записывает в lNode значение lParent
384     Записывает в lParent значение lParent->mParent
387   Возвращает lParent
```

<a id="sym-1810810"></a>

## FbxRedBlackTree::RecordType::GetBlackDepth

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 391 · function

```
int FbxRedBlackTree::RecordType::GetBlackDepth()
```

AST · строки 391–391

```
391 Возвращает mBlackDepth
```

<a id="sym-1810811"></a>

## FbxRedBlackTree::RecordType::RecordType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 396 · function

```
FbxRedBlackTree::RecordType::RecordType(const DataType & pData)
```

AST · строки 396–404

```
397 Инициализирует — : mData(pData) , mParent(0) , mLeftChild(0) , mRightChild(0) , mColor(eRed) , mBlackDepth(0)
403 Пустое тело функции.
```

<a id="sym-1810812"></a>

## FbxRedBlackTree::RecordType::RecordType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 406 · function

```
FbxRedBlackTree::RecordType::RecordType(const RecordType & pRecordType)
```

AST · строки 406–414

```
407 Инициализирует — : mData(pRecordType.mData) , mParent(0) , mLeftChild(0) , mRightChild(0) , mColor(pRecordType.mColor) , mBlackDepth(pRecordType.mBlackDepth)
413 Пустое тело функции.
```

<a id="sym-1810813"></a>

## FbxRedBlackTree::FbxRedBlackTree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 431 · function

```
FbxRedBlackTree::FbxRedBlackTree()
```

AST · строки 431–431

```
431 Инициализирует — : mRoot(0), mAllocator(sizeof(RecordType)), mSize(0)
431 Пустое тело функции.
```

<a id="sym-1810814"></a>

## FbxRedBlackTree::FbxRedBlackTree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 432 · function

```
FbxRedBlackTree::FbxRedBlackTree(const FbxRedBlackTree & pTree)
```

AST с фрагментами · строки 432–432

```
432 Инициализирует — : mRoot(0), mAllocator(sizeof(RecordType)), mSize(0)
432 Фрагмент с неоднозначным синтаксисом — operator=(pTree)
432 Операция — ;
```

<a id="sym-1810815"></a>

## FbxRedBlackTree::~FbxRedBlackTree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 433 · function

```
FbxRedBlackTree::~FbxRedBlackTree()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 433–433

```
433 Вызывает Clear()
```

<a id="sym-1810816"></a>

## FbxRedBlackTree::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 437 · function

```
FbxRedBlackTree & FbxRedBlackTree::operator =(const FbxRedBlackTree & pTree)
```

Границы Ctags · строки 437–470

```
439 Если ( this != &pTree )
441   Вызывает Clear()
443   Если ( pTree.mRoot )
445     Объявляет — void* lBuffer = mAllocator.AllocateRecords();
446     Записывает в mRoot значение new(lBuffer) RecordType(*(pTree.mRoot))
447     Записывает в mRoot->mLeftChild значение DuplicateSubTree(pTree.mRoot->mLeftChild)
448     Записывает в mRoot->mRightChild значение DuplicateSubTree(pTree.mRoot->mRightChild)
450     Если (mRoot->mLeftChild)
452       Записывает в mRoot->mLeftChild->mParent значение mRoot
455     Если (mRoot->mRightChild)
457       Записывает в mRoot->mRightChild->mParent значение mRoot
460   Иначе
462     Вызывает FBX_ASSERT( pTree.mSize == 0 )
463     Вызывает FBX_ASSERT( mRoot == 0 )
466   Записывает в mSize значение pTree.mSize
469 Возвращает *this
```

<a id="sym-1810817"></a>

## FbxRedBlackTree::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 472 · function

```
bool FbxRedBlackTree::operator ==(const FbxRedBlackTree & pTree) const
```

AST · строки 472–496

```
475 Если ( this == &pTree )
476   Возвращает true
478 Если ( GetSize() != pTree.GetSize() )
479   Возвращает false
483 Объявляет — ConstIteratorType End;
484 Объявляет — ConstIteratorType Iter1(Minimum());
485 Объявляет — ConstIteratorType Iter2(pTree.Minimum());
487 Цикл с условием — while( (Iter1 != End) && (Iter2 != End) && (Iter1->GetKey() == Iter2->GetKey()) && (Iter1->GetValue() == Iter2->GetValue()) )
491   Операция — ++Iter1
492   Операция — ++Iter2
495 Возвращает Iter1 == End && Iter2 == End
```

<a id="sym-1810818"></a>

## FbxRedBlackTree::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 501 · function

```
void FbxRedBlackTree::Reserve(unsigned int pRecordCount)
```

Передаёт управление mAllocator.Reserve с аргументами pRecordCount. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает mAllocator.Reserve(pRecordCount)
```

<a id="sym-1810819"></a>

## FbxRedBlackTree::GetSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 509 · function

```
int FbxRedBlackTree::GetSize() const
```

AST · строки 509–509

```
509 Возвращает mSize
```

<a id="sym-1810820"></a>

## FbxRedBlackTree::Empty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 511 · function

```
bool FbxRedBlackTree::Empty() const
```

Результат определяет оператор == для левого операнда mSize и правого операнда 0.

AST · строки 511–511

```
511 Возвращает mSize == 0
```

<a id="sym-1810821"></a>

## FbxRedBlackTree::Insert

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 518 · function

```
FbxPair<RecordType *,bool> FbxRedBlackTree::Insert(const DataType & pData)
```

AST · строки 518–580

```
520 Объявляет — Compare lCompareKeys;
521 Объявляет — bool lResult = false;
522 Объявляет — RecordType* lParent = 0;
523 Объявляет — RecordType* lNode = mRoot;
524 Цикл с условием — while (lNode != 0)
526   Объявляет — const KeyType& lNodeKey = lNode->GetKey();
527   Объявляет — const KeyType& lDataKey = pData.GetKey();
529   Если (lCompareKeys(lNodeKey, lDataKey) < 0)
531     Записывает в lParent значение lNode
532     Записывает в lNode значение lNode->mRightChild
534   Иначе
534     Если (lCompareKeys(lNodeKey, lDataKey) > 0)
536       Записывает в lParent значение lNode
537       Записывает в lNode значение lNode->mLeftChild
539     Иначе
541       Выходит из ближайшего цикла или switch — break;
545 Если (lNode == 0)
547   Объявляет — void* lBuffer = mAllocator.AllocateRecords();
548   Записывает в lNode значение new(lBuffer) RecordType(pData)
549   Операция — mSize++
551   Вызывает FBX_ASSERT(lNode == lBuffer)
553   Если (lParent)
555     Если (lCompareKeys(lParent->GetKey(), pData.GetKey()) < 0)
557       Вызывает FBX_ASSERT(lParent->mRightChild == 0)
558       Записывает в lParent->mRightChild значение lNode
559       Записывает в lNode->mParent значение lParent
561     Иначе
563       Вызывает FBX_ASSERT(lParent->mLeftChild == 0)
564       Записывает в lParent->mLeftChild значение lNode
565       Записывает в lNode->mParent значение lParent
568   Иначе
570     Записывает в mRoot значение lNode
574   Вызывает FixNodesAfterInsertion(lNode)
576   Записывает в lResult значение true
579 Возвращает FbxPair<RecordType*, bool>(lNode, lResult)
```

<a id="sym-1810822"></a>

## FbxRedBlackTree::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 585 · function

```
bool FbxRedBlackTree::Remove(const KeyType & pKey)
```

AST · строки 585–617

```
587 Объявляет — Compare lCompareKeys;
588 Объявляет — bool lResult = false;
589 Объявляет — RecordType* lNode = mRoot;
590 Цикл с условием — while (lNode != 0)
592   Если (lCompareKeys(lNode->GetKey(), pKey) < 0)
594     Записывает в lNode значение lNode->mRightChild
596   Иначе
596     Если (lCompareKeys(lNode->GetKey(), pKey) > 0)
598       Записывает в lNode значение lNode->mLeftChild
600     Иначе
602       Выходит из ближайшего цикла или switch — break;
606 Если (lNode)
608   Вызывает RemoveNode(lNode)
609   Операция — mSize--
610   Вызывает lNode->~RecordType()
611   Вызывает mAllocator.FreeMemory(lNode)
613   Записывает в lResult значение true
616 Возвращает lResult
```

<a id="sym-1810823"></a>

## FbxRedBlackTree::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 621 · function

```
void FbxRedBlackTree::Clear()
```

AST · строки 621–632

```
623 Если (mRoot)
625   Вызывает ClearSubTree(mRoot->mLeftChild)
626   Вызывает ClearSubTree(mRoot->mRightChild)
627   Вызывает mRoot->~RecordType()
628   Вызывает mAllocator.FreeMemory(mRoot)
629   Записывает в mRoot значение 0
630   Записывает в mSize значение 0
```

<a id="sym-1810824"></a>

## FbxRedBlackTree::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 637 · function

```
const RecordType * FbxRedBlackTree::Minimum() const
```

AST · строки 637–647

```
639 Если (0 != mRoot)
641   Возвращает mRoot->Minimum()
643 Иначе
645   Возвращает 0
```

<a id="sym-1810825"></a>

## FbxRedBlackTree::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 652 · function

```
RecordType * FbxRedBlackTree::Minimum()
```

AST · строки 652–662

```
654 Если (0 != mRoot)
656   Возвращает mRoot->Minimum()
658 Иначе
660   Возвращает 0
```

<a id="sym-1810826"></a>

## FbxRedBlackTree::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 667 · function

```
const RecordType * FbxRedBlackTree::Maximum() const
```

AST · строки 667–677

```
669 Если (0 != mRoot)
671   Возвращает mRoot->Maximum()
673 Иначе
675   Возвращает 0
```

<a id="sym-1810827"></a>

## FbxRedBlackTree::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 682 · function

```
RecordType * FbxRedBlackTree::Maximum()
```

AST · строки 682–692

```
684 Если (0 != mRoot)
686   Возвращает mRoot->Maximum()
688 Иначе
690   Возвращает 0
```

<a id="sym-1810828"></a>

## FbxRedBlackTree::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 698 · function

```
const RecordType * FbxRedBlackTree::Find(const KeyType & pKey) const
```

AST · строки 698–719

```
700 Объявляет — Compare lCompareKeys;
701 Объявляет — const RecordType* lNode = mRoot;
702 Цикл с условием — while (lNode != 0)
704   Если (lCompareKeys(lNode->GetKey(), pKey) < 0)
706     Записывает в lNode значение lNode->mRightChild
708   Иначе
708     Если (lCompareKeys(lNode->GetKey(), pKey) > 0)
710       Записывает в lNode значение lNode->mLeftChild
712     Иначе
714       Выходит из ближайшего цикла или switch — break;
718 Возвращает lNode
```

<a id="sym-1810829"></a>

## FbxRedBlackTree::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 725 · function

```
RecordType * FbxRedBlackTree::Find(const KeyType & pKey)
```

AST · строки 725–746

```
727 Объявляет — Compare lCompareKeys;
728 Объявляет — RecordType* lNode = mRoot;
729 Цикл с условием — while (lNode != 0)
731   Если (lCompareKeys(lNode->GetKey(), pKey) < 0)
733     Записывает в lNode значение lNode->mRightChild
735   Иначе
735     Если (lCompareKeys(lNode->GetKey(), pKey) > 0)
737       Записывает в lNode значение lNode->mLeftChild
739     Иначе
741       Выходит из ближайшего цикла или switch — break;
745 Возвращает lNode
```

<a id="sym-1810830"></a>

## FbxRedBlackTree::UpperBound

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 752 · function

```
const RecordType * FbxRedBlackTree::UpperBound(const KeyType & pKey) const
```

AST · строки 752–771

```
754 Объявляет — Compare lCompareKeys;
755 Объявляет — const RecordType* lNode = mRoot;
756 Объявляет — const RecordType* lCandidate = 0;
757 Цикл с условием — while (lNode != 0)
759   Если (lCompareKeys(lNode->GetKey(), pKey) <= 0)
761     Записывает в lNode значение lNode->mRightChild
763   Иначе
763     Если (lCompareKeys(lNode->GetKey(), pKey) > 0)
765       Записывает в lCandidate значение lNode
766       Записывает в lNode значение lNode->mLeftChild
770 Возвращает lCandidate
```

<a id="sym-1810831"></a>

## FbxRedBlackTree::UpperBound

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 777 · function

```
RecordType * FbxRedBlackTree::UpperBound(const KeyType & pKey)
```

AST · строки 777–796

```
779 Объявляет — Compare lCompareKeys;
780 Объявляет — RecordType* lNode = mRoot;
781 Объявляет — RecordType* lCandidate = 0;
782 Цикл с условием — while (lNode != 0)
784   Если (lCompareKeys(lNode->GetKey(), pKey) <= 0)
786     Записывает в lNode значение lNode->mRightChild
788   Иначе
788     Если (lCompareKeys(lNode->GetKey(), pKey) > 0)
790       Записывает в lCandidate значение lNode
791       Записывает в lNode значение lNode->mLeftChild
795 Возвращает lCandidate
```

<a id="sym-1810832"></a>

## FbxRedBlackTree::DuplicateSubTree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 803 · function

```
RecordType * FbxRedBlackTree::DuplicateSubTree(const RecordType * pNode)
```

AST · строки 803–826

```
805 Объявляет — RecordType* lNewSubTree = 0;
807 Если (pNode)
809   Объявляет — void* lBuffer = mAllocator.AllocateRecords();
810   Записывает в lNewSubTree значение new(lBuffer) RecordType(*pNode)
811   Записывает в lNewSubTree->mLeftChild значение DuplicateSubTree(pNode->mLeftChild)
812   Записывает в lNewSubTree->mRightChild значение DuplicateSubTree(pNode->mRightChild)
814   Если (lNewSubTree->mLeftChild)
816     Записывает в lNewSubTree->mLeftChild->mParent значение lNewSubTree
819   Если (lNewSubTree->mRightChild)
821     Записывает в lNewSubTree->mRightChild->mParent значение lNewSubTree
825 Возвращает lNewSubTree
```

<a id="sym-1810833"></a>

## FbxRedBlackTree::FixNodesAfterInsertion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 828 · function

```
void FbxRedBlackTree::FixNodesAfterInsertion(RecordType * pNode)
```

AST · строки 828–902

```
830 Объявляет — RecordType* lNode = pNode;
831 Объявляет — bool lDone = false;
833 Цикл с условием — while (!lDone)
835   Записывает в lDone значение true
837   Если (lNode->mParent == 0)
839     Записывает в lNode->mColor значение RecordType::eBlack
841   Иначе
841     Если (lNode->mParent->mColor == RecordType::eRed)
843       Объявляет — RecordType* lUncle = 0;
845       Если ((lNode->mParent != NULL) && (lNode->mParent->mParent != NULL))
847         Если (lNode->mParent == lNode->mParent->mParent->mLeftChild)
849           Записывает в lUncle значение lNode->mParent->mParent->mRightChild
851         Иначе
851           Если (lNode->mParent == lNode->mParent->mParent->mRightChild)
853             Записывает в lUncle значение lNode->mParent->mParent->mLeftChild
859       Если ((lNode->mParent != NULL) && (lNode->mParent->mParent != NULL))
861         Если (lUncle && lUncle->mColor == RecordType::eRed)
863           Записывает в lNode->mParent->mColor значение RecordType::eBlack
864           Записывает в lUncle->mColor значение RecordType::eBlack
865           Записывает в lNode->mParent->mParent->mColor значение RecordType::eRed
866           Записывает в lNode значение lNode->mParent->mParent
868           Записывает в lDone значение false
870         Иначе
872           Если ((lNode == lNode->mParent->mRightChild) && (lNode->mParent == lNode->mParent->mParent->mLeftChild))
875             Вызывает LeftRotate(lNode->mParent)
876             Записывает в lNode значение lNode->mLeftChild
878           Иначе
878             Если ((lNode == lNode->mParent->mLeftChild) && (lNode->mParent == lNode->mParent->mParent->mRightChild))
881               Вызывает RightRotate(lNode->mParent)
882               Записывает в lNode значение lNode->mRightChild
885           Записывает в lNode->mParent->mColor значение RecordType::eBlack
886           Записывает в lNode->mParent->mParent->mColor значение RecordType::eRed
887           Если ((lNode == lNode->mParent->mLeftChild) && (lNode->mParent == lNode->mParent->mParent->mLeftChild))
890             Вызывает RightRotate(lNode->mParent->mParent)
892           Иначе
894             Вызывает LeftRotate(lNode->mParent->mParent)
901 Записывает в mRoot->mColor значение RecordType::eBlack
```

<a id="sym-1810834"></a>

## FbxRedBlackTree::LeftRotate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 904 · function

```
void FbxRedBlackTree::LeftRotate(RecordType * pNode)
```

AST · строки 904–953

```
906 Вызывает FBX_ASSERT_RETURN(pNode)
908 Объявляет — RecordType* lNode = pNode->mRightChild;
909 Вызывает FBX_ASSERT_RETURN(lNode)
911 Ветка препроцессора — #ifdef _DEBUG
912   Объявляет — RecordType* A = pNode->mLeftChild;
913   Объявляет — RecordType* B = lNode->mLeftChild;
914   Объявляет — RecordType* C = lNode->mRightChild;
915   Объявляет — RecordType* Z = pNode->mParent;
918 Записывает в pNode->mRightChild значение lNode->mLeftChild
919 Если (pNode->mRightChild)
921   Записывает в pNode->mRightChild->mParent значение pNode
924 Записывает в lNode->mParent значение pNode->mParent
925 Если (pNode->mParent == 0)
927   Вызывает FBX_ASSERT(mRoot == pNode)
928   Записывает в mRoot значение lNode
930 Иначе
930   Если (pNode == pNode->mParent->mLeftChild)
932     Записывает в pNode->mParent->mLeftChild значение lNode
934   Иначе
936     Записывает в pNode->mParent->mRightChild значение lNode
938 Записывает в pNode->mParent значение lNode
939 Записывает в lNode->mLeftChild значение pNode
941 Вызывает FBX_ASSERT(pNode->mLeftChild == A)
942 Вызывает FBX_ASSERT(pNode->mRightChild == B)
943 Вызывает FBX_ASSERT(pNode->mParent == lNode)
945 Вызывает FBX_ASSERT(lNode->mLeftChild == pNode)
946 Вызывает FBX_ASSERT(lNode->mRightChild == C)
947 Вызывает FBX_ASSERT(lNode->mParent == Z)
949 Вызывает FBX_ASSERT(A == 0 || A->mParent == pNode)
950 Вызывает FBX_ASSERT(B == 0 || B->mParent == pNode)
951 Вызывает FBX_ASSERT(C == 0 || C->mParent == lNode)
952 Вызывает FBX_ASSERT(Z == 0 || Z->mLeftChild == lNode || Z->mRightChild == lNode)
```

<a id="sym-1810835"></a>

## FbxRedBlackTree::RightRotate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 955 · function

```
void FbxRedBlackTree::RightRotate(RecordType * pNode)
```

AST · строки 955–1001

```
957 Объявляет — RecordType* lNode = pNode->mLeftChild;
959 Ветка препроцессора — #ifdef _DEBUG
960   Объявляет — RecordType* A = lNode->mLeftChild;
961   Объявляет — RecordType* B = lNode->mRightChild;
962   Объявляет — RecordType* C = pNode->mRightChild;
963   Объявляет — RecordType* Z = pNode->mParent;
966 Записывает в pNode->mLeftChild значение lNode->mRightChild
967 Если (pNode->mLeftChild)
969   Записывает в pNode->mLeftChild->mParent значение pNode
972 Записывает в lNode->mParent значение pNode->mParent
973 Если (pNode->mParent == 0)
975   Вызывает FBX_ASSERT(mRoot == pNode)
976   Записывает в mRoot значение lNode
978 Иначе
978   Если (pNode == pNode->mParent->mRightChild)
980     Записывает в pNode->mParent->mRightChild значение lNode
982   Иначе
984     Записывает в pNode->mParent->mLeftChild значение lNode
986 Записывает в pNode->mParent значение lNode
987 Записывает в lNode->mRightChild значение pNode
989 Вызывает FBX_ASSERT(lNode->mLeftChild == A)
990 Вызывает FBX_ASSERT(lNode->mRightChild == pNode)
991 Вызывает FBX_ASSERT(lNode->mParent == Z)
993 Вызывает FBX_ASSERT(pNode->mLeftChild == B)
994 Вызывает FBX_ASSERT(pNode->mRightChild == C)
995 Вызывает FBX_ASSERT(pNode->mParent == lNode)
997 Вызывает FBX_ASSERT(A == 0 || A->mParent == lNode)
998 Вызывает FBX_ASSERT(B == 0 || B->mParent == pNode)
999 Вызывает FBX_ASSERT(C == 0 || C->mParent == pNode)
1000 Вызывает FBX_ASSERT(Z == 0 || Z->mLeftChild == lNode || Z->mRightChild == lNode)
```

<a id="sym-1810836"></a>

## FbxRedBlackTree::RemoveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 1003 · function

```
void FbxRedBlackTree::RemoveNode(RecordType * pNode)
```

AST · строки 1003–1113

```
1005 Если (pNode->mLeftChild == 0)
1007   Если (pNode->mRightChild == 0)
1009     Если (pNode->mParent)
1011       Если (pNode->mParent->mLeftChild == pNode)
1013         Записывает в pNode->mParent->mLeftChild значение 0
1015       Иначе
1015         Если (pNode->mParent->mRightChild == pNode)
1017           Записывает в pNode->mParent->mRightChild значение 0
1019         Иначе
1021           Вызывает FBX_ASSERT_NOW("Node not found in FbxRedBlackTree")
1024     Иначе
1026       Вызывает FBX_ASSERT(mRoot == pNode)
1027       Записывает в mRoot значение 0
1030     Если (pNode->mColor == RecordType::eBlack)
1032       Вызывает FixNodesAfterRemoval(pNode->mParent, 0)
1035   Иначе
1037     Если (pNode->mParent)
1039       Если (pNode->mParent->mLeftChild == pNode)
1041         Записывает в pNode->mParent->mLeftChild значение pNode->mRightChild
1042         Записывает в pNode->mRightChild->mParent значение pNode->mParent
1044       Иначе
1044         Если (pNode->mParent->mRightChild == pNode)
1046           Записывает в pNode->mParent->mRightChild значение pNode->mRightChild
1047           Записывает в pNode->mRightChild->mParent значение pNode->mParent
1049         Иначе
1051           Вызывает FBX_ASSERT_NOW("Node not found in FbxRedBlackTree")
1054     Иначе
1056       Вызывает FBX_ASSERT(mRoot == pNode)
1057       Записывает в mRoot значение pNode->mRightChild
1058       Записывает в pNode->mRightChild->mParent значение 0
1061     Если (pNode->mColor == RecordType::eBlack)
1063       Вызывает FixNodesAfterRemoval(pNode->mRightChild->mParent, pNode->mRightChild)
1067 Иначе
1069   Если (pNode->mRightChild == 0)
1071     Если (pNode->mParent)
1073       Если (pNode->mParent->mLeftChild == pNode)
1075         Записывает в pNode->mParent->mLeftChild значение pNode->mLeftChild
1076         Записывает в pNode->mLeftChild->mParent значение pNode->mParent
1078       Иначе
1078         Если (pNode->mParent->mRightChild == pNode)
1080           Записывает в pNode->mParent->mRightChild значение pNode->mLeftChild
1081           Записывает в pNode->mLeftChild->mParent значение pNode->mParent
1083         Иначе
1085           Вызывает FBX_ASSERT_NOW("Node not found in FbxRedBlackTree")
1088     Иначе
1090       Вызывает FBX_ASSERT(mRoot == pNode)
1091       Записывает в mRoot значение pNode->mLeftChild
1092       Записывает в pNode->mLeftChild->mParent значение 0
1095     Если (pNode->mColor == RecordType::eBlack)
1097       Вызывает FixNodesAfterRemoval(pNode->mLeftChild->mParent, pNode->mLeftChild)
1100   Иначе
1102     Объявляет — RecordType* lMinRightNode = pNode->mRightChild->Minimum();
1103     Вызывает RemoveNode(lMinRightNode)
1105     Записывает в lMinRightNode->mColor значение pNode->mColor
1106     Вызывает ReplaceNode(pNode, lMinRightNode)
1110 Записывает в pNode->mParent значение 0
1111 Записывает в pNode->mLeftChild значение 0
1112 Записывает в pNode->mRightChild значение 0
```

<a id="sym-1810837"></a>

## FbxRedBlackTree::ReplaceNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 1115 · function

```
void FbxRedBlackTree::ReplaceNode(RecordType * pNodeToReplace,RecordType * pReplacement)
```

AST · строки 1115–1146

```
1117 Записывает в pReplacement->mParent значение pNodeToReplace->mParent
1118 Если (pNodeToReplace->mParent)
1120   Если (pNodeToReplace->mParent->mLeftChild == pNodeToReplace)
1122     Записывает в pNodeToReplace->mParent->mLeftChild значение pReplacement
1124   Иначе
1124     Если (pNodeToReplace->mParent->mRightChild == pNodeToReplace)
1126       Записывает в pNodeToReplace->mParent->mRightChild значение pReplacement
1129 Иначе
1131   Вызывает FBX_ASSERT(mRoot == pNodeToReplace)
1132   Записывает в mRoot значение pReplacement
1135 Записывает в pReplacement->mLeftChild значение pNodeToReplace->mLeftChild
1136 Если (pReplacement->mLeftChild)
1138   Записывает в pReplacement->mLeftChild->mParent значение pReplacement
1141 Записывает в pReplacement->mRightChild значение pNodeToReplace->mRightChild
1142 Если (pReplacement->mRightChild)
1144   Записывает в pReplacement->mRightChild->mParent значение pReplacement
```

<a id="sym-1810838"></a>

## FbxRedBlackTree::Sibling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 1148 · function

```
RecordType * FbxRedBlackTree::Sibling(const RecordType * pParent,const RecordType * pNode) const
```

AST · строки 1148–1163

```
1150 Если (pParent)
1152   Если (pParent->mLeftChild == pNode)
1154     Возвращает pParent->mRightChild
1156   Иначе
1156     Если (pParent->mRightChild == pNode)
1158       Возвращает pParent->mLeftChild
1162 Возвращает 0
```

<a id="sym-1810839"></a>

## FbxRedBlackTree::IsBlack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 1165 · function

```
bool FbxRedBlackTree::IsBlack(const RecordType * pNode)
```

AST · строки 1165–1168

```
1167 Возвращает ((pNode == 0) || (pNode->mColor == RecordType::eBlack))
```

<a id="sym-1810840"></a>

## FbxRedBlackTree::FixNodesAfterRemoval

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 1170 · function

```
void FbxRedBlackTree::FixNodesAfterRemoval(RecordType * pParent,RecordType * pNode)
```

AST · строки 1170–1289

```
1172 Объявляет — RecordType* lParent = pParent;
1173 Объявляет — RecordType* lNode = pNode;
1174 Объявляет — bool lDone = false;
1176 Цикл с условием — while (!lDone)
1178   Записывает в lDone значение true
1180   Если (!IsBlack(lNode))
1182     Записывает в lNode->mColor значение RecordType::eBlack
1184   Иначе
1184     Если (lParent != NULL)
1186       Объявляет — RecordType* lSibling = Sibling(lParent, lNode);
1188       Если (!IsBlack(lSibling))
1190         Записывает в lParent->mColor значение RecordType::eRed
1191         Записывает в lSibling->mColor значение RecordType::eBlack
1192         Если (lNode == lParent->mLeftChild)
1194           Вызывает LeftRotate(lParent)
1196         Иначе
1198           Вызывает RightRotate(lParent)
1203         Записывает в lSibling значение Sibling(lParent, lNode)
1207       Если (lSibling && IsBlack(lParent) && IsBlack(lSibling) && IsBlack(lSibling->mLeftChild) && IsBlack(lSibling->mRightChild))
1213         Записывает в lSibling->mColor значение RecordType::eRed
1214         Записывает в lNode значение lParent
1215         Записывает в lParent значение lParent->mParent
1216         Записывает в lDone значение false
1218       Иначе
1220         Если (!IsBlack(lParent) && IsBlack(lSibling) && ((lSibling == 0) || IsBlack(lSibling->mLeftChild)) && ((lSibling == 0) || IsBlack(lSibling->mRightChild)))
1225           Если (lSibling)
1227             Записывает в lSibling->mColor значение RecordType::eRed
1229           Записывает в lParent->mColor значение RecordType::eBlack
1231         Иначе
1231           Если ( lSibling != 0 )
1233             Если ((lNode == lParent->mLeftChild) && IsBlack(lSibling) && !IsBlack(lSibling->mLeftChild) && IsBlack(lSibling->mRightChild))
1238               Записывает в lSibling->mColor значение RecordType::eRed
1239               Записывает в lSibling->mLeftChild->mColor значение RecordType::eBlack
1240               Вызывает RightRotate(lSibling)
1242             Иначе
1242               Если ((lNode == lParent->mRightChild) && IsBlack(lSibling) && IsBlack(lSibling->mLeftChild) && !IsBlack(lSibling->mRightChild))
1247                 Записывает в lSibling->mColor значение RecordType::eRed
1248                 Записывает в lSibling->mRightChild->mColor значение RecordType::eBlack
1249                 Вызывает LeftRotate(lSibling)
1253             Записывает в lSibling значение Sibling(lParent, lNode)
1254             Вызывает FBX_ASSERT(lSibling != 0 && lParent != 0)
1259             Если ( lSibling != 0 && lParent != 0 )
1261               Записывает в lSibling->mColor значение lParent->mColor
1262               Записывает в lParent->mColor значение RecordType::eBlack
1263               Если (lNode == lParent->mLeftChild)
1265                 Если (lSibling->mRightChild)
1267                   Записывает в lSibling->mRightChild->mColor значение RecordType::eBlack
1269                 Вызывает LeftRotate(lParent)
1271               Иначе
1273                 Если (lSibling->mLeftChild)
1275                   Записывает в lSibling->mLeftChild->mColor значение RecordType::eBlack
1277                 Вызывает RightRotate(lParent)
1285 Если (mRoot)
1287   Записывает в mRoot->mColor значение RecordType::eBlack
```

<a id="sym-1810841"></a>

## FbxRedBlackTree::ClearSubTree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 1291 · function

```
void FbxRedBlackTree::ClearSubTree(RecordType * pNode)
```

AST · строки 1291–1300

```
1293 Если (pNode)
1295   Вызывает ClearSubTree(pNode->mLeftChild)
1296   Вызывает ClearSubTree(pNode->mRightChild)
1297   Вызывает pNode->~RecordType()
1298   Вызывает mAllocator.FreeMemory(pNode)
```

<a id="sym-1810842"></a>

## FbxRedBlackTree::GetSubTreeSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxredblacktree.h, строка 1302 · function

```
int FbxRedBlackTree::GetSubTreeSize(RecordType * pNode) const
```

AST · строки 1302–1312

```
1304 Если (pNode)
1306   Возвращает GetSubTreeSize(pNode->mLeftChild) + GetSubTreeSize(pNode->mRightChild) + 1
1308 Иначе
1310   Возвращает 0
```

<a id="sym-1810843"></a>

## FbxSet::Value::Value

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 41 · function

```
FbxSet::Value::Value(const Type & pValue)
```

AST · строки 41–41

```
41 Инициализирует — : mValue(pValue)
41 Пустое тело функции.
```

<a id="sym-1810844"></a>

## FbxSet::Value::GetKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 42 · function

```
KeyType & FbxSet::Value::GetKey() const
```

Границы Ctags · строки 42–42

```
42 Возвращает mValue
```

<a id="sym-1810845"></a>

## FbxSet::Value::GetKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 43 · function

```
ConstKeyType & FbxSet::Value::GetKey()
```

Границы Ctags · строки 43–43

```
43 Возвращает mValue
```

<a id="sym-1810846"></a>

## FbxSet::Value::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 44 · function

```
ValueType & FbxSet::Value::GetValue() const
```

Границы Ctags · строки 44–44

```
44 Возвращает mValue
```

<a id="sym-1810847"></a>

## FbxSet::Value::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 45 · function

```
ConstValueType & FbxSet::Value::GetValue()
```

Границы Ctags · строки 45–45

```
45 Возвращает mValue
```

<a id="sym-1810848"></a>

## FbxSet::Value::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 51 · prototype

```
Value & FbxSet::Value::operator =(const Value &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810849"></a>

## FbxSet::Reserve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 67 · function

```
void FbxSet::Reserve(unsigned int pRecordCount)
```

Передаёт управление mTree.Reserve с аргументами pRecordCount. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает mTree.Reserve(pRecordCount)
```

<a id="sym-1810850"></a>

## FbxSet::GetSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 73 · function

```
int FbxSet::GetSize() const
```

Возвращает результат mTree.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает mTree.GetSize()
```

<a id="sym-1810851"></a>

## FbxSet::Insert

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 81 · function

```
FbxPair<RecordType *,bool> FbxSet::Insert(const ValueType & pValue)
```

AST · строки 81–84

```
83 Возвращает mTree.Insert(Value(pValue))
```

<a id="sym-1810852"></a>

## FbxSet::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 89 · function

```
int FbxSet::Remove(const ValueType & pValue)
```

Возвращает результат mTree.Remove с аргументами pValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает mTree.Remove(pValue)
```

<a id="sym-1810853"></a>

## FbxSet::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 95 · function

```
void FbxSet::Clear()
```

Передаёт управление mTree.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает mTree.Clear()
```

<a id="sym-1810854"></a>

## FbxSet::Empty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 101 · function

```
bool FbxSet::Empty() const
```

Возвращает результат mTree.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает mTree.Empty()
```

<a id="sym-1810855"></a>

## FbxSet::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 107 · function

```
Iterator FbxSet::Begin()
```

AST · строки 107–110

```
109 Возвращает Iterator(Minimum())
```

<a id="sym-1810856"></a>

## FbxSet::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 113 · function

```
Iterator FbxSet::End()
```

Возвращает результат Iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает Iterator()
```

<a id="sym-1810857"></a>

## FbxSet::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 119 · function

```
ConstIterator FbxSet::Begin() const
```

AST · строки 119–122

```
121 Возвращает ConstIterator(Minimum())
```

<a id="sym-1810858"></a>

## FbxSet::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 125 · function

```
ConstIterator FbxSet::End() const
```

Возвращает результат ConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает ConstIterator()
```

<a id="sym-1810859"></a>

## FbxSet::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 133 · function

```
const RecordType * FbxSet::Find(const ValueType & pValue) const
```

Возвращает результат mTree.Find с аргументами pValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает mTree.Find(pValue)
```

<a id="sym-1810860"></a>

## FbxSet::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 141 · function

```
RecordType * FbxSet::Find(const ValueType & pValue)
```

Возвращает результат mTree.Find с аргументами pValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает mTree.Find(pValue)
```

<a id="sym-1810861"></a>

## FbxSet::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 147 · function

```
const RecordType * FbxSet::Minimum() const
```

Возвращает результат mTree.Minimum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает mTree.Minimum()
```

<a id="sym-1810862"></a>

## FbxSet::Minimum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 153 · function

```
RecordType * FbxSet::Minimum()
```

Возвращает результат mTree.Minimum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает mTree.Minimum()
```

<a id="sym-1810863"></a>

## FbxSet::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 159 · function

```
const RecordType * FbxSet::Maximum() const
```

Возвращает результат mTree.Maximum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает mTree.Maximum()
```

<a id="sym-1810864"></a>

## FbxSet::Maximum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 165 · function

```
RecordType * FbxSet::Maximum()
```

Возвращает результат mTree.Maximum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает mTree.Maximum()
```

<a id="sym-1810865"></a>

## FbxSet::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 171 · function

```
bool FbxSet::operator ==(const FbxSet<Type,Compare,Allocator> & pOther) const
```

AST · строки 171–174

```
173 Возвращает (this == &pOther) || (mTree == pOther.mTree)
```

<a id="sym-1810866"></a>

## FbxSet::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 177 · function

```
bool FbxSet::operator !=(const FbxSet<Type,Compare,Allocator> & pOther) const
```

AST · строки 177–180

```
179 Возвращает !(*this == pOther)
```

<a id="sym-1810867"></a>

## FbxSet::Intersect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 185 · function

```
FbxSet FbxSet::Intersect(const FbxSet & pOther) const
```

AST · строки 185–195

```
187 Объявляет — FbxSet lReturn;
188 Объявляет — ConstIterator lBegin = Begin();
189 Цикл — for (; lBegin != End(); ++lBegin)
191   Если (pOther.Find(lBegin->GetValue()) != NULL)
192     Вызывает lReturn.Insert(lBegin->GetValue())
194 Возвращает lReturn
```

<a id="sym-1810868"></a>

## FbxSet::Union

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 200 · function

```
FbxSet FbxSet::Union(const FbxSet & pOther) const
```

AST · строки 200–210

```
202 Объявляет — FbxSet lReturn(*this);
203 Объявляет — ConstIterator lBegin = pOther.Begin();
204 Цикл — for (; lBegin != End(); ++lBegin)
206   Если (Find(lBegin->GetValue()) == NULL)
207     Вызывает lReturn.Insert(lBegin->GetValue())
209 Возвращает lReturn
```

<a id="sym-1810869"></a>

## FbxSet::FbxSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 216 · function

```
FbxSet::FbxSet()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1810870"></a>

## FbxSet::FbxSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 217 · function

```
FbxSet::FbxSet(const FbxSet & pSet)
```

AST · строки 217–217

```
217 Инициализирует — : mTree(pSet.mTree)
217 Пустое тело функции.
```

<a id="sym-1810871"></a>

## FbxSet::~FbxSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxset.h, строка 218 · function

```
FbxSet::~FbxSet()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–218

```
218 Вызывает Clear()
```

<a id="sym-1810872"></a>

## FbxStatus::FbxStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 48 · prototype

```
FbxStatus::FbxStatus()
```

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1810873"></a>

## FbxStatus::FbxStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 49 · prototype

```
FbxStatus::FbxStatus(EStatusCode pCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810874"></a>

## FbxStatus::FbxStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 50 · prototype

```
FbxStatus::FbxStatus(const FbxStatus & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810875"></a>

## FbxStatus::~FbxStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 52 · prototype

```
FbxStatus::~FbxStatus()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810876"></a>

## FbxStatus::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 54 · prototype

```
FbxStatus & FbxStatus::operator =(const FbxStatus & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810877"></a>

## FbxStatus::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 55 · prototype

```
FbxStatus & FbxStatus::operator +=(const FbxStatus & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810878"></a>

## FbxStatus::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 61 · function

```
bool FbxStatus::operator ==(const FbxStatus & rhs) const
```

AST · строки 61–61

```
61 Возвращает (mCode == rhs.mCode)
```

<a id="sym-1810879"></a>

## FbxStatus::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 66 · function

```
bool FbxStatus::operator ==(const EStatusCode pCode) const
```

AST · строки 66–66

```
66 Возвращает (mCode == pCode)
```

<a id="sym-1810880"></a>

## FbxStatus::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 71 · function

```
bool FbxStatus::operator !=(const FbxStatus & rhs) const
```

AST · строки 71–71

```
71 Возвращает (mCode != rhs.mCode)
```

<a id="sym-1810881"></a>

## FbxStatus::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 76 · function

```
bool FbxStatus::operator !=(const EStatusCode rhs) const
```

AST · строки 76–76

```
76 Возвращает (mCode != rhs)
```

<a id="sym-1810882"></a>

## FbxStatus::operator bool

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 82 · function

```
FbxStatus::operator bool() const
```

Результат определяет оператор == для левого операнда mCode и правого операнда eSuccess.

Границы Ctags · строки 82–82

```
82 Возвращает mCode==eSuccess
```

<a id="sym-1810883"></a>

## FbxStatus::Error

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 87 · function

```
bool FbxStatus::Error() const
```

AST с фрагментами · строки 87–87

```
87 Возвращает !this->operator bool()
```

<a id="sym-1810884"></a>

## FbxStatus::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 90 · prototype

```
void FbxStatus::Clear()
```

Комментарий исходника

```
! Clear error code and message from the instance. After this call, it will behave as if it contained eSuccess.
```

<a id="sym-1810885"></a>

## FbxStatus::GetCode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 93 · function

```
EStatusCode FbxStatus::GetCode() const
```

AST · строки 93–93

```
93 Возвращает mCode
```

<a id="sym-1810886"></a>

## FbxStatus::SetCode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 98 · prototype

```
void FbxStatus::SetCode(const EStatusCode rhs)
```

Комментарий исходника

```
Change the current code of the instance.
\param rhs New code value.
```

<a id="sym-1810887"></a>

## FbxStatus::SetCode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 106 · prototype

```
void FbxStatus::SetCode(const EStatusCode rhs,const char * pErrorMsg,...)
```

Комментарий исходника

```
Change the current code of the instance.
\param rhs New code value.
\param pErrorMsg Optional error description string. This string can have formatting characters
                 The function will use the vsnprintf function to assemble the final string
                 using an internal buffer of 4096 characters.
```

<a id="sym-1810888"></a>

## FbxStatus::GetErrorString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 109 · prototype

```
const char * FbxStatus::GetErrorString() const
```

Комментарий исходника

```
! Get the error message string corresponding to the current code.
```

<a id="sym-1810889"></a>

## FbxStatus::KeepErrorStringHistory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 117 · prototype

```
bool FbxStatus::KeepErrorStringHistory(bool pState)
```

Комментарий исходника

```
Configure this object to remember all the error messages string.
\param pState If set to true, this object will record all the error messages that can
              later be access by calling GetErrorStringHistory(). If set to false,
              any recorded history is also cleared.
\return Previous state of the flag.
```

<a id="sym-1810890"></a>

## FbxStatus::GetErrorStringHistory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstatus.h, строка 126 · prototype

```
void FbxStatus::GetErrorStringHistory(FbxArray<FbxString * > & pHistory)
```

Комментарий исходника

```
Get the history of all the error messages that have been set.
\param pHistory Array that is going to be filled with the stored string.

\remark the strings are allocated with FbxNew so the pHistory array must be deleted
         using the statement FbxArrayDelete<FbxString*>(pHistory).
\remark the error strings are returned in stack mode (last error -> first element)
```

<a id="sym-1810891"></a>

## FbxUTF8ToWC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 25 · prototype

```
FBXSDK_DLL void FbxUTF8ToWC(const char * pInUTF8,wchar_t * & pOutWideChar,size_t * pOutWideCharSize=NULL)
```

Комментарий исходника

```
Convert string from UTF8 to wide-char
\param pInUTF8 Input string
\param pOutWideChar output string
\param pOutWideCharSize size of the allocated output string buffer
\remark Output buffer should be release by caller
```

<a id="sym-1810892"></a>

## FbxWCToUTF8

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 32 · prototype

```
FBXSDK_DLL void FbxWCToUTF8(const wchar_t * pInWideChar,char * & pOutUTF8,size_t * pOutUTF8Size=NULL)
```

Комментарий исходника

```
Convert string from wide-char to UTF8
\param pInWideChar input string
\param pOutUTF8 output string
\param pOutUTF8Size size of the allocated output string buffer
\remark Output buffer should be release by caller
```

<a id="sym-1810893"></a>

## FbxWCToAnsi

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 40 · prototype

```
FBXSDK_DLL void FbxWCToAnsi(const wchar_t * pInWideChar,char * & pOutANSI,size_t * pOutANSISize=NULL)
```

Комментарий исходника

```
Convert string from wide-char to ANSI
\param pInWideChar input string
\param pOutANSI output string
\param pOutANSISize size of the allocated output string buffer
\remark Output buffer should be release by caller
```

<a id="sym-1810894"></a>

## FbxAnsiToWC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 47 · prototype

```
FBXSDK_DLL void FbxAnsiToWC(const char * pInANSI,wchar_t * & pOutWideChar,size_t * pOutWideCharSize=NULL)
```

Комментарий исходника

```
Convert string from ANSI to wide-char
\param pInANSI input string
\param pOutWideChar output string
\param pOutWideCharSize size of the allocated output string buffer
\remark Output buffer should be release by caller
```

<a id="sym-1810895"></a>

## FbxAnsiToUTF8

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 54 · prototype

```
FBXSDK_DLL void FbxAnsiToUTF8(const char * pInANSI,char * & pOutUTF8,size_t * pOutUTF8Size=NULL)
```

Комментарий исходника

```
Convert string from ANSI to UTF8
\param pInANSI input string
\param outUTF8 output string
\param pOutUTF8Size size of the allocated output string buffer
\remark Output buffer should be release by caller
```

<a id="sym-1810896"></a>

## FbxUTF8ToAnsi

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 61 · prototype

```
FBXSDK_DLL void FbxUTF8ToAnsi(const char * pInUTF8,char * & pOutANSI,size_t * pOutANSISize=NULL)
```

Комментарий исходника

```
Convert string from UTF8 to ANSI
\param pInUTF8 input string
\param pOutANSI output string
\param pOutANSISize size of the allocated output string buffer
\remark Output buffer should be release by caller
```

<a id="sym-1810897"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 74 · prototype

```
FbxString::FbxString()
```

Комментарий исходника

```
@{
! Default constructor.
```

<a id="sym-1810898"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 78 · prototype

```
FbxString::FbxString(const FbxString & pString)
```

Комментарий исходника

```
Copy constructor.
\param pString The FbxString to be copied.
```

<a id="sym-1810899"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 82 · prototype

```
FbxString::FbxString(const char * pString)
```

Комментарий исходника

```
String constructor.
\param pString The string used to construct FbxString.
```

<a id="sym-1810900"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 87 · prototype

```
FbxString::FbxString(char pChar,size_t pNbRepeat=1)
```

Комментарий исходника

```
Character constructor.
\param pChar The character used to construct FbxString.
\param pNbRepeat The number of times to repeat the character. Default value is 1
```

<a id="sym-1810901"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 92 · prototype

```
FbxString::FbxString(const char * pCharPtr,size_t pLength)
```

Комментарий исходника

```
String constructor with maximum length.
\param pCharPtr The string used to construct FbxString. 
\param pLength  Maximum length.
```

<a id="sym-1810902"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 96 · prototype

```
FbxString::FbxString(const int pValue)
```

Комментарий исходника

```
Integer constructor.
\param pValue The int value used to construct FbxString.
```

<a id="sym-1810903"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 100 · prototype

```
FbxString::FbxString(const float pValue)
```

Комментарий исходника

```
Float constructor.
\param pValue The float value used to construct FbxString.
```

<a id="sym-1810904"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 104 · prototype

```
FbxString::FbxString(const double pValue)
```

Комментарий исходника

```
Double constructor.
\param pValue The double value used to construct FbxString.
```

<a id="sym-1810905"></a>

## FbxString::~FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 107 · prototype

```
FbxString::~FbxString()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1810906"></a>

## FbxString::GetLen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 115 · prototype

```
size_t FbxString::GetLen() const
```

Комментарий исходника

```
@{
! Get string length like "C" strlen().
```

<a id="sym-1810907"></a>

## FbxString::Size

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 118 · prototype

```
size_t FbxString::Size() const
```

Комментарий исходника

```
! Get string length like "C" strlen().
```

<a id="sym-1810908"></a>

## FbxString::IsEmpty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 121 · prototype

```
bool FbxString::IsEmpty() const
```

Комментарий исходника

```
! Return \c true if string length equal zero.
```

<a id="sym-1810909"></a>

## FbxString::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 124 · prototype

```
FbxString & FbxString::Clear()
```

Комментарий исходника

```
! Discard the content of the string.
```

<a id="sym-1810910"></a>

## FbxString::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 129 · prototype

```
char & FbxString::operator [](int pIndex)
```

Комментарий исходника

```
Access by reference.
\param pIndex   The index.
\return The reference of the char at pIndex.
```

<a id="sym-1810911"></a>

## FbxString::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 134 · prototype

```
char FbxString::operator [](int pIndex) const
```

Комментарий исходника

```
Access by copy.
\param pIndex   The index.
\return The char at pIndex.
```

<a id="sym-1810912"></a>

## FbxString::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 137 · prototype

```
char * FbxString::Buffer()
```

Комментарий исходника

```
! Non-const buffer access.
```

<a id="sym-1810913"></a>

## FbxString::Buffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 140 · prototype

```
const char * FbxString::Buffer() const
```

Комментарий исходника

```
! Const buffer access.
```

<a id="sym-1810914"></a>

## FbxString::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 149 · prototype

```
const FbxString & FbxString::operator =(const FbxString & pString)
```

Комментарий исходника

```
FbxString assignment operator.
\param pString The FbxString to be assigned.
```

<a id="sym-1810915"></a>

## FbxString::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 153 · prototype

```
const FbxString & FbxString::operator =(char pChar)
```

Комментарий исходника

```
Character assignment operator.
\param pChar The character to be assigned.
```

<a id="sym-1810916"></a>

## FbxString::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 157 · prototype

```
const FbxString & FbxString::operator =(const char * pString)
```

Комментарий исходника

```
String assignment operator.
\param pString The string to be assigned.
```

<a id="sym-1810917"></a>

## FbxString::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 161 · prototype

```
const FbxString & FbxString::operator =(int pValue)
```

Комментарий исходника

```
Int assignment operator.
\param pValue The int value to be assigned.
```

<a id="sym-1810918"></a>

## FbxString::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 165 · prototype

```
const FbxString & FbxString::operator =(float pValue)
```

Комментарий исходника

```
Float assignment operator.
\param pValue The float value to be assigned.
```

<a id="sym-1810919"></a>

## FbxString::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 169 · prototype

```
const FbxString & FbxString::operator =(double pValue)
```

Комментарий исходника

```
Double assignment operator.
\param pValue The double value to be assigned.
```

<a id="sym-1810920"></a>

## FbxString::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 173 · prototype

```
const FbxString & FbxString::operator +=(const FbxString & pString)
```

Комментарий исходника

```
FbxString append.
\param pString The FbxString to be appended.
```

<a id="sym-1810921"></a>

## FbxString::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 177 · prototype

```
const FbxString & FbxString::operator +=(char pChar)
```

Комментарий исходника

```
Character append.
\param pChar  The character to be appended.
```

<a id="sym-1810922"></a>

## FbxString::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 181 · prototype

```
const FbxString & FbxString::operator +=(const char * pString)
```

Комментарий исходника

```
String append.
\param pString The string to be appended.
```

<a id="sym-1810923"></a>

## FbxString::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 185 · prototype

```
const FbxString & FbxString::operator +=(int pValue)
```

Комментарий исходника

```
Integer append.
\param pValue The int value to be appended.
```

<a id="sym-1810924"></a>

## FbxString::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 189 · prototype

```
const FbxString & FbxString::operator +=(float pValue)
```

Комментарий исходника

```
Float append.
\param pValue The float value to be appended.
```

<a id="sym-1810925"></a>

## FbxString::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 193 · prototype

```
const FbxString & FbxString::operator +=(double pValue)
```

Комментарий исходника

```
Double append.
\param pValue The double value to be appended.
```

<a id="sym-1810926"></a>

## FbxString::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 197 · prototype

```
bool FbxString::operator ==(const FbxString & pString) const
```

Комментарий исходника

```
Equality operator.
\param pString The FbxString to be compared.
```

<a id="sym-1810927"></a>

## FbxString::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 201 · prototype

```
bool FbxString::operator !=(const FbxString & pString) const
```

Комментарий исходника

```
Inequality operator.
\param pString The FbxString to be compared.
```

<a id="sym-1810928"></a>

## FbxString::operator <

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 205 · prototype

```
bool FbxString::operator <(const FbxString & pString) const
```

Комментарий исходника

```
Inferior to operator.
\param pString The FbxString to be compared.
```

<a id="sym-1810929"></a>

## FbxString::operator <=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 209 · prototype

```
bool FbxString::operator <=(const FbxString & pString) const
```

Комментарий исходника

```
Inferior or equal to operator.
\param pString The FbxString to be compared.
```

<a id="sym-1810930"></a>

## FbxString::operator >=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 213 · prototype

```
bool FbxString::operator >=(const FbxString & pString) const
```

Комментарий исходника

```
Superior or equal to operator.
\param pString The FbxString to be compared.
```

<a id="sym-1810931"></a>

## FbxString::operator >

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 217 · prototype

```
bool FbxString::operator >(const FbxString & pString) const
```

Комментарий исходника

```
Superior to operator.
\param pString The FbxString to be compared.
```

<a id="sym-1810932"></a>

## FbxString::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 221 · prototype

```
bool FbxString::operator ==(const char * pString) const
```

Комментарий исходника

```
Equality operator.
\param pString The string to be compared.
```

<a id="sym-1810933"></a>

## FbxString::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 225 · prototype

```
bool FbxString::operator !=(const char * pString) const
```

Комментарий исходника

```
Inequality operator.
\param pString The string to be compared.
```

<a id="sym-1810934"></a>

## FbxString::operator <

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 229 · prototype

```
bool FbxString::operator <(const char * pString) const
```

Комментарий исходника

```
Inferior to operator.
\param pString The string to be compared.
```

<a id="sym-1810935"></a>

## FbxString::operator <=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 233 · prototype

```
bool FbxString::operator <=(const char * pString) const
```

Комментарий исходника

```
Inferior or equal to operator.
\param pString The string to be compared.
```

<a id="sym-1810936"></a>

## FbxString::operator >=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 237 · prototype

```
bool FbxString::operator >=(const char * pString) const
```

Комментарий исходника

```
Superior or equal to operator.
\param pString The string to be compared.
```

<a id="sym-1810937"></a>

## FbxString::operator >

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 241 · prototype

```
bool FbxString::operator >(const char * pString) const
```

Комментарий исходника

```
Superior to operator.
\param pString The string to be compared.
```

<a id="sym-1810938"></a>

## FbxString::operator const char*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 294 · prototype

```
FbxString::operator const char*() const
```

Комментарий исходника

```
! Cast operator.
```

<a id="sym-1810939"></a>

## FbxString::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 299 · prototype

```
const FbxString & FbxString::Copy(const char * pString,size_t pLength)
```

Комментарий исходника

```
String assignment function with maximum length.
\param pString The string to be assigned.
\param pLength The maximum length of string to be assigned.
```

<a id="sym-1810940"></a>

## FbxString::Append

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 304 · prototype

```
const FbxString & FbxString::Append(const char * pString,size_t pLength)
```

Комментарий исходника

```
Append as "C" strncat().
\param pString The string to be appended.
\param pLength The length of chars to be appended.
```

<a id="sym-1810941"></a>

## FbxString::Compare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 308 · prototype

```
int FbxString::Compare(const char * pString) const
```

Комментарий исходника

```
Compare as "C" strcmp().
\param pString    The string to be compared.
```

<a id="sym-1810942"></a>

## FbxString::CompareNoCase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 312 · prototype

```
int FbxString::CompareNoCase(const char * pString) const
```

Комментарий исходника

```
Compare as "C" stricmp().
\param pString    The string to be compared.
```

<a id="sym-1810943"></a>

## FbxString::Swap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 316 · prototype

```
void FbxString::Swap(FbxString & pString)
```

Комментарий исходника

```
Swap the contents of two strings.
\param pString The FbxString to be swapped.
```

<a id="sym-1810944"></a>

## FbxString::Upper

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 319 · prototype

```
FbxString FbxString::Upper() const
```

Комментарий исходника

```
! Uppercase conversion.
```

<a id="sym-1810945"></a>

## FbxString::Lower

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 322 · prototype

```
FbxString FbxString::Lower() const
```

Комментарий исходника

```
! Lowercase conversion.
```

<a id="sym-1810946"></a>

## FbxString::Mid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 332 · prototype

```
FbxString FbxString::Mid(size_t pFirst,size_t pCount) const
```

Комментарий исходника

```
Extract middle string for a given length.
\param pFirst The start index of FbxString to be extracted.
\param pCount The length of sub-string to be extracted.
```

<a id="sym-1810947"></a>

## FbxString::Mid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 336 · prototype

```
FbxString FbxString::Mid(size_t pFirst) const
```

Комментарий исходника

```
Extract middle string up to the end.
\param pFirst The start index of FbxString to be extracted.
```

<a id="sym-1810948"></a>

## FbxString::Left

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 340 · prototype

```
FbxString FbxString::Left(size_t pCount) const
```

Комментарий исходника

```
Extract left string.
\param pCount The length of sub-string to be extracted.
```

<a id="sym-1810949"></a>

## FbxString::Right

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 344 · prototype

```
FbxString FbxString::Right(size_t pCount) const
```

Комментарий исходника

```
Extract right string.
\param pCount The length of sub-string to be extracted.
```

<a id="sym-1810950"></a>

## FbxString::Pad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 361 · prototype

```
FbxString FbxString::Pad(EPaddingType pPadding,size_t pLen,char pCar=' ') const
```

Комментарий исходника

```
Add padding characters.
\param pPadding The padding type.
\param pLen The length limit of FbxString after padding. 
\param pCar The character to be padded.
```

<a id="sym-1810951"></a>

## FbxString::UnPad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 367 · prototype

```
FbxString FbxString::UnPad(EPaddingType pPadding,char pCar='\0') const
```

Комментарий исходника

```
Remove padding characters.
\param pPadding The padding type.
\param pCar The character to be padded. 
\remark If pCar == '\0' the function will remove all the characters that are tested by isspace().
```

<a id="sym-1810952"></a>

## FbxString::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 378 · prototype

```
int FbxString::Find(char pChar,size_t pStartPosition=0) const
```

Комментарий исходника

```
Look for a single character match, like "C" strchr().
\param pChar The character to look for.
\param pStartPosition  Start position to look for.
\return Index or -1 if not found.
```

<a id="sym-1810953"></a>

## FbxString::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 384 · prototype

```
int FbxString::Find(const char * pStrSub,size_t pStartPosition=0) const
```

Комментарий исходника

```
Look for a substring match, like "C" strstr().
\param pStrSub The substring to look for.
\param pStartPosition  Start position to look for.
\return Starting index or -1 if not found.
```

<a id="sym-1810954"></a>

## FbxString::ReverseFind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 389 · prototype

```
int FbxString::ReverseFind(char pChar) const
```

Комментарий исходника

```
Look for the last occurrence of character in string, like "C" strrchr().
\param pChar The character to look for.
\return Index or -1 if not found.
```

<a id="sym-1810955"></a>

## FbxString::FindOneOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 395 · prototype

```
int FbxString::FindOneOf(const char * pStrCharSet,size_t pStartPosition=0) const
```

Комментарий исходника

```
Look for a single character match, like "C" strpbrk().
\param pStrCharSet The character set.
\param pStartPosition The start position.
\return Index or -1 if not found.
```

<a id="sym-1810956"></a>

## FbxString::FindAndReplace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 402 · prototype

```
bool FbxString::FindAndReplace(const char * pFind,const char * pReplaceBy,size_t pStartPosition=0)
```

Комментарий исходника

```
Replace a substring.
\param pFind The substring to look for.
\param pReplaceBy The string to replace by.
\param pStartPosition The start position. 
\return \c true if substring found and replaced.
```

<a id="sym-1810957"></a>

## FbxString::ReplaceAll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 408 · prototype

```
bool FbxString::ReplaceAll(const char * pFind,const char * pReplaceBy)
```

Комментарий исходника

```
Replace all occurrence of a substring.
\param pFind The substring to look for.
\param pReplaceBy The string to replace by.
\return \c true if something got replaced.
```

<a id="sym-1810958"></a>

## FbxString::ReplaceAll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 414 · prototype

```
bool FbxString::ReplaceAll(char pFind,char pReplaceBy)
```

Комментарий исходника

```
Replace all occurrence of character to find by replacement character.
\param pFind The character to look for.
\param pReplaceBy The character to replace by.
\return \c true if character found and replaced.
```

<a id="sym-1810959"></a>

## FbxString::GetTokenCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 424 · prototype

```
int FbxString::GetTokenCount(const char * pSpans) const
```

Комментарий исходника

```
Get number of tokens.
\param pSpans The span
\return The number of tokens.
```

<a id="sym-1810960"></a>

## FbxString::GetToken

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 429 · prototype

```
FbxString FbxString::GetToken(int pTokenIndex,const char * pSpans) const
```

Комментарий исходника

```
Get token at given index.
\param pTokenIndex The token index.
\param pSpans The span
```

<a id="sym-1810961"></a>

## FbxString::FbxString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 437 · prototype

```
FbxString::FbxString(size_t pSrc1Len,const char * pSrc1Data,size_t pSrc2Len,const char * pSrc2Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810962"></a>

## FbxString::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 438 · prototype

```
void FbxString::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810963"></a>

## FbxString::Invalidate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 441 · prototype

```
void FbxString::Invalidate()
```

Комментарий исходника

```
! Invalidate string.
```

<a id="sym-1810964"></a>

## FbxString::FreeBuffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 443 · prototype

```
void FbxString::FreeBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1810965"></a>

## FbxString::FreeBuffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 444 · prototype

```
void FbxString::FreeBuffer(char * & pOldData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810966"></a>

## FbxString::AllocCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 446 · prototype

```
bool FbxString::AllocCopy(FbxString & pDest,size_t pCopyLen,size_t pCopyIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1810967"></a>

## FbxString::AllocBuffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 447 · prototype

```
bool FbxString::AllocBuffer(size_t pLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810968"></a>

## FbxString::AllocBuffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 448 · prototype

```
bool FbxString::AllocBuffer(size_t pLen,char * & pOldData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810969"></a>

## FbxString::AssignCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 450 · prototype

```
bool FbxString::AssignCopy(size_t pSrcLen,const char * pSrcData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810970"></a>

## FbxString::ConcatInPlace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 451 · prototype

```
bool FbxString::ConcatInPlace(size_t pSrcLen,const char * pSrcData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810971"></a>

## FbxString::IsIn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 453 · prototype

```
bool FbxString::IsIn(char pChar,const char * pString) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1810972"></a>

## FbxString::InternalFindAndReplace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 454 · prototype

```
bool FbxString::InternalFindAndReplace(const char * pFind,const char * pReplaceBy,size_t & pStartPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1810973"></a>

## FBXSDK_INCOMPATIBLE_WITH_ARRAY

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 457 · prototype

```
FBXSDK_INCOMPATIBLE_WITH_ARRAY(FbxString)
```

[Одноимённые определения макроса](macros.md#macro-541)

<a id="sym-1810974"></a>

## operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 460 · prototype

```
FBXSDK_DLL FbxString operator +(const FbxString & pString1,const FbxString & pString2)
```

Комментарий исходника

```
! FbxString concatenation.
```

<a id="sym-1810975"></a>

## operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 463 · prototype

```
FBXSDK_DLL FbxString operator +(const FbxString & pString,char pChar)
```

Комментарий исходника

```
! Character concatenation.
```

<a id="sym-1810976"></a>

## operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 466 · prototype

```
FBXSDK_DLL FbxString operator +(const FbxString & pString1,const char * pString2)
```

Комментарий исходника

```
! String concatenation.
```

<a id="sym-1810977"></a>

## operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 469 · prototype

```
FBXSDK_DLL FbxString operator +(const FbxString & pString,int pValue)
```

Комментарий исходника

```
! Integer concatenation.
```

<a id="sym-1810978"></a>

## operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 472 · prototype

```
FBXSDK_DLL FbxString operator +(const FbxString & pString,float pValue)
```

Комментарий исходника

```
! Float concatenation.
```

<a id="sym-1810979"></a>

## operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 475 · prototype

```
FBXSDK_DLL FbxString operator +(const FbxString & pString,double pValue)
```

Комментарий исходника

```
! Double concatenation.
```

<a id="sym-1810980"></a>

## FbxStringCompare::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 478 · function

```
int FbxStringCompare::operator ()(const FbxString & pKeyA,const FbxString & pKeyB) const
```

Возвращает результат pKeyA.Compare с аргументами pKeyB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает pKeyA.Compare(pKeyB)
```

<a id="sym-1810981"></a>

## FbxStringCompareNoCase::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 481 · function

```
int FbxStringCompareNoCase::operator ()(const FbxString & pKeyA,const FbxString & pKeyB) const
```

Возвращает результат pKeyA.CompareNoCase с аргументами pKeyB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает pKeyA.CompareNoCase(pKeyB)
```

<a id="sym-1810982"></a>

## FbxCharPtrCompare::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 484 · function

```
int FbxCharPtrCompare::operator ()(const char * pKeyA,const char * pKeyB) const
```

Возвращает результат strcmp с аргументами pKeyA, pKeyB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает strcmp(pKeyA, pKeyB)
```

<a id="sym-1810983"></a>

## FbxCharPtrCompareNoCase::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 487 · function

```
int FbxCharPtrCompareNoCase::operator ()(const char * pKeyA,const char * pKeyB) const
```

Возвращает результат FBXSDK_stricmp с аргументами pKeyA, pKeyB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает FBXSDK_stricmp(pKeyA, pKeyB)
```

<a id="sym-1810984"></a>

## FbxRemoveChar

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstring.h, строка 493 · function

```
void FbxRemoveChar(FbxString & pString,char pToRemove)
```

AST · строки 493–501

```
495 Объявляет — int lPos = pString.ReverseFind(pToRemove);
496 Цикл с условием — while( lPos >= 0 )
498   Записывает в pString значение pString.Left(lPos) + pString.Mid(lPos + 1)
499   Записывает в lPos значение pString.ReverseFind(pToRemove)
```

<a id="sym-1810985"></a>

## FbxStringListItem::FbxStringListItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 27 · function

```
FbxStringListItem::FbxStringListItem()
```

Выполняет присваивание mReference из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в mReference значение 0
```

<a id="sym-1810986"></a>

## FbxStringListItem::FbxStringListItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 28 · function

```
FbxStringListItem::FbxStringListItem(const char * pString,FbxHandle pRef=0)
```

AST · строки 28–28

```
28 Записывает в mString значение pString
28 Записывает в mReference значение pRef
```

<a id="sym-1810987"></a>

## FbxCompareStringListSort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 34 · function

```
int FbxCompareStringListSort(const void * E1,const void * E2)
```

AST · строки 34–37

```
36 Возвращает FBXSDK_stricmp((*(FbxStringListItem**)E1)->mString.Buffer(), (*(FbxStringListItem**)E2)->mString.Buffer())
```

<a id="sym-1810988"></a>

## FbxCompareStringListFindEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 39 · function

```
int FbxCompareStringListFindEqual(const void * E1,const void * E2)
```

AST · строки 39–42

```
41 Возвращает FBXSDK_stricmp((*(FbxStringListItem*)E1).mString.Buffer(), (*(FbxStringListItem**)E2)->mString.Buffer())
```

<a id="sym-1810989"></a>

## FbxCompareCaseSensitiveStringList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 44 · function

```
int FbxCompareCaseSensitiveStringList(const void * E1,const void * E2)
```

AST · строки 44–47

```
46 Возвращает strcmp((*(FbxStringListItem*)E1).mString.Buffer(), (*(FbxStringListItem**)E2)->mString.Buffer())
```

<a id="sym-1810990"></a>

## FbxStringListT::AddItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 64 · function

```
int FbxStringListT::AddItem(Type * pItem)
```

Возвращает результат mList.Add с аргументами  pItem . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает mList.Add( pItem )
```

<a id="sym-1810991"></a>

## FbxStringListT::InsertItemAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 72 · function

```
int FbxStringListT::InsertItemAt(int pIndex,Type * pItem)
```

Возвращает результат mList.InsertAt с аргументами  pIndex, pItem . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает mList.InsertAt( pIndex, pItem )
```

<a id="sym-1810992"></a>

## FbxStringListT::GetItemAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 75 · function

```
Type * FbxStringListT::GetItemAt(int pIndex) const
```

Возвращает результат индексирования mList значением pIndex. Проверка допустимости индекса внутри оператора [] зависит от типа mList.

AST · строки 75–75

```
75 Возвращает mList[pIndex]
```

<a id="sym-1810993"></a>

## FbxStringListT::FindItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 80 · function

```
int FbxStringListT::FindItem(Type * pItem) const
```

Возвращает результат mList.Find с аргументами  pItem . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает mList.Find( pItem )
```

<a id="sym-1810994"></a>

## FbxStringListT::FbxStringListT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 90 · function

```
FbxStringListT::FbxStringListT()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1810995"></a>

## FbxStringListT::~FbxStringListT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 95 · function

```
FbxStringListT::~FbxStringListT()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает Clear()
```

<a id="sym-1810996"></a>

## FbxStringListT::RemoveLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 99 · function

```
void FbxStringListT::RemoveLast()
```

AST · строки 99–99

```
99 Вызывает RemoveAt( mList.GetCount()-1 )
```

<a id="sym-1810997"></a>

## FbxStringListT::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 104 · function

```
int FbxStringListT::GetCount() const
```

Возвращает результат mList.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает mList.GetCount()
```

<a id="sym-1810998"></a>

## FbxStringListT::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 107 · function

```
FbxString & FbxStringListT::operator [](int pIndex)
```

Границы Ctags · строки 107–107

```
107 Возвращает mList[pIndex]->mString
```

<a id="sym-1810999"></a>

## FbxStringListT::GetReferenceAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 110 · function

```
FbxHandle FbxStringListT::GetReferenceAt(int pIndex) const
```

AST · строки 110–110

```
110 Возвращает mList[pIndex]->mReference
```

<a id="sym-1811000"></a>

## FbxStringListT::SetReferenceAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 113 · function

```
void FbxStringListT::SetReferenceAt(int pIndex,FbxHandle pRef)
```

AST · строки 113–113

```
113 Записывает в mList[pIndex]->mReference значение pRef
```

