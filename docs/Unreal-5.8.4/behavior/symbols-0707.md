# Записи 706001–707000

[По модулям](README.md) · [Предыдущий том](symbols-0706.md) · [Следующий том](symbols-0708.md)

<a id="sym-706001"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1751 · function

```
v_int32x4 cv::v_interleave_pairs(const v_int32x4 & vec)
```

AST · строки 1751–1759

```
1753 Объявляет — v_int32x4 c;
1754 Записывает в c.val[0] значение vec.val[0]
1755 Записывает в c.val[1] значение vec.val[2]
1756 Записывает в c.val[2] значение vec.val[1]
1757 Записывает в c.val[3] значение vec.val[3]
1758 Возвращает c
```

<a id="sym-706002"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1761 · function

```
v_uint32x4 cv::v_interleave_pairs(const v_uint32x4 & vec)
```

AST · строки 1761–1761

```
1761 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-706003"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1762 · function

```
v_float32x4 cv::v_interleave_pairs(const v_float32x4 & vec)
```

AST · строки 1762–1762

```
1762 Возвращает v_reinterpret_as_f32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-706004"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1764 · function

```
v_int8x16 cv::v_pack_triplets(const v_int8x16 & vec)
```

AST · строки 1764–1768

```
1766 Объявляет — v_int8x16 c = v_int8x16(__builtin_msa_vshf_b((v16i8)((v2i64){0x0908060504020100, 0x131211100E0D0C0A}), msa_dupq_n_s8(0), vec.val));
1767 Возвращает c
```

<a id="sym-706005"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1770 · function

```
v_uint8x16 cv::v_pack_triplets(const v_uint8x16 & vec)
```

AST · строки 1770–1770

```
1770 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-706006"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1772 · function

```
v_int16x8 cv::v_pack_triplets(const v_int16x8 & vec)
```

AST · строки 1772–1776

```
1774 Объявляет — v_int16x8 c = v_int16x8(__builtin_msa_vshf_h((v8i16)((v2i64){0x0004000200010000, 0x0009000800060005}), msa_dupq_n_s16(0), vec.val));
1775 Возвращает c
```

<a id="sym-706007"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1778 · function

```
v_uint16x8 cv::v_pack_triplets(const v_uint16x8 & vec)
```

AST · строки 1778–1778

```
1778 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-706008"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1779 · function

```
v_int32x4 cv::v_pack_triplets(const v_int32x4 & vec)
```

AST · строки 1779–1779

```
1779 Возвращает vec
```

<a id="sym-706009"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1780 · function

```
v_uint32x4 cv::v_pack_triplets(const v_uint32x4 & vec)
```

AST · строки 1780–1780

```
1780 Возвращает vec
```

<a id="sym-706010"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1781 · function

```
v_float32x4 cv::v_pack_triplets(const v_float32x4 & vec)
```

AST · строки 1781–1781

```
1781 Возвращает vec
```

<a id="sym-706011"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1783 · function

```
v_float64x2 cv::v_lut(const double * tab,const int * idx)
```

AST с фрагментами · строки 1783–1791

```
1785 Объявляет — double CV_DECL_ALIGNED(32)
1785 Записывает в elems[2] значение { tab[idx[0]], tab[idx[1]] }
1790 Возвращает v_float64x2(msa_ld1q_f64(elems))
```

<a id="sym-706012"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1793 · function

```
v_float64x2 cv::v_lut_pairs(const double * tab,const int * idx)
```

AST · строки 1793–1796

```
1795 Возвращает v_float64x2(msa_ld1q_f64(tab + idx[0]))
```

<a id="sym-706013"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1798 · function

```
v_float64x2 cv::v_lut(const double * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 1798–1804

```
1800 Объявляет — int CV_DECL_ALIGNED(32)
1800 Операция — idx[4]
1801 Вызывает v_store_aligned(idx, idxvec)
1803 Возвращает v_float64x2(tab[idx[0]], tab[idx[1]])
```

<a id="sym-706014"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1806 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x4 & idxvec,v_float64x2 & x,v_float64x2 & y)
```

AST с фрагментами · строки 1806–1815

```
1808 Объявляет — int CV_DECL_ALIGNED(32)
1808 Операция — idx[4]
1809 Вызывает v_store_aligned(idx, idxvec)
1811 Объявляет — v2f64 xy0 = msa_ld1q_f64(tab + idx[0]);
1812 Объявляет — v2f64 xy1 = msa_ld1q_f64(tab + idx[1]);
1813 Записывает в x значение v_float64x2(MSA_TPV_REINTERPRET(v2f64, msa_ilvevq_s64(MSA_TPV_REINTERPRET(v2i64, xy1), MSA_TPV_REINTERPRET(v2i64, xy0))))
1814 Записывает в y значение v_float64x2(MSA_TPV_REINTERPRET(v2f64, msa_ilvodq_s64(MSA_TPV_REINTERPRET(v2i64, xy1), MSA_TPV_REINTERPRET(v2i64, xy0))))
```

<a id="sym-706015"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1818 · function

```
_Tp::lane_type cv::v_extract_n(const _Tp & a)
```

AST · строки 1818–1821

```
1820 Возвращает v_rotate_right<i>(a).get0()
```

<a id="sym-706016"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1824 · function

```
v_uint32x4 cv::v_broadcast_element(const v_uint32x4 & a)
```

AST · строки 1824–1827

```
1826 Возвращает v_setall_u32(v_extract_n<i>(a))
```

<a id="sym-706017"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1829 · function

```
v_int32x4 cv::v_broadcast_element(const v_int32x4 & a)
```

AST · строки 1829–1832

```
1831 Возвращает v_setall_s32(v_extract_n<i>(a))
```

<a id="sym-706018"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1834 · function

```
v_float32x4 cv::v_broadcast_element(const v_float32x4 & a)
```

AST · строки 1834–1837

```
1836 Возвращает v_setall_f32(v_extract_n<i>(a))
```

<a id="sym-706019"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1841 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 1841–1849

```
1843 Ветка препроцессора — #ifndef msa_ld1_f16
1844   Объявляет — v4f16 v = (v4f16)msa_ld1_s16((const short*)ptr);
1845   Ветка препроцессора — #else
1846     Объявляет — v4f16 v = msa_ld1_f16((const __fp16*)ptr);
1848 Возвращает v_float32x4(msa_cvt_f32_f16(v))
```

<a id="sym-706020"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1851 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 1851–1860

```
1853 Объявляет — v4f16 hv = msa_cvt_f16_f32(v.val);
1855 Ветка препроцессора — #ifndef msa_st1_f16
1856   Вызывает msa_st1_s16((short*)ptr, (int16x4_t)hv)
1857   Ветка препроцессора — #else
1858     Вызывает msa_st1_f16((__fp16*)ptr, hv)
```

<a id="sym-706021"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1862 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 1862–1868

```
1864 Объявляет — float buf[4];
1865 Цикл — for( int i = 0; i < 4; i++ )
1866   Записывает в buf[i] значение (float)ptr[i]
1867 Возвращает v_load(buf)
```

<a id="sym-706022"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1870 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 1870–1876

```
1872 Объявляет — float buf[4];
1873 Вызывает v_store(buf, v)
1874 Цикл — for( int i = 0; i < 4; i++ )
1875   Записывает в ptr[i] значение (float16_t)buf[i]
```

<a id="sym-706023"></a>

## cv::v_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1879 · function

```
void cv::v_cleanup()
```

AST · строки 1879–1879

```
1879 Пустое тело функции.
```

<a id="sym-706024"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 143 · function

```
cv::v_uint8x16::v_uint8x16()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-706025"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 144 · function

```
cv::v_uint8x16::v_uint8x16(uint8x16_t v)
```

AST · строки 144–144

```
144 Инициализирует — : val(v)
144 Пустое тело функции.
```

<a id="sym-706026"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 145 · function

```
cv::v_uint8x16::v_uint8x16(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15)
```

AST · строки 145–150

```
148 Объявляет — uchar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
149 Записывает в val значение vld1q_u8(v)
```

<a id="sym-706027"></a>

## cv::v_uint8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 151 · function

```
uchar cv::v_uint8x16::get0() const
```

Возвращает результат vgetq_lane_u8 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает vgetq_lane_u8(val, 0)
```

<a id="sym-706028"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 164 · function

```
cv::v_int8x16::v_int8x16()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-706029"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 165 · function

```
cv::v_int8x16::v_int8x16(int8x16_t v)
```

AST · строки 165–165

```
165 Инициализирует — : val(v)
165 Пустое тело функции.
```

<a id="sym-706030"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 166 · function

```
cv::v_int8x16::v_int8x16(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15)
```

AST · строки 166–171

```
169 Объявляет — schar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
170 Записывает в val значение vld1q_s8(v)
```

<a id="sym-706031"></a>

## cv::v_int8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 172 · function

```
schar cv::v_int8x16::get0() const
```

Возвращает результат vgetq_lane_s8 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает vgetq_lane_s8(val, 0)
```

<a id="sym-706032"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 185 · function

```
cv::v_uint16x8::v_uint16x8()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-706033"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 186 · function

```
cv::v_uint16x8::v_uint16x8(uint16x8_t v)
```

AST · строки 186–186

```
186 Инициализирует — : val(v)
186 Пустое тело функции.
```

<a id="sym-706034"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 187 · function

```
cv::v_uint16x8::v_uint16x8(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7)
```

AST · строки 187–191

```
189 Объявляет — ushort v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
190 Записывает в val значение vld1q_u16(v)
```

<a id="sym-706035"></a>

## cv::v_uint16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 192 · function

```
ushort cv::v_uint16x8::get0() const
```

Возвращает результат vgetq_lane_u16 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает vgetq_lane_u16(val, 0)
```

<a id="sym-706036"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 205 · function

```
cv::v_int16x8::v_int16x8()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-706037"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 206 · function

```
cv::v_int16x8::v_int16x8(int16x8_t v)
```

AST · строки 206–206

```
206 Инициализирует — : val(v)
206 Пустое тело функции.
```

<a id="sym-706038"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 207 · function

```
cv::v_int16x8::v_int16x8(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7)
```

AST · строки 207–211

```
209 Объявляет — short v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
210 Записывает в val значение vld1q_s16(v)
```

<a id="sym-706039"></a>

## cv::v_int16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 212 · function

```
short cv::v_int16x8::get0() const
```

Возвращает результат vgetq_lane_s16 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает vgetq_lane_s16(val, 0)
```

<a id="sym-706040"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 225 · function

```
cv::v_uint32x4::v_uint32x4()
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-706041"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 226 · function

```
cv::v_uint32x4::v_uint32x4(uint32x4_t v)
```

AST · строки 226–226

```
226 Инициализирует — : val(v)
226 Пустое тело функции.
```

<a id="sym-706042"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 227 · function

```
cv::v_uint32x4::v_uint32x4(unsigned v0,unsigned v1,unsigned v2,unsigned v3)
```

AST · строки 227–231

```
229 Объявляет — unsigned v[] = {v0, v1, v2, v3};
230 Записывает в val значение vld1q_u32(v)
```

<a id="sym-706043"></a>

## cv::v_uint32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 232 · function

```
unsigned cv::v_uint32x4::get0() const
```

Возвращает результат vgetq_lane_u32 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает vgetq_lane_u32(val, 0)
```

<a id="sym-706044"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 245 · function

```
cv::v_int32x4::v_int32x4()
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-706045"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 246 · function

```
cv::v_int32x4::v_int32x4(int32x4_t v)
```

AST · строки 246–246

```
246 Инициализирует — : val(v)
246 Пустое тело функции.
```

<a id="sym-706046"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 247 · function

```
cv::v_int32x4::v_int32x4(int v0,int v1,int v2,int v3)
```

AST · строки 247–251

```
249 Объявляет — int v[] = {v0, v1, v2, v3};
250 Записывает в val значение vld1q_s32(v)
```

<a id="sym-706047"></a>

## cv::v_int32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 252 · function

```
int cv::v_int32x4::get0() const
```

Возвращает результат vgetq_lane_s32 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает vgetq_lane_s32(val, 0)
```

<a id="sym-706048"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 264 · function

```
cv::v_float32x4::v_float32x4()
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-706049"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 265 · function

```
cv::v_float32x4::v_float32x4(float32x4_t v)
```

AST · строки 265–265

```
265 Инициализирует — : val(v)
265 Пустое тело функции.
```

<a id="sym-706050"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 266 · function

```
cv::v_float32x4::v_float32x4(float v0,float v1,float v2,float v3)
```

AST · строки 266–270

```
268 Объявляет — float v[] = {v0, v1, v2, v3};
269 Записывает в val значение vld1q_f32(v)
```

<a id="sym-706051"></a>

## cv::v_float32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 271 · function

```
float cv::v_float32x4::get0() const
```

Возвращает результат vgetq_lane_f32 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает vgetq_lane_f32(val, 0)
```

<a id="sym-706052"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 283 · function

```
cv::v_uint64x2::v_uint64x2()
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-706053"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 284 · function

```
cv::v_uint64x2::v_uint64x2(uint64x2_t v)
```

AST · строки 284–284

```
284 Инициализирует — : val(v)
284 Пустое тело функции.
```

<a id="sym-706054"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 285 · function

```
cv::v_uint64x2::v_uint64x2(uint64 v0,uint64 v1)
```

AST · строки 285–289

```
287 Объявляет — uint64 v[] = {v0, v1};
288 Записывает в val значение vld1q_u64(v)
```

<a id="sym-706055"></a>

## cv::v_uint64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 290 · function

```
uint64 cv::v_uint64x2::get0() const
```

Возвращает результат vgetq_lane_u64 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает vgetq_lane_u64(val, 0)
```

<a id="sym-706056"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 302 · function

```
cv::v_int64x2::v_int64x2()
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-706057"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 303 · function

```
cv::v_int64x2::v_int64x2(int64x2_t v)
```

AST · строки 303–303

```
303 Инициализирует — : val(v)
303 Пустое тело функции.
```

<a id="sym-706058"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 304 · function

```
cv::v_int64x2::v_int64x2(int64 v0,int64 v1)
```

AST · строки 304–308

```
306 Объявляет — int64 v[] = {v0, v1};
307 Записывает в val значение vld1q_s64(v)
```

<a id="sym-706059"></a>

## cv::v_int64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 309 · function

```
int64 cv::v_int64x2::get0() const
```

Возвращает результат vgetq_lane_s64 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает vgetq_lane_s64(val, 0)
```

<a id="sym-706060"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 322 · function

```
cv::v_float64x2::v_float64x2()
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-706061"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 323 · function

```
cv::v_float64x2::v_float64x2(float64x2_t v)
```

AST · строки 323–323

```
323 Инициализирует — : val(v)
323 Пустое тело функции.
```

<a id="sym-706062"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 324 · function

```
cv::v_float64x2::v_float64x2(double v0,double v1)
```

AST · строки 324–328

```
326 Объявляет — double v[] = {v0, v1};
327 Записывает в val значение vld1q_f64(v)
```

<a id="sym-706063"></a>

## cv::v_float64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 329 · function

```
double cv::v_float64x2::get0() const
```

Возвращает результат vgetq_lane_f64 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает vgetq_lane_f64(val, 0)
```

<a id="sym-706064"></a>

## cv::OPENCV_HAL_IMPL_NEON_INIT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 351 · function

```
cv::OPENCV_HAL_IMPL_NEON_INIT(uint8x16,uchar,u8)
```

Границы Ctags · строки 351–416

```
414 Объявляет — uint8x16_t ab = vcombine_u8(vmovn_u16(a.val), vmovn_u16(b.val));
415 Возвращает v_uint8x16(ab)
```

<a id="sym-706065"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 418 · function

```
v_uint8x16 cv::v_pack_b(const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d)
```

AST · строки 418–424

```
421 Объявляет — uint16x8_t nab = vcombine_u16(vmovn_u32(a.val), vmovn_u32(b.val));
422 Объявляет — uint16x8_t ncd = vcombine_u16(vmovn_u32(c.val), vmovn_u32(d.val));
423 Возвращает v_uint8x16(vcombine_u8(vmovn_u16(nab), vmovn_u16(ncd)))
```

<a id="sym-706066"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 426 · function

```
v_uint8x16 cv::v_pack_b(const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,const v_uint64x2 & e,const v_uint64x2 & f,const v_uint64x2 & g,const v_uint64x2 & h)
```

AST · строки 426–438

```
430 Объявляет — uint32x4_t ab = vcombine_u32(vmovn_u64(a.val), vmovn_u64(b.val));
431 Объявляет — uint32x4_t cd = vcombine_u32(vmovn_u64(c.val), vmovn_u64(d.val));
432 Объявляет — uint32x4_t ef = vcombine_u32(vmovn_u64(e.val), vmovn_u64(f.val));
433 Объявляет — uint32x4_t gh = vcombine_u32(vmovn_u64(g.val), vmovn_u64(h.val));
435 Объявляет — uint16x8_t abcd = vcombine_u16(vmovn_u32(ab), vmovn_u32(cd));
436 Объявляет — uint16x8_t efgh = vcombine_u16(vmovn_u32(ef), vmovn_u32(gh));
437 Возвращает v_uint8x16(vcombine_u8(vmovn_u16(abcd), vmovn_u16(efgh)))
```

<a id="sym-706067"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 440 · function

```
v_float32x4 cv::v_matmul(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & m3)
```

AST · строки 440–450

```
444 Объявляет — float32x2_t vl = vget_low_f32(v.val), vh = vget_high_f32(v.val);
445 Объявляет — float32x4_t res = vmulq_lane_f32(m0.val, vl, 0);
446 Записывает в res значение vmlaq_lane_f32(res, m1.val, vl, 1)
447 Записывает в res значение vmlaq_lane_f32(res, m2.val, vh, 0)
448 Записывает в res значение vmlaq_lane_f32(res, m3.val, vh, 1)
449 Возвращает v_float32x4(res)
```

<a id="sym-706068"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 452 · function

```
v_float32x4 cv::v_matmuladd(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & a)
```

AST · строки 452–462

```
456 Объявляет — float32x2_t vl = vget_low_f32(v.val), vh = vget_high_f32(v.val);
457 Объявляет — float32x4_t res = vmulq_lane_f32(m0.val, vl, 0);
458 Записывает в res значение vmlaq_lane_f32(res, m1.val, vl, 1)
459 Записывает в res значение vmlaq_lane_f32(res, m2.val, vh, 0)
460 Записывает в res значение vaddq_f32(res, a.val)
461 Возвращает v_float32x4(res)
```

<a id="sym-706069"></a>

## cv::OPENCV_HAL_IMPL_NEON_MUL_SAT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 531 · function

```
cv::OPENCV_HAL_IMPL_NEON_MUL_SAT(v_int8x16,v_int16x8)
```

Границы Ctags · строки 531–546

```
540 Записывает в c.val значение vmull_s8(vget_low_s8(a.val), vget_low_s8(b.val))
541 Ветка препроцессора — #if CV_NEON_AARCH64
542   Записывает в d.val значение vmull_high_s8(a.val, b.val)
543   Ветка препроцессора — #else // #if CV_NEON_AARCH64
544     Записывает в d.val значение vmull_s8(vget_high_s8(a.val), vget_high_s8(b.val))
```

<a id="sym-706070"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 548 · function

```
void cv::v_mul_expand(const v_uint8x16 & a,const v_uint8x16 & b,v_uint16x8 & c,v_uint16x8 & d)
```

AST · строки 548–557

```
551 Записывает в c.val значение vmull_u8(vget_low_u8(a.val), vget_low_u8(b.val))
552 Ветка препроцессора — #if CV_NEON_AARCH64
553   Записывает в d.val значение vmull_high_u8(a.val, b.val)
554   Ветка препроцессора — #else // #if CV_NEON_AARCH64
555     Записывает в d.val значение vmull_u8(vget_high_u8(a.val), vget_high_u8(b.val))
```

<a id="sym-706071"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 559 · function

```
void cv::v_mul_expand(const v_int16x8 & a,const v_int16x8 & b,v_int32x4 & c,v_int32x4 & d)
```

AST · строки 559–568

```
562 Записывает в c.val значение vmull_s16(vget_low_s16(a.val), vget_low_s16(b.val))
563 Ветка препроцессора — #if CV_NEON_AARCH64
564   Записывает в d.val значение vmull_high_s16(a.val, b.val)
565   Ветка препроцессора — #else // #if CV_NEON_AARCH64
566     Записывает в d.val значение vmull_s16(vget_high_s16(a.val), vget_high_s16(b.val))
```

<a id="sym-706072"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 570 · function

```
void cv::v_mul_expand(const v_uint16x8 & a,const v_uint16x8 & b,v_uint32x4 & c,v_uint32x4 & d)
```

AST · строки 570–579

```
573 Записывает в c.val значение vmull_u16(vget_low_u16(a.val), vget_low_u16(b.val))
574 Ветка препроцессора — #if CV_NEON_AARCH64
575   Записывает в d.val значение vmull_high_u16(a.val, b.val)
576   Ветка препроцессора — #else // #if CV_NEON_AARCH64
577     Записывает в d.val значение vmull_u16(vget_high_u16(a.val), vget_high_u16(b.val))
```

<a id="sym-706073"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 581 · function

```
void cv::v_mul_expand(const v_uint32x4 & a,const v_uint32x4 & b,v_uint64x2 & c,v_uint64x2 & d)
```

AST · строки 581–590

```
584 Записывает в c.val значение vmull_u32(vget_low_u32(a.val), vget_low_u32(b.val))
585 Ветка препроцессора — #if CV_NEON_AARCH64
586   Записывает в d.val значение vmull_high_u32(a.val, b.val)
587   Ветка препроцессора — #else // #if CV_NEON_AARCH64
588     Записывает в d.val значение vmull_u32(vget_high_u32(a.val), vget_high_u32(b.val))
```

<a id="sym-706074"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 592 · function

```
v_int16x8 cv::v_mul_hi(const v_int16x8 & a,const v_int16x8 & b)
```

AST с фрагментами · строки 592–604

```
594 Возвращает v_int16x8(vcombine_s16( vshrn_n_s32(vmull_s16( vget_low_s16(a.val), vget_low_s16(b.val)), 16), vshrn_n_s32( #if CV_NEON_AARCH64 vmull_high_s16(a.val, b.val) #else // #if CV_NEON_AARCH64 vmull_s16(vget_high_s16(a.val), vget_high_s16(b.val)) #endif // #if CV_NEON_AARCH64 , 16) ))
```

<a id="sym-706075"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 605 · function

```
v_uint16x8 cv::v_mul_hi(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST с фрагментами · строки 605–617

```
607 Возвращает v_uint16x8(vcombine_u16( vshrn_n_u32(vmull_u16( vget_low_u16(a.val), vget_low_u16(b.val)), 16), vshrn_n_u32( #if CV_NEON_AARCH64 vmull_high_u16(a.val, b.val) #else // #if CV_NEON_AARCH64 vmull_u16(vget_high_u16(a.val), vget_high_u16(b.val)) #endif // #if CV_NEON_AARCH64 , 16) ))
```

<a id="sym-706076"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 622 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 622–632

```
624 Объявляет — int16x8_t uzp1, uzp2;
625 Вызывает _v128_unzip(a.val, b.val, uzp1, uzp2)
626 Объявляет — int16x4_t a0 = vget_low_s16(uzp1);
627 Объявляет — int16x4_t b0 = vget_high_s16(uzp1);
628 Объявляет — int16x4_t a1 = vget_low_s16(uzp2);
629 Объявляет — int16x4_t b1 = vget_high_s16(uzp2);
630 Объявляет — int32x4_t p = vmull_s16(a0, b0);
631 Возвращает v_int32x4(vmlal_s16(p, a1, b1))
```

<a id="sym-706077"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 633 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 633–643

```
635 Объявляет — int16x8_t uzp1, uzp2;
636 Вызывает _v128_unzip(a.val, b.val, uzp1, uzp2)
637 Объявляет — int16x4_t a0 = vget_low_s16(uzp1);
638 Объявляет — int16x4_t b0 = vget_high_s16(uzp1);
639 Объявляет — int16x4_t a1 = vget_low_s16(uzp2);
640 Объявляет — int16x4_t b1 = vget_high_s16(uzp2);
641 Объявляет — int32x4_t p = vmlal_s16(c.val, a0, b0);
642 Возвращает v_int32x4(vmlal_s16(p, a1, b1))
```

<a id="sym-706078"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 646 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 646–656

```
648 Объявляет — int32x4_t uzp1, uzp2;
649 Вызывает _v128_unzip(a.val, b.val, uzp1, uzp2)
650 Объявляет — int32x2_t a0 = vget_low_s32(uzp1);
651 Объявляет — int32x2_t b0 = vget_high_s32(uzp1);
652 Объявляет — int32x2_t a1 = vget_low_s32(uzp2);
653 Объявляет — int32x2_t b1 = vget_high_s32(uzp2);
654 Объявляет — int64x2_t p = vmull_s32(a0, b0);
655 Возвращает v_int64x2(vmlal_s32(p, a1, b1))
```

<a id="sym-706079"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 657 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 657–667

```
659 Объявляет — int32x4_t uzp1, uzp2;
660 Вызывает _v128_unzip(a.val, b.val, uzp1, uzp2)
661 Объявляет — int32x2_t a0 = vget_low_s32(uzp1);
662 Объявляет — int32x2_t b0 = vget_high_s32(uzp1);
663 Объявляет — int32x2_t a1 = vget_low_s32(uzp2);
664 Объявляет — int32x2_t b1 = vget_high_s32(uzp2);
665 Объявляет — int64x2_t p = vmlal_s32(c.val, a0, b0);
666 Возвращает v_int64x2(vmlal_s32(p, a1, b1))
```

<a id="sym-706080"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 670 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 670–691

```
672 Ветка препроцессора — #if CV_NEON_DOT
673   Возвращает v_uint32x4(vdotq_u32(vdupq_n_u32(0), a.val, b.val))
674   Ветка препроцессора — #else
675     Объявляет — const uint8x16_t zero = vreinterpretq_u8_u32(vdupq_n_u32(0));
676     Объявляет — const uint8x16_t mask = vreinterpretq_u8_u32(vdupq_n_u32(0x00FF00FF));
677     Объявляет — const uint16x8_t zero32 = vreinterpretq_u16_u32(vdupq_n_u32(0));
678     Объявляет — const uint16x8_t mask32 = vreinterpretq_u16_u32(vdupq_n_u32(0x0000FFFF));
680     Объявляет — uint16x8_t even = vmulq_u16(vreinterpretq_u16_u8(vbslq_u8(mask, a.val, zero)), vreinterpretq_u16_u8(vbslq_u8(mask, b.val, zero)));
682     Объявляет — uint16x8_t odd = vmulq_u16(vshrq_n_u16(vreinterpretq_u16_u8(a.val), 8), vshrq_n_u16(vreinterpretq_u16_u8(b.val), 8));
685     Объявляет — uint32x4_t s0 = vaddq_u32(vreinterpretq_u32_u16(vbslq_u16(mask32, even, zero32)), vreinterpretq_u32_u16(vbslq_u16(mask32, odd, zero32)));
687     Объявляет — uint32x4_t s1 = vaddq_u32(vshrq_n_u32(vreinterpretq_u32_u16(even), 16), vshrq_n_u32(vreinterpretq_u32_u16(odd), 16));
689     Возвращает v_uint32x4(vaddq_u32(s0, s1))
```

<a id="sym-706081"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 692 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 692–700

```
695 Ветка препроцессора — #if CV_NEON_DOT
696   Возвращает v_uint32x4(vdotq_u32(c.val, a.val, b.val))
697   Ветка препроцессора — #else
698     Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706082"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 702 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 702–716

```
704 Ветка препроцессора — #if CV_NEON_DOT
705   Возвращает v_int32x4(vdotq_s32(vdupq_n_s32(0), a.val, b.val))
706   Ветка препроцессора — #else
707     Объявляет — int16x8_t p0 = vmull_s8(vget_low_s8(a.val), vget_low_s8(b.val));
708     Объявляет — int16x8_t p1 = vmull_s8(vget_high_s8(a.val), vget_high_s8(b.val));
709     Объявляет — int16x8_t uzp1, uzp2;
710     Вызывает _v128_unzip(p0, p1, uzp1, uzp2)
711     Объявляет — int16x8_t sum = vaddq_s16(uzp1, uzp2);
712     Объявляет — int16x4_t uzpl1, uzpl2;
713     Вызывает _v128_unzip(vget_low_s16(sum), vget_high_s16(sum), uzpl1, uzpl2)
714     Возвращает v_int32x4(vaddl_s16(uzpl1, uzpl2))
```

<a id="sym-706083"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 717 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 717–725

```
720 Ветка препроцессора — #if CV_NEON_DOT
721   Возвращает v_int32x4(vdotq_s32(c.val, a.val, b.val))
722   Ветка препроцессора — #else
723     Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706084"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 728 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 728–742

```
730 Объявляет — const uint16x8_t zero = vreinterpretq_u16_u32(vdupq_n_u32(0));
731 Объявляет — const uint16x8_t mask = vreinterpretq_u16_u32(vdupq_n_u32(0x0000FFFF));
733 Объявляет — uint32x4_t even = vmulq_u32(vreinterpretq_u32_u16(vbslq_u16(mask, a.val, zero)), vreinterpretq_u32_u16(vbslq_u16(mask, b.val, zero)));
735 Объявляет — uint32x4_t odd = vmulq_u32(vshrq_n_u32(vreinterpretq_u32_u16(a.val), 16), vshrq_n_u32(vreinterpretq_u32_u16(b.val), 16));
737 Объявляет — uint32x4_t uzp1, uzp2;
738 Вызывает _v128_unzip(even, odd, uzp1, uzp2)
739 Объявляет — uint64x2_t s0 = vaddl_u32(vget_low_u32(uzp1), vget_high_u32(uzp1));
740 Объявляет — uint64x2_t s1 = vaddl_u32(vget_low_u32(uzp2), vget_high_u32(uzp2));
741 Возвращает v_uint64x2(vaddq_u64(s0, s1))
```

<a id="sym-706085"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 743 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 743–744

```
744 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706086"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 746 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 746–758

```
748 Объявляет — int32x4_t p0 = vmull_s16(vget_low_s16(a.val), vget_low_s16(b.val));
749 Объявляет — int32x4_t p1 = vmull_s16(vget_high_s16(a.val), vget_high_s16(b.val));
751 Объявляет — int32x4_t uzp1, uzp2;
752 Вызывает _v128_unzip(p0, p1, uzp1, uzp2)
753 Объявляет — int32x4_t sum = vaddq_s32(uzp1, uzp2);
755 Объявляет — int32x2_t uzpl1, uzpl2;
756 Вызывает _v128_unzip(vget_low_s32(sum), vget_high_s32(sum), uzpl1, uzpl2)
757 Возвращает v_int64x2(vaddl_s32(uzpl1, uzpl2))
```

<a id="sym-706087"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 759 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 759–761

```
761 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706088"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 765 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 765–766

```
766 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-706089"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 767 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 767–769

```
769 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706090"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 775 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 775–788

```
777 Ветка препроцессора — #if CV_NEON_AARCH64
778   Объявляет — int32x4_t p = vmull_s16(vget_low_s16(a.val), vget_low_s16(b.val));
779   Возвращает v_int32x4(vmlal_high_s16(p, a.val, b.val))
780   Ветка препроцессора — #else
781     Объявляет — int16x4_t a0 = vget_low_s16(a.val);
782     Объявляет — int16x4_t a1 = vget_high_s16(a.val);
783     Объявляет — int16x4_t b0 = vget_low_s16(b.val);
784     Объявляет — int16x4_t b1 = vget_high_s16(b.val);
785     Объявляет — int32x4_t p = vmull_s16(a0, b0);
786     Возвращает v_int32x4(vmlal_s16(p, a1, b1))
```

<a id="sym-706091"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 789 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 789–802

```
791 Ветка препроцессора — #if CV_NEON_AARCH64
792   Объявляет — int32x4_t p = vmlal_s16(c.val, vget_low_s16(a.val), vget_low_s16(b.val));
793   Возвращает v_int32x4(vmlal_high_s16(p, a.val, b.val))
794   Ветка препроцессора — #else
795     Объявляет — int16x4_t a0 = vget_low_s16(a.val);
796     Объявляет — int16x4_t a1 = vget_high_s16(a.val);
797     Объявляет — int16x4_t b0 = vget_low_s16(b.val);
798     Объявляет — int16x4_t b1 = vget_high_s16(b.val);
799     Объявляет — int32x4_t p = vmlal_s16(c.val, a0, b0);
800     Возвращает v_int32x4(vmlal_s16(p, a1, b1))
```

<a id="sym-706092"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 805 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 805–818

```
807 Ветка препроцессора — #if CV_NEON_AARCH64
808   Объявляет — int64x2_t p = vmull_s32(vget_low_s32(a.val), vget_low_s32(b.val));
809   Возвращает v_int64x2(vmlal_high_s32(p, a.val, b.val))
810   Ветка препроцессора — #else
811     Объявляет — int32x2_t a0 = vget_low_s32(a.val);
812     Объявляет — int32x2_t a1 = vget_high_s32(a.val);
813     Объявляет — int32x2_t b0 = vget_low_s32(b.val);
814     Объявляет — int32x2_t b1 = vget_high_s32(b.val);
815     Объявляет — int64x2_t p = vmull_s32(a0, b0);
816     Возвращает v_int64x2(vmlal_s32(p, a1, b1))
```

<a id="sym-706093"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 819 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 819–832

```
821 Ветка препроцессора — #if CV_NEON_AARCH64
822   Объявляет — int64x2_t p = vmlal_s32(c.val, vget_low_s32(a.val), vget_low_s32(b.val));
823   Возвращает v_int64x2(vmlal_high_s32(p, a.val, b.val))
824   Ветка препроцессора — #else
825     Объявляет — int32x2_t a0 = vget_low_s32(a.val);
826     Объявляет — int32x2_t a1 = vget_high_s32(a.val);
827     Объявляет — int32x2_t b0 = vget_low_s32(b.val);
828     Объявляет — int32x2_t b1 = vget_high_s32(b.val);
829     Объявляет — int64x2_t p = vmlal_s32(c.val, a0, b0);
830     Возвращает v_int64x2(vmlal_s32(p, a1, b1))
```

<a id="sym-706094"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 835 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 835–846

```
837 Ветка препроцессора — #if CV_NEON_DOT
838   Возвращает v_uint32x4(vdotq_u32(vdupq_n_u32(0), a.val, b.val))
839   Ветка препроцессора — #else
840     Объявляет — uint16x8_t p0 = vmull_u8(vget_low_u8(a.val), vget_low_u8(b.val));
841     Объявляет — uint16x8_t p1 = vmull_u8(vget_high_u8(a.val), vget_high_u8(b.val));
842     Объявляет — uint32x4_t s0 = vaddl_u16(vget_low_u16(p0), vget_low_u16(p1));
843     Объявляет — uint32x4_t s1 = vaddl_u16(vget_high_u16(p0), vget_high_u16(p1));
844     Возвращает v_uint32x4(vaddq_u32(s0, s1))
```

<a id="sym-706095"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 847 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 847–854

```
849 Ветка препроцессора — #if CV_NEON_DOT
850   Возвращает v_uint32x4(vdotq_u32(c.val, a.val, b.val))
851   Ветка препроцессора — #else
852     Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706096"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 856 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 856–865

```
858 Ветка препроцессора — #if CV_NEON_DOT
859   Возвращает v_int32x4(vdotq_s32(vdupq_n_s32(0), a.val, b.val))
860   Ветка препроцессора — #else
861     Объявляет — int16x8_t prod = vmull_s8(vget_low_s8(a.val), vget_low_s8(b.val));
862     Записывает в prod значение vmlal_s8(prod, vget_high_s8(a.val), vget_high_s8(b.val))
863     Возвращает v_int32x4(vaddl_s16(vget_low_s16(prod), vget_high_s16(prod)))
```

<a id="sym-706097"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 866 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 866–873

```
868 Ветка препроцессора — #if CV_NEON_DOT
869   Возвращает v_int32x4(vdotq_s32(c.val, a.val, b.val))
870   Ветка препроцессора — #else
871     Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706098"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 876 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 876–883

```
878 Объявляет — uint32x4_t p0 = vmull_u16(vget_low_u16(a.val), vget_low_u16(b.val));
879 Объявляет — uint32x4_t p1 = vmull_u16(vget_high_u16(a.val), vget_high_u16(b.val));
880 Объявляет — uint64x2_t s0 = vaddl_u32(vget_low_u32(p0), vget_high_u32(p0));
881 Объявляет — uint64x2_t s1 = vaddl_u32(vget_low_u32(p1), vget_high_u32(p1));
882 Возвращает v_uint64x2(vaddq_u64(s0, s1))
```

<a id="sym-706099"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 884 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 884–885

```
885 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706100"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 887 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 887–892

```
889 Объявляет — int32x4_t prod = vmull_s16(vget_low_s16(a.val), vget_low_s16(b.val));
890 Записывает в prod значение vmlal_s16(prod, vget_high_s16(a.val), vget_high_s16(b.val))
891 Возвращает v_int64x2(vaddl_s32(vget_low_s32(prod), vget_high_s32(prod)))
```

<a id="sym-706101"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 893 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 893–894

```
894 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706102"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 898 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 898–899

```
899 Возвращает v_cvt_f64(v_dotprod_fast(a, b))
```

<a id="sym-706103"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 900 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 900–901

```
901 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706104"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 944 · function

```
v_float32x4 cv::v_sqrt(const v_float32x4 & x)
```

AST · строки 944–947

```
946 Возвращает v_float32x4(vsqrtq_f32(x.val))
```

<a id="sym-706105"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 949 · function

```
v_float32x4 cv::v_invsqrt(const v_float32x4 & x)
```

AST · строки 949–953

```
951 Объявляет — v_float32x4 one = v_setall_f32(1.0f);
952 Возвращает one / v_sqrt(x)
```

<a id="sym-706106"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 955 · function

```
v_float32x4 cv::v_sqrt(const v_float32x4 & x)
```

AST · строки 955–962

```
957 Объявляет — float32x4_t x1 = vmaxq_f32(x.val, vdupq_n_f32(FLT_MIN));
958 Объявляет — float32x4_t e = vrsqrteq_f32(x1);
959 Записывает в e значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(x1, e), e), e)
960 Записывает в e значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(x1, e), e), e)
961 Возвращает v_float32x4(vmulq_f32(x.val, e))
```

<a id="sym-706107"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 964 · function

```
v_float32x4 cv::v_invsqrt(const v_float32x4 & x)
```

AST · строки 964–970

```
966 Объявляет — float32x4_t e = vrsqrteq_f32(x.val);
967 Записывает в e значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(x.val, e), e), e)
968 Записывает в e значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(x.val, e), e), e)
969 Возвращает v_float32x4(e)
```

<a id="sym-706108"></a>

## cv::OPENCV_HAL_IMPL_NEON_ABS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 976 · function

```
cv::OPENCV_HAL_IMPL_NEON_ABS(v_uint8x16,v_int8x16,u8,s8)
```

Границы Ctags · строки 976–981

```
981 Возвращает v_float32x4(vabsq_f32(x.val))
```

<a id="sym-706109"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 999 · function

```
cv::operator ~(const v_float64x2 & a)
```

AST · строки 999–1002

```
1001 Возвращает v_float64x2(vreinterpretq_f64_s32(vmvnq_s32(vreinterpretq_s32_f64(a.val))))
```

<a id="sym-706110"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1004 · function

```
v_float64x2 cv::v_sqrt(const v_float64x2 & x)
```

AST · строки 1004–1007

```
1006 Возвращает v_float64x2(vsqrtq_f64(x.val))
```

<a id="sym-706111"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1009 · function

```
v_float64x2 cv::v_invsqrt(const v_float64x2 & x)
```

AST · строки 1009–1013

```
1011 Объявляет — v_float64x2 one = v_setall_f64(1.0f);
1012 Возвращает one / v_sqrt(x)
```

<a id="sym-706112"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1015 · function

```
v_float64x2 cv::v_abs(v_float64x2 x)
```

AST · строки 1015–1016

```
1016 Возвращает v_float64x2(vabsq_f64(x.val))
```

<a id="sym-706113"></a>

## cv::OPENCV_HAL_IMPL_NEON_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1027 · function

```
cv::OPENCV_HAL_IMPL_NEON_BIN_FUNC(v_uint8x16,v_min,vminq_u8)
```

Границы Ctags · строки 1027–1051

```
1049 Объявляет — int64x2_t vx = vreinterpretq_s64_u32(vdupq_n_u32(0xFFFFFFFF));
1050 Возвращает veorq_s64(a, vx)
```

<a id="sym-706114"></a>

## cv::vmvnq_u64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1052 · function

```
uint64x2_t cv::vmvnq_u64(uint64x2_t a)
```

AST · строки 1052–1056

```
1054 Объявляет — uint64x2_t vx = vreinterpretq_u64_u32(vdupq_n_u32(0xFFFFFFFF));
1055 Возвращает veorq_u64(a, vx)
```

<a id="sym-706115"></a>

## cv::OPENCV_HAL_IMPL_NEON_INT_CMP_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1072 · function

```
cv::OPENCV_HAL_IMPL_NEON_INT_CMP_OP(v_uint8x16,OPENCV_HAL_NOP,u8,u8)
```

Границы Ctags · строки 1072–1086

```
1086 Возвращает v_float32x4(vreinterpretq_f32_u32(vceqq_f32(a.val, a.val)))
```

<a id="sym-706116"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1088 · function

```
v_float64x2 cv::v_not_nan(const v_float64x2 & a)
```

AST · строки 1088–1089

```
1089 Возвращает v_float64x2(vreinterpretq_f64_u64(vceqq_f64(a.val, a.val)))
```

<a id="sym-706117"></a>

## cv::OPENCV_HAL_IMPL_NEON_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1092 · function

```
cv::OPENCV_HAL_IMPL_NEON_BIN_FUNC(v_uint8x16,v_add_wrap,vaddq_u8)
```

Границы Ctags · строки 1092–1115

```
1115 Возвращает v_int8x16(vqabsq_s8(vqsubq_s8(a.val, b.val)))
```

<a id="sym-706118"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1116 · function

```
v_int16x8 cv::v_absdiffs(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1116–1117

```
1117 Возвращает v_int16x8(vqabsq_s16(vqsubq_s16(a.val, b.val)))
```

<a id="sym-706119"></a>

## cv::OPENCV_HAL_IMPL_NEON_BIN_FUNC2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1125 · function

```
cv::OPENCV_HAL_IMPL_NEON_BIN_FUNC2(v_int8x16,v_uint8x16,vreinterpretq_u8_s8,v_absdiff,vabdq_s8)
```

Границы Ctags · строки 1125–1133

```
1131 Объявляет — v_float32x4 x(vmlaq_f32(vmulq_f32(a.val, a.val), b.val, b.val));
1132 Возвращает v_sqrt(x)
```

<a id="sym-706120"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1135 · function

```
v_float32x4 cv::v_sqr_magnitude(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1135–1138

```
1137 Возвращает v_float32x4(vmlaq_f32(vmulq_f32(a.val, a.val), b.val, b.val))
```

<a id="sym-706121"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1140 · function

```
v_float32x4 cv::v_fma(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

AST · строки 1140–1149

```
1142 Ветка препроцессора — #if CV_SIMD128_64F
1145   Возвращает v_float32x4(vfmaq_f32(c.val, a.val, b.val))
1146   Ветка препроцессора — #else
1147     Возвращает v_float32x4(vmlaq_f32(c.val, a.val, b.val))
```

<a id="sym-706122"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1151 · function

```
v_int32x4 cv::v_fma(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

AST · строки 1151–1154

```
1153 Возвращает v_int32x4(vmlaq_s32(c.val, a.val, b.val))
```

<a id="sym-706123"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1156 · function

```
v_float32x4 cv::v_muladd(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1159

```
1158 Возвращает v_fma(a, b, c)
```

<a id="sym-706124"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1161 · function

```
v_int32x4 cv::v_muladd(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1164

```
1163 Возвращает v_fma(a, b, c)
```

<a id="sym-706125"></a>

## cv::v_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1167 · function

```
v_float64x2 cv::v_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1167–1171

```
1169 Объявляет — v_float64x2 x(vaddq_f64(vmulq_f64(a.val, a.val), vmulq_f64(b.val, b.val)));
1170 Возвращает v_sqrt(x)
```

<a id="sym-706126"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1173 · function

```
v_float64x2 cv::v_sqr_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1173–1176

```
1175 Возвращает v_float64x2(vaddq_f64(vmulq_f64(a.val, a.val), vmulq_f64(b.val, b.val)))
```

<a id="sym-706127"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1178 · function

```
v_float64x2 cv::v_fma(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_HAL_INTRIN_NEON_HPP
#if CV_SIMD128_64F
```

AST · строки 1178–1181

```
1180 Возвращает v_float64x2(vfmaq_f64(c.val, a.val, b.val))
```

<a id="sym-706128"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1183 · function

```
v_float64x2 cv::v_muladd(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1186

```
1185 Возвращает v_fma(a, b, c)
```

<a id="sym-706129"></a>

## cv::OPENCV_HAL_IMPL_NEON_SHIFT_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1202 · function

```
cv::OPENCV_HAL_IMPL_NEON_SHIFT_OP(v_uint8x16,u8,schar,s8)
```

Границы Ctags · строки 1202–1297

```
1289 Ветка препроцессора — #if CV_NEON_AARCH64
1290   Объявляет — uint16_t t0 = vaddlvq_u8(a.val);
1291   Возвращает t0
1292   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1293     Объявляет — uint32x4_t t0 = vpaddlq_u16(vpaddlq_u8(a.val));
1294     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1295     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706130"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1298 · function

```
int cv::v_reduce_sum(const v_int8x16 & a)
```

AST · строки 1298–1308

```
1300 Ветка препроцессора — #if CV_NEON_AARCH64
1301   Объявляет — int16_t t0 = vaddlvq_s8(a.val);
1302   Возвращает t0
1303   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1304     Объявляет — int32x4_t t0 = vpaddlq_s16(vpaddlq_s8(a.val));
1305     Объявляет — int32x2_t t1 = vpadd_s32(vget_low_s32(t0), vget_high_s32(t0));
1306     Возвращает vget_lane_s32(vpadd_s32(t1, t1), 0)
```

<a id="sym-706131"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1309 · function

```
unsigned cv::v_reduce_sum(const v_uint16x8 & a)
```

AST · строки 1309–1319

```
1311 Ветка препроцессора — #if CV_NEON_AARCH64
1312   Объявляет — uint32_t t0 = vaddlvq_u16(a.val);
1313   Возвращает t0
1314   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1315     Объявляет — uint32x4_t t0 = vpaddlq_u16(a.val);
1316     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1317     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706132"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1320 · function

```
int cv::v_reduce_sum(const v_int16x8 & a)
```

AST · строки 1320–1330

```
1322 Ветка препроцессора — #if CV_NEON_AARCH64
1323   Объявляет — int32_t t0 = vaddlvq_s16(a.val);
1324   Возвращает t0
1325   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1326     Объявляет — int32x4_t t0 = vpaddlq_s16(a.val);
1327     Объявляет — int32x2_t t1 = vpadd_s32(vget_low_s32(t0), vget_high_s32(t0));
1328     Возвращает vget_lane_s32(vpadd_s32(t1, t1), 0)
```

<a id="sym-706133"></a>

## cv::OPENCV_HAL_IMPL_NEON_REDUCE_OP_16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1349 · function

```
cv::OPENCV_HAL_IMPL_NEON_REDUCE_OP_16(v_uint8x16,uint8x8,uchar,max,max,u8)
```

Границы Ctags · строки 1349–1407

```
1402 Ветка препроцессора — #if CV_NEON_AARCH64
1403   Возвращает vaddvq_u64(a.val)
1404   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1405     Возвращает vget_lane_u64(vadd_u64(vget_low_u64(a.val), vget_high_u64(a.val)),0)
```

<a id="sym-706134"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1408 · function

```
int64 cv::v_reduce_sum(const v_int64x2 & a)
```

AST · строки 1408–1415

```
1410 Ветка препроцессора — #if CV_NEON_AARCH64
1411   Возвращает vaddvq_s64(a.val)
1412   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1413     Возвращает vget_lane_s64(vadd_s64(vget_low_s64(a.val), vget_high_s64(a.val)),0)
```

<a id="sym-706135"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1417 · function

```
double cv::v_reduce_sum(const v_float64x2 & a)
```

Возвращает результат vaddvq_f64 с аргументами a.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1417–1420

```
1419 Возвращает vaddvq_f64(a.val)
```

<a id="sym-706136"></a>

## cv::v_reduce_sum4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1423 · function

```
v_float32x4 cv::v_reduce_sum4(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,const v_float32x4 & d)
```

AST · строки 1423–1442

```
1426 Ветка препроцессора — #if CV_NEON_AARCH64
1427   Объявляет — float32x4_t ab = vpaddq_f32(a.val, b.val);
1428   Объявляет — float32x4_t cd = vpaddq_f32(c.val, d.val);
1429   Возвращает v_float32x4(vpaddq_f32(ab, cd))
1430   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1431     Объявляет — float32x4x2_t ab = vtrnq_f32(a.val, b.val);
1432     Объявляет — float32x4x2_t cd = vtrnq_f32(c.val, d.val);
1434     Объявляет — float32x4_t u0 = vaddq_f32(ab.val[0], ab.val[1]);
1435     Объявляет — float32x4_t u1 = vaddq_f32(cd.val[0], cd.val[1]);
1437     Объявляет — float32x4_t v0 = vcombine_f32(vget_low_f32(u0), vget_low_f32(u1));
1438     Объявляет — float32x4_t v1 = vcombine_f32(vget_high_f32(u0), vget_high_f32(u1));
1440     Возвращает v_float32x4(vaddq_f32(v0, v1))
```

<a id="sym-706137"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1444 · function

```
unsigned cv::v_reduce_sad(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 1444–1455

```
1446 Ветка препроцессора — #if CV_NEON_AARCH64
1447   Объявляет — uint8x16_t t0 = vabdq_u8(a.val, b.val);
1448   Объявляет — uint16_t t1 = vaddlvq_u8(t0);
1449   Возвращает t1
1450   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1451     Объявляет — uint32x4_t t0 = vpaddlq_u16(vpaddlq_u8(vabdq_u8(a.val, b.val)));
1452     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1453     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706138"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1456 · function

```
unsigned cv::v_reduce_sad(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1456–1467

```
1458 Ветка препроцессора — #if CV_NEON_AARCH64
1459   Объявляет — uint8x16_t t0 = vreinterpretq_u8_s8(vabdq_s8(a.val, b.val));
1460   Объявляет — uint16_t t1 = vaddlvq_u8(t0);
1461   Возвращает t1
1462   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1463     Объявляет — uint32x4_t t0 = vpaddlq_u16(vpaddlq_u8(vreinterpretq_u8_s8(vabdq_s8(a.val, b.val))));
1464     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1465     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706139"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1468 · function

```
unsigned cv::v_reduce_sad(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1468–1479

```
1470 Ветка препроцессора — #if CV_NEON_AARCH64
1471   Объявляет — uint16x8_t t0 = vabdq_u16(a.val, b.val);
1472   Объявляет — uint32_t t1 = vaddlvq_u16(t0);
1473   Возвращает t1
1474   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1475     Объявляет — uint32x4_t t0 = vpaddlq_u16(vabdq_u16(a.val, b.val));
1476     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1477     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706140"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1480 · function

```
unsigned cv::v_reduce_sad(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1480–1491

```
1482 Ветка препроцессора — #if CV_NEON_AARCH64
1483   Объявляет — uint16x8_t t0 = vreinterpretq_u16_s16(vabdq_s16(a.val, b.val));
1484   Объявляет — uint32_t t1 = vaddlvq_u16(t0);
1485   Возвращает t1
1486   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1487     Объявляет — uint32x4_t t0 = vpaddlq_u16(vreinterpretq_u16_s16(vabdq_s16(a.val, b.val)));
1488     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1489     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706141"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1492 · function

```
unsigned cv::v_reduce_sad(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1492–1503

```
1494 Ветка препроцессора — #if CV_NEON_AARCH64
1495   Объявляет — uint32x4_t t0 = vabdq_u32(a.val, b.val);
1496   Объявляет — uint32_t t1 = vaddvq_u32(t0);
1497   Возвращает t1
1498   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1499     Объявляет — uint32x4_t t0 = vabdq_u32(a.val, b.val);
1500     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1501     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706142"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1504 · function

```
unsigned cv::v_reduce_sad(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1504–1515

```
1506 Ветка препроцессора — #if CV_NEON_AARCH64
1507   Объявляет — uint32x4_t t0 = vreinterpretq_u32_s32(vabdq_s32(a.val, b.val));
1508   Объявляет — uint32_t t1 = vaddvq_u32(t0);
1509   Возвращает t1
1510   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1511     Объявляет — uint32x4_t t0 = vreinterpretq_u32_s32(vabdq_s32(a.val, b.val));
1512     Объявляет — uint32x2_t t1 = vpadd_u32(vget_low_u32(t0), vget_high_u32(t0));
1513     Возвращает vget_lane_u32(vpadd_u32(t1, t1), 0)
```

<a id="sym-706143"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1516 · function

```
float cv::v_reduce_sad(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1516–1526

```
1518 Ветка препроцессора — #if CV_NEON_AARCH64
1519   Объявляет — float32x4_t t0 = vabdq_f32(a.val, b.val);
1520   Возвращает vaddvq_f32(t0)
1521   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1522     Объявляет — float32x4_t t0 = vabdq_f32(a.val, b.val);
1523     Объявляет — float32x2_t t1 = vpadd_f32(vget_low_f32(t0), vget_high_f32(t0));
1524     Возвращает vget_lane_f32(vpadd_f32(t1, t1), 0)
```

<a id="sym-706144"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1528 · function

```
v_uint8x16 cv::v_popcount(const v_uint8x16 & a)
```

AST · строки 1528–1529

```
1529 Возвращает v_uint8x16(vcntq_u8(a.val))
```

<a id="sym-706145"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1530 · function

```
v_uint8x16 cv::v_popcount(const v_int8x16 & a)
```

AST · строки 1530–1531

```
1531 Возвращает v_uint8x16(vcntq_u8(vreinterpretq_u8_s8(a.val)))
```

<a id="sym-706146"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1532 · function

```
v_uint16x8 cv::v_popcount(const v_uint16x8 & a)
```

AST · строки 1532–1533

```
1533 Возвращает v_uint16x8(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u16(a.val))))
```

<a id="sym-706147"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1534 · function

```
v_uint16x8 cv::v_popcount(const v_int16x8 & a)
```

AST · строки 1534–1535

```
1535 Возвращает v_uint16x8(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_s16(a.val))))
```

<a id="sym-706148"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1536 · function

```
v_uint32x4 cv::v_popcount(const v_uint32x4 & a)
```

AST · строки 1536–1537

```
1537 Возвращает v_uint32x4(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(a.val)))))
```

<a id="sym-706149"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1538 · function

```
v_uint32x4 cv::v_popcount(const v_int32x4 & a)
```

AST · строки 1538–1539

```
1539 Возвращает v_uint32x4(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_s32(a.val)))))
```

<a id="sym-706150"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1540 · function

```
v_uint64x2 cv::v_popcount(const v_uint64x2 & a)
```

AST · строки 1540–1541

```
1541 Возвращает v_uint64x2(vpaddlq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u64(a.val))))))
```

<a id="sym-706151"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1542 · function

```
v_uint64x2 cv::v_popcount(const v_int64x2 & a)
```

AST · строки 1542–1543

```
1543 Возвращает v_uint64x2(vpaddlq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_s64(a.val))))))
```

<a id="sym-706152"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1545 · function

```
int cv::v_signmask(const v_uint8x16 & a)
```

AST · строки 1545–1560

```
1547 Ветка препроцессора — #if CV_NEON_AARCH64
1548   Объявляет — const int8x16_t signPosition = {0,1,2,3,4,5,6,7,0,1,2,3,4,5,6,7};
1549   Объявляет — const uint8x16_t byteOrder = {0,8,1,9,2,10,3,11,4,12,5,13,6,14,7,15};
1550   Объявляет — uint8x16_t v0 = vshlq_u8(vshrq_n_u8(a.val, 7), signPosition);
1551   Объявляет — uint8x16_t v1 = vqtbl1q_u8(v0, byteOrder);
1552   Объявляет — uint32_t t0 = vaddlvq_u16(vreinterpretq_u16_u8(v1));
1553   Возвращает t0
1554   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1555     Объявляет — int8x8_t m0 = vcreate_s8(CV_BIG_UINT(0x0706050403020100));
1556     Объявляет — uint8x16_t v0 = vshlq_u8(vshrq_n_u8(a.val, 7), vcombine_s8(m0, m0));
1557     Объявляет — uint64x2_t v1 = vpaddlq_u32(vpaddlq_u16(vpaddlq_u8(v0)));
1558     Возвращает (int)vgetq_lane_u64(v1, 0) + ((int)vgetq_lane_u64(v1, 1) << 8)
```

<a id="sym-706153"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1562 · function

```
int cv::v_signmask(const v_int8x16 & a)
```

AST · строки 1562–1563

```
1563 Возвращает v_signmask(v_reinterpret_as_u8(a))
```

<a id="sym-706154"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1565 · function

```
int cv::v_signmask(const v_uint16x8 & a)
```

AST · строки 1565–1578

```
1567 Ветка препроцессора — #if CV_NEON_AARCH64
1568   Объявляет — const int16x8_t signPosition = {0,1,2,3,4,5,6,7};
1569   Объявляет — uint16x8_t v0 = vshlq_u16(vshrq_n_u16(a.val, 15), signPosition);
1570   Объявляет — uint32_t t0 = vaddlvq_u16(v0);
1571   Возвращает t0
1572   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1573     Объявляет — int16x4_t m0 = vcreate_s16(CV_BIG_UINT(0x0003000200010000));
1574     Объявляет — uint16x8_t v0 = vshlq_u16(vshrq_n_u16(a.val, 15), vcombine_s16(m0, m0));
1575     Объявляет — uint64x2_t v1 = vpaddlq_u32(vpaddlq_u16(v0));
1576     Возвращает (int)vgetq_lane_u64(v1, 0) + ((int)vgetq_lane_u64(v1, 1) << 4)
```

<a id="sym-706155"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1579 · function

```
int cv::v_signmask(const v_int16x8 & a)
```

AST · строки 1579–1580

```
1580 Возвращает v_signmask(v_reinterpret_as_u16(a))
```

<a id="sym-706156"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1582 · function

```
int cv::v_signmask(const v_uint32x4 & a)
```

AST · строки 1582–1595

```
1584 Ветка препроцессора — #if CV_NEON_AARCH64
1585   Объявляет — const int32x4_t signPosition = {0,1,2,3};
1586   Объявляет — uint32x4_t v0 = vshlq_u32(vshrq_n_u32(a.val, 31), signPosition);
1587   Объявляет — uint32_t t0 = vaddvq_u32(v0);
1588   Возвращает t0
1589   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1590     Объявляет — int32x2_t m0 = vcreate_s32(CV_BIG_UINT(0x0000000100000000));
1591     Объявляет — uint32x4_t v0 = vshlq_u32(vshrq_n_u32(a.val, 31), vcombine_s32(m0, m0));
1592     Объявляет — uint64x2_t v1 = vpaddlq_u32(v0);
1593     Возвращает (int)vgetq_lane_u64(v1, 0) + ((int)vgetq_lane_u64(v1, 1) << 2)
```

<a id="sym-706157"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1596 · function

```
int cv::v_signmask(const v_int32x4 & a)
```

AST · строки 1596–1597

```
1597 Возвращает v_signmask(v_reinterpret_as_u32(a))
```

<a id="sym-706158"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1598 · function

```
int cv::v_signmask(const v_float32x4 & a)
```

AST · строки 1598–1599

```
1599 Возвращает v_signmask(v_reinterpret_as_u32(a))
```

<a id="sym-706159"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1600 · function

```
int cv::v_signmask(const v_uint64x2 & a)
```

AST · строки 1600–1612

```
1602 Ветка препроцессора — #if CV_NEON_AARCH64
1603   Объявляет — const int64x2_t signPosition = {0,1};
1604   Объявляет — uint64x2_t v0 = vshlq_u64(vshrq_n_u64(a.val, 63), signPosition);
1605   Объявляет — uint64_t t0 = vaddvq_u64(v0);
1606   Возвращает t0
1607   Ветка препроцессора — #else // #if CV_NEON_AARCH64
1608     Объявляет — int64x1_t m0 = vdup_n_s64(0);
1609     Объявляет — uint64x2_t v0 = vshlq_u64(vshrq_n_u64(a.val, 63), vcombine_s64(m0, m0));
1610     Возвращает (int)vgetq_lane_u64(v0, 0) + ((int)vgetq_lane_u64(v0, 1) << 1)
```

<a id="sym-706160"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1613 · function

```
int cv::v_signmask(const v_int64x2 & a)
```

AST · строки 1613–1614

```
1614 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-706161"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1616 · function

```
int cv::v_signmask(const v_float64x2 & a)
```

AST · строки 1616–1617

```
1617 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-706162"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1620 · function

```
int cv::v_scan_forward(const v_int8x16 & a)
```

AST · строки 1620–1620

```
1620 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706163"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1621 · function

```
int cv::v_scan_forward(const v_uint8x16 & a)
```

AST · строки 1621–1621

```
1621 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706164"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1622 · function

```
int cv::v_scan_forward(const v_int16x8 & a)
```

AST · строки 1622–1622

```
1622 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706165"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1623 · function

```
int cv::v_scan_forward(const v_uint16x8 & a)
```

AST · строки 1623–1623

```
1623 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706166"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1624 · function

```
int cv::v_scan_forward(const v_int32x4 & a)
```

AST · строки 1624–1624

```
1624 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706167"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1625 · function

```
int cv::v_scan_forward(const v_uint32x4 & a)
```

AST · строки 1625–1625

```
1625 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706168"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1626 · function

```
int cv::v_scan_forward(const v_float32x4 & a)
```

AST · строки 1626–1626

```
1626 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706169"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1627 · function

```
int cv::v_scan_forward(const v_int64x2 & a)
```

AST · строки 1627–1627

```
1627 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706170"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1628 · function

```
int cv::v_scan_forward(const v_uint64x2 & a)
```

AST · строки 1628–1628

```
1628 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706171"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1630 · function

```
int cv::v_scan_forward(const v_float64x2 & a)
```

AST · строки 1630–1630

```
1630 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-706172"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1663 · function

```
cv::v_check_all(const v_uint64x2 & a)
```

AST · строки 1663–1667

```
1665 Объявляет — uint64x2_t v0 = vshrq_n_u64(a.val, 63);
1666 Возвращает (vgetq_lane_u64(v0, 0) & vgetq_lane_u64(v0, 1)) == 1
```

<a id="sym-706173"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1668 · function

```
bool cv::v_check_any(const v_uint64x2 & a)
```

AST · строки 1668–1672

```
1670 Объявляет — uint64x2_t v0 = vshrq_n_u64(a.val, 63);
1671 Возвращает (vgetq_lane_u64(v0, 0) | vgetq_lane_u64(v0, 1)) != 0
```

<a id="sym-706174"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1674 · function

```
bool cv::v_check_all(const v_int8x16 & a)
```

AST · строки 1674–1675

```
1675 Возвращает v_check_all(v_reinterpret_as_u8(a))
```

<a id="sym-706175"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1676 · function

```
bool cv::v_check_all(const v_int16x8 & a)
```

AST · строки 1676–1677

```
1677 Возвращает v_check_all(v_reinterpret_as_u16(a))
```

<a id="sym-706176"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1678 · function

```
bool cv::v_check_all(const v_int32x4 & a)
```

AST · строки 1678–1679

```
1679 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-706177"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1680 · function

```
bool cv::v_check_all(const v_float32x4 & a)
```

AST · строки 1680–1681

```
1681 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-706178"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1683 · function

```
bool cv::v_check_any(const v_int8x16 & a)
```

AST · строки 1683–1684

```
1684 Возвращает v_check_any(v_reinterpret_as_u8(a))
```

<a id="sym-706179"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1685 · function

```
bool cv::v_check_any(const v_int16x8 & a)
```

AST · строки 1685–1686

```
1686 Возвращает v_check_any(v_reinterpret_as_u16(a))
```

<a id="sym-706180"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1687 · function

```
bool cv::v_check_any(const v_int32x4 & a)
```

AST · строки 1687–1688

```
1688 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-706181"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1689 · function

```
bool cv::v_check_any(const v_float32x4 & a)
```

AST · строки 1689–1690

```
1690 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-706182"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1692 · function

```
bool cv::v_check_all(const v_int64x2 & a)
```

AST · строки 1692–1693

```
1693 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-706183"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1694 · function

```
bool cv::v_check_any(const v_int64x2 & a)
```

AST · строки 1694–1695

```
1695 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-706184"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1697 · function

```
bool cv::v_check_all(const v_float64x2 & a)
```

AST · строки 1697–1698

```
1698 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-706185"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1699 · function

```
bool cv::v_check_any(const v_float64x2 & a)
```

AST · строки 1699–1700

```
1700 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-706186"></a>

## cv::OPENCV_HAL_IMPL_NEON_SELECT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1709 · function

```
cv::OPENCV_HAL_IMPL_NEON_SELECT(v_uint8x16,u8,u8)
```

Границы Ctags с фрагментами · строки 1709–1773

```
1769 Операция — typedef unsigned int CV_DECL_ALIGNED(1)
1769 Операция — unaligned_uint
1770 Объявляет — uint8x8_t v0 = vcreate_u8(*(unaligned_uint*)ptr);
1771 Объявляет — uint16x4_t v1 = vget_low_u16(vmovl_u8(v0));
1772 Возвращает v_uint32x4(vmovl_u16(v1))
```

<a id="sym-706187"></a>

## cv::v_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1775 · function

```
v_int32x4 cv::v_load_expand_q(const schar * ptr)
```

AST с фрагментами · строки 1775–1781

```
1777 Операция — typedef unsigned int CV_DECL_ALIGNED(1)
1777 Операция — unaligned_uint
1778 Объявляет — int8x8_t v0 = vcreate_s8(*(unaligned_uint*)ptr);
1779 Объявляет — int16x4_t v1 = vget_low_s16(vmovl_s8(v0));
1780 Возвращает v_int32x4(vmovl_s16(v1))
```

<a id="sym-706188"></a>

## cv::OPENCV_HAL_IMPL_NEON_UNPACKS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1826 · function

```
cv::OPENCV_HAL_IMPL_NEON_UNPACKS(uint8x16,u8)
```

Границы Ctags · строки 1826–1841

```
1839 Объявляет — uint8x16_t vec = vrev64q_u8(a.val);
1840 Возвращает v_uint8x16(vextq_u8(vec, vec, 8))
```

<a id="sym-706189"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1843 · function

```
v_int8x16 cv::v_reverse(const v_int8x16 & a)
```

AST · строки 1843–1844

```
1844 Возвращает v_reinterpret_as_s8(v_reverse(v_reinterpret_as_u8(a)))
```

<a id="sym-706190"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1846 · function

```
v_uint16x8 cv::v_reverse(const v_uint16x8 & a)
```

AST · строки 1846–1850

```
1848 Объявляет — uint16x8_t vec = vrev64q_u16(a.val);
1849 Возвращает v_uint16x8(vextq_u16(vec, vec, 4))
```

<a id="sym-706191"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1852 · function

```
v_int16x8 cv::v_reverse(const v_int16x8 & a)
```

AST · строки 1852–1853

```
1853 Возвращает v_reinterpret_as_s16(v_reverse(v_reinterpret_as_u16(a)))
```

<a id="sym-706192"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1855 · function

```
v_uint32x4 cv::v_reverse(const v_uint32x4 & a)
```

AST · строки 1855–1859

```
1857 Объявляет — uint32x4_t vec = vrev64q_u32(a.val);
1858 Возвращает v_uint32x4(vextq_u32(vec, vec, 2))
```

<a id="sym-706193"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1861 · function

```
v_int32x4 cv::v_reverse(const v_int32x4 & a)
```

AST · строки 1861–1862

```
1862 Возвращает v_reinterpret_as_s32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-706194"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1864 · function

```
v_float32x4 cv::v_reverse(const v_float32x4 & a)
```

AST · строки 1864–1865

```
1865 Возвращает v_reinterpret_as_f32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-706195"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1867 · function

```
v_uint64x2 cv::v_reverse(const v_uint64x2 & a)
```

AST · строки 1867–1873

```
1869 Объявляет — uint64x2_t vec = a.val;
1870 Объявляет — uint64x1_t vec_lo = vget_low_u64(vec);
1871 Объявляет — uint64x1_t vec_hi = vget_high_u64(vec);
1872 Возвращает v_uint64x2(vcombine_u64(vec_hi, vec_lo))
```

<a id="sym-706196"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1875 · function

```
v_int64x2 cv::v_reverse(const v_int64x2 & a)
```

AST · строки 1875–1876

```
1876 Возвращает v_reinterpret_as_s64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-706197"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1879 · function

```
v_float64x2 cv::v_reverse(const v_float64x2 & a)
```

AST · строки 1879–1880

```
1880 Возвращает v_reinterpret_as_f64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-706198"></a>

## cv::OPENCV_HAL_IMPL_NEON_EXTRACT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1890 · function

```
cv::OPENCV_HAL_IMPL_NEON_EXTRACT(uint8x16,u8)
```

Границы Ctags · строки 1890–1945

```
1938 Объявляет — float32x4_t a_ = a.val;
1939 Объявляет — int32x4_t result;
1940 Операция — __asm__ ("fcvtns %0.4s, %1.4s" : "=w"(result) : "w"(a_) : /* No clobbers */)
1944 Возвращает v_int32x4(result)
```

<a id="sym-706199"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1956 · function

```
v_int32x4 cv::v_floor(const v_float32x4 & a)
```

AST · строки 1956–1961

```
1958 Объявляет — int32x4_t a1 = vcvtq_s32_f32(a.val);
1959 Объявляет — uint32x4_t mask = vcgtq_f32(vcvtq_f32_s32(a1), a.val);
1960 Возвращает v_int32x4(vaddq_s32(a1, vreinterpretq_s32_u32(mask)))
```

<a id="sym-706200"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1963 · function

```
v_int32x4 cv::v_ceil(const v_float32x4 & a)
```

AST · строки 1963–1968

```
1965 Объявляет — int32x4_t a1 = vcvtq_s32_f32(a.val);
1966 Объявляет — uint32x4_t mask = vcgtq_f32(a.val, vcvtq_f32_s32(a1));
1967 Возвращает v_int32x4(vsubq_s32(a1, vreinterpretq_s32_u32(mask)))
```

<a id="sym-706201"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1970 · function

```
v_int32x4 cv::v_trunc(const v_float32x4 & a)
```

AST · строки 1970–1971

```
1971 Возвращает v_int32x4(vcvtq_s32_f32(a.val))
```

<a id="sym-706202"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1974 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a)
```

AST · строки 1974–1978

```
1976 Объявляет — static const int32x2_t zero = vdup_n_s32(0);
1977 Возвращает v_int32x4(vcombine_s32(vmovn_s64(vcvtaq_s64_f64(a.val)), zero))
```

<a id="sym-706203"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1980 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1980–1983

```
1982 Возвращает v_int32x4(vcombine_s32(vmovn_s64(vcvtaq_s64_f64(a.val)), vmovn_s64(vcvtaq_s64_f64(b.val))))
```

<a id="sym-706204"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1985 · function

```
v_int32x4 cv::v_floor(const v_float64x2 & a)
```

AST · строки 1985–1992

```
1987 Объявляет — static const int32x2_t zero = vdup_n_s32(0);
1988 Объявляет — int64x2_t a1 = vcvtq_s64_f64(a.val);
1989 Объявляет — uint64x2_t mask = vcgtq_f64(vcvtq_f64_s64(a1), a.val);
1990 Записывает в a1 значение vaddq_s64(a1, vreinterpretq_s64_u64(mask))
1991 Возвращает v_int32x4(vcombine_s32(vmovn_s64(a1), zero))
```

<a id="sym-706205"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 1994 · function

```
v_int32x4 cv::v_ceil(const v_float64x2 & a)
```

AST · строки 1994–2001

```
1996 Объявляет — static const int32x2_t zero = vdup_n_s32(0);
1997 Объявляет — int64x2_t a1 = vcvtq_s64_f64(a.val);
1998 Объявляет — uint64x2_t mask = vcgtq_f64(a.val, vcvtq_f64_s64(a1));
1999 Записывает в a1 значение vsubq_s64(a1, vreinterpretq_s64_u64(mask))
2000 Возвращает v_int32x4(vcombine_s32(vmovn_s64(a1), zero))
```

<a id="sym-706206"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2003 · function

```
v_int32x4 cv::v_trunc(const v_float64x2 & a)
```

AST · строки 2003–2007

```
2005 Объявляет — static const int32x2_t zero = vdup_n_s32(0);
2006 Возвращает v_int32x4(vcombine_s32(vmovn_s64(vcvtaq_s64_f64(a.val)), zero))
```

<a id="sym-706207"></a>

## cv::OPENCV_HAL_IMPL_NEON_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2037 · function

```
cv::OPENCV_HAL_IMPL_NEON_TRANSPOSE4x4(uint32x4,u)
```

Границы Ctags · строки 2037–2214

```
2213 Возвращает v_float32x4(vcvtq_f32_s32(a.val))
```

<a id="sym-706208"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2217 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a)
```

AST · строки 2217–2221

```
2219 Объявляет — float32x2_t zero = vdup_n_f32(0.0f);
2220 Возвращает v_float32x4(vcombine_f32(vcvt_f32_f64(a.val), zero))
```

<a id="sym-706209"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2223 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 2223–2226

```
2225 Возвращает v_float32x4(vcombine_f32(vcvt_f32_f64(a.val), vcvt_f32_f64(b.val)))
```

<a id="sym-706210"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2228 · function

```
v_float64x2 cv::v_cvt_f64(const v_int32x4 & a)
```

AST · строки 2228–2231

```
2230 Возвращает v_float64x2(vcvt_f64_f32(vcvt_f32_s32(vget_low_s32(a.val))))
```

<a id="sym-706211"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2233 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_int32x4 & a)
```

AST · строки 2233–2236

```
2235 Возвращает v_float64x2(vcvt_f64_f32(vcvt_f32_s32(vget_high_s32(a.val))))
```

<a id="sym-706212"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2238 · function

```
v_float64x2 cv::v_cvt_f64(const v_float32x4 & a)
```

AST · строки 2238–2241

```
2240 Возвращает v_float64x2(vcvt_f64_f32(vget_low_f32(a.val)))
```

<a id="sym-706213"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2243 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_float32x4 & a)
```

AST · строки 2243–2246

```
2245 Возвращает v_float64x2(vcvt_f64_f32(vget_high_f32(a.val)))
```

<a id="sym-706214"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2248 · function

```
v_float64x2 cv::v_cvt_f64(const v_int64x2 & a)
```

AST · строки 2248–2249

```
2249 Возвращает v_float64x2(vcvtq_f64_s64(a.val))
```

<a id="sym-706215"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2255 · function

```
v_int8x16 cv::v_lut(const schar * tab,const int * idx)
```

AST с фрагментами · строки 2255–2277

```
2257 Объявляет — schar CV_DECL_ALIGNED(32)
2257 Записывает в elems[16] значение { tab[idx[ 0]], tab[idx[ 1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[ 8]], tab[idx[ 9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]] }
2276 Возвращает v_int8x16(vld1q_s8(elems))
```

<a id="sym-706216"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2278 · function

```
v_int8x16 cv::v_lut_pairs(const schar * tab,const int * idx)
```

AST с фрагментами · строки 2278–2300

```
2280 Объявляет — schar CV_DECL_ALIGNED(32)
2280 Записывает в elems[16] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1], tab[idx[4]], tab[idx[4] + 1], tab[idx[5]], tab[idx[5] + 1], tab[idx[6]], tab[idx[6] + 1], tab[idx[7]], tab[idx[7] + 1] }
2299 Возвращает v_int8x16(vld1q_s8(elems))
```

<a id="sym-706217"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2301 · function

```
v_int8x16 cv::v_lut_quads(const schar * tab,const int * idx)
```

AST с фрагментами · строки 2301–2323

```
2303 Объявляет — schar CV_DECL_ALIGNED(32)
2303 Записывает в elems[16] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[0] + 2], tab[idx[0] + 3], tab[idx[1]], tab[idx[1] + 1], tab[idx[1] + 2], tab[idx[1] + 3], tab[idx[2]], tab[idx[2] + 1], tab[idx[2] + 2], tab[idx[2] + 3], tab[idx[3]], tab[idx[3] + 1], tab[idx[3] + 2], tab[idx[3] + 3] }
2322 Возвращает v_int8x16(vld1q_s8(elems))
```

<a id="sym-706218"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2324 · function

```
v_uint8x16 cv::v_lut(const uchar * tab,const int * idx)
```

AST · строки 2324–2324

```
2324 Возвращает v_reinterpret_as_u8(v_lut((schar*)tab, idx))
```

<a id="sym-706219"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2325 · function

```
v_uint8x16 cv::v_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 2325–2325

```
2325 Возвращает v_reinterpret_as_u8(v_lut_pairs((schar*)tab, idx))
```

<a id="sym-706220"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2326 · function

```
v_uint8x16 cv::v_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 2326–2326

```
2326 Возвращает v_reinterpret_as_u8(v_lut_quads((schar*)tab, idx))
```

<a id="sym-706221"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2328 · function

```
v_int16x8 cv::v_lut(const short * tab,const int * idx)
```

AST с фрагментами · строки 2328–2342

```
2330 Объявляет — short CV_DECL_ALIGNED(32)
2330 Записывает в elems[8] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]] }
2341 Возвращает v_int16x8(vld1q_s16(elems))
```

<a id="sym-706222"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2343 · function

```
v_int16x8 cv::v_lut_pairs(const short * tab,const int * idx)
```

AST с фрагментами · строки 2343–2357

```
2345 Объявляет — short CV_DECL_ALIGNED(32)
2345 Записывает в elems[8] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1] }
2356 Возвращает v_int16x8(vld1q_s16(elems))
```

<a id="sym-706223"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2358 · function

```
v_int16x8 cv::v_lut_quads(const short * tab,const int * idx)
```

AST · строки 2358–2361

```
2360 Возвращает v_int16x8(vcombine_s16(vld1_s16(tab + idx[0]), vld1_s16(tab + idx[1])))
```

<a id="sym-706224"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2362 · function

```
v_uint16x8 cv::v_lut(const ushort * tab,const int * idx)
```

AST · строки 2362–2362

```
2362 Возвращает v_reinterpret_as_u16(v_lut((short*)tab, idx))
```

<a id="sym-706225"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2363 · function

```
v_uint16x8 cv::v_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 2363–2363

```
2363 Возвращает v_reinterpret_as_u16(v_lut_pairs((short*)tab, idx))
```

<a id="sym-706226"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2364 · function

```
v_uint16x8 cv::v_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 2364–2364

```
2364 Возвращает v_reinterpret_as_u16(v_lut_quads((short*)tab, idx))
```

<a id="sym-706227"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2366 · function

```
v_int32x4 cv::v_lut(const int * tab,const int * idx)
```

AST с фрагментами · строки 2366–2376

```
2368 Объявляет — int CV_DECL_ALIGNED(32)
2368 Записывает в elems[4] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] }
2375 Возвращает v_int32x4(vld1q_s32(elems))
```

<a id="sym-706228"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2377 · function

```
v_int32x4 cv::v_lut_pairs(const int * tab,const int * idx)
```

AST · строки 2377–2380

```
2379 Возвращает v_int32x4(vcombine_s32(vld1_s32(tab + idx[0]), vld1_s32(tab + idx[1])))
```

<a id="sym-706229"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2381 · function

```
v_int32x4 cv::v_lut_quads(const int * tab,const int * idx)
```

AST · строки 2381–2384

```
2383 Возвращает v_int32x4(vld1q_s32(tab + idx[0]))
```

<a id="sym-706230"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2385 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const int * idx)
```

AST · строки 2385–2385

```
2385 Возвращает v_reinterpret_as_u32(v_lut((int*)tab, idx))
```

<a id="sym-706231"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2386 · function

```
v_uint32x4 cv::v_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 2386–2386

```
2386 Возвращает v_reinterpret_as_u32(v_lut_pairs((int*)tab, idx))
```

<a id="sym-706232"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2387 · function

```
v_uint32x4 cv::v_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 2387–2387

```
2387 Возвращает v_reinterpret_as_u32(v_lut_quads((int*)tab, idx))
```

<a id="sym-706233"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2389 · function

```
v_int64x2 cv::v_lut(const int64_t * tab,const int * idx)
```

AST · строки 2389–2392

```
2391 Возвращает v_int64x2(vcombine_s64(vcreate_s64(tab[idx[0]]), vcreate_s64(tab[idx[1]])))
```

<a id="sym-706234"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2393 · function

```
v_int64x2 cv::v_lut_pairs(const int64_t * tab,const int * idx)
```

AST · строки 2393–2396

```
2395 Возвращает v_int64x2(vld1q_s64(tab + idx[0]))
```

<a id="sym-706235"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2397 · function

```
v_uint64x2 cv::v_lut(const uint64_t * tab,const int * idx)
```

AST · строки 2397–2397

```
2397 Возвращает v_reinterpret_as_u64(v_lut((const int64_t *)tab, idx))
```

<a id="sym-706236"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2398 · function

```
v_uint64x2 cv::v_lut_pairs(const uint64_t * tab,const int * idx)
```

AST · строки 2398–2398

```
2398 Возвращает v_reinterpret_as_u64(v_lut_pairs((const int64_t *)tab, idx))
```

<a id="sym-706237"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2400 · function

```
v_float32x4 cv::v_lut(const float * tab,const int * idx)
```

AST с фрагментами · строки 2400–2410

```
2402 Объявляет — float CV_DECL_ALIGNED(32)
2402 Записывает в elems[4] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] }
2409 Возвращает v_float32x4(vld1q_f32(elems))
```

<a id="sym-706238"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2411 · function

```
v_float32x4 cv::v_lut_pairs(const float * tab,const int * idx)
```

AST с фрагментами · строки 2411–2421

```
2413 Операция — typedef uint64 CV_DECL_ALIGNED(1)
2413 Операция — unaligned_uint64
2415 Объявляет — uint64 CV_DECL_ALIGNED(32)
2415 Записывает в elems[2] значение { *(unaligned_uint64*)(tab + idx[0]), *(unaligned_uint64*)(tab + idx[1]) }
2420 Возвращает v_float32x4(vreinterpretq_f32_u64(vld1q_u64(elems)))
```

<a id="sym-706239"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2422 · function

```
v_float32x4 cv::v_lut_quads(const float * tab,const int * idx)
```

AST · строки 2422–2425

```
2424 Возвращает v_float32x4(vld1q_f32(tab + idx[0]))
```

<a id="sym-706240"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2427 · function

```
v_int32x4 cv::v_lut(const int * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 2427–2437

```
2429 Объявляет — int CV_DECL_ALIGNED(32)
2429 Записывает в elems[4] значение { tab[vgetq_lane_s32(idxvec.val, 0)], tab[vgetq_lane_s32(idxvec.val, 1)], tab[vgetq_lane_s32(idxvec.val, 2)], tab[vgetq_lane_s32(idxvec.val, 3)] }
2436 Возвращает v_int32x4(vld1q_s32(elems))
```

<a id="sym-706241"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2439 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 2439–2449

```
2441 Объявляет — unsigned CV_DECL_ALIGNED(32)
2441 Записывает в elems[4] значение { tab[vgetq_lane_s32(idxvec.val, 0)], tab[vgetq_lane_s32(idxvec.val, 1)], tab[vgetq_lane_s32(idxvec.val, 2)], tab[vgetq_lane_s32(idxvec.val, 3)] }
2448 Возвращает v_uint32x4(vld1q_u32(elems))
```

<a id="sym-706242"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2451 · function

```
v_float32x4 cv::v_lut(const float * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 2451–2461

```
2453 Объявляет — float CV_DECL_ALIGNED(32)
2453 Записывает в elems[4] значение { tab[vgetq_lane_s32(idxvec.val, 0)], tab[vgetq_lane_s32(idxvec.val, 1)], tab[vgetq_lane_s32(idxvec.val, 2)], tab[vgetq_lane_s32(idxvec.val, 3)] }
2460 Возвращает v_float32x4(vld1q_f32(elems))
```

<a id="sym-706243"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2463 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x4 & idxvec,v_float32x4 & x,v_float32x4 & y)
```

AST с фрагментами · строки 2463–2479

```
2474 Объявляет — int CV_DECL_ALIGNED(32)
2474 Операция — idx[4]
2475 Вызывает v_store_aligned(idx, idxvec)
2477 Записывает в x значение v_float32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
2478 Записывает в y значение v_float32x4(tab[idx[0]+1], tab[idx[1]+1], tab[idx[2]+1], tab[idx[3]+1])
```

<a id="sym-706244"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2481 · function

```
v_int8x16 cv::v_interleave_pairs(const v_int8x16 & vec)
```

AST · строки 2481–2484

```
2483 Возвращает v_int8x16(vcombine_s8(vtbl1_s8(vget_low_s8(vec.val), vcreate_s8(0x0705060403010200)), vtbl1_s8(vget_high_s8(vec.val), vcreate_s8(0x0705060403010200))))
```

<a id="sym-706245"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2485 · function

```
v_uint8x16 cv::v_interleave_pairs(const v_uint8x16 & vec)
```

AST · строки 2485–2485

```
2485 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-706246"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2486 · function

```
v_int8x16 cv::v_interleave_quads(const v_int8x16 & vec)
```

AST · строки 2486–2489

```
2488 Возвращает v_int8x16(vcombine_s8(vtbl1_s8(vget_low_s8(vec.val), vcreate_s8(0x0703060205010400)), vtbl1_s8(vget_high_s8(vec.val), vcreate_s8(0x0703060205010400))))
```

<a id="sym-706247"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2490 · function

```
v_uint8x16 cv::v_interleave_quads(const v_uint8x16 & vec)
```

AST · строки 2490–2490

```
2490 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-706248"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2492 · function

```
v_int16x8 cv::v_interleave_pairs(const v_int16x8 & vec)
```

AST · строки 2492–2495

```
2494 Возвращает v_int16x8(vreinterpretq_s16_s8(vcombine_s8(vtbl1_s8(vget_low_s8(vreinterpretq_s8_s16(vec.val)), vcreate_s8(0x0706030205040100)), vtbl1_s8(vget_high_s8(vreinterpretq_s8_s16(vec.val)), vcreate_s8(0x0706030205040100)))))
```

<a id="sym-706249"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2496 · function

```
v_uint16x8 cv::v_interleave_pairs(const v_uint16x8 & vec)
```

AST · строки 2496–2496

```
2496 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-706250"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2497 · function

```
v_int16x8 cv::v_interleave_quads(const v_int16x8 & vec)
```

AST · строки 2497–2501

```
2499 Объявляет — int16x4x2_t res = vzip_s16(vget_low_s16(vec.val), vget_high_s16(vec.val));
2500 Возвращает v_int16x8(vcombine_s16(res.val[0], res.val[1]))
```

<a id="sym-706251"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2502 · function

```
v_uint16x8 cv::v_interleave_quads(const v_uint16x8 & vec)
```

AST · строки 2502–2502

```
2502 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

<a id="sym-706252"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2504 · function

```
v_int32x4 cv::v_interleave_pairs(const v_int32x4 & vec)
```

AST · строки 2504–2508

```
2506 Объявляет — int32x2x2_t res = vzip_s32(vget_low_s32(vec.val), vget_high_s32(vec.val));
2507 Возвращает v_int32x4(vcombine_s32(res.val[0], res.val[1]))
```

<a id="sym-706253"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2509 · function

```
v_uint32x4 cv::v_interleave_pairs(const v_uint32x4 & vec)
```

AST · строки 2509–2509

```
2509 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-706254"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2510 · function

```
v_float32x4 cv::v_interleave_pairs(const v_float32x4 & vec)
```

AST · строки 2510–2510

```
2510 Возвращает v_reinterpret_as_f32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-706255"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2512 · function

```
v_int8x16 cv::v_pack_triplets(const v_int8x16 & vec)
```

AST · строки 2512–2515

```
2514 Возвращает v_int8x16(vextq_s8(vcombine_s8(vtbl1_s8(vget_low_s8(vec.val), vcreate_s8(0x0605040201000000)), vtbl1_s8(vget_high_s8(vec.val), vcreate_s8(0x0807060504020100))), vdupq_n_s8(0), 2))
```

<a id="sym-706256"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2516 · function

```
v_uint8x16 cv::v_pack_triplets(const v_uint8x16 & vec)
```

AST · строки 2516–2516

```
2516 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-706257"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2518 · function

```
v_int16x8 cv::v_pack_triplets(const v_int16x8 & vec)
```

AST · строки 2518–2521

```
2520 Возвращает v_int16x8(vreinterpretq_s16_s8(vextq_s8(vcombine_s8(vtbl1_s8(vget_low_s8(vreinterpretq_s8_s16(vec.val)), vcreate_s8(0x0504030201000000)), vget_high_s8(vreinterpretq_s8_s16(vec.val))), vdupq_n_s8(0), 2)))
```

<a id="sym-706258"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2522 · function

```
v_uint16x8 cv::v_pack_triplets(const v_uint16x8 & vec)
```

AST · строки 2522–2522

```
2522 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-706259"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2524 · function

```
v_int32x4 cv::v_pack_triplets(const v_int32x4 & vec)
```

AST · строки 2524–2524

```
2524 Возвращает vec
```

<a id="sym-706260"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2525 · function

```
v_uint32x4 cv::v_pack_triplets(const v_uint32x4 & vec)
```

AST · строки 2525–2525

```
2525 Возвращает vec
```

<a id="sym-706261"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2526 · function

```
v_float32x4 cv::v_pack_triplets(const v_float32x4 & vec)
```

AST · строки 2526–2526

```
2526 Возвращает vec
```

<a id="sym-706262"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2529 · function

```
v_float64x2 cv::v_lut(const double * tab,const int * idx)
```

AST с фрагментами · строки 2529–2537

```
2531 Объявляет — double CV_DECL_ALIGNED(32)
2531 Записывает в elems[2] значение { tab[idx[0]], tab[idx[1]] }
2536 Возвращает v_float64x2(vld1q_f64(elems))
```

<a id="sym-706263"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2539 · function

```
v_float64x2 cv::v_lut_pairs(const double * tab,const int * idx)
```

AST · строки 2539–2542

```
2541 Возвращает v_float64x2(vld1q_f64(tab + idx[0]))
```

<a id="sym-706264"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2544 · function

```
v_float64x2 cv::v_lut(const double * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 2544–2552

```
2546 Объявляет — double CV_DECL_ALIGNED(32)
2546 Записывает в elems[2] значение { tab[vgetq_lane_s32(idxvec.val, 0)], tab[vgetq_lane_s32(idxvec.val, 1)], }
2551 Возвращает v_float64x2(vld1q_f64(elems))
```

<a id="sym-706265"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2554 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x4 & idxvec,v_float64x2 & x,v_float64x2 & y)
```

AST с фрагментами · строки 2554–2561

```
2556 Объявляет — int CV_DECL_ALIGNED(32)
2556 Операция — idx[4]
2557 Вызывает v_store_aligned(idx, idxvec)
2559 Записывает в x значение v_float64x2(tab[idx[0]], tab[idx[1]])
2560 Записывает в y значение v_float64x2(tab[idx[0]+1], tab[idx[1]+1])
```

<a id="sym-706266"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2566 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST с фрагментами · строки 2566–2575

```
2568 Фрагмент с неоднозначным синтаксисом — float16x4_t v =
2569 Ветка препроцессора — #ifndef vld1_f16 // APPLE compiler defines vld1_f16 as macro
2570   Операция — (float16x4_t)vld1_s16((const short*)ptr)
2571   Ветка препроцессора — #else
2572     Вызывает vld1_f16((const __fp16*)ptr)
2574 Возвращает v_float32x4(vcvt_f32_f16(v))
```

<a id="sym-706267"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2577 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 2577–2586

```
2579 Объявляет — float16x4_t hv = vcvt_f16_f32(v.val);
2581 Ветка препроцессора — #ifndef vst1_f16 // APPLE compiler defines vst1_f16 as macro
2582   Вызывает vst1_s16((short*)ptr, (int16x4_t)hv)
2583   Ветка препроцессора — #else
2584     Вызывает vst1_f16((__fp16*)ptr, hv)
```

<a id="sym-706268"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2588 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 2588–2594

```
2590 Объявляет — const int N = 4;
2591 Объявляет — float buf[N];
2592 Цикл — for( int i = 0; i < N; i++ )
2592   Записывает в buf[i] значение (float)ptr[i]
2593 Возвращает v_load(buf)
```

<a id="sym-706269"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2596 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 2596–2602

```
2598 Объявляет — const int N = 4;
2599 Объявляет — float buf[N];
2600 Вызывает v_store(buf, v)
2601 Цикл — for( int i = 0; i < N; i++ )
2601   Записывает в ptr[i] значение float16_t(buf[i])
```

<a id="sym-706270"></a>

## cv::v_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_neon.hpp, строка 2605 · function

```
void cv::v_cleanup()
```

AST · строки 2605–2605

```
2605 Пустое тело функции.
```

<a id="sym-706271"></a>

## cv::vuint8mf2_t::vuint8mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 28 · function

```
cv::vuint8mf2_t::vuint8mf2_t()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-706272"></a>

## cv::vuint8mf2_t::vuint8mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 29 · function

```
cv::vuint8mf2_t::vuint8mf2_t(const uchar * ptr)
```

AST · строки 29–35

```
31 Цикл — for (int i = 0; i < 8; ++i)
33   Записывает в val[i] значение ptr[i]
```

<a id="sym-706273"></a>

## cv::vint8mf2_t::vint8mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 40 · function

```
cv::vint8mf2_t::vint8mf2_t()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-706274"></a>

## cv::vint8mf2_t::vint8mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 41 · function

```
cv::vint8mf2_t::vint8mf2_t(const schar * ptr)
```

AST · строки 41–47

```
43 Цикл — for (int i = 0; i < 8; ++i)
45   Записывает в val[i] значение ptr[i]
```

<a id="sym-706275"></a>

## cv::vuint16mf2_t::vuint16mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 52 · function

```
cv::vuint16mf2_t::vuint16mf2_t()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-706276"></a>

## cv::vuint16mf2_t::vuint16mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 53 · function

```
cv::vuint16mf2_t::vuint16mf2_t(const ushort * ptr)
```

AST · строки 53–59

```
55 Цикл — for (int i = 0; i < 4; ++i)
57   Записывает в val[i] значение ptr[i]
```

<a id="sym-706277"></a>

## cv::vint16mf2_t::vint16mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 64 · function

```
cv::vint16mf2_t::vint16mf2_t()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-706278"></a>

## cv::vint16mf2_t::vint16mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 65 · function

```
cv::vint16mf2_t::vint16mf2_t(const short * ptr)
```

AST · строки 65–71

```
67 Цикл — for (int i = 0; i < 4; ++i)
69   Записывает в val[i] значение ptr[i]
```

<a id="sym-706279"></a>

## cv::vuint32mf2_t::vuint32mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 76 · function

```
cv::vuint32mf2_t::vuint32mf2_t()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-706280"></a>

## cv::vuint32mf2_t::vuint32mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 77 · function

```
cv::vuint32mf2_t::vuint32mf2_t(const unsigned * ptr)
```

AST · строки 77–81

```
79 Записывает в val[0] значение ptr[0]
80 Записывает в val[1] значение ptr[1]
```

<a id="sym-706281"></a>

## cv::vint32mf2_t::vint32mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 86 · function

```
cv::vint32mf2_t::vint32mf2_t()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-706282"></a>

## cv::vint32mf2_t::vint32mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 87 · function

```
cv::vint32mf2_t::vint32mf2_t(const int * ptr)
```

AST · строки 87–91

```
89 Записывает в val[0] значение ptr[0]
90 Записывает в val[1] значение ptr[1]
```

<a id="sym-706283"></a>

## cv::vfloat32mf2_t::vfloat32mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 96 · function

```
cv::vfloat32mf2_t::vfloat32mf2_t()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-706284"></a>

## cv::vfloat32mf2_t::vfloat32mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 97 · function

```
cv::vfloat32mf2_t::vfloat32mf2_t(const float * ptr)
```

AST · строки 97–101

```
99 Записывает в val[0] значение ptr[0]
100 Записывает в val[1] значение ptr[1]
```

<a id="sym-706285"></a>

## cv::vuint64mf2_t::vuint64mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 106 · function

```
cv::vuint64mf2_t::vuint64mf2_t()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-706286"></a>

## cv::vuint64mf2_t::vuint64mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 107 · function

```
cv::vuint64mf2_t::vuint64mf2_t(const uint64 * ptr)
```

AST · строки 107–110

```
109 Записывает в val[0] значение ptr[0]
```

<a id="sym-706287"></a>

## cv::vint64mf2_t::vint64mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 115 · function

```
cv::vint64mf2_t::vint64mf2_t()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-706288"></a>

## cv::vint64mf2_t::vint64mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 116 · function

```
cv::vint64mf2_t::vint64mf2_t(const int64 * ptr)
```

AST · строки 116–119

```
118 Записывает в val[0] значение ptr[0]
```

<a id="sym-706289"></a>

## cv::vfloat64mf2_t::vfloat64mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 124 · function

```
cv::vfloat64mf2_t::vfloat64mf2_t()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-706290"></a>

## cv::vfloat64mf2_t::vfloat64mf2_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 125 · function

```
cv::vfloat64mf2_t::vfloat64mf2_t(const double * ptr)
```

AST · строки 125–128

```
127 Записывает в val[0] значение ptr[0]
```

<a id="sym-706291"></a>

## cv::vuint8mf4_t::vuint8mf4_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 133 · function

```
cv::vuint8mf4_t::vuint8mf4_t()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-706292"></a>

## cv::vuint8mf4_t::vuint8mf4_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 134 · function

```
cv::vuint8mf4_t::vuint8mf4_t(const uchar * ptr)
```

AST · строки 134–140

```
136 Цикл — for (int i = 0; i < 4; ++i)
138   Записывает в val[i] значение ptr[i]
```

<a id="sym-706293"></a>

## cv::vint8mf4_t::vint8mf4_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 145 · function

```
cv::vint8mf4_t::vint8mf4_t()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-706294"></a>

## cv::vint8mf4_t::vint8mf4_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 146 · function

```
cv::vint8mf4_t::vint8mf4_t(const schar * ptr)
```

AST · строки 146–152

```
148 Цикл — for (int i = 0; i < 4; ++i)
150   Записывает в val[i] значение ptr[i]
```

<a id="sym-706295"></a>

## cv::vle8_v_u8mf4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 200 · function

```
cv::vle8_v_u8mf4(const uint8_t * base,size_t vl)
```

AST · строки 200–204

```
202 Вызывает CV_UNUSED(vl)
203 Возвращает vuint8mf4_t(base)
```

<a id="sym-706296"></a>

## cv::vle8_v_i8mf4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 205 · function

```
vint8mf4_t cv::vle8_v_i8mf4(const int8_t * base,size_t vl)
```

AST · строки 205–209

```
207 Вызывает CV_UNUSED(vl)
208 Возвращает vint8mf4_t(base)
```

<a id="sym-706297"></a>

## cv::vwcvtu_x_x_v_u16mf2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 211 · function

```
vuint16mf2_t cv::vwcvtu_x_x_v_u16mf2(vuint8mf4_t src,size_t vl)
```

AST · строки 211–219

```
213 Объявляет — ushort tmp[4];
214 Цикл — for (int i = 0; i < 4; ++i)
216   Записывает в tmp[i] значение (ushort)src.val[i]
218 Возвращает vle16_v_u16mf2(tmp, vl)
```

<a id="sym-706298"></a>

## cv::vwcvt_x_x_v_i16mf2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 220 · function

```
vint16mf2_t cv::vwcvt_x_x_v_i16mf2(vint8mf4_t src,size_t vl)
```

AST · строки 220–228

```
222 Объявляет — short tmp[4];
223 Цикл — for (int i = 0; i < 4; ++i)
225   Записывает в tmp[i] значение (short)src.val[i]
227 Возвращает vle16_v_i16mf2(tmp, vl)
```

<a id="sym-706299"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 238 · function

```
cv::v_uint8x16::v_uint8x16()
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-706300"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 239 · function

```
cv::v_uint8x16::v_uint8x16(vuint8m1_t v)
```

Передаёт управление vse8_v_u8m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает vse8_v_u8m1(val, v, nlanes)
```

<a id="sym-706301"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 243 · function

```
cv::v_uint8x16::v_uint8x16(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15)
```

AST · строки 243–251

```
246 Объявляет — uchar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
247 Цикл — for (int i = 0; i < nlanes; ++i)
249   Записывает в val[i] значение v[i]
```

<a id="sym-706302"></a>

## cv::v_uint8x16::operator vuint8m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 252 · function

```
cv::v_uint8x16::operator vuint8m1_t() const
```

Возвращает результат vle8_v_u8m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–255

```
254 Возвращает vle8_v_u8m1(val, nlanes)
```

<a id="sym-706303"></a>

## cv::v_uint8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 256 · function

```
uchar cv::v_uint8x16::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 256–259

```
258 Возвращает val[0]
```

<a id="sym-706304"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 269 · function

```
cv::v_int8x16::v_int8x16()
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-706305"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 270 · function

```
cv::v_int8x16::v_int8x16(vint8m1_t v)
```

Передаёт управление vse8_v_i8m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает vse8_v_i8m1(val, v, nlanes)
```

<a id="sym-706306"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 274 · function

```
cv::v_int8x16::v_int8x16(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15)
```

AST · строки 274–282

```
277 Объявляет — schar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
278 Цикл — for (int i = 0; i < nlanes; ++i)
280   Записывает в val[i] значение v[i]
```

<a id="sym-706307"></a>

## cv::v_int8x16::operator vint8m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 283 · function

```
cv::v_int8x16::operator vint8m1_t() const
```

Возвращает результат vle8_v_i8m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 283–286

```
285 Возвращает vle8_v_i8m1(val, nlanes)
```

<a id="sym-706308"></a>

## cv::v_int8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 287 · function

```
schar cv::v_int8x16::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 287–290

```
289 Возвращает val[0]
```

<a id="sym-706309"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 300 · function

```
cv::v_uint16x8::v_uint16x8()
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-706310"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 301 · function

```
cv::v_uint16x8::v_uint16x8(vuint16m1_t v)
```

Передаёт управление vse16_v_u16m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает vse16_v_u16m1(val, v, nlanes)
```

<a id="sym-706311"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 305 · function

```
cv::v_uint16x8::v_uint16x8(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7)
```

AST · строки 305–312

```
307 Объявляет — ushort v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
308 Цикл — for (int i = 0; i < nlanes; ++i)
310   Записывает в val[i] значение v[i]
```

<a id="sym-706312"></a>

## cv::v_uint16x8::operator vuint16m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 313 · function

```
cv::v_uint16x8::operator vuint16m1_t() const
```

Возвращает результат vle16_v_u16m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 313–316

```
315 Возвращает vle16_v_u16m1(val, nlanes)
```

<a id="sym-706313"></a>

## cv::v_uint16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 317 · function

```
ushort cv::v_uint16x8::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 317–320

```
319 Возвращает val[0]
```

<a id="sym-706314"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 330 · function

```
cv::v_int16x8::v_int16x8()
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-706315"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 331 · function

```
cv::v_int16x8::v_int16x8(vint16m1_t v)
```

Передаёт управление vse16_v_i16m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает vse16_v_i16m1(val, v, nlanes)
```

<a id="sym-706316"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 335 · function

```
cv::v_int16x8::v_int16x8(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7)
```

AST · строки 335–342

```
337 Объявляет — short v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
338 Цикл — for (int i = 0; i < nlanes; ++i)
340   Записывает в val[i] значение v[i]
```

<a id="sym-706317"></a>

## cv::v_int16x8::operator vint16m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 343 · function

```
cv::v_int16x8::operator vint16m1_t() const
```

Возвращает результат vle16_v_i16m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 343–346

```
345 Возвращает vle16_v_i16m1(val, nlanes)
```

<a id="sym-706318"></a>

## cv::v_int16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 347 · function

```
short cv::v_int16x8::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 347–350

```
349 Возвращает val[0]
```

<a id="sym-706319"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 360 · function

```
cv::v_uint32x4::v_uint32x4()
```

AST · строки 360–360

```
360 Пустое тело функции.
```

<a id="sym-706320"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 361 · function

```
cv::v_uint32x4::v_uint32x4(vuint32m1_t v)
```

Передаёт управление vse32_v_u32m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает vse32_v_u32m1(val, v, nlanes)
```

<a id="sym-706321"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 365 · function

```
cv::v_uint32x4::v_uint32x4(unsigned v0,unsigned v1,unsigned v2,unsigned v3)
```

AST · строки 365–372

```
367 Объявляет — unsigned v[] = {v0, v1, v2, v3};
368 Цикл — for (int i = 0; i < nlanes; ++i)
370   Записывает в val[i] значение v[i]
```

<a id="sym-706322"></a>

## cv::v_uint32x4::operator vuint32m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 373 · function

```
cv::v_uint32x4::operator vuint32m1_t() const
```

Возвращает результат vle32_v_u32m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 373–376

```
375 Возвращает vle32_v_u32m1(val, nlanes)
```

<a id="sym-706323"></a>

## cv::v_uint32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 377 · function

```
unsigned cv::v_uint32x4::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 377–380

```
379 Возвращает val[0]
```

<a id="sym-706324"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 390 · function

```
cv::v_int32x4::v_int32x4()
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-706325"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 391 · function

```
cv::v_int32x4::v_int32x4(vint32m1_t v)
```

Передаёт управление vse32_v_i32m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает vse32_v_i32m1(val, v, nlanes)
```

<a id="sym-706326"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 395 · function

```
cv::v_int32x4::v_int32x4(int v0,int v1,int v2,int v3)
```

AST · строки 395–402

```
397 Объявляет — int v[] = {v0, v1, v2, v3};
398 Цикл — for (int i = 0; i < nlanes; ++i)
400   Записывает в val[i] значение v[i]
```

<a id="sym-706327"></a>

## cv::v_int32x4::operator vint32m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 403 · function

```
cv::v_int32x4::operator vint32m1_t() const
```

Возвращает результат vle32_v_i32m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 403–406

```
405 Возвращает vle32_v_i32m1(val, nlanes)
```

<a id="sym-706328"></a>

## cv::v_int32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 407 · function

```
int cv::v_int32x4::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 407–410

```
409 Возвращает val[0]
```

<a id="sym-706329"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 419 · function

```
cv::v_float32x4::v_float32x4()
```

AST · строки 419–419

```
419 Пустое тело функции.
```

<a id="sym-706330"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 420 · function

```
cv::v_float32x4::v_float32x4(vfloat32m1_t v)
```

Передаёт управление vse32_v_f32m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает vse32_v_f32m1(val, v, nlanes)
```

<a id="sym-706331"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 424 · function

```
cv::v_float32x4::v_float32x4(float v0,float v1,float v2,float v3)
```

AST · строки 424–431

```
426 Объявляет — float v[] = {v0, v1, v2, v3};
427 Цикл — for (int i = 0; i < nlanes; ++i)
429   Записывает в val[i] значение v[i]
```

<a id="sym-706332"></a>

## cv::v_float32x4::operator vfloat32m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 432 · function

```
cv::v_float32x4::operator vfloat32m1_t() const
```

Возвращает результат vle32_v_f32m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 432–435

```
434 Возвращает vle32_v_f32m1(val, nlanes)
```

<a id="sym-706333"></a>

## cv::v_float32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 436 · function

```
float cv::v_float32x4::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 436–439

```
438 Возвращает val[0]
```

<a id="sym-706334"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 448 · function

```
cv::v_uint64x2::v_uint64x2()
```

AST · строки 448–448

```
448 Пустое тело функции.
```

<a id="sym-706335"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 449 · function

```
cv::v_uint64x2::v_uint64x2(vuint64m1_t v)
```

Передаёт управление vse64_v_u64m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает vse64_v_u64m1(val, v, nlanes)
```

<a id="sym-706336"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 453 · function

```
cv::v_uint64x2::v_uint64x2(uint64 v0,uint64 v1)
```

AST · строки 453–460

```
455 Объявляет — uint64 v[] = {v0, v1};
456 Цикл — for (int i = 0; i < nlanes; ++i)
458   Записывает в val[i] значение v[i]
```

<a id="sym-706337"></a>

## cv::v_uint64x2::operator vuint64m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 461 · function

```
cv::v_uint64x2::operator vuint64m1_t() const
```

Возвращает результат vle64_v_u64m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 461–464

```
463 Возвращает vle64_v_u64m1(val, nlanes)
```

<a id="sym-706338"></a>

## cv::v_uint64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 465 · function

```
uint64 cv::v_uint64x2::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 465–468

```
467 Возвращает val[0]
```

<a id="sym-706339"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 478 · function

```
cv::v_int64x2::v_int64x2()
```

AST · строки 478–478

```
478 Пустое тело функции.
```

<a id="sym-706340"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 479 · function

```
cv::v_int64x2::v_int64x2(vint64m1_t v)
```

Передаёт управление vse64_v_i64m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает vse64_v_i64m1(val, v, nlanes)
```

<a id="sym-706341"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 483 · function

```
cv::v_int64x2::v_int64x2(int64 v0,int64 v1)
```

AST · строки 483–490

```
485 Объявляет — int64 v[] = {v0, v1};
486 Цикл — for (int i = 0; i < nlanes; ++i)
488   Записывает в val[i] значение v[i]
```

<a id="sym-706342"></a>

## cv::v_int64x2::operator vint64m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 491 · function

```
cv::v_int64x2::operator vint64m1_t() const
```

Возвращает результат vle64_v_i64m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 491–494

```
493 Возвращает vle64_v_i64m1(val, nlanes)
```

<a id="sym-706343"></a>

## cv::v_int64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 495 · function

```
int64 cv::v_int64x2::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 495–498

```
497 Возвращает val[0]
```

<a id="sym-706344"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 509 · function

```
cv::v_float64x2::v_float64x2()
```

AST · строки 509–509

```
509 Пустое тело функции.
```

<a id="sym-706345"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 510 · function

```
cv::v_float64x2::v_float64x2(vfloat64m1_t v)
```

Передаёт управление vse64_v_f64m1 с аргументами val, v, nlanes. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает vse64_v_f64m1(val, v, nlanes)
```

<a id="sym-706346"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 514 · function

```
cv::v_float64x2::v_float64x2(double v0,double v1)
```

AST · строки 514–521

```
516 Объявляет — double v[] = {v0, v1};
517 Цикл — for (int i = 0; i < nlanes; ++i)
519   Записывает в val[i] значение v[i]
```

<a id="sym-706347"></a>

## cv::v_float64x2::operator vfloat64m1_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 522 · function

```
cv::v_float64x2::operator vfloat64m1_t() const
```

Возвращает результат vle64_v_f64m1 с аргументами val, nlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 522–525

```
524 Возвращает vle64_v_f64m1(val, nlanes)
```

<a id="sym-706348"></a>

## cv::v_float64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 526 · function

```
double cv::v_float64x2::get0() const
```

Возвращает результат индексирования val значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа val.

AST · строки 526–529

```
528 Возвращает val[0]
```

<a id="sym-706349"></a>

## cv::OPENCV_HAL_IMPL_RVV_SELF_REINTERPRET

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 577 · function

```
cv::OPENCV_HAL_IMPL_RVV_SELF_REINTERPRET(uint8x16,u8)
```

Границы Ctags · строки 577–663

```
662 Возвращает v_float32x4(vreinterpret_v_u32m1_f32m1(vreinterpret_v_u64m1_u32m1(vreinterpret_v_f64m1_u64m1(v))))
```

<a id="sym-706350"></a>

## cv::v_reinterpret_as_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 664 · function

```
v_float64x2 cv::v_reinterpret_as_f64(const v_float32x4 & v)
```

AST · строки 664–667

```
666 Возвращает v_float64x2(vreinterpret_v_u64m1_f64m1(vreinterpret_v_u32m1_u64m1(vreinterpret_v_f32m1_u32m1(v))))
```

<a id="sym-706351"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 762 · function

```
cv::v_load_halves(const schar * ptr0,const schar * ptr1)
```

AST · строки 762–770

```
764 Объявляет — schar elems[16] = { ptr0[0], ptr0[1], ptr0[2], ptr0[3], ptr0[4], ptr0[5], ptr0[6], ptr0[7], ptr1[0], ptr1[1], ptr1[2], ptr1[3], ptr1[4], ptr1[5], ptr1[6], ptr1[7] };
769 Возвращает v_int8x16(vle8_v_i8m1(elems, 16))
```

<a id="sym-706352"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 771 · function

```
v_uint8x16 cv::v_load_halves(const uchar * ptr0,const uchar * ptr1)
```

AST · строки 771–771

```
771 Возвращает v_reinterpret_as_u8(v_load_halves((schar*)ptr0, (schar*)ptr1))
```

<a id="sym-706353"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 773 · function

```
v_int16x8 cv::v_load_halves(const short * ptr0,const short * ptr1)
```

AST · строки 773–780

```
775 Объявляет — short elems[8] = { ptr0[0], ptr0[1], ptr0[2], ptr0[3], ptr1[0], ptr1[1], ptr1[2], ptr1[3] };
779 Возвращает v_int16x8(vle16_v_i16m1(elems, 8))
```

<a id="sym-706354"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 781 · function

```
v_uint16x8 cv::v_load_halves(const ushort * ptr0,const ushort * ptr1)
```

AST · строки 781–781

```
781 Возвращает v_reinterpret_as_u16(v_load_halves((short*)ptr0, (short*)ptr1))
```

<a id="sym-706355"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 783 · function

```
v_int32x4 cv::v_load_halves(const int * ptr0,const int * ptr1)
```

AST · строки 783–790

```
785 Объявляет — int elems[4] = { ptr0[0], ptr0[1], ptr1[0], ptr1[1] };
789 Возвращает v_int32x4(vle32_v_i32m1(elems, 4))
```

<a id="sym-706356"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 791 · function

```
v_float32x4 cv::v_load_halves(const float * ptr0,const float * ptr1)
```

AST · строки 791–798

```
793 Объявляет — float elems[4] = { ptr0[0], ptr0[1], ptr1[0], ptr1[1] };
797 Возвращает v_float32x4(vle32_v_f32m1(elems, 4))
```

<a id="sym-706357"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 799 · function

```
v_uint32x4 cv::v_load_halves(const unsigned * ptr0,const unsigned * ptr1)
```

AST · строки 799–799

```
799 Возвращает v_reinterpret_as_u32(v_load_halves((int*)ptr0, (int*)ptr1))
```

<a id="sym-706358"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 801 · function

```
v_int64x2 cv::v_load_halves(const int64 * ptr0,const int64 * ptr1)
```

AST · строки 801–808

```
803 Объявляет — int64 elems[2] = { ptr0[0], ptr1[0] };
807 Возвращает v_int64x2(vle64_v_i64m1(elems, 2))
```

<a id="sym-706359"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 809 · function

```
v_uint64x2 cv::v_load_halves(const uint64 * ptr0,const uint64 * ptr1)
```

AST · строки 809–809

```
809 Возвращает v_reinterpret_as_u64(v_load_halves((int64*)ptr0, (int64*)ptr1))
```

<a id="sym-706360"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 812 · function

```
v_float64x2 cv::v_load_halves(const double * ptr0,const double * ptr1)
```

AST · строки 812–819

```
814 Объявляет — double elems[2] = { ptr0[0], ptr1[0] };
818 Возвращает v_float64x2(vle64_v_f64m1(elems, 2))
```

<a id="sym-706361"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 825 · function

```
v_int8x16 cv::v_lut(const schar * tab,const int * idx)
```

AST · строки 825–847

```
827 Объявляет — schar elems[16] = { tab[idx[ 0]], tab[idx[ 1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[ 8]], tab[idx[ 9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]] };
846 Возвращает v_int8x16(vle8_v_i8m1(elems, 16))
```

<a id="sym-706362"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 848 · function

```
v_int8x16 cv::v_lut_pairs(const schar * tab,const int * idx)
```

AST · строки 848–870

```
850 Объявляет — schar elems[16] = { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1], tab[idx[4]], tab[idx[4] + 1], tab[idx[5]], tab[idx[5] + 1], tab[idx[6]], tab[idx[6] + 1], tab[idx[7]], tab[idx[7] + 1] };
869 Возвращает v_int8x16(vle8_v_i8m1(elems, 16))
```

<a id="sym-706363"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 871 · function

```
v_int8x16 cv::v_lut_quads(const schar * tab,const int * idx)
```

AST · строки 871–893

```
873 Объявляет — schar elems[16] = { tab[idx[0]], tab[idx[0] + 1], tab[idx[0] + 2], tab[idx[0] + 3], tab[idx[1]], tab[idx[1] + 1], tab[idx[1] + 2], tab[idx[1] + 3], tab[idx[2]], tab[idx[2] + 1], tab[idx[2] + 2], tab[idx[2] + 3], tab[idx[3]], tab[idx[3] + 1], tab[idx[3] + 2], tab[idx[3] + 3] };
892 Возвращает v_int8x16(vle8_v_i8m1(elems, 16))
```

<a id="sym-706364"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 894 · function

```
v_uint8x16 cv::v_lut(const uchar * tab,const int * idx)
```

AST · строки 894–894

```
894 Возвращает v_reinterpret_as_u8(v_lut((schar*)tab, idx))
```

<a id="sym-706365"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 895 · function

```
v_uint8x16 cv::v_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 895–895

```
895 Возвращает v_reinterpret_as_u8(v_lut_pairs((schar*)tab, idx))
```

<a id="sym-706366"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 896 · function

```
v_uint8x16 cv::v_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 896–896

```
896 Возвращает v_reinterpret_as_u8(v_lut_quads((schar*)tab, idx))
```

<a id="sym-706367"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 898 · function

```
v_int16x8 cv::v_lut(const short * tab,const int * idx)
```

AST · строки 898–912

```
900 Объявляет — short elems[8] = { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]] };
911 Возвращает v_int16x8(vle16_v_i16m1(elems, 8))
```

<a id="sym-706368"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 913 · function

```
v_int16x8 cv::v_lut_pairs(const short * tab,const int * idx)
```

AST · строки 913–927

```
915 Объявляет — short elems[8] = { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1] };
926 Возвращает v_int16x8(vle16_v_i16m1(elems, 8))
```

<a id="sym-706369"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 928 · function

```
v_int16x8 cv::v_lut_quads(const short * tab,const int * idx)
```

AST · строки 928–942

```
930 Объявляет — short elems[8] = { tab[idx[0]], tab[idx[0] + 1], tab[idx[0] + 2], tab[idx[0] + 3], tab[idx[1]], tab[idx[1] + 1], tab[idx[1] + 2], tab[idx[1] + 3] };
941 Возвращает v_int16x8(vle16_v_i16m1(elems, 8))
```

<a id="sym-706370"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 943 · function

```
v_uint16x8 cv::v_lut(const ushort * tab,const int * idx)
```

AST · строки 943–943

```
943 Возвращает v_reinterpret_as_u16(v_lut((short*)tab, idx))
```

<a id="sym-706371"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 944 · function

```
v_uint16x8 cv::v_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 944–944

```
944 Возвращает v_reinterpret_as_u16(v_lut_pairs((short*)tab, idx))
```

<a id="sym-706372"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 945 · function

```
v_uint16x8 cv::v_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 945–945

```
945 Возвращает v_reinterpret_as_u16(v_lut_quads((short*)tab, idx))
```

<a id="sym-706373"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 947 · function

```
v_int32x4 cv::v_lut(const int * tab,const int * idx)
```

AST · строки 947–957

```
949 Объявляет — int elems[4] = { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] };
956 Возвращает v_int32x4(vle32_v_i32m1(elems, 4))
```

<a id="sym-706374"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 958 · function

```
v_int32x4 cv::v_lut_pairs(const int * tab,const int * idx)
```

AST · строки 958–968

```
960 Объявляет — int elems[4] = { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1] };
967 Возвращает v_int32x4(vle32_v_i32m1(elems, 4))
```

<a id="sym-706375"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 969 · function

```
v_int32x4 cv::v_lut_quads(const int * tab,const int * idx)
```

AST · строки 969–972

```
971 Возвращает v_int32x4(vle32_v_i32m1(tab + idx[0], 4))
```

<a id="sym-706376"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 974 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const int * idx)
```

AST · строки 974–974

```
974 Возвращает v_reinterpret_as_u32(v_lut((int*)tab, idx))
```

<a id="sym-706377"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 975 · function

```
v_uint32x4 cv::v_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 975–975

```
975 Возвращает v_reinterpret_as_u32(v_lut_pairs((int*)tab, idx))
```

<a id="sym-706378"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 976 · function

```
v_uint32x4 cv::v_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 976–976

```
976 Возвращает v_reinterpret_as_u32(v_lut_quads((int*)tab, idx))
```

<a id="sym-706379"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 978 · function

```
v_int64x2 cv::v_lut(const int64_t * tab,const int * idx)
```

AST · строки 978–986

```
980 Объявляет — int64_t elems[2] = { tab[idx[0]], tab[idx[1]] };
985 Возвращает v_int64x2(vle64_v_i64m1(elems, 2))
```

<a id="sym-706380"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 987 · function

```
v_int64x2 cv::v_lut_pairs(const int64 * tab,const int * idx)
```

AST · строки 987–990

```
989 Возвращает v_int64x2(vle64_v_i64m1(tab + idx[0], 2))
```

<a id="sym-706381"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 991 · function

```
v_uint64x2 cv::v_lut(const uint64 * tab,const int * idx)
```

AST · строки 991–991

```
991 Возвращает v_reinterpret_as_u64(v_lut((const int64_t *)tab, idx))
```

<a id="sym-706382"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 992 · function

```
v_uint64x2 cv::v_lut_pairs(const uint64 * tab,const int * idx)
```

AST · строки 992–992

```
992 Возвращает v_reinterpret_as_u64(v_lut_pairs((const int64_t *)tab, idx))
```

<a id="sym-706383"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 994 · function

```
v_float32x4 cv::v_lut(const float * tab,const int * idx)
```

AST · строки 994–1004

```
996 Объявляет — float elems[4] = { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] };
1003 Возвращает v_float32x4(vle32_v_f32m1(elems, 4))
```

<a id="sym-706384"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1005 · function

```
v_float32x4 cv::v_lut_pairs(const float * tab,const int * idx)
```

AST · строки 1005–1015

```
1007 Объявляет — float elems[4] = { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1] };
1014 Возвращает v_float32x4(vle32_v_f32m1(elems, 4))
```

<a id="sym-706385"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1016 · function

```
v_float32x4 cv::v_lut_quads(const float * tab,const int * idx)
```

AST · строки 1016–1019

```
1018 Возвращает v_float32x4(vle32_v_f32m1(tab + idx[0], 4))
```

<a id="sym-706386"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1021 · function

```
v_int32x4 cv::v_lut(const int * tab,const v_int32x4 & idxvec)
```

AST · строки 1021–1031

```
1023 Объявляет — int elems[4] = { tab[v_extract_n<0>(idxvec)], tab[v_extract_n<1>(idxvec)], tab[v_extract_n<2>(idxvec)], tab[v_extract_n<3>(idxvec)] };
1030 Возвращает v_int32x4(vle32_v_i32m1(elems, 4))
```

<a id="sym-706387"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1033 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const v_int32x4 & idxvec)
```

AST · строки 1033–1043

```
1035 Объявляет — unsigned elems[4] = { tab[v_extract_n<0>(idxvec)], tab[v_extract_n<1>(idxvec)], tab[v_extract_n<2>(idxvec)], tab[v_extract_n<3>(idxvec)] };
1042 Возвращает v_uint32x4(vle32_v_u32m1(elems, 4))
```

<a id="sym-706388"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1045 · function

```
v_float32x4 cv::v_lut(const float * tab,const v_int32x4 & idxvec)
```

AST · строки 1045–1055

```
1047 Объявляет — float elems[4] = { tab[v_extract_n<0>(idxvec)], tab[v_extract_n<1>(idxvec)], tab[v_extract_n<2>(idxvec)], tab[v_extract_n<3>(idxvec)] };
1054 Возвращает v_float32x4(vle32_v_f32m1(elems, 4))
```

<a id="sym-706389"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1057 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x4 & idxvec,v_float32x4 & x,v_float32x4 & y)
```

AST · строки 1057–1064

```
1059 Объявляет — int idx[4];
1060 Вызывает v_store_aligned(idx, idxvec)
1062 Записывает в x значение v_float32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
1063 Записывает в y значение v_float32x4(tab[idx[0]+1], tab[idx[1]+1], tab[idx[2]+1], tab[idx[3]+1])
```

<a id="sym-706390"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1067 · function

```
v_float64x2 cv::v_lut(const double * tab,const int * idx)
```

AST · строки 1067–1075

```
1069 Объявляет — double elems[2] = { tab[idx[0]], tab[idx[1]] };
1074 Возвращает v_float64x2(vle64_v_f64m1(elems, 2))
```

<a id="sym-706391"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1077 · function

```
v_float64x2 cv::v_lut_pairs(const double * tab,const int * idx)
```

AST · строки 1077–1080

```
1079 Возвращает v_float64x2(vle64_v_f64m1(tab + idx[0], 2))
```

<a id="sym-706392"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1082 · function

```
v_float64x2 cv::v_lut(const double * tab,const v_int32x4 & idxvec)
```

AST · строки 1082–1090

```
1084 Объявляет — double elems[2] = { tab[v_extract_n<0>(idxvec)], tab[v_extract_n<1>(idxvec)] };
1089 Возвращает v_float64x2(vle64_v_f64m1(elems, 2))
```

<a id="sym-706393"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1092 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x4 & idxvec,v_float64x2 & x,v_float64x2 & y)
```

AST · строки 1092–1099

```
1094 Объявляет — int idx[4] = {0};
1095 Вызывает v_store_aligned(idx, idxvec)
1097 Записывает в x значение v_float64x2(tab[idx[0]], tab[idx[1]])
1098 Записывает в y значение v_float64x2(tab[idx[0]+1], tab[idx[1]+1])
```

<a id="sym-706394"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1104 · function

```
v_uint8x16 cv::v_pack_b(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1104–1110

```
1106 Объявляет — ushort ptr[16] = {0};
1107 Вызывает v_store(ptr, a)
1108 Вызывает v_store(ptr + 8, b)
1109 Возвращает v_uint8x16(vnsrl_wx_u8m1(vle16_v_u16m2(ptr, 16), 0, 16))
```

<a id="sym-706395"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1112 · function

```
v_uint8x16 cv::v_pack_b(const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d)
```

AST · строки 1112–1121

```
1115 Объявляет — unsigned ptr[16] = {0};
1116 Вызывает v_store(ptr, a)
1117 Вызывает v_store(ptr + 4, b)
1118 Вызывает v_store(ptr + 8, c)
1119 Вызывает v_store(ptr + 12, d)
1120 Возвращает v_uint8x16(vnsrl_wx_u8m1(vnsrl_wx_u16m2(vle32_v_u32m4(ptr, 16), 0, 16), 0, 16))
```

<a id="sym-706396"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1123 · function

```
v_uint8x16 cv::v_pack_b(const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,const v_uint64x2 & e,const v_uint64x2 & f,const v_uint64x2 & g,const v_uint64x2 & h)
```

AST · строки 1123–1137

```
1127 Объявляет — uint64 ptr[16] = {0};
1128 Вызывает v_store(ptr, a)
1129 Вызывает v_store(ptr + 2, b)
1130 Вызывает v_store(ptr + 4, c)
1131 Вызывает v_store(ptr + 6, d)
1132 Вызывает v_store(ptr + 8, e)
1133 Вызывает v_store(ptr + 10, f)
1134 Вызывает v_store(ptr + 12, g)
1135 Вызывает v_store(ptr + 14, h)
1136 Возвращает v_uint8x16(vnsrl_wx_u8m1(vnsrl_wx_u16m2(vnsrl_wx_u32m4(vle64_v_u64m8(ptr, 16), 0, 16), 0, 16), 0, 16))
```

<a id="sym-706397"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1226 · function

```
cv::operator ~(const v_float32x4 & a)
```

AST · строки 1226–1229

```
1228 Возвращает v_float32x4(vreinterpret_v_i32m1_f32m1(vnot_v_i32m1(vreinterpret_v_f32m1_i32m1(a), 4)))
```

<a id="sym-706398"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1247 · function

```
cv::operator ~(const v_float64x2 & a)
```

AST · строки 1247–1250

```
1249 Возвращает v_float64x2(vreinterpret_v_i64m1_f64m1(vnot_v_i64m1(vreinterpret_v_f64m1_i64m1(a), 2)))
```

<a id="sym-706399"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1355 · function

```
cv::v_not_nan(const v_float32x4 & a)
```

Результат определяет оператор == для левого операнда a и правого операнда a.

AST · строки 1355–1356

```
1356 Возвращает a == a
```

<a id="sym-706400"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1359 · function

```
v_float64x2 cv::v_not_nan(const v_float64x2 & a)
```

Результат определяет оператор == для левого операнда a и правого операнда a.

AST · строки 1359–1360

```
1360 Возвращает a == a
```

<a id="sym-706401"></a>

## cv::v_reduce_sum4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1468 · function

```
cv::v_reduce_sum4(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,const v_float32x4 & d)
```

AST · строки 1468–1479

```
1471 Объявляет — float elems[4] = { v_reduce_sum(a), v_reduce_sum(b), v_reduce_sum(c), v_reduce_sum(d) };
1478 Возвращает v_float32x4(vle32_v_f32m1(elems, 4))
```

<a id="sym-706402"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1483 · function

```
v_float32x4 cv::v_sqrt(const v_float32x4 & x)
```

AST · строки 1483–1486

```
1485 Возвращает v_float32x4(vfsqrt_v_f32m1(x, 4))
```

<a id="sym-706403"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1488 · function

```
v_float32x4 cv::v_invsqrt(const v_float32x4 & x)
```

AST · строки 1488–1492

```
1490 Объявляет — v_float32x4 one = v_setall_f32(1.0f);
1491 Возвращает one / v_sqrt(x)
```

<a id="sym-706404"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1495 · function

```
v_float64x2 cv::v_sqrt(const v_float64x2 & x)
```

AST · строки 1495–1498

```
1497 Возвращает v_float64x2(vfsqrt_v_f64m1(x, 4))
```

<a id="sym-706405"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1500 · function

```
v_float64x2 cv::v_invsqrt(const v_float64x2 & x)
```

AST · строки 1500–1504

```
1502 Объявляет — v_float64x2 one = v_setall_f64(1.0f);
1503 Возвращает one / v_sqrt(x)
```

<a id="sym-706406"></a>

## cv::v_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1507 · function

```
v_float32x4 cv::v_magnitude(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1507–1511

```
1509 Объявляет — v_float32x4 x(vfmacc_vv_f32m1(vfmul_vv_f32m1(a, a, 4), b, b, 4));
1510 Возвращает v_sqrt(x)
```

<a id="sym-706407"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1513 · function

```
v_float32x4 cv::v_sqr_magnitude(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1513–1516

```
1515 Возвращает v_float32x4(vfmacc_vv_f32m1(vfmul_vv_f32m1(a, a, 4), b, b, 4))
```

<a id="sym-706408"></a>

## cv::v_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1519 · function

```
v_float64x2 cv::v_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1519–1523

```
1521 Объявляет — v_float64x2 x(vfmacc_vv_f64m1(vfmul_vv_f64m1(a, a, 2), b, b, 2));
1522 Возвращает v_sqrt(x)
```

<a id="sym-706409"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1525 · function

```
v_float64x2 cv::v_sqr_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1525–1528

```
1527 Возвращает v_float64x2(vfmacc_vv_f64m1(vfmul_vv_f64m1(a, a, 2), b, b, 2))
```

<a id="sym-706410"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1533 · function

```
v_float32x4 cv::v_fma(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

AST · строки 1533–1536

```
1535 Возвращает v_float32x4(vfmacc_vv_f32m1(c, a, b, 4))
```

<a id="sym-706411"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1537 · function

```
v_int32x4 cv::v_fma(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

AST · строки 1537–1540

```
1539 Возвращает v_int32x4(vmacc_vv_i32m1(c, a, b, 4))
```

<a id="sym-706412"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1542 · function

```
v_float32x4 cv::v_muladd(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1542–1545

```
1544 Возвращает v_fma(a, b, c)
```

<a id="sym-706413"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1547 · function

```
v_int32x4 cv::v_muladd(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1547–1550

```
1549 Возвращает v_fma(a, b, c)
```

<a id="sym-706414"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1553 · function

```
v_float64x2 cv::v_fma(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_HAL_INTRIN_RVV_HPP
#if CV_SIMD128_64F
```

AST · строки 1553–1556

```
1555 Возвращает v_float64x2(vfmacc_vv_f64m1(c, a, b, 2))
```

<a id="sym-706415"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1558 · function

```
v_float64x2 cv::v_muladd(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1558–1561

```
1560 Возвращает v_fma(a, b, c)
```

<a id="sym-706416"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1586 · function

```
cv::v_check_all(const v_int8x16 & a)
```

AST · строки 1586–1587

```
1587 Возвращает v_check_all(v_reinterpret_as_u8(a))
```

<a id="sym-706417"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1588 · function

```
bool cv::v_check_any(const v_int8x16 & a)
```

AST · строки 1588–1589

```
1589 Возвращает v_check_any(v_reinterpret_as_u8(a))
```

<a id="sym-706418"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1591 · function

```
bool cv::v_check_all(const v_int16x8 & a)
```

AST · строки 1591–1592

```
1592 Возвращает v_check_all(v_reinterpret_as_u16(a))
```

<a id="sym-706419"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1593 · function

```
bool cv::v_check_any(const v_int16x8 & a)
```

AST · строки 1593–1594

```
1594 Возвращает v_check_any(v_reinterpret_as_u16(a))
```

<a id="sym-706420"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1596 · function

```
bool cv::v_check_all(const v_int32x4 & a)
```

AST · строки 1596–1597

```
1597 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-706421"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1598 · function

```
bool cv::v_check_any(const v_int32x4 & a)
```

AST · строки 1598–1599

```
1599 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-706422"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1601 · function

```
bool cv::v_check_all(const v_float32x4 & a)
```

AST · строки 1601–1602

```
1602 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-706423"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1603 · function

```
bool cv::v_check_any(const v_float32x4 & a)
```

AST · строки 1603–1604

```
1604 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-706424"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1606 · function

```
bool cv::v_check_all(const v_int64x2 & a)
```

AST · строки 1606–1607

```
1607 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-706425"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1608 · function

```
bool cv::v_check_any(const v_int64x2 & a)
```

AST · строки 1608–1609

```
1609 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-706426"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1612 · function

```
bool cv::v_check_all(const v_float64x2 & a)
```

AST · строки 1612–1613

```
1613 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-706427"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1614 · function

```
bool cv::v_check_any(const v_float64x2 & a)
```

AST · строки 1614–1615

```
1615 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-706428"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1634 · function

```
cv::v_check_all(const v_uint8x16 & a)
```

AST · строки 1634–1635

```
1635 Возвращает v_check_all(v_reinterpret_as_s8(a))
```

<a id="sym-706429"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1636 · function

```
bool cv::v_check_any(const v_uint8x16 & a)
```

AST · строки 1636–1637

```
1637 Возвращает v_check_any(v_reinterpret_as_s8(a))
```

<a id="sym-706430"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1639 · function

```
bool cv::v_check_all(const v_uint16x8 & a)
```

AST · строки 1639–1640

```
1640 Возвращает v_check_all(v_reinterpret_as_s16(a))
```

<a id="sym-706431"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1641 · function

```
bool cv::v_check_any(const v_uint16x8 & a)
```

AST · строки 1641–1642

```
1642 Возвращает v_check_any(v_reinterpret_as_s16(a))
```

<a id="sym-706432"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1644 · function

```
bool cv::v_check_all(const v_uint32x4 & a)
```

AST · строки 1644–1645

```
1645 Возвращает v_check_all(v_reinterpret_as_s32(a))
```

<a id="sym-706433"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1646 · function

```
bool cv::v_check_any(const v_uint32x4 & a)
```

AST · строки 1646–1647

```
1647 Возвращает v_check_any(v_reinterpret_as_s32(a))
```

<a id="sym-706434"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1649 · function

```
bool cv::v_check_all(const v_float32x4 & a)
```

AST · строки 1649–1650

```
1650 Возвращает v_check_all(v_reinterpret_as_s32(a))
```

<a id="sym-706435"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1651 · function

```
bool cv::v_check_any(const v_float32x4 & a)
```

AST · строки 1651–1652

```
1652 Возвращает v_check_any(v_reinterpret_as_s32(a))
```

<a id="sym-706436"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1654 · function

```
bool cv::v_check_all(const v_uint64x2 & a)
```

AST · строки 1654–1655

```
1655 Возвращает v_check_all(v_reinterpret_as_s64(a))
```

<a id="sym-706437"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1656 · function

```
bool cv::v_check_any(const v_uint64x2 & a)
```

AST · строки 1656–1657

```
1657 Возвращает v_check_any(v_reinterpret_as_s64(a))
```

<a id="sym-706438"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1660 · function

```
bool cv::v_check_all(const v_float64x2 & a)
```

AST · строки 1660–1661

```
1661 Возвращает v_check_all(v_reinterpret_as_s64(a))
```

<a id="sym-706439"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1662 · function

```
bool cv::v_check_any(const v_float64x2 & a)
```

AST · строки 1662–1663

```
1663 Возвращает v_check_any(v_reinterpret_as_s64(a))
```

<a id="sym-706440"></a>

## cv::OPENCV_HAL_IMPL_RVV_ABSDIFF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1674 · function

```
cv::OPENCV_HAL_IMPL_RVV_ABSDIFF(v_uint8x16,absdiff)
```

Границы Ctags · строки 1674–1819

```
1818 Возвращает v_float32x4(vfcvt_f_x_v_f32m1(a, 4))
```

<a id="sym-706441"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1822 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a)
```

AST · строки 1822–1827

```
1824 Объявляет — double arr[4] = {a.val[0], a.val[1], 0, 0};
1825 Объявляет — vfloat64m2_t tmp = vle64_v_f64m2(arr, 4);
1826 Возвращает v_float32x4(vfncvt_f_f_w_f32m1(tmp, 4))
```

<a id="sym-706442"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1829 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1829–1834

```
1831 Объявляет — double arr[4] = {a.val[0], a.val[1], b.val[0], b.val[1]};
1832 Объявляет — vfloat64m2_t tmp = vle64_v_f64m2(arr, 4);
1833 Возвращает v_float32x4(vfncvt_f_f_w_f32m1(tmp, 4))
```

<a id="sym-706443"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1836 · function

```
v_float64x2 cv::v_cvt_f64(const v_int32x4 & a)
```

AST · строки 1836–1845

```
1838 Объявляет — double ptr[4] = {0};
1839 Вызывает vse64_v_f64m2(ptr, vfwcvt_f_x_v_f64m2(a, 4), 4)
1840 Объявляет — double elems[2] = { ptr[0], ptr[1] };
1844 Возвращает v_float64x2(vle64_v_f64m1(elems, 2))
```

<a id="sym-706444"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1847 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_int32x4 & a)
```

AST · строки 1847–1856

```
1849 Объявляет — double ptr[4] = {0};
1850 Вызывает vse64_v_f64m2(ptr, vfwcvt_f_x_v_f64m2(a, 4), 4)
1851 Объявляет — double elems[2] = { ptr[2], ptr[3] };
1855 Возвращает v_float64x2(vle64_v_f64m1(elems, 2))
```

<a id="sym-706445"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1858 · function

```
v_float64x2 cv::v_cvt_f64(const v_float32x4 & a)
```

AST · строки 1858–1867

```
1860 Объявляет — double ptr[4] = {0};
1861 Вызывает vse64_v_f64m2(ptr, vfwcvt_f_f_v_f64m2(a, 4), 4)
1862 Объявляет — double elems[2] = { ptr[0], ptr[1] };
1866 Возвращает v_float64x2(vle64_v_f64m1(elems, 2))
```

<a id="sym-706446"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1869 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_float32x4 & a)
```

AST · строки 1869–1878

```
1871 Объявляет — double ptr[4] = {0};
1872 Вызывает vse64_v_f64m2(ptr, vfwcvt_f_f_v_f64m2(a, 4), 4)
1873 Объявляет — double elems[2] = { ptr[2], ptr[3] };
1877 Возвращает v_float64x2(vle64_v_f64m1(elems, 2))
```

<a id="sym-706447"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1880 · function

```
v_float64x2 cv::v_cvt_f64(const v_int64x2 & a)
```

AST · строки 1880–1883

```
1882 Возвращает v_float64x2(vfcvt_f_x_v_f64m1(a, 2))
```

<a id="sym-706448"></a>

## cv::OPENCV_HAL_IMPL_RVV_BROADCAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 1894 · function

```
cv::OPENCV_HAL_IMPL_RVV_BROADCAST(v_uint8x16,u8)
```

Границы Ctags · строки 1894–2020

```
2019 Возвращает v_uint32x4(vwcvtu_x_x_v_u32m1(vwcvtu_x_x_v_u16mf2(vle8_v_u8mf4(ptr, 4), 4), 4))
```

<a id="sym-706449"></a>

## cv::v_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2022 · function

```
v_int32x4 cv::v_load_expand_q(const schar * ptr)
```

AST · строки 2022–2025

```
2024 Возвращает v_int32x4(vwcvt_x_x_v_i32m1(vwcvt_x_x_v_i16mf2(vle8_v_i8mf4(ptr, 4), 4), 4))
```

<a id="sym-706450"></a>

## cv::OPENCV_HAL_IMPL_RVV_UNPACKS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2149 · prototype

```
cv::OPENCV_HAL_IMPL_RVV_UNPACKS(uint8x16,uchar,u8)
```

[Одноимённые определения макроса](macros.md#macro-1608)

<a id="sym-706451"></a>

## cv::OPENCV_HAL_IMPL_RVV_POPCOUNT_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2343 · function

```
cv::OPENCV_HAL_IMPL_RVV_POPCOUNT_OP(v_uint8x16,v_uint8x16,uchar,uchar,u8)
```

Границы Ctags · строки 2343–2370

```
2370 Возвращает v_signmask(v_reinterpret_as_u8(a))
```

<a id="sym-706452"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2371 · function

```
int cv::v_signmask(const v_int16x8 & a)
```

AST · строки 2371–2372

```
2372 Возвращает v_signmask(v_reinterpret_as_u16(a))
```

<a id="sym-706453"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2373 · function

```
int cv::v_signmask(const v_int32x4 & a)
```

AST · строки 2373–2374

```
2374 Возвращает v_signmask(v_reinterpret_as_u32(a))
```

<a id="sym-706454"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2375 · function

```
int cv::v_signmask(const v_float32x4 & a)
```

AST · строки 2375–2376

```
2376 Возвращает v_signmask(v_reinterpret_as_u32(a))
```

<a id="sym-706455"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2377 · function

```
int cv::v_signmask(const v_int64x2 & a)
```

AST · строки 2377–2378

```
2378 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-706456"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2380 · function

```
int cv::v_signmask(const v_float64x2 & a)
```

AST · строки 2380–2381

```
2381 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-706457"></a>

## cv::OPENCV_HAL_IMPL_RVV_SCAN_FORWOARD_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2398 · function

```
cv::OPENCV_HAL_IMPL_RVV_SCAN_FORWOARD_OP(v_uint8x16,uchar,u8)
```

Границы Ctags · строки 2398–2419

```
2417 Объявляет — uint64 ptr[2] = {0x0908060504020100, 0xFFFFFFFF0E0D0C0A};
2418 Возвращает v_int8x16((vint8m1_t)vrgather_vv_u8m1((vuint8m1_t)vint8m1_t(vec), (vuint8m1_t)vle64_v_u64m1(ptr, 2), 16))
```

<a id="sym-706458"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2420 · function

```
v_uint8x16 cv::v_pack_triplets(const v_uint8x16 & vec)
```

AST · строки 2420–2423

```
2422 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-706459"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2425 · function

```
v_int16x8 cv::v_pack_triplets(const v_int16x8 & vec)
```

AST · строки 2425–2429

```
2427 Объявляет — uint64 ptr[2] = {0x0908060504020100, 0xFFFFFFFF0E0D0C0A};
2428 Возвращает v_int16x8((vint16m1_t)vrgather_vv_u8m1((vuint8m1_t)vint16m1_t(vec), (vuint8m1_t)vle64_v_u64m1(ptr, 2), 16))
```

<a id="sym-706460"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2430 · function

```
v_uint16x8 cv::v_pack_triplets(const v_uint16x8 & vec)
```

AST · строки 2430–2433

```
2432 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-706461"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2435 · function

```
v_int32x4 cv::v_pack_triplets(const v_int32x4 & vec)
```

AST · строки 2435–2435

```
2435 Возвращает vec
```

<a id="sym-706462"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2436 · function

```
v_uint32x4 cv::v_pack_triplets(const v_uint32x4 & vec)
```

AST · строки 2436–2436

```
2436 Возвращает vec
```

<a id="sym-706463"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2437 · function

```
v_float32x4 cv::v_pack_triplets(const v_float32x4 & vec)
```

AST · строки 2437–2437

```
2437 Возвращает vec
```

<a id="sym-706464"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2470 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 2470–2473

```
2472 Возвращает v_float32x4(vfwcvt_f_f_v_f32m1(vle16_v_f16mf2(ptr, 4), 4))
```

<a id="sym-706465"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2475 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 2475–2478

```
2477 Вызывает vse16_v_f16mf2(ptr, vfncvt_f_f_w_f16mf2(v, 4), 4)
```

<a id="sym-706466"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2480 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 2480–2486

```
2482 Объявляет — const int N = 4;
2483 Объявляет — float buf[N];
2484 Цикл — for( int i = 0; i < N; i++ )
2484   Записывает в buf[i] значение (float)ptr[i]
2485 Возвращает v_load(buf)
```

<a id="sym-706467"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2488 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 2488–2494

```
2490 Объявляет — const int N = 4;
2491 Объявляет — float buf[N];
2492 Вызывает v_store(buf, v)
2493 Цикл — for( int i = 0; i < N; i++ )
2493   Записывает в ptr[i] значение float16_t(buf[i])
```

<a id="sym-706468"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2499 · function

```
v_int32x4 cv::v_round(const v_float32x4 & a)
```

AST · строки 2499–2502

```
2501 Возвращает v_int32x4(vfcvt_x_f_v_i32m1(a, 4))
```

<a id="sym-706469"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2504 · function

```
v_int32x4 cv::v_floor(const v_float32x4 & a)
```

AST · строки 2504–2509

```
2506 Объявляет — v_float32x4 ZP5 = v_setall_f32(0.5f);
2507 Объявляет — v_float32x4 t = a - ZP5;
2508 Возвращает v_int32x4(vfcvt_x_f_v_i32m1(t, 4))
```

<a id="sym-706470"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2511 · function

```
v_int32x4 cv::v_ceil(const v_float32x4 & a)
```

AST · строки 2511–2516

```
2513 Объявляет — v_float32x4 ZP5 = v_setall_f32(0.5f);
2514 Объявляет — v_float32x4 t = a + ZP5;
2515 Возвращает v_int32x4(vfcvt_x_f_v_i32m1(t, 4))
```

<a id="sym-706471"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2518 · function

```
v_int32x4 cv::v_trunc(const v_float32x4 & a)
```

AST · строки 2518–2521

```
2520 Возвращает v_int32x4(vfcvt_rtz_x_f_v_i32m1(a, 4))
```

<a id="sym-706472"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2523 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a)
```

AST · строки 2523–2528

```
2525 Объявляет — double arr[4] = {a.val[0], a.val[1], 0, 0};
2526 Объявляет — vfloat64m2_t tmp = vle64_v_f64m2(arr, 4);
2527 Возвращает v_int32x4(vfncvt_x_f_w_i32m1(tmp, 4))
```

<a id="sym-706473"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2530 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 2530–2535

```
2532 Объявляет — double arr[4] = {a.val[0], a.val[1], b.val[0], b.val[1]};
2533 Объявляет — vfloat64m2_t tmp = vle64_v_f64m2(arr, 4);
2534 Возвращает v_int32x4(vfncvt_x_f_w_i32m1(tmp, 4))
```

<a id="sym-706474"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2537 · function

```
v_int32x4 cv::v_floor(const v_float64x2 & a)
```

AST · строки 2537–2542

```
2539 Объявляет — double arr[4] = {a.val[0]-0.5f, a.val[1]-0.5f, 0, 0};
2540 Объявляет — vfloat64m2_t tmp = vle64_v_f64m2(arr, 4);
2541 Возвращает v_int32x4(vfncvt_x_f_w_i32m1(tmp, 4))
```

<a id="sym-706475"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2544 · function

```
v_int32x4 cv::v_ceil(const v_float64x2 & a)
```

AST · строки 2544–2549

```
2546 Объявляет — double arr[4] = {a.val[0]+0.5f, a.val[1]+0.5f, 0, 0};
2547 Объявляет — vfloat64m2_t tmp = vle64_v_f64m2(arr, 4);
2548 Возвращает v_int32x4(vfncvt_x_f_w_i32m1(tmp, 4))
```

<a id="sym-706476"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2551 · function

```
v_int32x4 cv::v_trunc(const v_float64x2 & a)
```

AST · строки 2551–2556

```
2553 Объявляет — double arr[4] = {a.val[0], a.val[1], 0, 0};
2554 Объявляет — vfloat64m2_t tmp = vle64_v_f64m2(arr, 4);
2555 Возвращает v_int32x4(vfncvt_rtz_x_f_w_i32m1(tmp, 4))
```

<a id="sym-706477"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2563 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 2563–2570

```
2565 Объявляет — int ptr[8] = {0};
2566 Объявляет — v_int32x4 t1, t2;
2567 Вызывает vse32_v_i32m2(ptr, vwmul_vv_i32m2(a, b, 8), 8)
2568 Вызывает v_load_deinterleave(ptr, t1, t2)
2569 Возвращает t1 + t2
```

<a id="sym-706478"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2571 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 2571–2578

```
2573 Объявляет — int ptr[8] = {0};
2574 Объявляет — v_int32x4 t1, t2;
2575 Вызывает vse32_v_i32m2(ptr, vwmul_vv_i32m2(a, b, 8), 8)
2576 Вызывает v_load_deinterleave(ptr, t1, t2)
2577 Возвращает t1 + t2 + c
```

<a id="sym-706479"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2581 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 2581–2588

```
2583 Объявляет — int64 ptr[4] = {0};
2584 Объявляет — v_int64x2 t1, t2;
2585 Вызывает vse64_v_i64m2(ptr, vwmul_vv_i64m2(a, b, 4), 4)
2586 Вызывает v_load_deinterleave(ptr, t1, t2)
2587 Возвращает t1 + t2
```

<a id="sym-706480"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2589 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 2589–2596

```
2591 Объявляет — int64 ptr[4] = {0};
2592 Объявляет — v_int64x2 t1, t2;
2593 Вызывает vse64_v_i64m2(ptr, vwmul_vv_i64m2(a, b, 4), 4)
2594 Вызывает v_load_deinterleave(ptr, t1, t2)
2595 Возвращает t1 + t2 + c
```

<a id="sym-706481"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2599 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 2599–2606

```
2601 Объявляет — unsigned ptr[16] = {0};
2602 Объявляет — v_uint32x4 t1, t2, t3, t4;
2603 Вызывает vse32_v_u32m4(ptr, vwcvtu_x_x_v_u32m4(vwmulu_vv_u16m2(a, b, 16), 16), 16)
2604 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2605 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706482"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2607 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 2607–2615

```
2610 Объявляет — unsigned ptr[16] = {0};
2611 Объявляет — v_uint32x4 t1, t2, t3, t4;
2612 Вызывает vse32_v_u32m4(ptr, vwcvtu_x_x_v_u32m4(vwmulu_vv_u16m2(a, b, 16), 16), 16)
2613 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2614 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706483"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2617 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 2617–2624

```
2619 Объявляет — int ptr[16] = {0};
2620 Объявляет — v_int32x4 t1, t2, t3, t4;
2621 Вызывает vse32_v_i32m4(ptr, vwcvt_x_x_v_i32m4(vwmul_vv_i16m2(a, b, 16), 16), 16)
2622 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2623 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706484"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2625 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 2625–2633

```
2628 Объявляет — int ptr[16] = {0};
2629 Объявляет — v_int32x4 t1, t2, t3, t4;
2630 Вызывает vse32_v_i32m4(ptr, vwcvt_x_x_v_i32m4(vwmul_vv_i16m2(a, b, 16), 16), 16)
2631 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2632 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706485"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2636 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 2636–2643

```
2638 Объявляет — uint64 ptr[8] = {0};
2639 Объявляет — v_uint64x2 t1, t2, t3, t4;
2640 Вызывает vse64_v_u64m4(ptr, vwcvtu_x_x_v_u64m4(vwmulu_vv_u32m2(a, b, 8), 8), 8)
2641 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2642 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706486"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2644 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 2644–2651

```
2646 Объявляет — uint64 ptr[8] = {0};
2647 Объявляет — v_uint64x2 t1, t2, t3, t4;
2648 Вызывает vse64_v_u64m4(ptr, vwcvtu_x_x_v_u64m4(vwmulu_vv_u32m2(a, b, 8), 8), 8)
2649 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2650 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706487"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2653 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 2653–2660

```
2655 Объявляет — int64 ptr[8] = {0};
2656 Объявляет — v_int64x2 t1, t2, t3, t4;
2657 Вызывает vse64_v_i64m4(ptr, vwcvt_x_x_v_i64m4(vwmul_vv_i32m2(a, b, 8), 8), 8)
2658 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2659 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706488"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2661 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 2661–2669

```
2664 Объявляет — int64 ptr[8] = {0};
2665 Объявляет — v_int64x2 t1, t2, t3, t4;
2666 Вызывает vse64_v_i64m4(ptr, vwcvt_x_x_v_i64m4(vwmul_vv_i32m2(a, b, 8), 8), 8)
2667 Вызывает v_load_deinterleave(ptr, t1, t2, t3, t4)
2668 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706489"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2673 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 2673–2674

```
2674 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-706490"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2675 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 2675–2677

```
2677 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706491"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2683 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 2683–2690

```
2685 Объявляет — int ptr[8] = {0};
2686 Вызывает vse32_v_i32m2(ptr, vwmul_vv_i32m2(a, b, 8), 8)
2687 Объявляет — v_int32x4 t1 = v_load(ptr);
2688 Объявляет — v_int32x4 t2 = v_load(ptr+4);
2689 Возвращает t1 + t2
```

<a id="sym-706492"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2691 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 2691–2698

```
2693 Объявляет — int ptr[8] = {0};
2694 Вызывает vse32_v_i32m2(ptr, vwmul_vv_i32m2(a, b, 8), 8)
2695 Объявляет — v_int32x4 t1 = v_load(ptr);
2696 Объявляет — v_int32x4 t2 = v_load(ptr+4);
2697 Возвращает t1 + t2 + c
```

<a id="sym-706493"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2701 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 2701–2708

```
2703 Объявляет — int64 ptr[4] = {0};
2704 Вызывает vse64_v_i64m2(ptr, vwmul_vv_i64m2(a, b, 4), 4)
2705 Объявляет — v_int64x2 t1 = v_load(ptr);
2706 Объявляет — v_int64x2 t2 = v_load(ptr+2);
2707 Возвращает t1 + t2
```

<a id="sym-706494"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2709 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 2709–2716

```
2711 Объявляет — int64 ptr[4] = {0};
2712 Вызывает vse64_v_i64m2(ptr, vwmul_vv_i64m2(a, b, 4), 4)
2713 Объявляет — v_int64x2 t1 = v_load(ptr);
2714 Объявляет — v_int64x2 t2 = v_load(ptr+2);
2715 Возвращает t1 + t2 + c
```

<a id="sym-706495"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2720 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 2720–2729

```
2722 Объявляет — unsigned ptr[16] = {0};
2723 Вызывает vse32_v_u32m4(ptr, vwcvtu_x_x_v_u32m4(vwmulu_vv_u16m2(a, b, 16), 16), 16)
2724 Объявляет — v_uint32x4 t1 = v_load(ptr);
2725 Объявляет — v_uint32x4 t2 = v_load(ptr+4);
2726 Объявляет — v_uint32x4 t3 = v_load(ptr+8);
2727 Объявляет — v_uint32x4 t4 = v_load(ptr+12);
2728 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706496"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2730 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 2730–2739

```
2732 Объявляет — unsigned ptr[16] = {0};
2733 Вызывает vse32_v_u32m4(ptr, vwcvtu_x_x_v_u32m4(vwmulu_vv_u16m2(a, b, 16), 16), 16)
2734 Объявляет — v_uint32x4 t1 = v_load(ptr);
2735 Объявляет — v_uint32x4 t2 = v_load(ptr+4);
2736 Объявляет — v_uint32x4 t3 = v_load(ptr+8);
2737 Объявляет — v_uint32x4 t4 = v_load(ptr+12);
2738 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706497"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2740 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 2740–2749

```
2742 Объявляет — int ptr[16] = {0};
2743 Вызывает vse32_v_i32m4(ptr, vwcvt_x_x_v_i32m4(vwmul_vv_i16m2(a, b, 16), 16), 16)
2744 Объявляет — v_int32x4 t1 = v_load(ptr);
2745 Объявляет — v_int32x4 t2 = v_load(ptr+4);
2746 Объявляет — v_int32x4 t3 = v_load(ptr+8);
2747 Объявляет — v_int32x4 t4 = v_load(ptr+12);
2748 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706498"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2750 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 2750–2759

```
2752 Объявляет — int ptr[16] = {0};
2753 Вызывает vse32_v_i32m4(ptr, vwcvt_x_x_v_i32m4(vwmul_vv_i16m2(a, b, 16), 16), 16)
2754 Объявляет — v_int32x4 t1 = v_load(ptr);
2755 Объявляет — v_int32x4 t2 = v_load(ptr+4);
2756 Объявляет — v_int32x4 t3 = v_load(ptr+8);
2757 Объявляет — v_int32x4 t4 = v_load(ptr+12);
2758 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706499"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2762 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 2762–2771

```
2764 Объявляет — uint64 ptr[8] = {0};
2765 Вызывает vse64_v_u64m4(ptr, vwcvtu_x_x_v_u64m4(vwmulu_vv_u32m2(a, b, 8), 8), 8)
2766 Объявляет — v_uint64x2 t1 = v_load(ptr);
2767 Объявляет — v_uint64x2 t2 = v_load(ptr+2);
2768 Объявляет — v_uint64x2 t3 = v_load(ptr+4);
2769 Объявляет — v_uint64x2 t4 = v_load(ptr+6);
2770 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706500"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2772 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 2772–2781

```
2774 Объявляет — uint64 ptr[8] = {0};
2775 Вызывает vse64_v_u64m4(ptr, vwcvtu_x_x_v_u64m4(vwmulu_vv_u32m2(a, b, 8), 8), 8)
2776 Объявляет — v_uint64x2 t1 = v_load(ptr);
2777 Объявляет — v_uint64x2 t2 = v_load(ptr+2);
2778 Объявляет — v_uint64x2 t3 = v_load(ptr+4);
2779 Объявляет — v_uint64x2 t4 = v_load(ptr+6);
2780 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706501"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2782 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 2782–2791

```
2784 Объявляет — int64 ptr[8] = {0};
2785 Вызывает vse64_v_i64m4(ptr, vwcvt_x_x_v_i64m4(vwmul_vv_i32m2(a, b, 8), 8), 8)
2786 Объявляет — v_int64x2 t1 = v_load(ptr);
2787 Объявляет — v_int64x2 t2 = v_load(ptr+2);
2788 Объявляет — v_int64x2 t3 = v_load(ptr+4);
2789 Объявляет — v_int64x2 t4 = v_load(ptr+6);
2790 Возвращает t1 + t2 + t3 + t4
```

<a id="sym-706502"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2792 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 2792–2801

```
2794 Объявляет — int64 ptr[8] = {0};
2795 Вызывает vse64_v_i64m4(ptr, vwcvt_x_x_v_i64m4(vwmul_vv_i32m2(a, b, 8), 8), 8)
2796 Объявляет — v_int64x2 t1 = v_load(ptr);
2797 Объявляет — v_int64x2 t2 = v_load(ptr+2);
2798 Объявляет — v_int64x2 t3 = v_load(ptr+4);
2799 Объявляет — v_int64x2 t4 = v_load(ptr+6);
2800 Возвращает t1 + t2 + t3 + t4 + c
```

<a id="sym-706503"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2805 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 2805–2806

```
2806 Возвращает v_cvt_f64(v_dotprod_fast(a, b))
```

<a id="sym-706504"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2807 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 2807–2808

```
2808 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706505"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2812 · function

```
v_float32x4 cv::v_matmul(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & m3)
```

AST · строки 2812–2821

```
2816 Объявляет — vfloat32m1_t res = vfmul_vf_f32m1(m0, v_extract_n<0>(v), 4);
2817 Записывает в res значение vfmacc_vf_f32m1(res, v_extract_n<1>(v), m1, 4)
2818 Записывает в res значение vfmacc_vf_f32m1(res, v_extract_n<2>(v), m2, 4)
2819 Записывает в res значение vfmacc_vf_f32m1(res, v_extract_n<3>(v), m3, 4)
2820 Возвращает v_float32x4(res)
```

<a id="sym-706506"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2823 · function

```
v_float32x4 cv::v_matmuladd(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & a)
```

AST · строки 2823–2831

```
2827 Объявляет — vfloat32m1_t res = vfmul_vf_f32m1(m0, v_extract_n<0>(v), 4);
2828 Записывает в res значение vfmacc_vf_f32m1(res, v_extract_n<1>(v), m1, 4)
2829 Записывает в res значение vfmacc_vf_f32m1(res, v_extract_n<2>(v), m2, 4)
2830 Возвращает v_float32x4(res) + a
```

<a id="sym-706507"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2849 · function

```
cv::v_mul_hi(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 2849–2852

```
2851 Возвращает v_int16x8(vnsra_wx_i16m1(vwmul_vv_i32m2(a, b, 8), 16, 8))
```

<a id="sym-706508"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2853 · function

```
v_uint16x8 cv::v_mul_hi(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 2853–2856

```
2855 Возвращает v_uint16x8(vnsrl_wx_u16m1(vwmulu_vv_u32m2(a, b, 8), 16, 8))
```

<a id="sym-706509"></a>

## cv::OPENCV_HAL_IMPL_RVV_MUL_SAT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv.hpp, строка 2874 · function

```
cv::OPENCV_HAL_IMPL_RVV_MUL_SAT(v_uint8x16,v_uint16x8)
```

Границы Ctags · строки 2874–2880

```
2880 Пустое тело функции.
```

<a id="sym-706510"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 29 · function

```
cv::v_uint8x16::v_uint8x16()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-706511"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 30 · function

```
cv::v_uint8x16::v_uint8x16(vuint8m1_t v)
```

AST · строки 30–30

```
30 Инициализирует — : val(v)
30 Пустое тело функции.
```

<a id="sym-706512"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 31 · function

```
cv::v_uint8x16::v_uint8x16(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15)
```

AST · строки 31–36

```
34 Объявляет — uchar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
35 Записывает в val значение (vuint8m1_t)vle_v_u8m1((unsigned char*)v, 16)
```

<a id="sym-706513"></a>

## cv::v_uint8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 37 · function

```
uchar cv::v_uint8x16::get0() const
```

Возвращает результат vmv_x_s_u8m1_u8 с аргументами val, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает vmv_x_s_u8m1_u8(val, 16)
```

<a id="sym-706514"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 50 · function

```
cv::v_int8x16::v_int8x16()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-706515"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 51 · function

```
cv::v_int8x16::v_int8x16(vint8m1_t v)
```

AST · строки 51–51

```
51 Инициализирует — : val(v)
51 Пустое тело функции.
```

<a id="sym-706516"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 52 · function

```
cv::v_int8x16::v_int8x16(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15)
```

AST · строки 52–57

```
55 Объявляет — schar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
56 Записывает в val значение (vint8m1_t)vle_v_i8m1((schar*)v, 16)
```

<a id="sym-706517"></a>

## cv::v_int8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 58 · function

```
schar cv::v_int8x16::get0() const
```

Возвращает результат vmv_x_s_i8m1_i8 с аргументами val, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает vmv_x_s_i8m1_i8(val, 16)
```

<a id="sym-706518"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 71 · function

```
cv::v_uint16x8::v_uint16x8()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-706519"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 72 · function

```
cv::v_uint16x8::v_uint16x8(vuint16m1_t v)
```

AST · строки 72–72

```
72 Инициализирует — : val(v)
72 Пустое тело функции.
```

<a id="sym-706520"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 73 · function

```
cv::v_uint16x8::v_uint16x8(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7)
```

AST · строки 73–77

```
75 Объявляет — ushort v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
76 Записывает в val значение (vuint16m1_t)vle_v_u16m1((unsigned short*)v, 8)
```

<a id="sym-706521"></a>

## cv::v_uint16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 78 · function

```
ushort cv::v_uint16x8::get0() const
```

Возвращает результат vmv_x_s_u16m1_u16 с аргументами val, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает vmv_x_s_u16m1_u16(val, 8)
```

<a id="sym-706522"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 91 · function

```
cv::v_int16x8::v_int16x8()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-706523"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 92 · function

```
cv::v_int16x8::v_int16x8(vint16m1_t v)
```

AST · строки 92–92

```
92 Инициализирует — : val(v)
92 Пустое тело функции.
```

<a id="sym-706524"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 93 · function

```
cv::v_int16x8::v_int16x8(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7)
```

AST · строки 93–97

```
95 Объявляет — short v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
96 Записывает в val значение (vint16m1_t)vle_v_i16m1((signed short*)v, 8)
```

<a id="sym-706525"></a>

## cv::v_int16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 98 · function

```
short cv::v_int16x8::get0() const
```

Возвращает результат vmv_x_s_i16m1_i16 с аргументами val, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает vmv_x_s_i16m1_i16(val, 8)
```

<a id="sym-706526"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 111 · function

```
cv::v_uint32x4::v_uint32x4()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-706527"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 112 · function

```
cv::v_uint32x4::v_uint32x4(vuint32m1_t v)
```

AST · строки 112–112

```
112 Инициализирует — : val(v)
112 Пустое тело функции.
```

<a id="sym-706528"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 113 · function

```
cv::v_uint32x4::v_uint32x4(unsigned v0,unsigned v1,unsigned v2,unsigned v3)
```

AST · строки 113–117

```
115 Объявляет — unsigned v[] = {v0, v1, v2, v3};
116 Записывает в val значение (vuint32m1_t)vle_v_u32m1((unsigned int*)v, 4)
```

<a id="sym-706529"></a>

## cv::v_uint32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 118 · function

```
unsigned cv::v_uint32x4::get0() const
```

Возвращает результат vmv_x_s_u32m1_u32 с аргументами val, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает vmv_x_s_u32m1_u32(val, 4)
```

<a id="sym-706530"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 131 · function

```
cv::v_int32x4::v_int32x4()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-706531"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 132 · function

```
cv::v_int32x4::v_int32x4(vint32m1_t v)
```

AST · строки 132–132

```
132 Инициализирует — : val(v)
132 Пустое тело функции.
```

<a id="sym-706532"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 133 · function

```
cv::v_int32x4::v_int32x4(int v0,int v1,int v2,int v3)
```

AST · строки 133–137

```
135 Объявляет — int v[] = {v0, v1, v2, v3};
136 Записывает в val значение (vint32m1_t)vle_v_i32m1((signed int*)v, 4)
```

<a id="sym-706533"></a>

## cv::v_int32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 138 · function

```
int cv::v_int32x4::get0() const
```

Возвращает результат vmv_x_s_i32m1_i32 с аргументами val, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает vmv_x_s_i32m1_i32(val, 4)
```

<a id="sym-706534"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 150 · function

```
cv::v_float32x4::v_float32x4()
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-706535"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 151 · function

```
cv::v_float32x4::v_float32x4(vfloat32m1_t v)
```

AST · строки 151–151

```
151 Инициализирует — : val(v)
151 Пустое тело функции.
```

<a id="sym-706536"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 152 · function

```
cv::v_float32x4::v_float32x4(float v0,float v1,float v2,float v3)
```

AST · строки 152–156

```
154 Объявляет — float v[] = {v0, v1, v2, v3};
155 Записывает в val значение (vfloat32m1_t)vle_v_f32m1((float*)v, 4)
```

<a id="sym-706537"></a>

## cv::v_float32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 157 · function

```
float cv::v_float32x4::get0() const
```

Возвращает результат vfmv_f_s_f32m1_f32 с аргументами val, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает vfmv_f_s_f32m1_f32(val, 4)
```

<a id="sym-706538"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 169 · function

```
cv::v_uint64x2::v_uint64x2()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-706539"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 170 · function

```
cv::v_uint64x2::v_uint64x2(vuint64m1_t v)
```

AST · строки 170–170

```
170 Инициализирует — : val(v)
170 Пустое тело функции.
```

<a id="sym-706540"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 171 · function

```
cv::v_uint64x2::v_uint64x2(uint64 v0,uint64 v1)
```

AST · строки 171–175

```
173 Объявляет — uint64 v[] = {v0, v1};
174 Записывает в val значение (vuint64m1_t)vle_v_u64m1((unsigned long*)v, 2)
```

<a id="sym-706541"></a>

## cv::v_uint64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 176 · function

```
uint64 cv::v_uint64x2::get0() const
```

Возвращает результат vmv_x_s_u64m1_u64 с аргументами val, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает vmv_x_s_u64m1_u64(val, 2)
```

<a id="sym-706542"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 188 · function

```
cv::v_int64x2::v_int64x2()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-706543"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 189 · function

```
cv::v_int64x2::v_int64x2(vint64m1_t v)
```

AST · строки 189–189

```
189 Инициализирует — : val(v)
189 Пустое тело функции.
```

<a id="sym-706544"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 190 · function

```
cv::v_int64x2::v_int64x2(int64 v0,int64 v1)
```

AST · строки 190–194

```
192 Объявляет — int64 v[] = {v0, v1};
193 Записывает в val значение (vint64m1_t)vle_v_i64m1((long*)v, 2)
```

<a id="sym-706545"></a>

## cv::v_int64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 195 · function

```
int64 cv::v_int64x2::get0() const
```

Возвращает результат vmv_x_s_i64m1_i64 с аргументами val, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает vmv_x_s_i64m1_i64(val, 2)
```

<a id="sym-706546"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 207 · function

```
cv::v_float64x2::v_float64x2()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-706547"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 208 · function

```
cv::v_float64x2::v_float64x2(vfloat64m1_t v)
```

AST · строки 208–208

```
208 Инициализирует — : val(v)
208 Пустое тело функции.
```

<a id="sym-706548"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 209 · function

```
cv::v_float64x2::v_float64x2(double v0,double v1)
```

AST · строки 209–213

```
211 Объявляет — double v[] = {v0, v1};
212 Записывает в val значение (vfloat64m1_t)vle_v_f64m1((double*)v, 2)
```

<a id="sym-706549"></a>

## cv::v_float64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 214 · function

```
double cv::v_float64x2::get0() const
```

Возвращает результат vfmv_f_s_f64m1_f64 с аргументами val, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает vfmv_f_s_f64m1_f64(val, 2)
```

<a id="sym-706550"></a>

## cv::OPENCV_HAL_IMPL_RISCVV_INIT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 235 · function

```
cv::OPENCV_HAL_IMPL_RISCVV_INIT(uint8x16,vuint8,u8)
```

Границы Ctags · строки 235–257

```
257 Возвращает v_float32x4((vfloat32m1_t){0})
```

<a id="sym-706551"></a>

## cv::v_setall_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 258 · function

```
v_float32x4 cv::v_setall_f32(float v)
```

AST · строки 258–258

```
258 Возвращает v_float32x4(vfmv_v_f_f32m1(v, 4))
```

<a id="sym-706552"></a>

## cv::v_setzero_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 260 · function

```
v_float64x2 cv::v_setzero_f64()
```

AST · строки 260–260

```
260 Возвращает v_float64x2(vfmv_v_f_f64m1(0, 2))
```

<a id="sym-706553"></a>

## cv::v_setall_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 261 · function

```
v_float64x2 cv::v_setall_f64(double v)
```

AST · строки 261–261

```
261 Возвращает v_float64x2(vfmv_v_f_f64m1(v, 2))
```

<a id="sym-706554"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 307 · function

```
cv::operator /(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 307–310

```
309 Возвращает v_float32x4(vfdiv_vv_f32m1(a.val, b.val, 4))
```

<a id="sym-706555"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 311 · function

```
v_float32x4 & cv::operator /=(v_float32x4 & a,const v_float32x4 & b)
```

Границы Ctags · строки 311–315

```
313 Записывает в a.val значение vfdiv_vv_f32m1(a.val, b.val, 4)
314 Возвращает a
```

<a id="sym-706556"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 320 · function

```
cv::operator /(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 320–323

```
322 Возвращает v_float64x2(vfdiv_vv_f64m1(a.val, b.val, 2))
```

<a id="sym-706557"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 324 · function

```
v_float64x2 & cv::operator /=(v_float64x2 & a,const v_float64x2 & b)
```

Границы Ctags · строки 324–328

```
326 Записывает в a.val значение vfdiv_vv_f64m1(a.val, b.val, 2)
327 Возвращает a
```

<a id="sym-706558"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 359 · function

```
cv::v_sqrt(const v_float32x4 & x)
```

AST · строки 359–362

```
361 Возвращает v_float32x4(vfsqrt_v_f32m1(x.val, 4))
```

<a id="sym-706559"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 364 · function

```
v_float32x4 cv::v_invsqrt(const v_float32x4 & x)
```

AST · строки 364–367

```
366 Возвращает v_float32x4(vfrdiv_vf_f32m1(vfsqrt_v_f32m1(x.val, 4), 1, 4))
```

<a id="sym-706560"></a>

## cv::v_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 369 · function

```
v_float32x4 cv::v_magnitude(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 369–373

```
371 Объявляет — v_float32x4 x(vfmacc_vv_f32m1(vfmul_vv_f32m1(a.val, a.val, 4), b.val, b.val, 4));
372 Возвращает v_sqrt(x)
```

<a id="sym-706561"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 375 · function

```
v_float32x4 cv::v_sqr_magnitude(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 375–378

```
377 Возвращает v_float32x4(vfmacc_vv_f32m1(vfmul_vv_f32m1(a.val, a.val, 4), b.val, b.val, 4))
```

<a id="sym-706562"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 380 · function

```
v_float32x4 cv::v_fma(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

AST · строки 380–383

```
382 Возвращает v_float32x4(vfmacc_vv_f32m1(c.val, a.val, b.val, 4))
```

<a id="sym-706563"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 385 · function

```
v_int32x4 cv::v_fma(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

AST · строки 385–388

```
387 Возвращает v_int32x4(vmacc_vv_i32m1(c.val, a.val, b.val, 4))
```

<a id="sym-706564"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 390 · function

```
v_float32x4 cv::v_muladd(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает v_fma(a, b, c)
```

<a id="sym-706565"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 395 · function

```
v_int32x4 cv::v_muladd(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает v_fma(a, b, c)
```

<a id="sym-706566"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 400 · function

```
v_float32x4 cv::v_matmul(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & m3)
```

AST · строки 400–409

```
404 Объявляет — vfloat32m1_t res = vfmul_vf_f32m1(m0.val, v.val[0], 4);
405 Записывает в res значение vfmacc_vf_f32m1(res, v.val[1], m1.val, 4)
406 Записывает в res значение vfmacc_vf_f32m1(res, v.val[2], m2.val, 4)
407 Записывает в res значение vfmacc_vf_f32m1(res, v.val[3], m3.val, 4)
408 Возвращает v_float32x4(res)
```

<a id="sym-706567"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 411 · function

```
v_float32x4 cv::v_matmuladd(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & a)
```

AST · строки 411–420

```
415 Объявляет — vfloat32m1_t res = vfmul_vf_f32m1(m0.val, v.val[0], 4);
416 Записывает в res значение vfmacc_vf_f32m1(res, v.val[1], m1.val, 4)
417 Записывает в res значение vfmacc_vf_f32m1(res, v.val[2], m2.val, 4)
418 Записывает в res значение vfadd_vv_f32m1(res, a.val, 4)
419 Возвращает v_float32x4(res)
```

<a id="sym-706568"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 422 · function

```
v_float64x2 cv::v_sqrt(const v_float64x2 & x)
```

AST · строки 422–425

```
424 Возвращает v_float64x2(vfsqrt_v_f64m1(x.val, 2))
```

<a id="sym-706569"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 427 · function

```
v_float64x2 cv::v_invsqrt(const v_float64x2 & x)
```

AST · строки 427–430

```
429 Возвращает v_float64x2(vfrdiv_vf_f64m1(vfsqrt_v_f64m1(x.val, 2), 1, 2))
```

<a id="sym-706570"></a>

## cv::v_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 432 · function

```
v_float64x2 cv::v_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 432–436

```
434 Объявляет — v_float64x2 x(vfmacc_vv_f64m1(vfmul_vv_f64m1(a.val, a.val, 2), b.val, b.val, 2));
435 Возвращает v_sqrt(x)
```

<a id="sym-706571"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 438 · function

```
v_float64x2 cv::v_sqr_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 438–441

```
440 Возвращает v_float64x2(vfmacc_vv_f64m1(vfmul_vv_f64m1(a.val, a.val, 2), b.val, b.val, 2))
```

<a id="sym-706572"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 443 · function

```
v_float64x2 cv::v_fma(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_HAL_INTRIN_RISCVV_HPP
```

AST · строки 443–446

```
445 Возвращает v_float64x2(vfmacc_vv_f64m1(c.val, a.val, b.val, 2))
```

<a id="sym-706573"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 448 · function

```
v_float64x2 cv::v_muladd(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает v_fma(a, b, c)
```

<a id="sym-706574"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 486 · function

```
cv::operator ~(const v_float32x4 & a)
```

AST · строки 486–489

```
488 Возвращает v_float32x4((vfloat32m1_t)(vnot_v_i32m1((vint32m1_t)(a.val), 4)))
```

<a id="sym-706575"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 506 · function

```
cv::operator ~(const v_float64x2 & a)
```

AST · строки 506–509

```
508 Возвращает v_float64x2((vfloat64m1_t)(vnot_v_i64m1((vint64m1_t)(a.val), 2)))
```

<a id="sym-706576"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 510 · function

```
v_int16x8 cv::v_mul_hi(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 510–513

```
512 Возвращает v_int16x8(vmulh_vv_i16m1(a.val, b.val, 8))
```

<a id="sym-706577"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 514 · function

```
v_uint16x8 cv::v_mul_hi(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 514–517

```
516 Возвращает v_uint16x8(vmulhu_vv_u16m1(a.val, b.val, 8))
```

<a id="sym-706578"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 527 · function

```
v_uint32x4 cv::v_abs(v_int32x4 x)
```

AST · строки 527–531

```
529 Объявляет — vbool32_t mask=vmslt_vx_i32m1_b32(x.val, 0, 4);
530 Возвращает v_uint32x4((vuint32m1_t)vrsub_vx_i32m1_m(mask, x.val, x.val, 0, 4))
```

<a id="sym-706579"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 533 · function

```
v_uint16x8 cv::v_abs(v_int16x8 x)
```

AST · строки 533–537

```
535 Объявляет — vbool16_t mask=vmslt_vx_i16m1_b16(x.val, 0, 8);
536 Возвращает v_uint16x8((vuint16m1_t)vrsub_vx_i16m1_m(mask, x.val, x.val, 0, 8))
```

<a id="sym-706580"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 539 · function

```
v_uint8x16 cv::v_abs(v_int8x16 x)
```

AST · строки 539–543

```
541 Объявляет — vbool8_t mask=vmslt_vx_i8m1_b8(x.val, 0, 16);
542 Возвращает v_uint8x16((vuint8m1_t)vrsub_vx_i8m1_m(mask, x.val, x.val, 0, 16))
```

<a id="sym-706581"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 545 · function

```
v_float32x4 cv::v_abs(v_float32x4 x)
```

AST · строки 545–548

```
547 Возвращает (v_float32x4)vfsgnjx_vv_f32m1(x.val, x.val, 4)
```

<a id="sym-706582"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 550 · function

```
v_float64x2 cv::v_abs(v_float64x2 x)
```

AST · строки 550–553

```
552 Возвращает (v_float64x2)vfsgnjx_vv_f64m1(x.val, x.val, 2)
```

<a id="sym-706583"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 555 · function

```
v_float32x4 cv::v_absdiff(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 555–559

```
557 Объявляет — vfloat32m1_t ret = vfsub_vv_f32m1(a.val, b.val, 4);
558 Возвращает (v_float32x4)vfsgnjx_vv_f32m1(ret, ret, 4)
```

<a id="sym-706584"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 561 · function

```
v_float64x2 cv::v_absdiff(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 561–565

```
563 Объявляет — vfloat64m1_t ret = vfsub_vv_f64m1(a.val, b.val, 2);
564 Возвращает (v_float64x2)vfsgnjx_vv_f64m1(ret, ret, 2)
```

<a id="sym-706585"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 579 · function

```
cv::v_absdiffs(v_int8x16 a,v_int8x16 b)
```

AST · строки 579–583

```
580 Объявляет — vint8m1_t vmax = vmax_vv_i8m1(a.val, b.val, 16);
581 Объявляет — vint8m1_t vmin = vmin_vv_i8m1(a.val, b.val, 16);
582 Возвращает v_int8x16(vssub_vv_i8m1(vmax, vmin, 16))
```

<a id="sym-706586"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 584 · function

```
v_int16x8 cv::v_absdiffs(v_int16x8 a,v_int16x8 b)
```

AST · строки 584–588

```
585 Объявляет — vint16m1_t vmax = vmax_vv_i16m1(a.val, b.val, 8);
586 Объявляет — vint16m1_t vmin = vmin_vv_i16m1(a.val, b.val, 8);
587 Возвращает v_int16x8(vssub_vv_i16m1(vmax, vmin, 8))
```

<a id="sym-706587"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 602 · function

```
cv::v_mul_expand(const v_int8x16 & a,const v_int8x16 & b,v_int16x8 & c,v_int16x8 & d)
```

AST · строки 602–609

```
605 Объявляет — vint16m2_t res = vundefined_i16m2();
606 Записывает в res значение vwmul_vv_i16m2(a.val, b.val, 16)
607 Записывает в c.val значение vget_i16m2_i16m1(res, 0)
608 Записывает в d.val значение vget_i16m2_i16m1(res, 1)
```

<a id="sym-706588"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 611 · function

```
void cv::v_mul_expand(const v_uint8x16 & a,const v_uint8x16 & b,v_uint16x8 & c,v_uint16x8 & d)
```

AST · строки 611–618

```
614 Объявляет — vuint16m2_t res = vundefined_u16m2();
615 Записывает в res значение vwmulu_vv_u16m2(a.val, b.val, 16)
616 Записывает в c.val значение vget_u16m2_u16m1(res, 0)
617 Записывает в d.val значение vget_u16m2_u16m1(res, 1)
```

<a id="sym-706589"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 620 · function

```
void cv::v_mul_expand(const v_int16x8 & a,const v_int16x8 & b,v_int32x4 & c,v_int32x4 & d)
```

AST · строки 620–627

```
623 Объявляет — vint32m2_t res = vundefined_i32m2();
624 Записывает в res значение vwmul_vv_i32m2(a.val, b.val, 8)
625 Записывает в c.val значение vget_i32m2_i32m1(res, 0)
626 Записывает в d.val значение vget_i32m2_i32m1(res, 1)
```

<a id="sym-706590"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 629 · function

```
void cv::v_mul_expand(const v_uint16x8 & a,const v_uint16x8 & b,v_uint32x4 & c,v_uint32x4 & d)
```

AST · строки 629–636

```
632 Объявляет — vuint32m2_t res = vundefined_u32m2();
633 Записывает в res значение vwmulu_vv_u32m2(a.val, b.val, 8)
634 Записывает в c.val значение vget_u32m2_u32m1(res, 0)
635 Записывает в d.val значение vget_u32m2_u32m1(res, 1)
```

<a id="sym-706591"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 638 · function

```
void cv::v_mul_expand(const v_int32x4 & a,const v_int32x4 & b,v_int64x2 & c,v_int64x2 & d)
```

AST · строки 638–645

```
641 Объявляет — vint64m2_t res = vundefined_i64m2();
642 Записывает в res значение vwmul_vv_i64m2(a.val, b.val, 4)
643 Записывает в c.val значение vget_i64m2_i64m1(res, 0)
644 Записывает в d.val значение vget_i64m2_i64m1(res, 1)
```

<a id="sym-706592"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 647 · function

```
void cv::v_mul_expand(const v_uint32x4 & a,const v_uint32x4 & b,v_uint64x2 & c,v_uint64x2 & d)
```

AST · строки 647–654

```
650 Объявляет — vuint64m2_t res = vundefined_u64m2();
651 Записывает в res значение vwmulu_vv_u64m2(a.val, b.val, 4)
652 Записывает в c.val значение vget_u64m2_u64m1(res, 0)
653 Записывает в d.val значение vget_u64m2_u64m1(res, 1)
```

<a id="sym-706593"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 670 · function

```
cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 670–676

```
672 Объявляет — vint32m2_t res = vundefined_i32m2();
673 Записывает в res значение vwmul_vv_i32m2(a.val, b.val, 8)
674 Записывает в res значение vrgather_vv_i32m2(res, (vuint32m2_t){0, 2, 4, 6, 1, 3, 5, 7}, 8)
675 Возвращает v_int32x4(vadd_vv_i32m1(vget_i32m2_i32m1(res, 0), vget_i32m2_i32m1(res, 1), 4))
```

<a id="sym-706594"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 677 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 677–683

```
679 Объявляет — vint32m2_t res = vundefined_i32m2();
680 Записывает в res значение vwmul_vv_i32m2(a.val, b.val, 8)
681 Записывает в res значение vrgather_vv_i32m2(res, (vuint32m2_t){0, 2, 4, 6, 1, 3, 5, 7}, 8)
682 Возвращает v_int32x4(vadd_vv_i32m1(vadd_vv_i32m1(vget_i32m2_i32m1(res, 0),vget_i32m2_i32m1(res, 1), 4), c.val, 4))
```

<a id="sym-706595"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 686 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 686–692

```
688 Объявляет — vint64m2_t res = vundefined_i64m2();
689 Записывает в res значение vwmul_vv_i64m2(a.val, b.val, 4)
690 Записывает в res значение vrgather_vv_i64m2(res, (vuint64m2_t){0, 2, 1, 3}, 4)
691 Возвращает v_int64x2(vadd_vv_i64m1(vget_i64m2_i64m1(res, 0), vget_i64m2_i64m1(res, 1), 2))
```

<a id="sym-706596"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 693 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 693–699

```
695 Объявляет — vint64m2_t res = vundefined_i64m2();
696 Записывает в res значение vwmul_vv_i64m2(a.val, b.val, 4)
697 Записывает в res значение vrgather_vv_i64m2(res, (vuint64m2_t){0, 2, 1, 3}, 4)
698 Возвращает v_int64x2(vadd_vv_i64m1(vadd_vv_i64m1(vget_i64m2_i64m1(res, 0), vget_i64m2_i64m1(res, 1), 2), c.val, 2))
```

<a id="sym-706597"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 702 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 702–710

```
704 Объявляет — vuint16m2_t v1 = vundefined_u16m2();
705 Объявляет — vuint32m2_t v2 = vundefined_u32m2();
706 Записывает в v1 значение vwmulu_vv_u16m2(a.val, b.val, 16)
707 Записывает в v1 значение vrgather_vv_u16m2(v1, (vuint16m2_t){0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15}, 16)
708 Записывает в v2 значение vwaddu_vv_u32m2(vget_u16m2_u16m1(v1, 0), vget_u16m2_u16m1(v1, 1), 8)
709 Возвращает v_uint32x4(vadd_vv_u32m1(vget_u32m2_u32m1(v2, 0), vget_u32m2_u32m1(v2, 1), 4))
```

<a id="sym-706598"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 712 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 712–721

```
715 Объявляет — vuint16m2_t v1 = vundefined_u16m2();
716 Объявляет — vuint32m2_t v2 = vundefined_u32m2();
717 Записывает в v1 значение vwmulu_vv_u16m2(a.val, b.val, 16)
718 Записывает в v1 значение vrgather_vv_u16m2(v1, (vuint16m2_t){0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15}, 16)
719 Записывает в v2 значение vwaddu_vv_u32m2(vget_u16m2_u16m1(v1, 0), vget_u16m2_u16m1(v1, 1), 8)
720 Возвращает v_uint32x4(vadd_vv_u32m1(vadd_vv_u32m1(vget_u32m2_u32m1(v2, 0), vget_u32m2_u32m1(v2, 1), 4), c.val, 4))
```

<a id="sym-706599"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 723 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 723–731

```
725 Объявляет — vint16m2_t v1 = vundefined_i16m2();
726 Объявляет — vint32m2_t v2 = vundefined_i32m2();
727 Записывает в v1 значение vwmul_vv_i16m2(a.val, b.val, 16)
728 Записывает в v1 значение vrgather_vv_i16m2(v1, (vuint16m2_t){0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15}, 16)
729 Записывает в v2 значение vwadd_vv_i32m2(vget_i16m2_i16m1(v1, 0), vget_i16m2_i16m1(v1, 1), 8)
730 Возвращает v_int32x4(vadd_vv_i32m1(vget_i32m2_i32m1(v2, 0), vget_i32m2_i32m1(v2, 1), 4))
```

<a id="sym-706600"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 733 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 733–742

```
736 Объявляет — vint16m2_t v1 = vundefined_i16m2();
737 Объявляет — vint32m2_t v2 = vundefined_i32m2();
738 Записывает в v1 значение vwmul_vv_i16m2(a.val, b.val, 16)
739 Записывает в v1 значение vrgather_vv_i16m2(v1, (vuint16m2_t){0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15}, 16)
740 Записывает в v2 значение vwadd_vv_i32m2(vget_i16m2_i16m1(v1, 0), vget_i16m2_i16m1(v1, 1), 8)
741 Возвращает v_int32x4(vadd_vv_i32m1(vadd_vv_i32m1(vget_i32m2_i32m1(v2, 0), vget_i32m2_i32m1(v2, 1), 4), c.val, 4))
```

<a id="sym-706601"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 744 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 744–752

```
746 Объявляет — vuint32m2_t v1 = vundefined_u32m2();
747 Объявляет — vuint64m2_t v2 = vundefined_u64m2();
748 Записывает в v1 значение vwmulu_vv_u32m2(a.val, b.val, 8)
749 Записывает в v1 значение vrgather_vv_u32m2(v1, (vuint32m2_t){0, 4, 1, 5, 2, 6, 3, 7}, 8)
750 Записывает в v2 значение vwaddu_vv_u64m2(vget_u32m2_u32m1(v1, 0), vget_u32m2_u32m1(v1, 1), 4)
751 Возвращает v_uint64x2(vadd_vv_u64m1(vget_u64m2_u64m1(v2, 0), vget_u64m2_u64m1(v2, 1), 2))
```

<a id="sym-706602"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 754 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 754–763

```
757 Объявляет — vuint32m2_t v1 = vundefined_u32m2();
758 Объявляет — vuint64m2_t v2 = vundefined_u64m2();
759 Записывает в v1 значение vwmulu_vv_u32m2(a.val, b.val, 8)
760 Записывает в v1 значение vrgather_vv_u32m2(v1, (vuint32m2_t){0, 4, 1, 5, 2, 6, 3, 7}, 8)
761 Записывает в v2 значение vwaddu_vv_u64m2(vget_u32m2_u32m1(v1, 0), vget_u32m2_u32m1(v1, 1), 4)
762 Возвращает v_uint64x2(vadd_vv_u64m1(vadd_vv_u64m1(vget_u64m2_u64m1(v2, 0), vget_u64m2_u64m1(v2, 1), 2), c.val, 2))
```

<a id="sym-706603"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 765 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 765–773

```
767 Объявляет — vint32m2_t v1 = vundefined_i32m2();
768 Объявляет — vint64m2_t v2 = vundefined_i64m2();
769 Записывает в v1 значение vwmul_vv_i32m2(a.val, b.val, 8)
770 Записывает в v1 значение vrgather_vv_i32m2(v1, (vuint32m2_t){0, 4, 1, 5, 2, 6, 3, 7}, 8)
771 Записывает в v2 значение vwadd_vv_i64m2(vget_i32m2_i32m1(v1, 0), vget_i32m2_i32m1(v1, 1), 4)
772 Возвращает v_int64x2(vadd_vv_i64m1(vget_i64m2_i64m1(v2, 0), vget_i64m2_i64m1(v2, 1), 2))
```

<a id="sym-706604"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 775 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 775–784

```
778 Объявляет — vint32m2_t v1 = vundefined_i32m2();
779 Объявляет — vint64m2_t v2 = vundefined_i64m2();
780 Записывает в v1 значение vwmul_vv_i32m2(a.val, b.val, 8)
781 Записывает в v1 значение vrgather_vv_i32m2(v1, (vuint32m2_t){0, 4, 1, 5, 2, 6, 3, 7}, 8)
782 Записывает в v2 значение vwadd_vv_i64m2(vget_i32m2_i32m1(v1, 0), vget_i32m2_i32m1(v1, 1), 4)
783 Возвращает v_int64x2(vadd_vv_i64m1(vadd_vv_i64m1(vget_i64m2_i64m1(v2, 0), vget_i64m2_i64m1(v2, 1), 2), c.val, 2))
```

<a id="sym-706605"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 788 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 788–793

```
790 Объявляет — vint32m2_t v1 = vundefined_i32m2();
791 Записывает в v1 значение vwmul_vv_i32m2(a.val, b.val, 8)
792 Возвращает v_int32x4(vadd_vv_i32m1(vget_i32m2_i32m1(v1, 0), vget_i32m2_i32m1(v1, 1), 4))
```

<a id="sym-706606"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 795 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 795–800

```
797 Объявляет — vint32m2_t v1 = vundefined_i32m2();
798 Записывает в v1 значение vwmul_vv_i32m2(a.val, b.val, 8)
799 Возвращает v_int32x4(vadd_vv_i32m1(vadd_vv_i32m1(vget_i32m2_i32m1(v1, 0), vget_i32m2_i32m1(v1, 1), 4), c.val, 4))
```

<a id="sym-706607"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 803 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 803–808

```
805 Объявляет — vint64m2_t v1 = vundefined_i64m2();
806 Записывает в v1 значение vwmul_vv_i64m2(a.val, b.val, 4)
807 Возвращает v_int64x2(vadd_vv_i64m1(vget_i64m2_i64m1(v1, 0), vget_i64m2_i64m1(v1, 1), 2))
```

<a id="sym-706608"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 809 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 809–814

```
811 Объявляет — vint64m2_t v1 = vundefined_i64m2();
812 Записывает в v1 значение vwmul_vv_i64m2(a.val, b.val, 8)
813 Возвращает v_int64x2(vadd_vv_i64m1(vadd_vv_i64m1(vget_i64m2_i64m1(v1, 0), vget_i64m2_i64m1(v1, 1), 4), c.val, 4))
```

<a id="sym-706609"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 817 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 817–824

```
819 Объявляет — vuint16m2_t v1 = vundefined_u16m2();
820 Объявляет — vuint32m2_t v2 = vundefined_u32m2();
821 Записывает в v1 значение vwmulu_vv_u16m2(a.val, b.val, 16)
822 Записывает в v2 значение vwaddu_vv_u32m2(vget_u16m2_u16m1(v1, 0), vget_u16m2_u16m1(v1, 1), 8)
823 Возвращает v_uint32x4(vadd_vv_u32m1(vget_u32m2_u32m1(v2, 0), vget_u32m2_u32m1(v2, 1), 4))
```

<a id="sym-706610"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 826 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 826–833

```
828 Объявляет — vuint16m2_t v1 = vundefined_u16m2();
829 Объявляет — vuint32m2_t v2 = vundefined_u32m2();
830 Записывает в v1 значение vwmulu_vv_u16m2(a.val, b.val, 16)
831 Записывает в v2 значение vwaddu_vv_u32m2(vget_u16m2_u16m1(v1, 0), vget_u16m2_u16m1(v1, 1), 8)
832 Возвращает v_uint32x4(vadd_vv_u32m1(vadd_vv_u32m1(vget_u32m2_u32m1(v2, 0), vget_u32m2_u32m1(v2, 1), 4), c.val, 4))
```

<a id="sym-706611"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 835 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 835–842

```
837 Объявляет — vint16m2_t v1 = vundefined_i16m2();
838 Объявляет — vint32m2_t v2 = vundefined_i32m2();
839 Записывает в v1 значение vwmul_vv_i16m2(a.val, b.val, 16)
840 Записывает в v2 значение vwadd_vv_i32m2(vget_i16m2_i16m1(v1, 0), vget_i16m2_i16m1(v1, 1), 8)
841 Возвращает v_int32x4(vadd_vv_i32m1(vget_i32m2_i32m1(v2, 0), vget_i32m2_i32m1(v2, 1), 4))
```

<a id="sym-706612"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 843 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 843–850

```
845 Объявляет — vint16m2_t v1 = vundefined_i16m2();
846 Объявляет — vint32m2_t v2 = vundefined_i32m2();
847 Записывает в v1 значение vwmul_vv_i16m2(a.val, b.val, 16)
848 Записывает в v2 значение vwadd_vv_i32m2(vget_i16m2_i16m1(v1, 0), vget_i16m2_i16m1(v1, 1), 8)
849 Возвращает v_int32x4(vadd_vv_i32m1(vadd_vv_i32m1(vget_i32m2_i32m1(v2, 0), vget_i32m2_i32m1(v2, 1), 4), c.val, 4))
```

<a id="sym-706613"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 853 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 853–860

```
855 Объявляет — vuint32m2_t v1 = vundefined_u32m2();
856 Объявляет — vuint64m2_t v2 = vundefined_u64m2();
857 Записывает в v1 значение vwmulu_vv_u32m2(a.val, b.val, 8)
858 Записывает в v2 значение vwaddu_vv_u64m2(vget_u32m2_u32m1(v1, 0), vget_u32m2_u32m1(v1, 1), 4)
859 Возвращает v_uint64x2(vadd_vv_u64m1(vget_u64m2_u64m1(v2, 0), vget_u64m2_u64m1(v2, 1), 2))
```

<a id="sym-706614"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 861 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 861–868

```
863 Объявляет — vuint32m2_t v1 = vundefined_u32m2();
864 Объявляет — vuint64m2_t v2 = vundefined_u64m2();
865 Записывает в v1 значение vwmulu_vv_u32m2(a.val, b.val, 8)
866 Записывает в v2 значение vwaddu_vv_u64m2(vget_u32m2_u32m1(v1, 0), vget_u32m2_u32m1(v1, 1), 4)
867 Возвращает v_uint64x2(vadd_vv_u64m1(vadd_vv_u64m1(vget_u64m2_u64m1(v2, 0), vget_u64m2_u64m1(v2, 1), 2), c.val, 2))
```

<a id="sym-706615"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 870 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 870–877

```
872 Объявляет — vint32m2_t v1 = vundefined_i32m2();
873 Объявляет — vint64m2_t v2 = vundefined_i64m2();
874 Записывает в v1 значение vwmul_vv_i32m2(a.val, b.val, 8)
875 Записывает в v2 значение vwadd_vv_i64m2(vget_i32m2_i32m1(v1, 0), vget_i32m2_i32m1(v1, 1), 4)
876 Возвращает v_int64x2(vadd_vv_i64m1(vget_i64m2_i64m1(v2, 0), vget_i64m2_i64m1(v2, 1), 2))
```

<a id="sym-706616"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 878 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 878–885

```
880 Объявляет — vint32m2_t v1 = vundefined_i32m2();
881 Объявляет — vint64m2_t v2 = vundefined_i64m2();
882 Записывает в v1 значение vwmul_vv_i32m2(a.val, b.val, 8)
883 Записывает в v2 значение vwadd_vv_i64m2(vget_i32m2_i32m1(v1, 0), vget_i32m2_i32m1(v1, 1), 4)
884 Возвращает v_int64x2(vadd_vv_i64m1(vadd_vv_i64m1(vget_i64m2_i64m1(v2, 0), vget_i64m2_i64m1(v2, 1), 2), c.val, 2))
```

<a id="sym-706617"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 910 · function

```
cv::v_reduce_sum(const v_float32x4 & a)
```

AST · строки 910–915

```
912 Объявляет — vfloat32m1_t val = vfmv_v_f_f32m1(0.0, 4);
913 Записывает в val значение vfredsum_vs_f32m1_f32m1(val, a.val, val, 4)
914 Возвращает vfmv_f_s_f32m1_f32(val, 4)
```

<a id="sym-706618"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 916 · function

```
double cv::v_reduce_sum(const v_float64x2 & a)
```

AST · строки 916–921

```
918 Объявляет — vfloat64m1_t val = vfmv_v_f_f64m1(0.0, 2);
919 Записывает в val значение vfredsum_vs_f64m1_f64m1(val, a.val, val, 2)
920 Возвращает vfmv_f_s_f64m1_f64(val, 2)
```

<a id="sym-706619"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 922 · function

```
uint64 cv::v_reduce_sum(const v_uint64x2 & a)
```

AST · строки 922–923

```
923 Возвращает vext_x_v_u64m1_u64((vuint64m1_t)a.val, 0, 2)+vext_x_v_u64m1_u64((vuint64m1_t)a.val, 1, 2)
```

<a id="sym-706620"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 925 · function

```
int64 cv::v_reduce_sum(const v_int64x2 & a)
```

AST · строки 925–926

```
926 Возвращает vext_x_v_i64m1_i64((vint64m1_t)a.val, 0, 2)+vext_x_v_i64m1_i64((vint64m1_t)a.val, 1, 2)
```

<a id="sym-706621"></a>

## cv::OPENCV_HAL_IMPL_RISCVV_REDUCE_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 938 · function

```
max cv::OPENCV_HAL_IMPL_RISCVV_REDUCE_OP(min)
```

Границы Ctags · строки 938–952

```
943 Объявляет — vfloat32m1_t a0 = vfmv_v_f_f32m1(0.0, 4);
944 Объявляет — vfloat32m1_t b0 = vfmv_v_f_f32m1(0.0, 4);
945 Объявляет — vfloat32m1_t c0 = vfmv_v_f_f32m1(0.0, 4);
946 Объявляет — vfloat32m1_t d0 = vfmv_v_f_f32m1(0.0, 4);
947 Записывает в a0 значение vfredsum_vs_f32m1_f32m1(a0, a.val, a0, 4)
948 Записывает в b0 значение vfredsum_vs_f32m1_f32m1(b0, b.val, b0, 4)
949 Записывает в c0 значение vfredsum_vs_f32m1_f32m1(c0, c.val, c0, 4)
950 Записывает в d0 значение vfredsum_vs_f32m1_f32m1(d0, d.val, d0, 4)
951 Возвращает v_float32x4(a0[0], b0[0], c0[0], d0[0])
```

<a id="sym-706622"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 954 · function

```
float cv::v_reduce_sad(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 954–962

```
956 Объявляет — vfloat32m1_t a0 = vfmv_v_f_f32m1(0.0, 4);
957 Объявляет — vfloat32m1_t x = vfsub_vv_f32m1(a.val, b.val, 4);
958 Объявляет — vbool32_t mask=vmflt_vf_f32m1_b32(x, 0, 4);
959 Объявляет — vfloat32m1_t val = vfrsub_vf_f32m1_m(mask, x, x, 0, 4);
960 Записывает в a0 значение vfredsum_vs_f32m1_f32m1(a0, val, a0, 4)
961 Возвращает a0[0]
```

<a id="sym-706623"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1025 · function

```
v_float32x4 cv::operator !=(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1025–1030

```
1027 Объявляет — vbool32_t mask = vmfne_vv_f32m1_b32(a.val, b.val, 4);
1028 Объявляет — vint32m1_t res = vmerge_vxm_i32m1(mask, vmv_v_x_i32m1(0.0, 4), -1, 4);
1029 Возвращает v_float32x4((vfloat32m1_t)res)
```

<a id="sym-706624"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1031 · function

```
v_float32x4 cv::operator <(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1031–1036

```
1033 Объявляет — vbool32_t mask = vmflt_vv_f32m1_b32(a.val, b.val, 4);
1034 Объявляет — vint32m1_t res = vmerge_vxm_i32m1(mask, vmv_v_x_i32m1(0.0, 4), -1, 4);
1035 Возвращает v_float32x4((vfloat32m1_t)res)
```

<a id="sym-706625"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1037 · function

```
v_float32x4 cv::operator <=(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1037–1042

```
1039 Объявляет — vbool32_t mask = vmfle_vv_f32m1_b32(a.val, b.val, 4);
1040 Объявляет — vint32m1_t res = vmerge_vxm_i32m1(mask, vmv_v_x_i32m1(0.0, 4), -1, 4);
1041 Возвращает v_float32x4((vfloat32m1_t)res)
```

<a id="sym-706626"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1043 · function

```
v_float32x4 cv::operator >(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1043–1048

```
1045 Объявляет — vbool32_t mask = vmfgt_vv_f32m1_b32(a.val, b.val, 4);
1046 Объявляет — vint32m1_t res = vmerge_vxm_i32m1(mask, vmv_v_x_i32m1(0.0, 4), -1, 4);
1047 Возвращает v_float32x4((vfloat32m1_t)res)
```

<a id="sym-706627"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1049 · function

```
v_float32x4 cv::operator >=(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1049–1054

```
1051 Объявляет — vbool32_t mask = vmfge_vv_f32m1_b32(a.val, b.val, 4);
1052 Объявляет — vint32m1_t res = vmerge_vxm_i32m1(mask, vmv_v_x_i32m1(0.0, 4), -1, 4);
1053 Возвращает v_float32x4((vfloat32m1_t)res)
```

<a id="sym-706628"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1055 · function

```
v_float32x4 cv::v_not_nan(const v_float32x4 & a)
```

AST · строки 1055–1060

```
1057 Объявляет — vbool32_t mask = vmford_vv_f32m1_b32(a.val, a.val, 4);
1058 Объявляет — vint32m1_t res = vmerge_vxm_i32m1(mask, vmv_v_x_i32m1(0.0, 4), -1, 4);
1059 Возвращает v_float32x4((vfloat32m1_t)res)
```

<a id="sym-706629"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1063 · function

```
v_float64x2 cv::operator ==(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1063–1068

```
1065 Объявляет — vbool64_t mask = vmfeq_vv_f64m1_b64(a.val, b.val, 2);
1066 Объявляет — vint64m1_t res = vmerge_vxm_i64m1(mask, vmv_v_x_i64m1(0.0, 2), -1, 2);
1067 Возвращает v_float64x2((vfloat64m1_t)res)
```

<a id="sym-706630"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1069 · function

```
v_float64x2 cv::operator !=(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1069–1074

```
1071 Объявляет — vbool64_t mask = vmfne_vv_f64m1_b64(a.val, b.val, 2);
1072 Объявляет — vint64m1_t res = vmerge_vxm_i64m1(mask, vmv_v_x_i64m1(0.0, 2), -1, 2);
1073 Возвращает v_float64x2((vfloat64m1_t)res)
```

<a id="sym-706631"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1075 · function

```
v_float64x2 cv::operator <(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1075–1080

```
1077 Объявляет — vbool64_t mask = vmflt_vv_f64m1_b64(a.val, b.val, 2);
1078 Объявляет — vint64m1_t res = vmerge_vxm_i64m1(mask, vmv_v_x_i64m1(0.0, 2), -1, 2);
1079 Возвращает v_float64x2((vfloat64m1_t)res)
```

<a id="sym-706632"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1081 · function

```
v_float64x2 cv::operator <=(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1081–1086

```
1083 Объявляет — vbool64_t mask = vmfle_vv_f64m1_b64(a.val, b.val, 2);
1084 Объявляет — vint64m1_t res = vmerge_vxm_i64m1(mask, vmv_v_x_i64m1(0.0, 2), -1, 2);
1085 Возвращает v_float64x2((vfloat64m1_t)res)
```

<a id="sym-706633"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1087 · function

```
v_float64x2 cv::operator >(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1087–1092

```
1089 Объявляет — vbool64_t mask = vmfgt_vv_f64m1_b64(a.val, b.val, 2);
1090 Объявляет — vint64m1_t res = vmerge_vxm_i64m1(mask, vmv_v_x_i64m1(0.0, 2), -1, 2);
1091 Возвращает v_float64x2((vfloat64m1_t)res)
```

<a id="sym-706634"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1093 · function

```
v_float64x2 cv::operator >=(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1093–1098

```
1095 Объявляет — vbool64_t mask = vmfge_vv_f64m1_b64(a.val, b.val, 2);
1096 Объявляет — vint64m1_t res = vmerge_vxm_i64m1(mask, vmv_v_x_i64m1(0.0, 2), -1, 2);
1097 Возвращает v_float64x2((vfloat64m1_t)res)
```

<a id="sym-706635"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1099 · function

```
v_float64x2 cv::v_not_nan(const v_float64x2 & a)
```

AST · строки 1099–1104

```
1101 Объявляет — vbool64_t mask = vmford_vv_f64m1_b64(a.val, a.val, 2);
1102 Объявляет — vint64m1_t res = vmerge_vxm_i64m1(mask, vmv_v_x_i64m1(0.0, 2), -1, 2);
1103 Возвращает v_float64x2((vfloat64m1_t)res)
```

<a id="sym-706636"></a>

## cv::OPENCV_HAL_IMPL_RISCVV_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1122 · function

```
cv::OPENCV_HAL_IMPL_RISCVV_TRANSPOSE4x4(uint,u32)
```

Границы Ctags с фрагментами · строки 1122–1276

```
1249 Ветка препроцессора — #if 1
1250   Объявляет — schar CV_DECL_ALIGNED(32)
1250   Записывает в elems[16] значение { tab[idx[ 0]], tab[idx[ 1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[ 8]], tab[idx[ 9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]] }
1269   Возвращает v_int8x16(vle_v_i8m1(elems, 16))
1270   Ветка препроцессора — #else
1271     Объявляет — int32xm4_t index32 = vlev_int32xm4(idx, 16);
1272     Объявляет — vint16m2_t index16 = vnsra_vx_i16m2_int32xm4(index32, 0, 16);
1273     Объявляет — vint8m1_t index = vnsra_vx_i8m1_i16m2(index16, 0, 16);
1274     Возвращает v_int8x16(vlxbv_i8m1(tab, index, 16))
```

<a id="sym-706637"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1278 · function

```
v_int8x16 cv::v_lut_pairs(const schar * tab,const int * idx)
```

AST с фрагментами · строки 1278–1299

```
1279 Объявляет — schar CV_DECL_ALIGNED(32)
1279 Записывает в elems[16] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1], tab[idx[4]], tab[idx[4] + 1], tab[idx[5]], tab[idx[5] + 1], tab[idx[6]], tab[idx[6] + 1], tab[idx[7]], tab[idx[7] + 1] }
1298 Возвращает v_int8x16(vle_v_i8m1(elems, 16))
```

<a id="sym-706638"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1300 · function

```
v_int8x16 cv::v_lut_quads(const schar * tab,const int * idx)
```

AST с фрагментами · строки 1300–1322

```
1302 Объявляет — schar CV_DECL_ALIGNED(32)
1302 Записывает в elems[16] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[0] + 2], tab[idx[0] + 3], tab[idx[1]], tab[idx[1] + 1], tab[idx[1] + 2], tab[idx[1] + 3], tab[idx[2]], tab[idx[2] + 1], tab[idx[2] + 2], tab[idx[2] + 3], tab[idx[3]], tab[idx[3] + 1], tab[idx[3] + 2], tab[idx[3] + 3] }
1321 Возвращает v_int8x16(vle_v_i8m1(elems, 16))
```

<a id="sym-706639"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1324 · function

```
v_uint8x16 cv::v_lut(const uchar * tab,const int * idx)
```

AST · строки 1324–1324

```
1324 Возвращает v_reinterpret_as_u8(v_lut((schar*)tab, idx))
```

<a id="sym-706640"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1325 · function

```
v_uint8x16 cv::v_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 1325–1325

```
1325 Возвращает v_reinterpret_as_u8(v_lut_pairs((schar*)tab, idx))
```

<a id="sym-706641"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1326 · function

```
v_uint8x16 cv::v_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 1326–1326

```
1326 Возвращает v_reinterpret_as_u8(v_lut_quads((schar*)tab, idx))
```

<a id="sym-706642"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1328 · function

```
v_int16x8 cv::v_lut(const short * tab,const int * idx)
```

AST с фрагментами · строки 1328–1342

```
1330 Объявляет — short CV_DECL_ALIGNED(32)
1330 Записывает в elems[8] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]] }
1341 Возвращает v_int16x8(vle_v_i16m1(elems, 8))
```

<a id="sym-706643"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1343 · function

```
v_int16x8 cv::v_lut_pairs(const short * tab,const int * idx)
```

AST с фрагментами · строки 1343–1357

```
1345 Объявляет — short CV_DECL_ALIGNED(32)
1345 Записывает в elems[8] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1] }
1356 Возвращает v_int16x8(vle_v_i16m1(elems, 8))
```

<a id="sym-706644"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1358 · function

```
v_int16x8 cv::v_lut_quads(const short * tab,const int * idx)
```

AST с фрагментами · строки 1358–1372

```
1360 Объявляет — short CV_DECL_ALIGNED(32)
1360 Записывает в elems[8] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[0] + 2], tab[idx[0] + 3], tab[idx[1]], tab[idx[1] + 1], tab[idx[1] + 2], tab[idx[1] + 3] }
1371 Возвращает v_int16x8(vle_v_i16m1(elems, 8))
```

<a id="sym-706645"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1373 · function

```
v_uint16x8 cv::v_lut(const ushort * tab,const int * idx)
```

AST · строки 1373–1373

```
1373 Возвращает v_reinterpret_as_u16(v_lut((short*)tab, idx))
```

<a id="sym-706646"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1374 · function

```
v_uint16x8 cv::v_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 1374–1374

```
1374 Возвращает v_reinterpret_as_u16(v_lut_pairs((short*)tab, idx))
```

<a id="sym-706647"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1375 · function

```
v_uint16x8 cv::v_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 1375–1375

```
1375 Возвращает v_reinterpret_as_u16(v_lut_quads((short*)tab, idx))
```

<a id="sym-706648"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1377 · function

```
v_int32x4 cv::v_lut(const int * tab,const int * idx)
```

AST с фрагментами · строки 1377–1387

```
1379 Объявляет — int CV_DECL_ALIGNED(32)
1379 Записывает в elems[4] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] }
1386 Возвращает v_int32x4(vle_v_i32m1(elems, 4))
```

<a id="sym-706649"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1388 · function

```
v_int32x4 cv::v_lut_pairs(const int * tab,const int * idx)
```

AST с фрагментами · строки 1388–1398

```
1390 Объявляет — int CV_DECL_ALIGNED(32)
1390 Записывает в elems[4] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1] }
1397 Возвращает v_int32x4(vle_v_i32m1(elems, 4))
```

<a id="sym-706650"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1399 · function

```
v_int32x4 cv::v_lut_quads(const int * tab,const int * idx)
```

AST · строки 1399–1402

```
1401 Возвращает v_int32x4(vle_v_i32m1(tab+idx[0], 4))
```

<a id="sym-706651"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1403 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const int * idx)
```

AST · строки 1403–1403

```
1403 Возвращает v_reinterpret_as_u32(v_lut((int*)tab, idx))
```

<a id="sym-706652"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1404 · function

```
v_uint32x4 cv::v_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 1404–1404

```
1404 Возвращает v_reinterpret_as_u32(v_lut_pairs((int*)tab, idx))
```

<a id="sym-706653"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1405 · function

```
v_uint32x4 cv::v_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 1405–1405

```
1405 Возвращает v_reinterpret_as_u32(v_lut_quads((int*)tab, idx))
```

<a id="sym-706654"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1407 · function

```
v_int64x2 cv::v_lut(const int64_t * tab,const int * idx)
```

AST · строки 1407–1411

```
1409 Объявляет — vint64m1_t res = {tab[idx[0]], tab[idx[1]]};
1410 Возвращает v_int64x2(res)
```

<a id="sym-706655"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1412 · function

```
v_int64x2 cv::v_lut_pairs(const int64_t * tab,const int * idx)
```

AST · строки 1412–1415

```
1414 Возвращает v_int64x2(vle_v_i64m1(tab+idx[0], 2))
```

<a id="sym-706656"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1417 · function

```
v_uint64x2 cv::v_lut(const uint64_t * tab,const int * idx)
```

AST · строки 1417–1421

```
1419 Объявляет — vuint64m1_t res = {tab[idx[0]], tab[idx[1]]};
1420 Возвращает v_uint64x2(res)
```

<a id="sym-706657"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1422 · function

```
v_uint64x2 cv::v_lut_pairs(const uint64_t * tab,const int * idx)
```

AST · строки 1422–1425

```
1424 Возвращает v_uint64x2(vle_v_u64m1(tab+idx[0], 2))
```

<a id="sym-706658"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1427 · function

```
v_float32x4 cv::v_lut(const float * tab,const int * idx)
```

AST с фрагментами · строки 1427–1437

```
1429 Объявляет — float CV_DECL_ALIGNED(32)
1429 Записывает в elems[4] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] }
1436 Возвращает v_float32x4(vle_v_f32m1(elems, 4))
```

<a id="sym-706659"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1438 · function

```
v_float32x4 cv::v_lut_pairs(const float * tab,const int * idx)
```

AST с фрагментами · строки 1438–1448

```
1440 Объявляет — float CV_DECL_ALIGNED(32)
1440 Записывает в elems[4] значение { tab[idx[0]], tab[idx[0]+1], tab[idx[1]], tab[idx[1]+1] }
1447 Возвращает v_float32x4(vle_v_f32m1(elems, 4))
```

<a id="sym-706660"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1449 · function

```
v_float32x4 cv::v_lut_quads(const float * tab,const int * idx)
```

AST · строки 1449–1452

```
1451 Возвращает v_float32x4(vle_v_f32m1(tab + idx[0], 4))
```

<a id="sym-706661"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1453 · function

```
v_float64x2 cv::v_lut(const double * tab,const int * idx)
```

AST · строки 1453–1457

```
1455 Объявляет — vfloat64m1_t res = {tab[idx[0]], tab[idx[1]]};
1456 Возвращает v_float64x2(res)
```

<a id="sym-706662"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1458 · function

```
v_float64x2 cv::v_lut_pairs(const double * tab,const int * idx)
```

AST · строки 1458–1461

```
1460 Возвращает v_float64x2(vle_v_f64m1(tab+idx[0], 2))
```

<a id="sym-706663"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1463 · function

```
v_int32x4 cv::v_lut(const int * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 1463–1473

```
1465 Объявляет — int CV_DECL_ALIGNED(32)
1465 Записывает в elems[4] значение { tab[idxvec.val[0]], tab[idxvec.val[1]], tab[idxvec.val[2]], tab[idxvec.val[3]] }
1472 Возвращает v_int32x4(vle_v_i32m1(elems, 4))
```

<a id="sym-706664"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1475 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 1475–1485

```
1477 Объявляет — unsigned CV_DECL_ALIGNED(32)
1477 Записывает в elems[4] значение { tab[idxvec.val[0]], tab[idxvec.val[1]], tab[idxvec.val[2]], tab[idxvec.val[3]] }
1484 Возвращает v_uint32x4(vle_v_u32m1(elems, 4))
```

<a id="sym-706665"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1487 · function

```
v_float32x4 cv::v_lut(const float * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 1487–1497

```
1489 Объявляет — float CV_DECL_ALIGNED(32)
1489 Записывает в elems[4] значение { tab[idxvec.val[0]], tab[idxvec.val[1]], tab[idxvec.val[2]], tab[idxvec.val[3]] }
1496 Возвращает v_float32x4(vle_v_f32m1(elems, 4))
```

<a id="sym-706666"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1498 · function

```
v_float64x2 cv::v_lut(const double * tab,const v_int32x4 & idxvec)
```

AST · строки 1498–1502

```
1500 Объявляет — vfloat64m1_t res = {tab[idxvec.val[0]], tab[idxvec.val[1]]};
1501 Возвращает v_float64x2(res)
```

<a id="sym-706667"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1503 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x4 & idxvec,v_float32x4 & x,v_float32x4 & y)
```

AST · строки 1503–1510

```
1505 Объявляет — vint32m1_t index_x = vmul_vx_i32m1(idxvec.val, 4, 4);
1506 Объявляет — vint32m1_t index_y = vadd_vx_i32m1(index_x, 4, 4);
1508 Записывает в x.val значение vlxe_v_f32m1(tab, index_x, 4)
1509 Записывает в y.val значение vlxe_v_f32m1(tab, index_y, 4)
```

<a id="sym-706668"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1512 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x4 & idxvec,v_float64x2 & x,v_float64x2 & y)
```

AST с фрагментами · строки 1512–1519

```
1514 Объявляет — int CV_DECL_ALIGNED(32)
1514 Операция — idx[4]
1515 Вызывает v_store_aligned(idx, idxvec)
1517 Записывает в x значение v_float64x2(tab[idx[0]], tab[idx[1]])
1518 Записывает в y значение v_float64x2(tab[idx[0]+1], tab[idx[1]+1])
```

<a id="sym-706669"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1561 · function

```
cv::v_pack_b(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1561–1567

```
1563 Объявляет — vuint16m2_t tmp = vundefined_u16m2();
1564 Записывает в tmp значение vset_u16m2(tmp, 0, a.val)
1565 Записывает в tmp значение vset_u16m2(tmp, 1, b.val)
1566 Возвращает v_uint8x16(vnsrl_vx_u8m1(tmp, 0, 16))
```

<a id="sym-706670"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1569 · function

```
v_uint8x16 cv::v_pack_b(const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d)
```

AST · строки 1569–1580

```
1572 Объявляет — vuint32m4_t vabcd = vundefined_u32m4();
1573 Объявляет — vuint16m2_t v16 = vundefined_u16m2();
1574 Записывает в vabcd значение vset_u32m4(vabcd, 0, a.val)
1575 Записывает в vabcd значение vset_u32m4(vabcd, 1, b.val)
1576 Записывает в vabcd значение vset_u32m4(vabcd, 2, c.val)
1577 Записывает в vabcd значение vset_u32m4(vabcd, 3, d.val)
1578 Записывает в v16 значение vnsrl_vx_u16m2(vabcd, 0, 16)
1579 Возвращает v_uint8x16(vnsrl_vx_u8m1(v16, 0, 16))
```

<a id="sym-706671"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1582 · function

```
v_uint8x16 cv::v_pack_b(const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,const v_uint64x2 & e,const v_uint64x2 & f,const v_uint64x2 & g,const v_uint64x2 & h)
```

AST · строки 1582–1600

```
1586 Объявляет — vuint64m8_t v64 = vundefined_u64m8();
1587 Объявляет — vuint32m4_t v32 = vundefined_u32m4();
1588 Объявляет — vuint16m2_t v16 = vundefined_u16m2();
1589 Записывает в v64 значение vset_u64m8(v64, 0, a.val)
1590 Записывает в v64 значение vset_u64m8(v64, 1, b.val)
1591 Записывает в v64 значение vset_u64m8(v64, 2, c.val)
1592 Записывает в v64 значение vset_u64m8(v64, 3, d.val)
1593 Записывает в v64 значение vset_u64m8(v64, 4, e.val)
1594 Записывает в v64 значение vset_u64m8(v64, 5, f.val)
1595 Записывает в v64 значение vset_u64m8(v64, 6, g.val)
1596 Записывает в v64 значение vset_u64m8(v64, 7, h.val)
1597 Записывает в v32 значение vnsrl_vx_u32m4(v64, 0, 16)
1598 Записывает в v16 значение vnsrl_vx_u16m2(v32, 0, 16)
1599 Возвращает v_uint8x16(vnsrl_vx_u8m1(v16, 0, 16))
```

<a id="sym-706672"></a>

## cv::OPENCV_HAL_IMPL_RISCVV_MUL_SAT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1664 · prototype

```
cv::OPENCV_HAL_IMPL_RISCVV_MUL_SAT(v_int8x16,v_int16x8)
```

[Одноимённые определения макроса](macros.md#macro-1607)

<a id="sym-706673"></a>

## cv::vcnt_u8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1692 · function

```
vuint8m1_t cv::vcnt_u8(vuint8m1_t val)
```

AST · строки 1692–1695

```
1693 Объявляет — vuint8m1_t v0 = val & 1;
1694 Возвращает vlxe_v_u8m1((unsigned char*)popCountTable, val >> 1, 16)+v0
```

<a id="sym-706674"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1698 · function

```
v_uint8x16 cv::v_popcount(const v_uint8x16 & a)
```

AST · строки 1698–1701

```
1700 Возвращает v_uint8x16(vcnt_u8(a.val))
```

<a id="sym-706675"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1704 · function

```
v_uint8x16 cv::v_popcount(const v_int8x16 & a)
```

AST · строки 1704–1707

```
1706 Возвращает v_uint8x16(vcnt_u8((vuint8m1_t)a.val))
```

<a id="sym-706676"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1710 · function

```
v_uint16x8 cv::v_popcount(const v_uint16x8 & a)
```

AST · строки 1710–1718

```
1712 Объявляет — vuint8m2_t tmp = vundefined_u8m2();
1713 Записывает в tmp значение vset_u8m2(tmp, 0, vcnt_u8((vuint8m1_t)a.val))
1714 Объявляет — vuint64m2_t mask = (vuint64m2_t){0x0E0C0A0806040200, 0, 0x0F0D0B0907050301, 0};
1715 Записывает в tmp значение vrgather_vv_u8m2(tmp, (vuint8m2_t)mask, 32)
1716 Объявляет — vuint16m2_t res = vwaddu_vv_u16m2(vget_u8m2_u8m1(tmp, 0), vget_u8m2_u8m1(tmp, 1), 8);
1717 Возвращает v_uint16x8(vget_u16m2_u16m1(res, 0))
```

<a id="sym-706677"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1721 · function

```
v_uint16x8 cv::v_popcount(const v_int16x8 & a)
```

AST · строки 1721–1729

```
1723 Объявляет — vuint8m2_t tmp = vundefined_u8m2();
1724 Записывает в tmp значение vset_u8m2(tmp, 0, vcnt_u8((vuint8m1_t)a.val))
1725 Объявляет — vuint64m2_t mask = (vuint64m2_t){0x0E0C0A0806040200, 0, 0x0F0D0B0907050301, 0};
1726 Записывает в tmp значение vrgather_vv_u8m2(tmp, (vuint8m2_t)mask, 32)
1727 Объявляет — vuint16m2_t res = vwaddu_vv_u16m2(vget_u8m2_u8m1(tmp, 0), vget_u8m2_u8m1(tmp, 1), 8);
1728 Возвращает v_uint16x8(vget_u16m2_u16m1(res, 0))
```

<a id="sym-706678"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1732 · function

```
v_uint32x4 cv::v_popcount(const v_uint32x4 & a)
```

AST · строки 1732–1742

```
1734 Объявляет — vuint8m2_t tmp = vundefined_u8m2();
1735 Записывает в tmp значение vset_u8m2(tmp, 0, vcnt_u8((vuint8m1_t)a.val))
1736 Объявляет — vuint64m2_t mask = (vuint64m2_t){0xFFFFFFFF0C080400, 0xFFFFFFFF0D090501, 0xFFFFFFFF0E0A0602, 0xFFFFFFFF0F0B0703};
1738 Записывает в tmp значение vrgather_vv_u8m2(tmp, (vuint8m2_t)mask, 32)
1739 Объявляет — vuint16m2_t res_ = vwaddu_vv_u16m2(vget_u8m2_u8m1(tmp, 0), vget_u8m2_u8m1(tmp, 1), 16);
1740 Объявляет — vuint32m2_t res = vwaddu_vv_u32m2(vget_u16m2_u16m1(res_, 0), vget_u16m2_u16m1(res_, 1), 8);
1741 Возвращает v_uint32x4(vget_u32m2_u32m1(res, 0))
```

<a id="sym-706679"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1745 · function

```
v_uint32x4 cv::v_popcount(const v_int32x4 & a)
```

AST · строки 1745–1755

```
1747 Объявляет — vuint8m2_t tmp = vundefined_u8m2();
1748 Записывает в tmp значение vset_u8m2(tmp, 0, vcnt_u8((vuint8m1_t)a.val))
1749 Объявляет — vuint64m2_t mask = (vuint64m2_t){0xFFFFFFFF0C080400, 0xFFFFFFFF0D090501, 0xFFFFFFFF0E0A0602, 0xFFFFFFFF0F0B0703};
1751 Записывает в tmp значение vrgather_vv_u8m2(tmp, (vuint8m2_t)mask, 32)
1752 Объявляет — vuint16m2_t res_ = vwaddu_vv_u16m2(vget_u8m2_u8m1(tmp, 0), vget_u8m2_u8m1(tmp, 1), 16);
1753 Объявляет — vuint32m2_t res = vwaddu_vv_u32m2(vget_u16m2_u16m1(res_, 0), vget_u16m2_u16m1(res_, 1), 8);
1754 Возвращает v_uint32x4(vget_u32m2_u32m1(res, 0))
```

<a id="sym-706680"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1758 · function

```
v_uint64x2 cv::v_popcount(const v_uint64x2 & a)
```

AST · строки 1758–1772

```
1760 Объявляет — vuint8m2_t tmp = vundefined_u8m2();
1761 Записывает в tmp значение vset_u8m2(tmp, 0, vcnt_u8((vuint8m1_t)a.val))
1762 Объявляет — vuint64m2_t mask = (vuint64m2_t){0x0706050403020100, 0x0000000000000000, 0x0F0E0D0C0B0A0908, 0x0000000000000000};
1764 Записывает в tmp значение vrgather_vv_u8m2(tmp, (vuint8m2_t)mask, 32)
1765 Объявляет — vuint8m1_t zero = vmv_v_x_u8m1(0, 16);
1766 Объявляет — vuint8m1_t res1 = zero;
1767 Объявляет — vuint8m1_t res2 = zero;
1768 Записывает в res1 значение vredsum_vs_u8m1_u8m1(res1, vget_u8m2_u8m1(tmp, 0), zero, 8)
1769 Записывает в res2 значение vredsum_vs_u8m1_u8m1(res2, vget_u8m2_u8m1(tmp, 1), zero, 8)
1771 Возвращает v_uint64x2((unsigned long)vmv_x_s_u8m1_u8(res1, 8), (unsigned long)vmv_x_s_u8m1_u8(res2, 8))
```

<a id="sym-706681"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1775 · function

```
v_uint64x2 cv::v_popcount(const v_int64x2 & a)
```

AST · строки 1775–1789

```
1777 Объявляет — vuint8m2_t tmp = vundefined_u8m2();
1778 Записывает в tmp значение vset_u8m2(tmp, 0, vcnt_u8((vuint8m1_t)a.val))
1779 Объявляет — vuint64m2_t mask = (vuint64m2_t){0x0706050403020100, 0x0000000000000000, 0x0F0E0D0C0B0A0908, 0x0000000000000000};
1781 Записывает в tmp значение vrgather_vv_u8m2(tmp, (vuint8m2_t)mask, 32)
1782 Объявляет — vuint8m1_t zero = vmv_v_x_u8m1(0, 16);
1783 Объявляет — vuint8m1_t res1 = zero;
1784 Объявляет — vuint8m1_t res2 = zero;
1785 Записывает в res1 значение vredsum_vs_u8m1_u8m1(res1, vget_u8m2_u8m1(tmp, 0), zero, 8)
1786 Записывает в res2 значение vredsum_vs_u8m1_u8m1(res2, vget_u8m2_u8m1(tmp, 1), zero, 8)
1788 Возвращает v_uint64x2((unsigned long)vmv_x_s_u8m1_u8(res1, 8), (unsigned long)vmv_x_s_u8m1_u8(res2, 8))
```

<a id="sym-706682"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1792 · function

```
int cv::v_signmask(const v_uint8x16 & a)
```

AST · строки 1792–1802

```
1794 Объявляет — vuint8m1_t t0 = vsrl_vx_u8m1(a.val, 7, 16);
1795 Объявляет — vuint8m1_t m1 = (vuint8m1_t){SMASK, SMASK};
1796 Объявляет — vuint16m2_t t1 = vwmulu_vv_u16m2(t0, m1, 16);
1797 Объявляет — vuint32m1_t res = vmv_v_x_u32m1(0, 4);
1798 Объявляет — vuint32m2_t t2 = vwmulu_vx_u32m2(vget_u16m2_u16m1(t1, 1), 256, 8);
1799 Записывает в res значение vredsum_vs_u32m2_u32m1(res, t2, res, 8)
1800 Записывает в res значение vwredsumu_vs_u16m1_u32m1(res, vget_u16m2_u16m1(t1, 0), res, 8)
1801 Возвращает vmv_x_s_u32m1_u32(res, 8)
```

<a id="sym-706683"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1803 · function

```
int cv::v_signmask(const v_int8x16 & a)
```

AST · строки 1803–1813

```
1805 Объявляет — vuint8m1_t t0 = vsrl_vx_u8m1((vuint8m1_t)a.val, 7, 16);
1806 Объявляет — vuint8m1_t m1 = (vuint8m1_t){SMASK, SMASK};
1807 Объявляет — vint16m2_t t1 = (vint16m2_t)vwmulu_vv_u16m2(t0, m1, 16);
1808 Объявляет — vint32m1_t res = vmv_v_x_i32m1(0, 4);
1809 Объявляет — vint32m2_t t2 = vwmul_vx_i32m2(vget_i16m2_i16m1(t1, 1), 256, 8);
1810 Записывает в res значение vredsum_vs_i32m2_i32m1(res, t2, res, 8)
1811 Записывает в res значение vwredsum_vs_i16m1_i32m1(res, vget_i16m2_i16m1(t1, 0), res, 8)
1812 Возвращает vmv_x_s_i32m1_i32(res, 8)
```

<a id="sym-706684"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1815 · function

```
int cv::v_signmask(const v_int16x8 & a)
```

AST · строки 1815–1823

```
1817 Объявляет — vint16m1_t t0 = (vint16m1_t)vsrl_vx_u16m1((vuint16m1_t)a.val, 15, 8);
1818 Объявляет — vint16m1_t m1 = (vint16m1_t){SMASK};
1819 Объявляет — vint16m1_t t1 = vmul_vv_i16m1(t0, m1, 8);
1820 Объявляет — vint16m1_t res = vmv_v_x_i16m1(0, 8);
1821 Записывает в res значение vredsum_vs_i16m1_i16m1(res, t1, res, 8)
1822 Возвращает vmv_x_s_i16m1_i16(res, 8)
```

<a id="sym-706685"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1824 · function

```
int cv::v_signmask(const v_uint16x8 & a)
```

AST · строки 1824–1832

```
1826 Объявляет — vint16m1_t t0 = (vint16m1_t)vsrl_vx_u16m1((vuint16m1_t)a.val, 15, 8);
1827 Объявляет — vint16m1_t m1 = (vint16m1_t){SMASK};
1828 Объявляет — vint16m1_t t1 = vmul_vv_i16m1(t0, m1, 8);
1829 Объявляет — vint16m1_t res = vmv_v_x_i16m1(0, 8);
1830 Записывает в res значение vredsum_vs_i16m1_i16m1(res, t1, res, 8)
1831 Возвращает vmv_x_s_i16m1_i16(res, 8)
```

<a id="sym-706686"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1833 · function

```
int cv::v_signmask(const v_int32x4 & a)
```

AST · строки 1833–1841

```
1835 Объявляет — vint32m1_t t0 = (vint32m1_t)vsrl_vx_u32m1((vuint32m1_t)a.val, 31, 4);
1836 Объявляет — vint32m1_t m1 = (vint32m1_t){1, 2, 4, 8};
1837 Объявляет — vint32m1_t res = vmv_v_x_i32m1(0, 4);
1838 Объявляет — vint32m1_t t1 = vmul_vv_i32m1(t0, m1, 4);
1839 Записывает в res значение vredsum_vs_i32m1_i32m1(res, t1, res, 4)
1840 Возвращает vmv_x_s_i32m1_i32(res, 4)
```

<a id="sym-706687"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1842 · function

```
int cv::v_signmask(const v_uint32x4 & a)
```

AST · строки 1842–1850

```
1844 Объявляет — vint32m1_t t0 = (vint32m1_t)vsrl_vx_u32m1(a.val, 31, 4);
1845 Объявляет — vint32m1_t m1 = (vint32m1_t){1, 2, 4, 8};
1846 Объявляет — vint32m1_t res = vmv_v_x_i32m1(0, 4);
1847 Объявляет — vint32m1_t t1 = vmul_vv_i32m1(t0, m1, 4);
1848 Записывает в res значение vredsum_vs_i32m1_i32m1(res, t1, res, 4)
1849 Возвращает vmv_x_s_i32m1_i32(res, 4)
```

<a id="sym-706688"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1851 · function

```
int cv::v_signmask(const v_uint64x2 & a)
```

AST · строки 1851–1856

```
1853 Объявляет — vuint64m1_t v0 = vsrl_vx_u64m1(a.val, 63, 2);
1854 Объявляет — int res = (int)vext_x_v_u64m1_u64(v0, 0, 2) + ((int)vext_x_v_u64m1_u64(v0, 1, 2) << 1);
1855 Возвращает res
```

<a id="sym-706689"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1857 · function

```
int cv::v_signmask(const v_int64x2 & a)
```

AST · строки 1857–1858

```
1858 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-706690"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1859 · function

```
int cv::v_signmask(const v_float64x2 & a)
```

AST · строки 1859–1860

```
1860 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-706691"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1861 · function

```
int cv::v_signmask(const v_float32x4 & a)
```

AST · строки 1861–1869

```
1863 Объявляет — vint32m1_t t0 = (vint32m1_t)vsrl_vx_u32m1((vuint32m1_t)a.val, 31, 4);
1864 Объявляет — vint32m1_t m1 = (vint32m1_t){1, 2, 4, 8};
1865 Объявляет — vint32m1_t res = vmv_v_x_i32m1(0, 4);
1866 Объявляет — vint32m1_t t1 = vmul_vv_i32m1(t0, m1, 4);
1867 Записывает в res значение vredsum_vs_i32m1_i32m1(res, t1, res, 4)
1868 Возвращает vmv_x_s_i32m1_i32(res, 4)
```

<a id="sym-706692"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1871 · function

```
int cv::v_scan_forward(const v_int8x16 & a)
```

AST · строки 1871–1874

```
1872 Объявляет — int val = v_signmask(a);
1873 Если (val==0)
1873   Возвращает 0
1874 Иначе
1874   Возвращает trailingZeros32(val)
```

<a id="sym-706693"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1875 · function

```
int cv::v_scan_forward(const v_uint8x16 & a)
```

AST · строки 1875–1878

```
1876 Объявляет — int val = v_signmask(a);
1877 Если (val==0)
1877   Возвращает 0
1878 Иначе
1878   Возвращает trailingZeros32(val)
```

<a id="sym-706694"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1879 · function

```
int cv::v_scan_forward(const v_int16x8 & a)
```

AST · строки 1879–1882

```
1880 Объявляет — int val = v_signmask(a);
1881 Если (val==0)
1881   Возвращает 0
1882 Иначе
1882   Возвращает trailingZeros32(val)
```

<a id="sym-706695"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1883 · function

```
int cv::v_scan_forward(const v_uint16x8 & a)
```

AST · строки 1883–1886

```
1884 Объявляет — int val = v_signmask(a);
1885 Если (val==0)
1885   Возвращает 0
1886 Иначе
1886   Возвращает trailingZeros32(val)
```

<a id="sym-706696"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1887 · function

```
int cv::v_scan_forward(const v_int32x4 & a)
```

AST · строки 1887–1890

```
1888 Объявляет — int val = v_signmask(a);
1889 Если (val==0)
1889   Возвращает 0
1890 Иначе
1890   Возвращает trailingZeros32(val)
```

<a id="sym-706697"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1891 · function

```
int cv::v_scan_forward(const v_uint32x4 & a)
```

AST · строки 1891–1894

```
1892 Объявляет — int val = v_signmask(a);
1893 Если (val==0)
1893   Возвращает 0
1894 Иначе
1894   Возвращает trailingZeros32(val)
```

<a id="sym-706698"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1895 · function

```
int cv::v_scan_forward(const v_float32x4 & a)
```

AST · строки 1895–1898

```
1896 Объявляет — int val = v_signmask(a);
1897 Если (val==0)
1897   Возвращает 0
1898 Иначе
1898   Возвращает trailingZeros32(val)
```

<a id="sym-706699"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1899 · function

```
int cv::v_scan_forward(const v_int64x2 & a)
```

AST · строки 1899–1902

```
1900 Объявляет — int val = v_signmask(a);
1901 Если (val==0)
1901   Возвращает 0
1902 Иначе
1902   Возвращает trailingZeros32(val)
```

<a id="sym-706700"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1903 · function

```
int cv::v_scan_forward(const v_uint64x2 & a)
```

AST · строки 1903–1906

```
1904 Объявляет — int val = v_signmask(a);
1905 Если (val==0)
1905   Возвращает 0
1906 Иначе
1906   Возвращает trailingZeros32(val)
```

<a id="sym-706701"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1927 · function

```
cv::v_check_all(const v_int8x16 & a)
```

AST · строки 1927–1928

```
1928 Возвращает v_check_all(v_reinterpret_as_u8(a))
```

<a id="sym-706702"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1929 · function

```
bool cv::v_check_all(const v_int16x8 & a)
```

AST · строки 1929–1930

```
1930 Возвращает v_check_all(v_reinterpret_as_u16(a))
```

<a id="sym-706703"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1931 · function

```
bool cv::v_check_all(const v_int32x4 & a)
```

AST · строки 1931–1932

```
1932 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-706704"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1933 · function

```
bool cv::v_check_all(const v_float32x4 & a)
```

AST · строки 1933–1934

```
1934 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-706705"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1935 · function

```
bool cv::v_check_all(const v_int64x2 & a)
```

AST · строки 1935–1936

```
1936 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-706706"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1937 · function

```
bool cv::v_check_all(const v_float64x2 & a)
```

AST · строки 1937–1938

```
1938 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-706707"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1940 · function

```
bool cv::v_check_any(const v_int8x16 & a)
```

AST · строки 1940–1941

```
1941 Возвращает v_check_any(v_reinterpret_as_u8(a))
```

<a id="sym-706708"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1942 · function

```
bool cv::v_check_any(const v_int16x8 & a)
```

AST · строки 1942–1943

```
1943 Возвращает v_check_any(v_reinterpret_as_u16(a))
```

<a id="sym-706709"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1944 · function

```
bool cv::v_check_any(const v_int32x4 & a)
```

AST · строки 1944–1945

```
1945 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-706710"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1946 · function

```
bool cv::v_check_any(const v_float32x4 & a)
```

AST · строки 1946–1947

```
1947 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-706711"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1948 · function

```
bool cv::v_check_any(const v_int64x2 & a)
```

AST · строки 1948–1949

```
1949 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-706712"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1950 · function

```
bool cv::v_check_any(const v_float64x2 & a)
```

AST · строки 1950–1951

```
1951 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-706713"></a>

## cv::v_select

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1965 · function

```
cv::v_select(const v_float32x4 & mask,const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1965–1968

```
1967 Возвращает v_float32x4((vfloat32m1_t)vmerge_vvm_u32m1((vbool32_t)mask.val, (vuint32m1_t)b.val, (vuint32m1_t)a.val, 4))
```

<a id="sym-706714"></a>

## cv::v_select

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 1969 · function

```
v_float64x2 cv::v_select(const v_float64x2 & mask,const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1969–1972

```
1971 Возвращает v_float64x2((vfloat64m1_t)vmerge_vvm_u64m1((vbool64_t)mask.val, (vuint64m1_t)b.val, (vuint64m1_t)a.val, 2))
```

<a id="sym-706715"></a>

## cv::v_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2005 · function

```
cv::v_load_expand_q(const uchar * ptr)
```

AST · строки 2005–2013

```
2007 Объявляет — vuint16m2_t b = vundefined_u16m2();
2008 Объявляет — vuint32m2_t c = vundefined_u32m2();
2009 Объявляет — vuint8m1_t val = vle_v_u8m1(ptr, 4);
2010 Записывает в b значение vwaddu_vv_u16m2(val, vmv_v_x_u8m1(0, 4), 4)
2011 Записывает в c значение vwaddu_vv_u32m2(vget_u16m2_u16m1(b, 0), vmv_v_x_u16m1(0, 4), 4)
2012 Возвращает v_uint32x4(vget_u32m2_u32m1(c, 0))
```

<a id="sym-706716"></a>

## cv::v_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2015 · function

```
v_int32x4 cv::v_load_expand_q(const schar * ptr)
```

AST · строки 2015–2023

```
2017 Объявляет — vint16m2_t b = vundefined_i16m2();
2018 Объявляет — vint32m2_t c = vundefined_i32m2();
2019 Объявляет — vint8m1_t val = vle_v_i8m1(ptr, 4);
2020 Записывает в b значение vwadd_vv_i16m2(val, vmv_v_x_i8m1(0, 4), 4)
2021 Записывает в c значение vwadd_vv_i32m2(vget_i16m2_i16m1(b, 0), vmv_v_x_i16m1(0, 4), 4)
2022 Возвращает v_int32x4(vget_i32m2_i32m1(c, 0))
```

<a id="sym-706717"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2074 · function

```
cv::v_reverse(const v_uint8x16 & a)
```

AST · строки 2074–2078

```
2076 Объявляет — vuint64m1_t mask = (vuint64m1_t){0x08090A0B0C0D0E0F, 0x0001020304050607};
2077 Возвращает v_uint8x16(vrgather_vv_u8m1(a.val, (vuint8m1_t)mask, 16))
```

<a id="sym-706718"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2079 · function

```
v_int8x16 cv::v_reverse(const v_int8x16 & a)
```

AST · строки 2079–2083

```
2081 Объявляет — vint64m1_t mask = (vint64m1_t){0x08090A0B0C0D0E0F, 0x0001020304050607};
2082 Возвращает v_int8x16(vrgather_vv_i8m1(a.val, (vuint8m1_t)mask, 16))
```

<a id="sym-706719"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2085 · function

```
v_uint16x8 cv::v_reverse(const v_uint16x8 & a)
```

AST · строки 2085–2089

```
2087 Объявляет — vuint64m1_t mask = (vuint64m1_t){0x0004000500060007, 0x000000100020003};
2088 Возвращает v_uint16x8(vrgather_vv_u16m1(a.val, (vuint16m1_t)mask, 8))
```

<a id="sym-706720"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2091 · function

```
v_int16x8 cv::v_reverse(const v_int16x8 & a)
```

AST · строки 2091–2095

```
2093 Объявляет — vint64m1_t mask = (vint64m1_t){0x0004000500060007, 0x000000100020003};
2094 Возвращает v_int16x8(vrgather_vv_i16m1(a.val, (vuint16m1_t)mask, 8))
```

<a id="sym-706721"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2096 · function

```
v_uint32x4 cv::v_reverse(const v_uint32x4 & a)
```

AST · строки 2096–2099

```
2098 Возвращает v_uint32x4(vrgather_vv_u32m1(a.val, (vuint32m1_t){3, 2, 1, 0}, 4))
```

<a id="sym-706722"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2101 · function

```
v_int32x4 cv::v_reverse(const v_int32x4 & a)
```

AST · строки 2101–2104

```
2103 Возвращает v_int32x4(vrgather_vv_i32m1(a.val, (vuint32m1_t){3, 2, 1, 0}, 4))
```

<a id="sym-706723"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2106 · function

```
v_float32x4 cv::v_reverse(const v_float32x4 & a)
```

AST · строки 2106–2107

```
2107 Возвращает v_reinterpret_as_f32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-706724"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2109 · function

```
v_uint64x2 cv::v_reverse(const v_uint64x2 & a)
```

Возвращает результат v_uint64x2 с аргументами a.val[1], a.val[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2109–2112

```
2111 Возвращает v_uint64x2(a.val[1], a.val[0])
```

<a id="sym-706725"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2114 · function

```
v_int64x2 cv::v_reverse(const v_int64x2 & a)
```

Возвращает результат v_int64x2 с аргументами a.val[1], a.val[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2114–2117

```
2116 Возвращает v_int64x2(a.val[1], a.val[0])
```

<a id="sym-706726"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2119 · function

```
v_float64x2 cv::v_reverse(const v_float64x2 & a)
```

Возвращает результат v_float64x2 с аргументами a.val[1], a.val[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2119–2122

```
2121 Возвращает v_float64x2(a.val[1], a.val[0])
```

<a id="sym-706727"></a>

## cv::OPENCV_HAL_IMPL_RISCVV_EXTRACT_N

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2143 · function

```
cv::OPENCV_HAL_IMPL_RISCVV_EXTRACT_N(v_uint8x16,uchar,u8)
```

Границы Ctags · строки 2143–2174

```
2168 Вызывает __builtin_riscv_fsrm(0)
2169 Объявляет — vint32m1_t nan = vand_vx_i32m1((vint32m1_t)a.val, 0x7f800000, 4);
2170 Объявляет — vbool32_t mask = vmsne_vx_i32m1_b32(nan, 0x7f800000, 4);
2171 Объявляет — vint32m1_t val = vfcvt_x_f_v_i32m1_m(mask, vmv_v_x_i32m1(0, 4), a.val, 4);
2172 Вызывает __builtin_riscv_fsrm(0)
2173 Возвращает v_int32x4(val)
```

<a id="sym-706728"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2175 · function

```
v_int32x4 cv::v_floor(const v_float32x4 & a)
```

AST · строки 2175–2183

```
2177 Вызывает __builtin_riscv_fsrm(2)
2178 Объявляет — vint32m1_t nan = vand_vx_i32m1((vint32m1_t)a.val, 0x7f800000, 4);
2179 Объявляет — vbool32_t mask = vmsne_vx_i32m1_b32(nan, 0x7f800000, 4);
2180 Объявляет — vint32m1_t val = vfcvt_x_f_v_i32m1_m(mask, vmv_v_x_i32m1(0, 4), a.val, 4);
2181 Вызывает __builtin_riscv_fsrm(0)
2182 Возвращает v_int32x4(val)
```

<a id="sym-706729"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2185 · function

```
v_int32x4 cv::v_ceil(const v_float32x4 & a)
```

AST · строки 2185–2193

```
2187 Вызывает __builtin_riscv_fsrm(3)
2188 Объявляет — vint32m1_t nan = vand_vx_i32m1((vint32m1_t)a.val, 0x7f800000, 4);
2189 Объявляет — vbool32_t mask = vmsne_vx_i32m1_b32(nan, 0x7f800000, 4);
2190 Объявляет — vint32m1_t val = vfcvt_x_f_v_i32m1_m(mask, vmv_v_x_i32m1(0, 4), a.val, 4);
2191 Вызывает __builtin_riscv_fsrm(0)
2192 Возвращает v_int32x4(val)
```

<a id="sym-706730"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2195 · function

```
v_int32x4 cv::v_trunc(const v_float32x4 & a)
```

AST · строки 2195–2203

```
2197 Вызывает __builtin_riscv_fsrm(1)
2198 Объявляет — vint32m1_t nan = vand_vx_i32m1((vint32m1_t)a.val, 0x7f800000, 4);
2199 Объявляет — vbool32_t mask = vmsne_vx_i32m1_b32(nan, 0x7f800000, 4);
2200 Объявляет — vint32m1_t val = vfcvt_x_f_v_i32m1_m(mask, vmv_v_x_i32m1(0, 4), a.val, 4);
2201 Вызывает __builtin_riscv_fsrm(0)
2202 Возвращает v_int32x4(val)
```

<a id="sym-706731"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2205 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a)
```

AST · строки 2205–2215

```
2207 Вызывает __builtin_riscv_fsrm(0)
2208 Объявляет — vfloat64m2_t _val = vundefined_f64m2();
2209 Записывает в _val значение vset_f64m2(_val, 0, a.val)
2211 Записывает в _val значение vset_f64m2(_val, 1, vfmv_v_f_f64m1(0, 2))
2212 Объявляет — vint32m1_t val = vfncvt_x_f_v_i32m1(_val, 4);
2213 Вызывает __builtin_riscv_fsrm(0)
2214 Возвращает v_int32x4(val)
```

<a id="sym-706732"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2216 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 2216–2225

```
2218 Вызывает __builtin_riscv_fsrm(0)
2219 Объявляет — vfloat64m2_t _val = vundefined_f64m2();
2220 Записывает в _val значение vset_f64m2(_val, 0, a.val)
2221 Записывает в _val значение vset_f64m2(_val, 1, b.val)
2222 Объявляет — vint32m1_t val = vfncvt_x_f_v_i32m1(_val, 4);
2223 Вызывает __builtin_riscv_fsrm(0)
2224 Возвращает v_int32x4(val)
```

<a id="sym-706733"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2226 · function

```
v_int32x4 cv::v_floor(const v_float64x2 & a)
```

AST · строки 2226–2238

```
2228 Вызывает __builtin_riscv_fsrm(2)
2229 Объявляет — vfloat64m2_t _val = vundefined_f64m2();
2230 Записывает в _val значение vset_f64m2(_val, 0, a.val)
2231 Объявляет — vfloat32m1_t aval = vfncvt_f_f_v_f32m1(_val, 2);
2233 Объявляет — vint32m1_t nan = vand_vx_i32m1((vint32m1_t)aval, 0x7f800000, 4);
2234 Объявляет — vbool32_t mask = vmsne_vx_i32m1_b32(nan, 0x7f800000, 4);
2235 Объявляет — vint32m1_t val = vfcvt_x_f_v_i32m1_m(mask, vmv_v_x_i32m1(0, 4), aval, 4);
2236 Вызывает __builtin_riscv_fsrm(0)
2237 Возвращает v_int32x4(val)
```

<a id="sym-706734"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2240 · function

```
v_int32x4 cv::v_ceil(const v_float64x2 & a)
```

AST · строки 2240–2252

```
2242 Вызывает __builtin_riscv_fsrm(3)
2243 Объявляет — vfloat64m2_t _val = vundefined_f64m2();
2244 Записывает в _val значение vset_f64m2(_val, 0, a.val)
2245 Объявляет — vfloat32m1_t aval = vfncvt_f_f_v_f32m1(_val, 2);
2247 Объявляет — vint32m1_t nan = vand_vx_i32m1((vint32m1_t)aval, 0x7f800000, 4);
2248 Объявляет — vbool32_t mask = vmsne_vx_i32m1_b32(nan, 0x7f800000, 4);
2249 Объявляет — vint32m1_t val = vfcvt_x_f_v_i32m1_m(mask, vmv_v_x_i32m1(0, 4), aval, 4);
2250 Вызывает __builtin_riscv_fsrm(0)
2251 Возвращает v_int32x4(val)
```

<a id="sym-706735"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2254 · function

```
v_int32x4 cv::v_trunc(const v_float64x2 & a)
```

AST · строки 2254–2266

```
2256 Вызывает __builtin_riscv_fsrm(1)
2257 Объявляет — vfloat64m2_t _val = vundefined_f64m2();
2258 Записывает в _val значение vset_f64m2(_val, 0, a.val)
2259 Объявляет — vfloat32m1_t aval = vfncvt_f_f_v_f32m1(_val, 2);
2261 Объявляет — vint32m1_t nan = vand_vx_i32m1((vint32m1_t)aval, 0x7f800000, 4);
2262 Объявляет — vbool32_t mask = vmsne_vx_i32m1_b32(nan, 0x7f800000, 4);
2263 Объявляет — vint32m1_t val = vfcvt_x_f_v_i32m1_m(mask, vmv_v_x_i32m1(0, 4), aval, 4);
2264 Вызывает __builtin_riscv_fsrm(0)
2265 Возвращает v_int32x4(val)
```

<a id="sym-706736"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2392 · function

```
cv::v_cvt_f32(const v_int32x4 & a)
```

AST · строки 2392–2395

```
2394 Возвращает v_float32x4(vfcvt_f_x_v_f32m1(a.val, 4))
```

<a id="sym-706737"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2398 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a)
```

AST · строки 2398–2404

```
2400 Объявляет — vfloat64m2_t _val = vundefined_f64m2();
2401 Записывает в _val значение vset_f64m2(_val, 0, a.val)
2402 Объявляет — vfloat32m1_t aval = vfncvt_f_f_v_f32m1(_val, 2);
2403 Возвращает v_float32x4(aval)
```

<a id="sym-706738"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2406 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 2406–2413

```
2408 Объявляет — vfloat64m2_t _val = vundefined_f64m2();
2409 Записывает в _val значение vset_f64m2(_val, 0, a.val)
2410 Записывает в _val значение vset_f64m2(_val, 1, b.val)
2411 Объявляет — vfloat32m1_t aval = vfncvt_f_f_v_f32m1(_val, 4);
2412 Возвращает v_float32x4(aval)
```

<a id="sym-706739"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2415 · function

```
v_float64x2 cv::v_cvt_f64(const v_int32x4 & a)
```

AST · строки 2415–2420

```
2417 Объявляет — vfloat32m1_t val = vfcvt_f_x_v_f32m1(a.val, 4);
2418 Объявляет — vfloat64m2_t _val = vfwcvt_f_f_v_f64m2(val, 4);
2419 Возвращает v_float64x2(vget_f64m2_f64m1(_val, 0))
```

<a id="sym-706740"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2422 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_int32x4 & a)
```

AST · строки 2422–2427

```
2424 Объявляет — vfloat32m1_t val = vfcvt_f_x_v_f32m1(a.val, 4);
2425 Объявляет — vfloat64m2_t _val = vfwcvt_f_f_v_f64m2(val, 4);
2426 Возвращает v_float64x2(vget_f64m2_f64m1(_val, 1))
```

<a id="sym-706741"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2429 · function

```
v_float64x2 cv::v_cvt_f64(const v_float32x4 & a)
```

AST · строки 2429–2433

```
2431 Объявляет — vfloat64m2_t _val = vfwcvt_f_f_v_f64m2(a.val, 4);
2432 Возвращает v_float64x2(vget_f64m2_f64m1(_val, 0))
```

<a id="sym-706742"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2435 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_float32x4 & a)
```

AST · строки 2435–2439

```
2437 Объявляет — vfloat64m2_t _val = vfwcvt_f_f_v_f64m2(a.val, 4);
2438 Возвращает v_float64x2(vget_f64m2_f64m1(_val, 1))
```

<a id="sym-706743"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2441 · function

```
v_float64x2 cv::v_cvt_f64(const v_int64x2 & a)
```

AST · строки 2441–2444

```
2443 Возвращает v_float64x2(vfcvt_f_x_v_f64m1(a.val, 2))
```

<a id="sym-706744"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2447 · function

```
v_int8x16 cv::v_interleave_pairs(const v_int8x16 & vec)
```

AST · строки 2447–2451

```
2449 Объявляет — vuint64m1_t m0 = {0x0705060403010200, 0x0F0D0E0C0B090A08};
2450 Возвращает v_int8x16(vrgather_vv_i8m1(vec.val, (vuint8m1_t)m0, 16))
```

<a id="sym-706745"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2452 · function

```
v_uint8x16 cv::v_interleave_pairs(const v_uint8x16 & vec)
```

AST · строки 2452–2455

```
2454 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-706746"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2457 · function

```
v_int8x16 cv::v_interleave_quads(const v_int8x16 & vec)
```

AST · строки 2457–2461

```
2459 Объявляет — vuint64m1_t m0 = {0x0703060205010400, 0x0F0B0E0A0D090C08};
2460 Возвращает v_int8x16(vrgather_vv_i8m1(vec.val, (vuint8m1_t)m0, 16))
```

<a id="sym-706747"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2462 · function

```
v_uint8x16 cv::v_interleave_quads(const v_uint8x16 & vec)
```

AST · строки 2462–2465

```
2464 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-706748"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2467 · function

```
v_int16x8 cv::v_interleave_pairs(const v_int16x8 & vec)
```

AST · строки 2467–2471

```
2469 Объявляет — vuint64m1_t m0 = {0x0706030205040100, 0x0F0E0B0A0D0C0908};
2470 Возвращает v_int16x8((vint16m1_t)vrgather_vv_u8m1((vuint8m1_t)vec.val, (vuint8m1_t)m0, 16))
```

<a id="sym-706749"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2472 · function

```
v_uint16x8 cv::v_interleave_pairs(const v_uint16x8 & vec)
```

AST · строки 2472–2472

```
2472 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-706750"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2473 · function

```
v_int16x8 cv::v_interleave_quads(const v_int16x8 & vec)
```

AST · строки 2473–2477

```
2475 Объявляет — vuint64m1_t m0 = {0x0B0A030209080100, 0x0F0E07060D0C0504};
2476 Возвращает v_int16x8((vint16m1_t)vrgather_vv_u8m1((vuint8m1_t)(vec.val), (vuint8m1_t)m0, 16))
```

<a id="sym-706751"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2478 · function

```
v_uint16x8 cv::v_interleave_quads(const v_uint16x8 & vec)
```

AST · строки 2478–2478

```
2478 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

<a id="sym-706752"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2480 · function

```
v_int32x4 cv::v_interleave_pairs(const v_int32x4 & vec)
```

AST · строки 2480–2484

```
2482 Объявляет — vuint64m1_t m0 = {0x0B0A090803020100, 0x0F0E0D0C07060504};
2483 Возвращает v_int32x4((vint32m1_t)vrgather_vv_u8m1((vuint8m1_t)(vec.val), (vuint8m1_t)m0, 16))
```

<a id="sym-706753"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2485 · function

```
v_uint32x4 cv::v_interleave_pairs(const v_uint32x4 & vec)
```

AST · строки 2485–2485

```
2485 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-706754"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2486 · function

```
v_float32x4 cv::v_interleave_pairs(const v_float32x4 & vec)
```

AST · строки 2486–2486

```
2486 Возвращает v_reinterpret_as_f32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-706755"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2487 · function

```
v_int8x16 cv::v_pack_triplets(const v_int8x16 & vec)
```

AST · строки 2487–2491

```
2489 Объявляет — vuint64m1_t m0 = {0x0908060504020100, 0xFFFFFFFF0E0D0C0A};
2490 Возвращает v_int8x16((vint8m1_t)vrgather_vv_u8m1((vuint8m1_t)(vec.val), (vuint8m1_t)m0, 16))
```

<a id="sym-706756"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2492 · function

```
v_uint8x16 cv::v_pack_triplets(const v_uint8x16 & vec)
```

AST · строки 2492–2492

```
2492 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-706757"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2494 · function

```
v_int16x8 cv::v_pack_triplets(const v_int16x8 & vec)
```

AST · строки 2494–2498

```
2496 Объявляет — vuint64m1_t m0 = {0x0908050403020100, 0xFFFFFFFF0D0C0B0A};
2497 Возвращает v_int16x8((vint16m1_t)vrgather_vv_u8m1((vuint8m1_t)(vec.val), (vuint8m1_t)m0, 16))
```

<a id="sym-706758"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2499 · function

```
v_uint16x8 cv::v_pack_triplets(const v_uint16x8 & vec)
```

AST · строки 2499–2499

```
2499 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-706759"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2501 · function

```
v_int32x4 cv::v_pack_triplets(const v_int32x4 & vec)
```

AST · строки 2501–2501

```
2501 Возвращает vec
```

<a id="sym-706760"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2502 · function

```
v_uint32x4 cv::v_pack_triplets(const v_uint32x4 & vec)
```

AST · строки 2502–2502

```
2502 Возвращает vec
```

<a id="sym-706761"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2503 · function

```
v_float32x4 cv::v_pack_triplets(const v_float32x4 & vec)
```

AST · строки 2503–2503

```
2503 Возвращает vec
```

<a id="sym-706762"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2506 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 2506–2507

```
2507 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-706763"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2508 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 2508–2510

```
2510 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706764"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2511 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 2511–2516

```
2513 Объявляет — vint64m2_t v1 = vwmul_vv_i64m2(a.val, b.val, 4);
2514 Объявляет — vfloat64m1_t res = vfcvt_f_x_v_f64m1(vadd_vv_i64m1(vget_i64m2_i64m1(v1, 0), vget_i64m2_i64m1(v1, 1), 2), 2);
2515 Возвращает v_float64x2(res)
```

<a id="sym-706765"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2517 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 2517–2519

```
2518 Объявляет — v_float64x2 res = v_dotprod_expand_fast(a, b);
2519 Возвращает res + c
```

<a id="sym-706766"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2522 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 2522–2527

```
2524 Объявляет — vfloat16m1_t v = vle_v_f16m1((__fp16*)ptr, 4);
2525 Объявляет — vfloat32m2_t v32 = vfwcvt_f_f_v_f32m2(v, 4);
2526 Возвращает v_float32x4(vget_f32m2_f32m1(v32, 0))
```

<a id="sym-706767"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2529 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 2529–2535

```
2531 Объявляет — vfloat32m2_t v32 = vundefined_f32m2();
2532 Записывает в v32 значение vset_f32m2(v32, 0, v.val)
2533 Объявляет — vfloat16m1_t hv = vfncvt_f_f_v_f16m1(v32, 4);
2534 Вызывает vse_v_f16m1((__fp16*)ptr, hv, 4)
```

<a id="sym-706768"></a>

## cv::v_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_rvv071.hpp, строка 2538 · function

```
void cv::v_cleanup()
```

AST · строки 2538–2538

```
2538 Пустое тело функции.
```

<a id="sym-706769"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 79 · function

```
cv::v_uint8x16::v_uint8x16()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-706770"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 80 · function

```
cv::v_uint8x16::v_uint8x16(__m128i v)
```

AST · строки 80–80

```
80 Инициализирует — : val(v)
80 Пустое тело функции.
```

<a id="sym-706771"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 81 · function

```
cv::v_uint8x16::v_uint8x16(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15)
```

AST · строки 81–88

```
84 Записывает в val значение _mm_setr_epi8((char)v0, (char)v1, (char)v2, (char)v3, (char)v4, (char)v5, (char)v6, (char)v7, (char)v8, (char)v9, (char)v10, (char)v11, (char)v12, (char)v13, (char)v14, (char)v15)
```

<a id="sym-706772"></a>

## cv::v_uint8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 90 · function

```
uchar cv::v_uint8x16::get0() const
```

AST · строки 90–93

```
92 Возвращает (uchar)_mm_cvtsi128_si32(val)
```

<a id="sym-706773"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 105 · function

```
cv::v_int8x16::v_int8x16()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-706774"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 106 · function

```
cv::v_int8x16::v_int8x16(__m128i v)
```

AST · строки 106–106

```
106 Инициализирует — : val(v)
106 Пустое тело функции.
```

<a id="sym-706775"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 107 · function

```
cv::v_int8x16::v_int8x16(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15)
```

AST · строки 107–114

```
110 Записывает в val значение _mm_setr_epi8((char)v0, (char)v1, (char)v2, (char)v3, (char)v4, (char)v5, (char)v6, (char)v7, (char)v8, (char)v9, (char)v10, (char)v11, (char)v12, (char)v13, (char)v14, (char)v15)
```

<a id="sym-706776"></a>

## cv::v_int8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 116 · function

```
schar cv::v_int8x16::get0() const
```

AST · строки 116–119

```
118 Возвращает (schar)_mm_cvtsi128_si32(val)
```

<a id="sym-706777"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 131 · function

```
cv::v_uint16x8::v_uint16x8()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-706778"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 132 · function

```
cv::v_uint16x8::v_uint16x8(__m128i v)
```

AST · строки 132–132

```
132 Инициализирует — : val(v)
132 Пустое тело функции.
```

<a id="sym-706779"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 133 · function

```
cv::v_uint16x8::v_uint16x8(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7)
```

AST · строки 133–137

```
135 Записывает в val значение _mm_setr_epi16((short)v0, (short)v1, (short)v2, (short)v3, (short)v4, (short)v5, (short)v6, (short)v7)
```

<a id="sym-706780"></a>

## cv::v_uint16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 139 · function

```
ushort cv::v_uint16x8::get0() const
```

AST · строки 139–142

```
141 Возвращает (ushort)_mm_cvtsi128_si32(val)
```

<a id="sym-706781"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 154 · function

```
cv::v_int16x8::v_int16x8()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-706782"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 155 · function

```
cv::v_int16x8::v_int16x8(__m128i v)
```

AST · строки 155–155

```
155 Инициализирует — : val(v)
155 Пустое тело функции.
```

<a id="sym-706783"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 156 · function

```
cv::v_int16x8::v_int16x8(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7)
```

AST · строки 156–160

```
158 Записывает в val значение _mm_setr_epi16((short)v0, (short)v1, (short)v2, (short)v3, (short)v4, (short)v5, (short)v6, (short)v7)
```

<a id="sym-706784"></a>

## cv::v_int16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 162 · function

```
short cv::v_int16x8::get0() const
```

AST · строки 162–165

```
164 Возвращает (short)_mm_cvtsi128_si32(val)
```

<a id="sym-706785"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 177 · function

```
cv::v_uint32x4::v_uint32x4()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-706786"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 178 · function

```
cv::v_uint32x4::v_uint32x4(__m128i v)
```

AST · строки 178–178

```
178 Инициализирует — : val(v)
178 Пустое тело функции.
```

<a id="sym-706787"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 179 · function

```
cv::v_uint32x4::v_uint32x4(unsigned v0,unsigned v1,unsigned v2,unsigned v3)
```

AST · строки 179–182

```
181 Записывает в val значение _mm_setr_epi32((int)v0, (int)v1, (int)v2, (int)v3)
```

<a id="sym-706788"></a>

## cv::v_uint32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 184 · function

```
unsigned cv::v_uint32x4::get0() const
```

AST · строки 184–187

```
186 Возвращает (unsigned)_mm_cvtsi128_si32(val)
```

<a id="sym-706789"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 199 · function

```
cv::v_int32x4::v_int32x4()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-706790"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 200 · function

```
cv::v_int32x4::v_int32x4(__m128i v)
```

AST · строки 200–200

```
200 Инициализирует — : val(v)
200 Пустое тело функции.
```

<a id="sym-706791"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 201 · function

```
cv::v_int32x4::v_int32x4(int v0,int v1,int v2,int v3)
```

AST · строки 201–204

```
203 Записывает в val значение _mm_setr_epi32(v0, v1, v2, v3)
```

<a id="sym-706792"></a>

## cv::v_int32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 206 · function

```
int cv::v_int32x4::get0() const
```

Возвращает результат _mm_cvtsi128_si32 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает _mm_cvtsi128_si32(val)
```

<a id="sym-706793"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 221 · function

```
cv::v_float32x4::v_float32x4()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-706794"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 222 · function

```
cv::v_float32x4::v_float32x4(__m128 v)
```

AST · строки 222–222

```
222 Инициализирует — : val(v)
222 Пустое тело функции.
```

<a id="sym-706795"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 223 · function

```
cv::v_float32x4::v_float32x4(float v0,float v1,float v2,float v3)
```

AST · строки 223–226

```
225 Записывает в val значение _mm_setr_ps(v0, v1, v2, v3)
```

<a id="sym-706796"></a>

## cv::v_float32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 228 · function

```
float cv::v_float32x4::get0() const
```

Возвращает результат _mm_cvtss_f32 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает _mm_cvtss_f32(val)
```

<a id="sym-706797"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 243 · function

```
cv::v_uint64x2::v_uint64x2()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-706798"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 244 · function

```
cv::v_uint64x2::v_uint64x2(__m128i v)
```

AST · строки 244–244

```
244 Инициализирует — : val(v)
244 Пустое тело функции.
```

<a id="sym-706799"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 245 · function

```
cv::v_uint64x2::v_uint64x2(uint64 v0,uint64 v1)
```

AST · строки 245–254

```
247 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER >= 1920/*MSVS 2019*/ && defined(_M_X64) && !defined(__clang__)
248   Записывает в val значение _mm_setr_epi64x((int64_t)v0, (int64_t)v1)
249   Ветка препроцессора — #elif defined(__GNUC__)
250     Записывает в val значение _mm_setr_epi64((__m64)v0, (__m64)v1)
251     Ветка препроцессора — #else
252       Записывает в val значение _mm_setr_epi32((int)v0, (int)(v0 >> 32), (int)v1, (int)(v1 >> 32))
```

<a id="sym-706800"></a>

## cv::v_uint64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 256 · function

```
uint64 cv::v_uint64x2::get0() const
```

AST · строки 256–265

```
258 Ветка препроцессора — #if !defined(__x86_64__) && !defined(_M_X64)
259   Объявляет — int a = _mm_cvtsi128_si32(val);
260   Объявляет — int b = _mm_cvtsi128_si32(_mm_srli_epi64(val, 32));
261   Возвращает (unsigned)a | ((uint64)(unsigned)b << 32)
262   Ветка препроцессора — #else
263     Возвращает (uint64)_mm_cvtsi128_si64(val)
```

<a id="sym-706801"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 277 · function

```
cv::v_int64x2::v_int64x2()
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-706802"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 278 · function

```
cv::v_int64x2::v_int64x2(__m128i v)
```

AST · строки 278–278

```
278 Инициализирует — : val(v)
278 Пустое тело функции.
```

<a id="sym-706803"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 279 · function

```
cv::v_int64x2::v_int64x2(int64 v0,int64 v1)
```

AST · строки 279–288

```
281 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER >= 1920/*MSVS 2019*/ && defined(_M_X64) && !defined(__clang__)
282   Записывает в val значение _mm_setr_epi64x((int64_t)v0, (int64_t)v1)
283   Ветка препроцессора — #elif defined(__GNUC__)
284     Записывает в val значение _mm_setr_epi64((__m64)v0, (__m64)v1)
285     Ветка препроцессора — #else
286       Записывает в val значение _mm_setr_epi32((int)v0, (int)(v0 >> 32), (int)v1, (int)(v1 >> 32))
```

<a id="sym-706804"></a>

## cv::v_int64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 290 · function

```
int64 cv::v_int64x2::get0() const
```

AST · строки 290–299

```
292 Ветка препроцессора — #if !defined(__x86_64__) && !defined(_M_X64)
293   Объявляет — int a = _mm_cvtsi128_si32(val);
294   Объявляет — int b = _mm_cvtsi128_si32(_mm_srli_epi64(val, 32));
295   Возвращает (int64)((unsigned)a | ((uint64)(unsigned)b << 32))
296   Ветка препроцессора — #else
297     Возвращает _mm_cvtsi128_si64(val)
```

<a id="sym-706805"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 311 · function

```
cv::v_float64x2::v_float64x2()
```

AST · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-706806"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 312 · function

```
cv::v_float64x2::v_float64x2(__m128d v)
```

AST · строки 312–312

```
312 Инициализирует — : val(v)
312 Пустое тело функции.
```

<a id="sym-706807"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 313 · function

```
cv::v_float64x2::v_float64x2(double v0,double v1)
```

AST · строки 313–316

```
315 Записывает в val значение _mm_setr_pd(v0, v1)
```

<a id="sym-706808"></a>

## cv::v_float64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 318 · function

```
double cv::v_float64x2::get0() const
```

Возвращает результат _mm_cvtsd_f64 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает _mm_cvtsd_f64(val)
```

<a id="sym-706809"></a>

## cv::hal_sse_internal::v_sse_reinterpret_as

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 329 · prototype

```
to_sse_type cv::hal_sse_internal::v_sse_reinterpret_as(const from_sse_type & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-706810"></a>

## cv::OPENCV_HAL_IMPL_SSE_INITVEC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 353 · function

```
cv::OPENCV_HAL_IMPL_SSE_INITVEC(v_uint8x16,uchar,u8,si128,epi8,schar,OPENCV_HAL_NOP)
```

Границы Ctags · строки 353–362

```
362 Возвращает v_uint64x2(_mm_setzero_si128())
```

<a id="sym-706811"></a>

## cv::v_setzero_s64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 363 · function

```
v_int64x2 cv::v_setzero_s64()
```

AST · строки 363–363

```
363 Возвращает v_int64x2(_mm_setzero_si128())
```

<a id="sym-706812"></a>

## cv::v_setall_u64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 364 · function

```
v_uint64x2 cv::v_setall_u64(uint64 val)
```

Возвращает результат v_uint64x2 с аргументами val, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–364

```
364 Возвращает v_uint64x2(val, val)
```

<a id="sym-706813"></a>

## cv::v_setall_s64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 365 · function

```
v_int64x2 cv::v_setall_s64(int64 val)
```

Возвращает результат v_int64x2 с аргументами val, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает v_int64x2(val, val)
```

<a id="sym-706814"></a>

## cv::v_reinterpret_as_u64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 368 · function

```
v_uint64x2 cv::v_reinterpret_as_u64(const _Tpvec & a)
```

Возвращает результат v_uint64x2 с аргументами a.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает v_uint64x2(a.val)
```

<a id="sym-706815"></a>

## cv::v_reinterpret_as_s64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 370 · function

```
v_int64x2 cv::v_reinterpret_as_s64(const _Tpvec & a)
```

Возвращает результат v_int64x2 с аргументами a.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает v_int64x2(a.val)
```

<a id="sym-706816"></a>

## cv::v_reinterpret_as_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 371 · function

```
v_float32x4 cv::v_reinterpret_as_f32(const v_uint64x2 & a)
```

AST · строки 371–372

```
372 Возвращает v_float32x4(_mm_castsi128_ps(a.val))
```

<a id="sym-706817"></a>

## cv::v_reinterpret_as_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 373 · function

```
v_float32x4 cv::v_reinterpret_as_f32(const v_int64x2 & a)
```

AST · строки 373–374

```
374 Возвращает v_float32x4(_mm_castsi128_ps(a.val))
```

<a id="sym-706818"></a>

## cv::v_reinterpret_as_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 375 · function

```
v_float64x2 cv::v_reinterpret_as_f64(const v_uint64x2 & a)
```

AST · строки 375–376

```
376 Возвращает v_float64x2(_mm_castsi128_pd(a.val))
```

<a id="sym-706819"></a>

## cv::v_reinterpret_as_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 377 · function

```
v_float64x2 cv::v_reinterpret_as_f64(const v_int64x2 & a)
```

AST · строки 377–378

```
378 Возвращает v_float64x2(_mm_castsi128_pd(a.val))
```

<a id="sym-706820"></a>

## cv::OPENCV_HAL_IMPL_SSE_INIT_FROM_FLT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 386 · function

```
cv::OPENCV_HAL_IMPL_SSE_INIT_FROM_FLT(v_uint8x16,u8)
```

Границы Ctags · строки 386–395

```
395 Возвращает a
```

<a id="sym-706821"></a>

## cv::v_reinterpret_as_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 396 · function

```
v_float64x2 cv::v_reinterpret_as_f64(const v_float64x2 & a)
```

AST · строки 396–396

```
396 Возвращает a
```

<a id="sym-706822"></a>

## cv::v_reinterpret_as_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 397 · function

```
v_float32x4 cv::v_reinterpret_as_f32(const v_float64x2 & a)
```

AST · строки 397–397

```
397 Возвращает v_float32x4(_mm_castpd_ps(a.val))
```

<a id="sym-706823"></a>

## cv::v_reinterpret_as_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 398 · function

```
v_float64x2 cv::v_reinterpret_as_f64(const v_float32x4 & a)
```

AST · строки 398–398

```
398 Возвращает v_float64x2(_mm_castps_pd(a.val))
```

<a id="sym-706824"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 401 · function

```
v_uint8x16 cv::v_pack(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 401–406

```
403 Объявляет — __m128i delta = _mm_set1_epi16(255);
404 Возвращает v_uint8x16(_mm_packus_epi16(_mm_subs_epu16(a.val, _mm_subs_epu16(a.val, delta)), _mm_subs_epu16(b.val, _mm_subs_epu16(b.val, delta))))
```

<a id="sym-706825"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 408 · function

```
void cv::v_pack_store(uchar * ptr,const v_uint16x8 & a)
```

AST · строки 408–413

```
410 Объявляет — __m128i delta = _mm_set1_epi16(255);
411 Объявляет — __m128i a1 = _mm_subs_epu16(a.val, _mm_subs_epu16(a.val, delta));
412 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packus_epi16(a1, a1))
```

<a id="sym-706826"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 415 · function

```
v_uint8x16 cv::v_pack_u(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 415–416

```
416 Возвращает v_uint8x16(_mm_packus_epi16(a.val, b.val))
```

<a id="sym-706827"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 418 · function

```
void cv::v_pack_u_store(uchar * ptr,const v_int16x8 & a)
```

AST · строки 418–419

```
419 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packus_epi16(a.val, a.val))
```

<a id="sym-706828"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 422 · function

```
v_uint8x16 cv::v_rshr_pack(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 422–428

```
425 Объявляет — __m128i delta = _mm_set1_epi16((short)(1 << (n-1)));
426 Возвращает v_uint8x16(_mm_packus_epi16(_mm_srli_epi16(_mm_adds_epu16(a.val, delta), n), _mm_srli_epi16(_mm_adds_epu16(b.val, delta), n)))
```

<a id="sym-706829"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 431 · function

```
void cv::v_rshr_pack_store(uchar * ptr,const v_uint16x8 & a)
```

AST · строки 431–436

```
433 Объявляет — __m128i delta = _mm_set1_epi16((short)(1 << (n-1)));
434 Объявляет — __m128i a1 = _mm_srli_epi16(_mm_adds_epu16(a.val, delta), n);
435 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packus_epi16(a1, a1))
```

<a id="sym-706830"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 439 · function

```
v_uint8x16 cv::v_rshr_pack_u(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 439–444

```
441 Объявляет — __m128i delta = _mm_set1_epi16((short)(1 << (n-1)));
442 Возвращает v_uint8x16(_mm_packus_epi16(_mm_srai_epi16(_mm_adds_epi16(a.val, delta), n), _mm_srai_epi16(_mm_adds_epi16(b.val, delta), n)))
```

<a id="sym-706831"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 447 · function

```
void cv::v_rshr_pack_u_store(uchar * ptr,const v_int16x8 & a)
```

AST · строки 447–452

```
449 Объявляет — __m128i delta = _mm_set1_epi16((short)(1 << (n-1)));
450 Объявляет — __m128i a1 = _mm_srai_epi16(_mm_adds_epi16(a.val, delta), n);
451 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packus_epi16(a1, a1))
```

<a id="sym-706832"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 454 · function

```
v_int8x16 cv::v_pack(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 454–455

```
455 Возвращает v_int8x16(_mm_packs_epi16(a.val, b.val))
```

<a id="sym-706833"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 457 · function

```
void cv::v_pack_store(schar * ptr,const v_int16x8 & a)
```

AST · строки 457–458

```
458 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packs_epi16(a.val, a.val))
```

<a id="sym-706834"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 461 · function

```
v_int8x16 cv::v_rshr_pack(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 461–467

```
464 Объявляет — __m128i delta = _mm_set1_epi16((short)(1 << (n-1)));
465 Возвращает v_int8x16(_mm_packs_epi16(_mm_srai_epi16(_mm_adds_epi16(a.val, delta), n), _mm_srai_epi16(_mm_adds_epi16(b.val, delta), n)))
```

<a id="sym-706835"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 469 · function

```
void cv::v_rshr_pack_store(schar * ptr,const v_int16x8 & a)
```

AST · строки 469–475

```
472 Объявляет — __m128i delta = _mm_set1_epi16((short)(1 << (n-1)));
473 Объявляет — __m128i a1 = _mm_srai_epi16(_mm_adds_epi16(a.val, delta), n);
474 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packs_epi16(a1, a1))
```

<a id="sym-706836"></a>

## cv::v_select_si128

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 479 · function

```
__m128i cv::v_select_si128(__m128i mask,__m128i a,__m128i b)
```

AST · строки 479–486

```
481 Ветка препроцессора — #if CV_SSE4_1
482   Возвращает _mm_blendv_epi8(b, a, mask)
483   Ветка препроцессора — #else
484     Возвращает _mm_xor_si128(b, _mm_and_si128(_mm_xor_si128(a, b), mask))
```

<a id="sym-706837"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 488 · function

```
v_uint16x8 cv::v_pack(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 488–489

```
489 Возвращает v_uint16x8(_v128_packs_epu32(a.val, b.val))
```

<a id="sym-706838"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 491 · function

```
void cv::v_pack_store(ushort * ptr,const v_uint32x4 & a)
```

AST · строки 491–497

```
493 Объявляет — __m128i z = _mm_setzero_si128(), maxval32 = _mm_set1_epi32(65535), delta32 = _mm_set1_epi32(32768);
494 Объявляет — __m128i a1 = _mm_sub_epi32(v_select_si128(_mm_cmpgt_epi32(z, a.val), maxval32, a.val), delta32);
495 Объявляет — __m128i r = _mm_packs_epi32(a1, a1);
496 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_sub_epi16(r, _mm_set1_epi16(-32768)))
```

<a id="sym-706839"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 500 · function

```
v_uint16x8 cv::v_rshr_pack(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 500–506

```
502 Объявляет — __m128i delta = _mm_set1_epi32(1 << (n-1)), delta32 = _mm_set1_epi32(32768);
503 Объявляет — __m128i a1 = _mm_sub_epi32(_mm_srli_epi32(_mm_add_epi32(a.val, delta), n), delta32);
504 Объявляет — __m128i b1 = _mm_sub_epi32(_mm_srli_epi32(_mm_add_epi32(b.val, delta), n), delta32);
505 Возвращает v_uint16x8(_mm_sub_epi16(_mm_packs_epi32(a1, b1), _mm_set1_epi16(-32768)))
```

<a id="sym-706840"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 509 · function

```
void cv::v_rshr_pack_store(ushort * ptr,const v_uint32x4 & a)
```

AST · строки 509–515

```
511 Объявляет — __m128i delta = _mm_set1_epi32(1 << (n-1)), delta32 = _mm_set1_epi32(32768);
512 Объявляет — __m128i a1 = _mm_sub_epi32(_mm_srli_epi32(_mm_add_epi32(a.val, delta), n), delta32);
513 Объявляет — __m128i a2 = _mm_sub_epi16(_mm_packs_epi32(a1, a1), _mm_set1_epi16(-32768));
514 Вызывает _mm_storel_epi64((__m128i*)ptr, a2)
```

<a id="sym-706841"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 517 · function

```
v_uint16x8 cv::v_pack_u(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 517–531

```
519 Ветка препроцессора — #if CV_SSE4_1
520   Возвращает v_uint16x8(_mm_packus_epi32(a.val, b.val))
521   Ветка препроцессора — #else
522     Объявляет — __m128i delta32 = _mm_set1_epi32(32768);
525     Объявляет — __m128i a1 = _mm_and_si128(a.val, _mm_cmpgt_epi32(a.val, _mm_set1_epi32(0)));
526     Объявляет — __m128i b1 = _mm_and_si128(b.val, _mm_cmpgt_epi32(b.val, _mm_set1_epi32(0)));
528     Объявляет — __m128i r = _mm_packs_epi32(_mm_sub_epi32(a1, delta32), _mm_sub_epi32(b1, delta32));
529     Возвращает v_uint16x8(_mm_sub_epi16(r, _mm_set1_epi16(-32768)))
```

<a id="sym-706842"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 533 · function

```
void cv::v_pack_u_store(ushort * ptr,const v_int32x4 & a)
```

AST · строки 533–543

```
535 Ветка препроцессора — #if CV_SSE4_1
536   Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packus_epi32(a.val, a.val))
537   Ветка препроцессора — #else
538     Объявляет — __m128i delta32 = _mm_set1_epi32(32768);
539     Объявляет — __m128i a1 = _mm_sub_epi32(a.val, delta32);
540     Объявляет — __m128i r = _mm_sub_epi16(_mm_packs_epi32(a1, a1), _mm_set1_epi16(-32768));
541     Вызывает _mm_storel_epi64((__m128i*)ptr, r)
```

<a id="sym-706843"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 546 · function

```
v_uint16x8 cv::v_rshr_pack_u(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 546–560

```
548 Ветка препроцессора — #if CV_SSE4_1
549   Объявляет — __m128i delta = _mm_set1_epi32(1 << (n - 1));
550   Возвращает v_uint16x8(_mm_packus_epi32(_mm_srai_epi32(_mm_add_epi32(a.val, delta), n), _mm_srai_epi32(_mm_add_epi32(b.val, delta), n)))
552   Ветка препроцессора — #else
553     Объявляет — __m128i delta = _mm_set1_epi32(1 << (n-1)), delta32 = _mm_set1_epi32(32768);
554     Объявляет — __m128i a1 = _mm_sub_epi32(_mm_srai_epi32(_mm_add_epi32(a.val, delta), n), delta32);
555     Объявляет — __m128i a2 = _mm_sub_epi16(_mm_packs_epi32(a1, a1), _mm_set1_epi16(-32768));
556     Объявляет — __m128i b1 = _mm_sub_epi32(_mm_srai_epi32(_mm_add_epi32(b.val, delta), n), delta32);
557     Объявляет — __m128i b2 = _mm_sub_epi16(_mm_packs_epi32(b1, b1), _mm_set1_epi16(-32768));
558     Возвращает v_uint16x8(_mm_unpacklo_epi64(a2, b2))
```

<a id="sym-706844"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 563 · function

```
void cv::v_rshr_pack_u_store(ushort * ptr,const v_int32x4 & a)
```

AST · строки 563–575

```
565 Ветка препроцессора — #if CV_SSE4_1
566   Объявляет — __m128i delta = _mm_set1_epi32(1 << (n - 1));
567   Объявляет — __m128i a1 = _mm_srai_epi32(_mm_add_epi32(a.val, delta), n);
568   Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packus_epi32(a1, a1))
569   Ветка препроцессора — #else
570     Объявляет — __m128i delta = _mm_set1_epi32(1 << (n-1)), delta32 = _mm_set1_epi32(32768);
571     Объявляет — __m128i a1 = _mm_sub_epi32(_mm_srai_epi32(_mm_add_epi32(a.val, delta), n), delta32);
572     Объявляет — __m128i a2 = _mm_sub_epi16(_mm_packs_epi32(a1, a1), _mm_set1_epi16(-32768));
573     Вызывает _mm_storel_epi64((__m128i*)ptr, a2)
```

<a id="sym-706845"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 577 · function

```
v_int16x8 cv::v_pack(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 577–578

```
578 Возвращает v_int16x8(_mm_packs_epi32(a.val, b.val))
```

<a id="sym-706846"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 580 · function

```
void cv::v_pack_store(short * ptr,const v_int32x4 & a)
```

AST · строки 580–583

```
582 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packs_epi32(a.val, a.val))
```

<a id="sym-706847"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 586 · function

```
v_int16x8 cv::v_rshr_pack(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 586–591

```
588 Объявляет — __m128i delta = _mm_set1_epi32(1 << (n-1));
589 Возвращает v_int16x8(_mm_packs_epi32(_mm_srai_epi32(_mm_add_epi32(a.val, delta), n), _mm_srai_epi32(_mm_add_epi32(b.val, delta), n)))
```

<a id="sym-706848"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 594 · function

```
void cv::v_rshr_pack_store(short * ptr,const v_int32x4 & a)
```

AST · строки 594–599

```
596 Объявляет — __m128i delta = _mm_set1_epi32(1 << (n-1));
597 Объявляет — __m128i a1 = _mm_srai_epi32(_mm_add_epi32(a.val, delta), n);
598 Вызывает _mm_storel_epi64((__m128i*)ptr, _mm_packs_epi32(a1, a1))
```

<a id="sym-706849"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 603 · function

```
v_uint32x4 cv::v_pack(const v_uint64x2 & a,const v_uint64x2 & b)
```

AST · строки 603–608

```
605 Объявляет — __m128i v0 = _mm_unpacklo_epi32(a.val, b.val);
606 Объявляет — __m128i v1 = _mm_unpackhi_epi32(a.val, b.val);
607 Возвращает v_uint32x4(_mm_unpacklo_epi32(v0, v1))
```

<a id="sym-706850"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 610 · function

```
void cv::v_pack_store(unsigned * ptr,const v_uint64x2 & a)
```

AST · строки 610–614

```
612 Объявляет — __m128i a1 = _mm_shuffle_epi32(a.val, _MM_SHUFFLE(0, 2, 2, 0));
613 Вызывает _mm_storel_epi64((__m128i*)ptr, a1)
```

<a id="sym-706851"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 617 · function

```
v_int32x4 cv::v_pack(const v_int64x2 & a,const v_int64x2 & b)
```

AST · строки 617–622

```
619 Объявляет — __m128i v0 = _mm_unpacklo_epi32(a.val, b.val);
620 Объявляет — __m128i v1 = _mm_unpackhi_epi32(a.val, b.val);
621 Возвращает v_int32x4(_mm_unpacklo_epi32(v0, v1))
```

<a id="sym-706852"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 624 · function

```
void cv::v_pack_store(int * ptr,const v_int64x2 & a)
```

AST · строки 624–628

```
626 Объявляет — __m128i a1 = _mm_shuffle_epi32(a.val, _MM_SHUFFLE(0, 2, 2, 0));
627 Вызывает _mm_storel_epi64((__m128i*)ptr, a1)
```

<a id="sym-706853"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 631 · function

```
v_uint32x4 cv::v_rshr_pack(const v_uint64x2 & a,const v_uint64x2 & b)
```

AST · строки 631–640

```
633 Объявляет — uint64 delta = (uint64)1 << (n-1);
634 Объявляет — v_uint64x2 delta2(delta, delta);
635 Объявляет — __m128i a1 = _mm_srli_epi64(_mm_add_epi64(a.val, delta2.val), n);
636 Объявляет — __m128i b1 = _mm_srli_epi64(_mm_add_epi64(b.val, delta2.val), n);
637 Объявляет — __m128i v0 = _mm_unpacklo_epi32(a1, b1);
638 Объявляет — __m128i v1 = _mm_unpackhi_epi32(a1, b1);
639 Возвращает v_uint32x4(_mm_unpacklo_epi32(v0, v1))
```

<a id="sym-706854"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 643 · function

```
void cv::v_rshr_pack_store(unsigned * ptr,const v_uint64x2 & a)
```

AST · строки 643–650

```
645 Объявляет — uint64 delta = (uint64)1 << (n-1);
646 Объявляет — v_uint64x2 delta2(delta, delta);
647 Объявляет — __m128i a1 = _mm_srli_epi64(_mm_add_epi64(a.val, delta2.val), n);
648 Объявляет — __m128i a2 = _mm_shuffle_epi32(a1, _MM_SHUFFLE(0, 2, 2, 0));
649 Вызывает _mm_storel_epi64((__m128i*)ptr, a2)
```

<a id="sym-706855"></a>

## cv::v_sign_epi64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 652 · function

```
__m128i cv::v_sign_epi64(__m128i a)
```

AST · строки 652–655

```
654 Возвращает _mm_shuffle_epi32(_mm_srai_epi32(a, 31), _MM_SHUFFLE(3, 3, 1, 1))
```

<a id="sym-706856"></a>

## cv::v_srai_epi64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 657 · function

```
__m128i cv::v_srai_epi64(__m128i a,int imm)
```

AST · строки 657–661

```
659 Объявляет — __m128i smask = v_sign_epi64(a);
660 Возвращает _mm_xor_si128(_mm_srli_epi64(_mm_xor_si128(a, smask), imm), smask)
```

<a id="sym-706857"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 664 · function

```
v_int32x4 cv::v_rshr_pack(const v_int64x2 & a,const v_int64x2 & b)
```

AST · строки 664–673

```
666 Объявляет — int64 delta = (int64)1 << (n-1);
667 Объявляет — v_int64x2 delta2(delta, delta);
668 Объявляет — __m128i a1 = v_srai_epi64(_mm_add_epi64(a.val, delta2.val), n);
669 Объявляет — __m128i b1 = v_srai_epi64(_mm_add_epi64(b.val, delta2.val), n);
670 Объявляет — __m128i v0 = _mm_unpacklo_epi32(a1, b1);
671 Объявляет — __m128i v1 = _mm_unpackhi_epi32(a1, b1);
672 Возвращает v_int32x4(_mm_unpacklo_epi32(v0, v1))
```

<a id="sym-706858"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 676 · function

```
void cv::v_rshr_pack_store(int * ptr,const v_int64x2 & a)
```

AST · строки 676–683

```
678 Объявляет — int64 delta = (int64)1 << (n-1);
679 Объявляет — v_int64x2 delta2(delta, delta);
680 Объявляет — __m128i a1 = v_srai_epi64(_mm_add_epi64(a.val, delta2.val), n);
681 Объявляет — __m128i a2 = _mm_shuffle_epi32(a1, _MM_SHUFFLE(0, 2, 2, 0));
682 Вызывает _mm_storel_epi64((__m128i*)ptr, a2)
```

<a id="sym-706859"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 686 · function

```
v_uint8x16 cv::v_pack_b(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 686–690

```
688 Объявляет — __m128i ab = _mm_packs_epi16(a.val, b.val);
689 Возвращает v_uint8x16(ab)
```

<a id="sym-706860"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 692 · function

```
v_uint8x16 cv::v_pack_b(const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d)
```

AST · строки 692–698

```
695 Объявляет — __m128i ab = _mm_packs_epi32(a.val, b.val);
696 Объявляет — __m128i cd = _mm_packs_epi32(c.val, d.val);
697 Возвращает v_uint8x16(_mm_packs_epi16(ab, cd))
```

<a id="sym-706861"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 700 · function

```
v_uint8x16 cv::v_pack_b(const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,const v_uint64x2 & e,const v_uint64x2 & f,const v_uint64x2 & g,const v_uint64x2 & h)
```

AST · строки 700–712

```
704 Объявляет — __m128i ab = _mm_packs_epi32(a.val, b.val);
705 Объявляет — __m128i cd = _mm_packs_epi32(c.val, d.val);
706 Объявляет — __m128i ef = _mm_packs_epi32(e.val, f.val);
707 Объявляет — __m128i gh = _mm_packs_epi32(g.val, h.val);
709 Объявляет — __m128i abcd = _mm_packs_epi32(ab, cd);
710 Объявляет — __m128i efgh = _mm_packs_epi32(ef, gh);
711 Возвращает v_uint8x16(_mm_packs_epi16(abcd, efgh))
```

<a id="sym-706862"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 714 · function

```
v_float32x4 cv::v_matmul(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & m3)
```

AST · строки 714–724

```
718 Объявляет — __m128 v0 = _mm_mul_ps(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE(0, 0, 0, 0)), m0.val);
719 Объявляет — __m128 v1 = _mm_mul_ps(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE(1, 1, 1, 1)), m1.val);
720 Объявляет — __m128 v2 = _mm_mul_ps(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE(2, 2, 2, 2)), m2.val);
721 Объявляет — __m128 v3 = _mm_mul_ps(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE(3, 3, 3, 3)), m3.val);
723 Возвращает v_float32x4(_mm_add_ps(_mm_add_ps(v0, v1), _mm_add_ps(v2, v3)))
```

<a id="sym-706863"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 726 · function

```
v_float32x4 cv::v_matmuladd(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & a)
```

AST · строки 726–735

```
730 Объявляет — __m128 v0 = _mm_mul_ps(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE(0, 0, 0, 0)), m0.val);
731 Объявляет — __m128 v1 = _mm_mul_ps(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE(1, 1, 1, 1)), m1.val);
732 Объявляет — __m128 v2 = _mm_mul_ps(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE(2, 2, 2, 2)), m2.val);
734 Возвращает v_float32x4(_mm_add_ps(_mm_add_ps(v0, v1), _mm_add_ps(v2, a.val)))
```

<a id="sym-706864"></a>

## cv::OPENCV_HAL_IMPL_SSE_MUL_SAT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 786 · function

```
cv::OPENCV_HAL_IMPL_SSE_MUL_SAT(v_uint8x16,v_uint16x8)
```

Границы Ctags · строки 786–800

```
795 Объявляет — v_uint16x8 a0, a1, b0, b1;
796 Вызывает v_expand(a, a0, a1)
797 Вызывает v_expand(b, b0, b1)
798 Записывает в c значение v_mul_wrap(a0, b0)
799 Записывает в d значение v_mul_wrap(a1, b1)
```

<a id="sym-706865"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 802 · function

```
void cv::v_mul_expand(const v_int8x16 & a,const v_int8x16 & b,v_int16x8 & c,v_int16x8 & d)
```

AST · строки 802–810

```
805 Объявляет — v_int16x8 a0, a1, b0, b1;
806 Вызывает v_expand(a, a0, a1)
807 Вызывает v_expand(b, b0, b1)
808 Записывает в c значение v_mul_wrap(a0, b0)
809 Записывает в d значение v_mul_wrap(a1, b1)
```

<a id="sym-706866"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 812 · function

```
void cv::v_mul_expand(const v_int16x8 & a,const v_int16x8 & b,v_int32x4 & c,v_int32x4 & d)
```

AST · строки 812–819

```
815 Объявляет — __m128i v0 = _mm_mullo_epi16(a.val, b.val);
816 Объявляет — __m128i v1 = _mm_mulhi_epi16(a.val, b.val);
817 Записывает в c.val значение _mm_unpacklo_epi16(v0, v1)
818 Записывает в d.val значение _mm_unpackhi_epi16(v0, v1)
```

<a id="sym-706867"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 821 · function

```
void cv::v_mul_expand(const v_uint16x8 & a,const v_uint16x8 & b,v_uint32x4 & c,v_uint32x4 & d)
```

AST · строки 821–828

```
824 Объявляет — __m128i v0 = _mm_mullo_epi16(a.val, b.val);
825 Объявляет — __m128i v1 = _mm_mulhi_epu16(a.val, b.val);
826 Записывает в c.val значение _mm_unpacklo_epi16(v0, v1)
827 Записывает в d.val значение _mm_unpackhi_epi16(v0, v1)
```

<a id="sym-706868"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 830 · function

```
void cv::v_mul_expand(const v_uint32x4 & a,const v_uint32x4 & b,v_uint64x2 & c,v_uint64x2 & d)
```

AST · строки 830–837

```
833 Объявляет — __m128i c0 = _mm_mul_epu32(a.val, b.val);
834 Объявляет — __m128i c1 = _mm_mul_epu32(_mm_srli_epi64(a.val, 32), _mm_srli_epi64(b.val, 32));
835 Записывает в c.val значение _mm_unpacklo_epi64(c0, c1)
836 Записывает в d.val значение _mm_unpackhi_epi64(c0, c1)
```

<a id="sym-706869"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 839 · function

```
v_int16x8 cv::v_mul_hi(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 839–839

```
839 Возвращает v_int16x8(_mm_mulhi_epi16(a.val, b.val))
```

<a id="sym-706870"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 840 · function

```
v_uint16x8 cv::v_mul_hi(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 840–840

```
840 Возвращает v_uint16x8(_mm_mulhi_epu16(a.val, b.val))
```

<a id="sym-706871"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 845 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 845–846

```
846 Возвращает v_int32x4(_mm_madd_epi16(a.val, b.val))
```

<a id="sym-706872"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 847 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 847–848

```
848 Возвращает v_dotprod(a, b) + c
```

<a id="sym-706873"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 851 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 851–873

```
853 Ветка препроцессора — #if CV_SSE4_1
854   Объявляет — __m128i even = _mm_mul_epi32(a.val, b.val);
855   Объявляет — __m128i odd = _mm_mul_epi32(_mm_srli_epi64(a.val, 32), _mm_srli_epi64(b.val, 32));
856   Возвращает v_int64x2(_mm_add_epi64(even, odd))
857   Ветка препроцессора — #else
858     Объявляет — __m128i even_u = _mm_mul_epu32(a.val, b.val);
859     Объявляет — __m128i odd_u = _mm_mul_epu32(_mm_srli_epi64(a.val, 32), _mm_srli_epi64(b.val, 32));
861     Объявляет — __m128i a_sign = _mm_srai_epi32(a.val, 31);
862     Объявляет — __m128i b_sign = _mm_srai_epi32(b.val, 31);
864     Объявляет — __m128i axb = _mm_and_si128(a.val, b_sign);
865     Объявляет — __m128i bxa = _mm_and_si128(b.val, a_sign);
867     Объявляет — __m128i ssum = _mm_add_epi32(bxa, axb);
868     Объявляет — __m128i even_ssum = _mm_slli_epi64(ssum, 32);
869     Объявляет — __m128i odd_ssum = _mm_and_si128(ssum, _mm_set_epi32(-1, 0, -1, 0));
871     Возвращает v_int64x2(_mm_add_epi64(_mm_sub_epi64(even_u, even_ssum), _mm_sub_epi64(odd_u, odd_ssum)))
```

<a id="sym-706874"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 874 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 874–875

```
875 Возвращает v_dotprod(a, b) + c
```

<a id="sym-706875"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 878 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 878–887

```
880 Объявляет — __m128i a0 = _mm_srli_epi16(_mm_slli_si128(a.val, 1), 8);
881 Объявляет — __m128i a1 = _mm_srli_epi16(a.val, 8);
882 Объявляет — __m128i b0 = _mm_srli_epi16(_mm_slli_si128(b.val, 1), 8);
883 Объявляет — __m128i b1 = _mm_srli_epi16(b.val, 8);
884 Объявляет — __m128i p0 = _mm_madd_epi16(a0, b0);
885 Объявляет — __m128i p1 = _mm_madd_epi16(a1, b1);
886 Возвращает v_uint32x4(_mm_add_epi32(p0, p1))
```

<a id="sym-706876"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 888 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 888–889

```
889 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706877"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 891 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 891–900

```
893 Объявляет — __m128i a0 = _mm_srai_epi16(_mm_slli_si128(a.val, 1), 8);
894 Объявляет — __m128i a1 = _mm_srai_epi16(a.val, 8);
895 Объявляет — __m128i b0 = _mm_srai_epi16(_mm_slli_si128(b.val, 1), 8);
896 Объявляет — __m128i b1 = _mm_srai_epi16(b.val, 8);
897 Объявляет — __m128i p0 = _mm_madd_epi16(a0, b0);
898 Объявляет — __m128i p1 = _mm_madd_epi16(a1, b1);
899 Возвращает v_int32x4(_mm_add_epi32(p0, p1))
```

<a id="sym-706878"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 901 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 901–902

```
902 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706879"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 905 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 905–919

```
907 Объявляет — v_uint32x4 c, d;
908 Вызывает v_mul_expand(a, b, c, d)
910 Объявляет — v_uint64x2 c0, c1, d0, d1;
911 Вызывает v_expand(c, c0, c1)
912 Вызывает v_expand(d, d0, d1)
914 Обновляет c0 операцией += с c1
914 Обновляет d0 операцией += с d1
915 Возвращает v_uint64x2(_mm_add_epi64( _mm_unpacklo_epi64(c0.val, d0.val), _mm_unpackhi_epi64(c0.val, d0.val) ))
```

<a id="sym-706880"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 920 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 920–921

```
921 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706881"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 923 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 923–932

```
925 Объявляет — v_int32x4 prod = v_dotprod(a, b);
926 Объявляет — v_int64x2 c, d;
927 Вызывает v_expand(prod, c, d)
928 Возвращает v_int64x2(_mm_add_epi64( _mm_unpacklo_epi64(c.val, d.val), _mm_unpackhi_epi64(c.val, d.val) ))
```

<a id="sym-706882"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 933 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 933–934

```
934 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706883"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 937 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 937–950

```
939 Ветка препроцессора — #if CV_SSE4_1
940   Возвращает v_cvt_f64(v_dotprod(a, b))
941   Ветка препроцессора — #else
942     Объявляет — v_float64x2 c = v_cvt_f64(a) * v_cvt_f64(b);
943     Объявляет — v_float64x2 d = v_cvt_f64_high(a) * v_cvt_f64_high(b);
945     Возвращает v_float64x2(_mm_add_pd( _mm_unpacklo_pd(c.val, d.val), _mm_unpackhi_pd(c.val, d.val) ))
```

<a id="sym-706884"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 951 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 951–952

```
952 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-706885"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 957 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–958

```
958 Возвращает v_dotprod(a, b)
```

<a id="sym-706886"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 959 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 959–960

```
960 Возвращает v_dotprod(a, b) + c
```

<a id="sym-706887"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 963 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–964

```
964 Возвращает v_dotprod(a, b)
```

<a id="sym-706888"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 965 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 965–966

```
966 Возвращает v_dotprod_fast(a, b) + c
```

<a id="sym-706889"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 969 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 969–978

```
971 Объявляет — __m128i a0 = v_expand_low(a).val;
972 Объявляет — __m128i a1 = v_expand_high(a).val;
973 Объявляет — __m128i b0 = v_expand_low(b).val;
974 Объявляет — __m128i b1 = v_expand_high(b).val;
975 Объявляет — __m128i p0 = _mm_madd_epi16(a0, b0);
976 Объявляет — __m128i p1 = _mm_madd_epi16(a1, b1);
977 Возвращает v_uint32x4(_mm_add_epi32(p0, p1))
```

<a id="sym-706890"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 979 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 979–980

```
980 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706891"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 982 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 982–995

```
984 Ветка препроцессора — #if CV_SSE4_1
985   Объявляет — __m128i a0 = _mm_cvtepi8_epi16(a.val);
986   Объявляет — __m128i a1 = v_expand_high(a).val;
987   Объявляет — __m128i b0 = _mm_cvtepi8_epi16(b.val);
988   Объявляет — __m128i b1 = v_expand_high(b).val;
989   Объявляет — __m128i p0 = _mm_madd_epi16(a0, b0);
990   Объявляет — __m128i p1 = _mm_madd_epi16(a1, b1);
991   Возвращает v_int32x4(_mm_add_epi32(p0, p1))
992   Ветка препроцессора — #else
993     Возвращает v_dotprod_expand(a, b)
```

<a id="sym-706892"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 996 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 996–997

```
997 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706893"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1000 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1000–1011

```
1002 Объявляет — v_uint32x4 c, d;
1003 Вызывает v_mul_expand(a, b, c, d)
1005 Объявляет — v_uint64x2 c0, c1, d0, d1;
1006 Вызывает v_expand(c, c0, c1)
1007 Вызывает v_expand(d, d0, d1)
1009 Обновляет c0 операцией += с c1
1009 Обновляет d0 операцией += с d1
1010 Возвращает c0 + d0
```

<a id="sym-706894"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1012 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 1012–1013

```
1013 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706895"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1015 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1015–1021

```
1017 Объявляет — v_int32x4 prod = v_dotprod(a, b);
1018 Объявляет — v_int64x2 c, d;
1019 Вызывает v_expand(prod, c, d)
1020 Возвращает c + d
```

<a id="sym-706896"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1022 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 1022–1023

```
1023 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-706897"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1026 · prototype

```
v_float64x2 cv::v_fma(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0706.md#sym-705890) · [вариант 2](symbols-0707.md#sym-706127) · [вариант 3](symbols-0707.md#sym-706414) · [вариант 4](symbols-0707.md#sym-706572) · [вариант 5](symbols-0707.md#sym-706930) · [вариант 6](symbols-0708.md#sym-707537)

Комментарий исходника

```
32 >> 64f
```

<a id="sym-706898"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1027 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1027–1028

```
1028 Возвращает v_fma(v_cvt_f64(a), v_cvt_f64(b), v_cvt_f64_high(a) * v_cvt_f64_high(b))
```

<a id="sym-706899"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1029 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 1029–1030

```
1030 Возвращает v_fma(v_cvt_f64(a), v_cvt_f64(b), v_fma(v_cvt_f64_high(a), v_cvt_f64_high(b), c))
```

<a id="sym-706900"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1052 · function

```
cv::v_sqrt(const v_float32x4 & x)
```

AST · строки 1052–1053

```
1053 Возвращает v_float32x4(_mm_sqrt_ps(x.val))
```

<a id="sym-706901"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1055 · function

```
v_float32x4 cv::v_invsqrt(const v_float32x4 & x)
```

AST · строки 1055–1063

```
1057 Объявляет — const __m128 _0_5 = _mm_set1_ps(0.5f), _1_5 = _mm_set1_ps(1.5f);
1058 Объявляет — __m128 t = x.val;
1059 Объявляет — __m128 h = _mm_mul_ps(t, _0_5);
1060 Записывает в t значение _mm_rsqrt_ps(t)
1061 Записывает в t значение _mm_mul_ps(t, _mm_sub_ps(_1_5, _mm_mul_ps(_mm_mul_ps(t, t), h)))
1062 Возвращает v_float32x4(t)
```

<a id="sym-706902"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1065 · function

```
v_float64x2 cv::v_sqrt(const v_float64x2 & x)
```

AST · строки 1065–1066

```
1066 Возвращает v_float64x2(_mm_sqrt_pd(x.val))
```

<a id="sym-706903"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1068 · function

```
v_float64x2 cv::v_invsqrt(const v_float64x2 & x)
```

AST · строки 1068–1072

```
1070 Объявляет — const __m128d v_1 = _mm_set1_pd(1.);
1071 Возвращает v_float64x2(_mm_div_pd(v_1, _mm_sqrt_pd(x.val)))
```

<a id="sym-706904"></a>

## cv::OPENCV_HAL_IMPL_SSE_ABS_INT_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1078 · function

```
cv::OPENCV_HAL_IMPL_SSE_ABS_INT_FUNC(v_uint8x16,v_int8x16,min,u8,i8)
```

Границы Ctags · строки 1078–1085

```
1082 Объявляет — __m128i s = _mm_srli_epi32(x.val, 31);
1083 Объявляет — __m128i f = _mm_srai_epi32(x.val, 31);
1084 Возвращает v_uint32x4(_mm_add_epi32(_mm_xor_si128(x.val, f), s))
```

<a id="sym-706905"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1086 · function

```
v_float32x4 cv::v_abs(const v_float32x4 & x)
```

AST · строки 1086–1087

```
1087 Возвращает v_float32x4(_mm_and_ps(x.val, _mm_castsi128_ps(_mm_set1_epi32(0x7fffffff))))
```

<a id="sym-706906"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1088 · function

```
v_float64x2 cv::v_abs(const v_float64x2 & x)
```

AST · строки 1088–1092

```
1090 Возвращает v_float64x2(_mm_and_pd(x.val, _mm_castsi128_pd(_mm_srli_epi64(_mm_set1_epi32(-1), 1))))
```

<a id="sym-706907"></a>

## cv::OPENCV_HAL_IMPL_SSE_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1102 · function

```
cv::OPENCV_HAL_IMPL_SSE_BIN_FUNC(v_uint8x16,v_min,_mm_min_epu8)
```

Границы Ctags · строки 1102–1120

```
1113 Ветка препроцессора — #if CV_SSE4_1
1114   Возвращает v_int8x16(_mm_min_epi8(a.val, b.val))
1115   Ветка препроцессора — #else
1116     Объявляет — __m128i delta = _mm_set1_epi8((char)-128);
1117     Возвращает v_int8x16(_mm_xor_si128(delta, _mm_min_epu8(_mm_xor_si128(a.val, delta), _mm_xor_si128(b.val, delta))))
```

<a id="sym-706908"></a>

## cv::v_max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1121 · function

```
v_int8x16 cv::v_max(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1121–1130

```
1123 Ветка препроцессора — #if CV_SSE4_1
1124   Возвращает v_int8x16(_mm_max_epi8(a.val, b.val))
1125   Ветка препроцессора — #else
1126     Объявляет — __m128i delta = _mm_set1_epi8((char)-128);
1127     Возвращает v_int8x16(_mm_xor_si128(delta, _mm_max_epu8(_mm_xor_si128(a.val, delta), _mm_xor_si128(b.val, delta))))
```

<a id="sym-706909"></a>

## cv::v_min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1131 · function

```
v_uint16x8 cv::v_min(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1131–1138

```
1133 Ветка препроцессора — #if CV_SSE4_1
1134   Возвращает v_uint16x8(_mm_min_epu16(a.val, b.val))
1135   Ветка препроцессора — #else
1136     Возвращает v_uint16x8(_mm_subs_epu16(a.val, _mm_subs_epu16(a.val, b.val)))
```

<a id="sym-706910"></a>

## cv::v_max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1139 · function

```
v_uint16x8 cv::v_max(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1139–1146

```
1141 Ветка препроцессора — #if CV_SSE4_1
1142   Возвращает v_uint16x8(_mm_max_epu16(a.val, b.val))
1143   Ветка препроцессора — #else
1144     Возвращает v_uint16x8(_mm_adds_epu16(_mm_subs_epu16(a.val, b.val), b.val))
```

<a id="sym-706911"></a>

## cv::v_min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1147 · function

```
v_uint32x4 cv::v_min(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1147–1156

```
1149 Ветка препроцессора — #if CV_SSE4_1
1150   Возвращает v_uint32x4(_mm_min_epu32(a.val, b.val))
1151   Ветка препроцессора — #else
1152     Объявляет — __m128i delta = _mm_set1_epi32((int)0x80000000);
1153     Объявляет — __m128i mask = _mm_cmpgt_epi32(_mm_xor_si128(a.val, delta), _mm_xor_si128(b.val, delta));
1154     Возвращает v_uint32x4(v_select_si128(mask, b.val, a.val))
```

<a id="sym-706912"></a>

## cv::v_max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1157 · function

```
v_uint32x4 cv::v_max(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1157–1166

```
1159 Ветка препроцессора — #if CV_SSE4_1
1160   Возвращает v_uint32x4(_mm_max_epu32(a.val, b.val))
1161   Ветка препроцессора — #else
1162     Объявляет — __m128i delta = _mm_set1_epi32((int)0x80000000);
1163     Объявляет — __m128i mask = _mm_cmpgt_epi32(_mm_xor_si128(a.val, delta), _mm_xor_si128(b.val, delta));
1164     Возвращает v_uint32x4(v_select_si128(mask, a.val, b.val))
```

<a id="sym-706913"></a>

## cv::v_min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1167 · function

```
v_int32x4 cv::v_min(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1167–1174

```
1169 Ветка препроцессора — #if CV_SSE4_1
1170   Возвращает v_int32x4(_mm_min_epi32(a.val, b.val))
1171   Ветка препроцессора — #else
1172     Возвращает v_int32x4(v_select_si128(_mm_cmpgt_epi32(a.val, b.val), b.val, a.val))
```

<a id="sym-706914"></a>

## cv::v_max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1175 · function

```
v_int32x4 cv::v_max(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1175–1182

```
1177 Ветка препроцессора — #if CV_SSE4_1
1178   Возвращает v_int32x4(_mm_max_epi32(a.val, b.val))
1179   Ветка препроцессора — #else
1180     Возвращает v_int32x4(v_select_si128(_mm_cmpgt_epi32(a.val, b.val), a.val, b.val))
```

<a id="sym-706915"></a>

## cv::OPENCV_HAL_IMPL_SSE_FLT_CMP_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1260 · function

```
cv::OPENCV_HAL_IMPL_SSE_FLT_CMP_OP(v_float32x4,ps)
```

Границы Ctags · строки 1260–1282

```
1282 Возвращает v_float32x4(_mm_cmpord_ps(a.val, a.val))
```

<a id="sym-706916"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1283 · function

```
v_float64x2 cv::v_not_nan(const v_float64x2 & a)
```

AST · строки 1283–1284

```
1284 Возвращает v_float64x2(_mm_cmpord_pd(a.val, a.val))
```

<a id="sym-706917"></a>

## cv::OPENCV_HAL_IMPL_SSE_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1286 · function

```
cv::OPENCV_HAL_IMPL_SSE_BIN_FUNC(v_uint8x16,v_add_wrap,_mm_add_epi8)
```

Границы Ctags · строки 1286–1305

```
1299 Объявляет — __m128i ad = _mm_srai_epi16(a.val, 8);
1300 Объявляет — __m128i bd = _mm_srai_epi16(b.val, 8);
1301 Объявляет — __m128i p0 = _mm_mullo_epi16(a.val, b.val);
1302 Объявляет — __m128i p1 = _mm_slli_epi16(_mm_mullo_epi16(ad, bd), 8);
1303 Объявляет — const __m128i b01 = _mm_set1_epi32(0xFF00FF00);
1304 Возвращает v_uint8x16(_v128_blendv_epi8(p0, p1, b01))
```

<a id="sym-706918"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1306 · function

```
v_int8x16 cv::v_mul_wrap(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1306–1309

```
1308 Возвращает v_reinterpret_as_s8(v_mul_wrap(v_reinterpret_as_u8(a), v_reinterpret_as_u8(b)))
```

<a id="sym-706919"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1313 · function

```
v_uint8x16 cv::v_absdiff(const v_uint8x16 & a,const v_uint8x16 & b)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1313–1314

```
1314 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-706920"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1315 · function

```
v_uint16x8 cv::v_absdiff(const v_uint16x8 & a,const v_uint16x8 & b)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1315–1316

```
1316 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-706921"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1317 · function

```
v_uint32x4 cv::v_absdiff(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1317–1318

```
1318 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-706922"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1320 · function

```
v_uint8x16 cv::v_absdiff(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1320–1325

```
1322 Объявляет — v_int8x16 d = v_sub_wrap(a, b);
1323 Объявляет — v_int8x16 m = a < b;
1324 Возвращает v_reinterpret_as_u8(v_sub_wrap(d ^ m, m))
```

<a id="sym-706923"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1326 · function

```
v_uint16x8 cv::v_absdiff(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1326–1329

```
1328 Возвращает v_reinterpret_as_u16(v_sub_wrap(v_max(a, b), v_min(a, b)))
```

<a id="sym-706924"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1330 · function

```
v_uint32x4 cv::v_absdiff(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1330–1335

```
1332 Объявляет — v_int32x4 d = a - b;
1333 Объявляет — v_int32x4 m = a < b;
1334 Возвращает v_reinterpret_as_u32((d ^ m) - m)
```

<a id="sym-706925"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1338 · function

```
v_int8x16 cv::v_absdiffs(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1338–1343

```
1340 Объявляет — v_int8x16 d = a - b;
1341 Объявляет — v_int8x16 m = a < b;
1342 Возвращает (d ^ m) - m
```

<a id="sym-706926"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1344 · function

```
v_int16x8 cv::v_absdiffs(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1344–1345

```
1345 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-706927"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1348 · function

```
v_int32x4 cv::v_fma(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

AST · строки 1348–1351

```
1350 Возвращает a * b + c
```

<a id="sym-706928"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1353 · function

```
v_int32x4 cv::v_muladd(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1353–1356

```
1355 Возвращает v_fma(a, b, c)
```

<a id="sym-706929"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1358 · function

```
v_float32x4 cv::v_fma(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

AST · строки 1358–1365

```
1360 Ветка препроцессора — #if CV_FMA3
1361   Возвращает v_float32x4(_mm_fmadd_ps(a.val, b.val, c.val))
1362   Ветка препроцессора — #else
1363     Возвращает v_float32x4(_mm_add_ps(_mm_mul_ps(a.val, b.val), c.val))
```

<a id="sym-706930"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1367 · function

```
v_float64x2 cv::v_fma(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_HAL_SSE_HPP
```

AST · строки 1367–1374

```
1369 Ветка препроцессора — #if CV_FMA3
1370   Возвращает v_float64x2(_mm_fmadd_pd(a.val, b.val, c.val))
1371   Ветка препроцессора — #else
1372     Возвращает v_float64x2(_mm_add_pd(_mm_mul_pd(a.val, b.val), c.val))
```

<a id="sym-706931"></a>

## cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1458 · function

```
__m128i cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()(const __m128i & a,const __m128i &) const
```

AST · строки 1458–1461

```
1460 Возвращает a
```

<a id="sym-706932"></a>

## cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1468 · function

```
__m128i cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()(const __m128i & a,const __m128i & b) const
```

AST · строки 1468–1471

```
1470 Возвращает _mm_unpacklo_epi64(_mm_unpackhi_epi64(a, a), b)
```

<a id="sym-706933"></a>

## cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1478 · function

```
__m128i cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()(const __m128i &,const __m128i & b) const
```

AST · строки 1478–1481

```
1480 Возвращает b
```

<a id="sym-706934"></a>

## cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1489 · function

```
__m128i cv::hal_sse_internal::v_sse_palignr_u8_class::operator ()(const __m128i & a,const __m128i & b) const
```

Возвращает результат _mm_alignr_epi8 с аргументами b, a, imm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1489–1492

```
1491 Возвращает _mm_alignr_epi8(b, a, imm)
```

<a id="sym-706935"></a>

## cv::hal_sse_internal::v_sse_palignr_u8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1504 · function

```
__m128i cv::hal_sse_internal::v_sse_palignr_u8(const __m128i & a,const __m128i & b)
```

AST · строки 1504–1508

```
1506 Вызывает CV_StaticAssert((imm >= 0) && (imm <= 16), "Invalid imm for v_sse_palignr_u8.")
1507 Возвращает v_sse_palignr_u8_class<imm>()(a, b)
```

<a id="sym-706936"></a>

## cv::v_rotate_right

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1512 · function

```
_Tpvec cv::v_rotate_right(const _Tpvec & a)
```

AST · строки 1512–1519

```
1514 Объявляет — using namespace hal_sse_internal;
1515 Операция — enum { imm2 = (imm * sizeof(typename _Tpvec::lane_type)) }
1516 Возвращает _Tpvec(v_sse_reinterpret_as<typename _Tpvec::vector_type>( _mm_srli_si128( v_sse_reinterpret_as<__m128i>(a.val), imm2)))
```

<a id="sym-706937"></a>

## cv::v_rotate_left

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1522 · function

```
_Tpvec cv::v_rotate_left(const _Tpvec & a)
```

AST · строки 1522–1529

```
1524 Объявляет — using namespace hal_sse_internal;
1525 Операция — enum { imm2 = (imm * sizeof(typename _Tpvec::lane_type)) }
1526 Возвращает _Tpvec(v_sse_reinterpret_as<typename _Tpvec::vector_type>( _mm_slli_si128( v_sse_reinterpret_as<__m128i>(a.val), imm2)))
```

<a id="sym-706938"></a>

## cv::v_rotate_right

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1532 · function

```
_Tpvec cv::v_rotate_right(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 1532–1540

```
1534 Объявляет — using namespace hal_sse_internal;
1535 Операция — enum { imm2 = (imm * sizeof(typename _Tpvec::lane_type)) }
1536 Возвращает _Tpvec(v_sse_reinterpret_as<typename _Tpvec::vector_type>( v_sse_palignr_u8<imm2>( v_sse_reinterpret_as<__m128i>(a.val), v_sse_reinterpret_as<__m128i>(b.val))))
```

<a id="sym-706939"></a>

## cv::v_rotate_left

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1543 · function

```
_Tpvec cv::v_rotate_left(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 1543–1551

```
1545 Объявляет — using namespace hal_sse_internal;
1546 Операция — enum { imm2 = ((_Tpvec::nlanes - imm) * sizeof(typename _Tpvec::lane_type)) }
1547 Возвращает _Tpvec(v_sse_reinterpret_as<typename _Tpvec::vector_type>( v_sse_palignr_u8<imm2>( v_sse_reinterpret_as<__m128i>(b.val), v_sse_reinterpret_as<__m128i>(a.val))))
```

<a id="sym-706940"></a>

## cv::OPENCV_HAL_IMPL_SSE_LOADSTORE_INT_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1585 · function

```
cv::OPENCV_HAL_IMPL_SSE_LOADSTORE_INT_OP(v_uint8x16,uchar)
```

Границы Ctags · строки 1585–1637

```
1635 Объявляет — __m128i half = _mm_sad_epu8(a.val, _mm_setzero_si128());
1636 Возвращает (unsigned)_mm_cvtsi128_si32(_mm_add_epi32(half, _mm_unpackhi_epi64(half, half)))
```

<a id="sym-706941"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1638 · function

```
int cv::v_reduce_sum(const v_int8x16 & a)
```

AST · строки 1638–1643

```
1640 Объявляет — __m128i half = _mm_set1_epi8((schar)-128);
1641 Записывает в half значение _mm_sad_epu8(_mm_xor_si128(a.val, half), _mm_setzero_si128())
1642 Возвращает _mm_cvtsi128_si32(_mm_add_epi32(half, _mm_unpackhi_epi64(half, half))) - 2048
```

<a id="sym-706942"></a>

## cv::OPENCV_HAL_IMPL_SSE_REDUCE_OP_16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1666 · function

```
max cv::OPENCV_HAL_IMPL_SSE_REDUCE_OP_16(min)
```

Границы Ctags · строки 1666–1714

```
1714 Возвращает v_reduce_sum(v_expand_low(a) + v_expand_high(a))
```

<a id="sym-706943"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1715 · function

```
unsigned cv::v_reduce_sum(const v_uint16x8 & a)
```

AST · строки 1715–1716

```
1716 Возвращает v_reduce_sum(v_expand_low(a) + v_expand_high(a))
```

<a id="sym-706944"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1718 · function

```
uint64 cv::v_reduce_sum(const v_uint64x2 & a)
```

AST с фрагментами · строки 1718–1723

```
1720 Объявляет — uint64 CV_DECL_ALIGNED(32)
1720 Операция — idx[2]
1721 Вызывает v_store_aligned(idx, a)
1722 Возвращает idx[0] + idx[1]
```

<a id="sym-706945"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1724 · function

```
int64 cv::v_reduce_sum(const v_int64x2 & a)
```

AST с фрагментами · строки 1724–1729

```
1726 Объявляет — int64 CV_DECL_ALIGNED(32)
1726 Операция — idx[2]
1727 Вызывает v_store_aligned(idx, a)
1728 Возвращает idx[0] + idx[1]
```

<a id="sym-706946"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1730 · function

```
double cv::v_reduce_sum(const v_float64x2 & a)
```

AST с фрагментами · строки 1730–1735

```
1732 Объявляет — double CV_DECL_ALIGNED(32)
1732 Операция — idx[2]
1733 Вызывает v_store_aligned(idx, a)
1734 Возвращает idx[0] + idx[1]
```

<a id="sym-706947"></a>

## cv::v_reduce_sum4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1737 · function

```
v_float32x4 cv::v_reduce_sum4(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,const v_float32x4 & d)
```

AST · строки 1737–1749

```
1740 Ветка препроцессора — #if CV_SSE3
1741   Объявляет — __m128 ab = _mm_hadd_ps(a.val, b.val);
1742   Объявляет — __m128 cd = _mm_hadd_ps(c.val, d.val);
1743   Возвращает v_float32x4(_mm_hadd_ps(ab, cd))
1744   Ветка препроцессора — #else
1745     Объявляет — __m128 ac = _mm_add_ps(_mm_unpacklo_ps(a.val, c.val), _mm_unpackhi_ps(a.val, c.val));
1746     Объявляет — __m128 bd = _mm_add_ps(_mm_unpacklo_ps(b.val, d.val), _mm_unpackhi_ps(b.val, d.val));
1747     Возвращает v_float32x4(_mm_add_ps(_mm_unpacklo_ps(ac, bd), _mm_unpackhi_ps(ac, bd)))
```

<a id="sym-706948"></a>

## cv::OPENCV_HAL_IMPL_SSE_REDUCE_OP_4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1751 · function

```
cv::OPENCV_HAL_IMPL_SSE_REDUCE_OP_4(v_uint32x4,unsigned,max,std::max)
```

Границы Ctags · строки 1751–1762

```
1760 Объявляет — __m128i half = _mm_sad_epu8(a.val, b.val);
1761 Возвращает (unsigned)_mm_cvtsi128_si32(_mm_add_epi32(half, _mm_unpackhi_epi64(half, half)))
```

<a id="sym-706949"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1763 · function

```
unsigned cv::v_reduce_sad(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1763–1768

```
1765 Объявляет — __m128i half = _mm_set1_epi8(0x7f);
1766 Записывает в half значение _mm_sad_epu8(_mm_add_epi8(a.val, half), _mm_add_epi8(b.val, half))
1767 Возвращает (unsigned)_mm_cvtsi128_si32(_mm_add_epi32(half, _mm_unpackhi_epi64(half, half)))
```

<a id="sym-706950"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1769 · function

```
unsigned cv::v_reduce_sad(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1769–1774

```
1771 Объявляет — v_uint32x4 l, h;
1772 Вызывает v_expand(v_absdiff(a, b), l, h)
1773 Возвращает v_reduce_sum(l + h)
```

<a id="sym-706951"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1775 · function

```
unsigned cv::v_reduce_sad(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1775–1780

```
1777 Объявляет — v_uint32x4 l, h;
1778 Вызывает v_expand(v_absdiff(a, b), l, h)
1779 Возвращает v_reduce_sum(l + h)
```

<a id="sym-706952"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1781 · function

```
unsigned cv::v_reduce_sad(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1781–1784

```
1783 Возвращает v_reduce_sum(v_absdiff(a, b))
```

<a id="sym-706953"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1785 · function

```
unsigned cv::v_reduce_sad(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1785–1788

```
1787 Возвращает v_reduce_sum(v_absdiff(a, b))
```

<a id="sym-706954"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1789 · function

```
float cv::v_reduce_sad(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1789–1792

```
1791 Возвращает v_reduce_sum(v_absdiff(a, b))
```

<a id="sym-706955"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1794 · function

```
v_uint8x16 cv::v_popcount(const v_uint8x16 & a)
```

AST · строки 1794–1804

```
1796 Объявляет — __m128i m1 = _mm_set1_epi32(0x55555555);
1797 Объявляет — __m128i m2 = _mm_set1_epi32(0x33333333);
1798 Объявляет — __m128i m4 = _mm_set1_epi32(0x0f0f0f0f);
1799 Объявляет — __m128i p = a.val;
1800 Записывает в p значение _mm_add_epi32(_mm_and_si128(_mm_srli_epi32(p, 1), m1), _mm_and_si128(p, m1))
1801 Записывает в p значение _mm_add_epi32(_mm_and_si128(_mm_srli_epi32(p, 2), m2), _mm_and_si128(p, m2))
1802 Записывает в p значение _mm_add_epi32(_mm_and_si128(_mm_srli_epi32(p, 4), m4), _mm_and_si128(p, m4))
1803 Возвращает v_uint8x16(p)
```

<a id="sym-706956"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1805 · function

```
v_uint16x8 cv::v_popcount(const v_uint16x8 & a)
```

AST · строки 1805–1810

```
1807 Объявляет — v_uint8x16 p = v_popcount(v_reinterpret_as_u8(a));
1808 Обновляет p операцией += с v_rotate_right<1>(p)
1809 Возвращает v_reinterpret_as_u16(p) & v_setall_u16(0x00ff)
```

<a id="sym-706957"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1811 · function

```
v_uint32x4 cv::v_popcount(const v_uint32x4 & a)
```

AST · строки 1811–1817

```
1813 Объявляет — v_uint8x16 p = v_popcount(v_reinterpret_as_u8(a));
1814 Обновляет p операцией += с v_rotate_right<1>(p)
1815 Обновляет p операцией += с v_rotate_right<2>(p)
1816 Возвращает v_reinterpret_as_u32(p) & v_setall_u32(0x000000ff)
```

<a id="sym-706958"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1818 · function

```
v_uint64x2 cv::v_popcount(const v_uint64x2 & a)
```

AST · строки 1818–1821

```
1820 Возвращает v_uint64x2(_mm_sad_epu8(v_popcount(v_reinterpret_as_u8(a)).val, _mm_setzero_si128()))
```

<a id="sym-706959"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1822 · function

```
v_uint8x16 cv::v_popcount(const v_int8x16 & a)
```

AST · строки 1822–1823

```
1823 Возвращает v_popcount(v_reinterpret_as_u8(a))
```

<a id="sym-706960"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1824 · function

```
v_uint16x8 cv::v_popcount(const v_int16x8 & a)
```

AST · строки 1824–1825

```
1825 Возвращает v_popcount(v_reinterpret_as_u16(a))
```

<a id="sym-706961"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1826 · function

```
v_uint32x4 cv::v_popcount(const v_int32x4 & a)
```

AST · строки 1826–1827

```
1827 Возвращает v_popcount(v_reinterpret_as_u32(a))
```

<a id="sym-706962"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1828 · function

```
v_uint64x2 cv::v_popcount(const v_int64x2 & a)
```

AST · строки 1828–1829

```
1829 Возвращает v_popcount(v_reinterpret_as_u64(a))
```

<a id="sym-706963"></a>

## cv::OPENCV_HAL_IMPL_SSE_CHECK_SIGNS_SHORT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1848 · function

```
cv::OPENCV_HAL_IMPL_SSE_CHECK_SIGNS_SHORT(v_uint16x8)
```

Границы Ctags · строки 1848–1851

```
1851 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a)))
```

<a id="sym-706964"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1852 · function

```
int cv::v_scan_forward(const v_uint8x16 & a)
```

AST · строки 1852–1852

```
1852 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a)))
```

<a id="sym-706965"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1853 · function

```
int cv::v_scan_forward(const v_int16x8 & a)
```

AST · строки 1853–1853

```
1853 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 2
```

<a id="sym-706966"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1854 · function

```
int cv::v_scan_forward(const v_uint16x8 & a)
```

AST · строки 1854–1854

```
1854 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 2
```

<a id="sym-706967"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1855 · function

```
int cv::v_scan_forward(const v_int32x4 & a)
```

AST · строки 1855–1855

```
1855 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-706968"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1856 · function

```
int cv::v_scan_forward(const v_uint32x4 & a)
```

AST · строки 1856–1856

```
1856 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-706969"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1857 · function

```
int cv::v_scan_forward(const v_float32x4 & a)
```

AST · строки 1857–1857

```
1857 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-706970"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1858 · function

```
int cv::v_scan_forward(const v_int64x2 & a)
```

AST · строки 1858–1858

```
1858 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-706971"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1859 · function

```
int cv::v_scan_forward(const v_uint64x2 & a)
```

AST · строки 1859–1859

```
1859 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-706972"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1860 · function

```
int cv::v_scan_forward(const v_float64x2 & a)
```

AST · строки 1860–1860

```
1860 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-706973"></a>

## cv::OPENCV_HAL_IMPL_SSE_SELECT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1869 · function

```
cv::OPENCV_HAL_IMPL_SSE_SELECT(v_uint8x16,OPENCV_HAL_NOP,OPENCV_HAL_NOP,epi8)
```

Границы Ctags с фрагментами · строки 1869–1976

```
1968 Ветка препроцессора — #if CV_SSSE3
1969   Объявляет — static const __m128i perm = _mm_setr_epi8(15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
1970   Возвращает v_uint8x16(_mm_shuffle_epi8(a.val, perm))
1971   Ветка препроцессора — #else
1972     Объявляет — uchar CV_DECL_ALIGNED(32)
1972     Операция — d[16]
1973     Вызывает v_store_aligned(d, a)
1974     Возвращает v_uint8x16(d[15], d[14], d[13], d[12], d[11], d[10], d[9], d[8], d[7], d[6], d[5], d[4], d[3], d[2], d[1], d[0])
```

<a id="sym-706974"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1978 · function

```
v_int8x16 cv::v_reverse(const v_int8x16 & a)
```

AST · строки 1978–1979

```
1979 Возвращает v_reinterpret_as_s8(v_reverse(v_reinterpret_as_u8(a)))
```

<a id="sym-706975"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1981 · function

```
v_uint16x8 cv::v_reverse(const v_uint16x8 & a)
```

AST · строки 1981–1992

```
1983 Ветка препроцессора — #if CV_SSSE3
1984   Объявляет — static const __m128i perm = _mm_setr_epi8(14, 15, 12, 13, 10, 11, 8, 9, 6, 7, 4, 5, 2, 3, 0, 1);
1985   Возвращает v_uint16x8(_mm_shuffle_epi8(a.val, perm))
1986   Ветка препроцессора — #else
1987     Объявляет — __m128i r = _mm_shuffle_epi32(a.val, _MM_SHUFFLE(0, 1, 2, 3));
1988     Записывает в r значение _mm_shufflelo_epi16(r, _MM_SHUFFLE(2, 3, 0, 1))
1989     Записывает в r значение _mm_shufflehi_epi16(r, _MM_SHUFFLE(2, 3, 0, 1))
1990     Возвращает v_uint16x8(r)
```

<a id="sym-706976"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1994 · function

```
v_int16x8 cv::v_reverse(const v_int16x8 & a)
```

AST · строки 1994–1995

```
1995 Возвращает v_reinterpret_as_s16(v_reverse(v_reinterpret_as_u16(a)))
```

<a id="sym-706977"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 1997 · function

```
v_uint32x4 cv::v_reverse(const v_uint32x4 & a)
```

AST · строки 1997–2000

```
1999 Возвращает v_uint32x4(_mm_shuffle_epi32(a.val, _MM_SHUFFLE(0, 1, 2, 3)))
```

<a id="sym-706978"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2002 · function

```
v_int32x4 cv::v_reverse(const v_int32x4 & a)
```

AST · строки 2002–2003

```
2003 Возвращает v_reinterpret_as_s32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-706979"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2005 · function

```
v_float32x4 cv::v_reverse(const v_float32x4 & a)
```

AST · строки 2005–2006

```
2006 Возвращает v_reinterpret_as_f32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-706980"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2008 · function

```
v_uint64x2 cv::v_reverse(const v_uint64x2 & a)
```

AST · строки 2008–2011

```
2010 Возвращает v_uint64x2(_mm_shuffle_epi32(a.val, _MM_SHUFFLE(1, 0, 3, 2)))
```

<a id="sym-706981"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2013 · function

```
v_int64x2 cv::v_reverse(const v_int64x2 & a)
```

AST · строки 2013–2014

```
2014 Возвращает v_reinterpret_as_s64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-706982"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2016 · function

```
v_float64x2 cv::v_reverse(const v_float64x2 & a)
```

AST · строки 2016–2017

```
2017 Возвращает v_reinterpret_as_f64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-706983"></a>

## cv::v_extract

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2020 · function

```
_Tpvec cv::v_extract(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 2020–2023

```
2022 Возвращает v_rotate_right<s>(a, b)
```

<a id="sym-706984"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2025 · function

```
v_int32x4 cv::v_round(const v_float32x4 & a)
```

AST · строки 2025–2026

```
2026 Возвращает v_int32x4(_mm_cvtps_epi32(a.val))
```

<a id="sym-706985"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2028 · function

```
v_int32x4 cv::v_floor(const v_float32x4 & a)
```

AST · строки 2028–2033

```
2030 Объявляет — __m128i a1 = _mm_cvtps_epi32(a.val);
2031 Объявляет — __m128i mask = _mm_castps_si128(_mm_cmpgt_ps(_mm_cvtepi32_ps(a1), a.val));
2032 Возвращает v_int32x4(_mm_add_epi32(a1, mask))
```

<a id="sym-706986"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2035 · function

```
v_int32x4 cv::v_ceil(const v_float32x4 & a)
```

AST · строки 2035–2040

```
2037 Объявляет — __m128i a1 = _mm_cvtps_epi32(a.val);
2038 Объявляет — __m128i mask = _mm_castps_si128(_mm_cmpgt_ps(a.val, _mm_cvtepi32_ps(a1)));
2039 Возвращает v_int32x4(_mm_sub_epi32(a1, mask))
```

<a id="sym-706987"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2042 · function

```
v_int32x4 cv::v_trunc(const v_float32x4 & a)
```

AST · строки 2042–2043

```
2043 Возвращает v_int32x4(_mm_cvttps_epi32(a.val))
```

<a id="sym-706988"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2045 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a)
```

AST · строки 2045–2046

```
2046 Возвращает v_int32x4(_mm_cvtpd_epi32(a.val))
```

<a id="sym-706989"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2048 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 2048–2052

```
2050 Объявляет — __m128i ai = _mm_cvtpd_epi32(a.val), bi = _mm_cvtpd_epi32(b.val);
2051 Возвращает v_int32x4(_mm_unpacklo_epi64(ai, bi))
```

<a id="sym-706990"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2054 · function

```
v_int32x4 cv::v_floor(const v_float64x2 & a)
```

AST · строки 2054–2060

```
2056 Объявляет — __m128i a1 = _mm_cvtpd_epi32(a.val);
2057 Объявляет — __m128i mask = _mm_castpd_si128(_mm_cmpgt_pd(_mm_cvtepi32_pd(a1), a.val));
2058 Записывает в mask значение _mm_srli_si128(_mm_slli_si128(mask, 4), 8)
2059 Возвращает v_int32x4(_mm_add_epi32(a1, mask))
```

<a id="sym-706991"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2062 · function

```
v_int32x4 cv::v_ceil(const v_float64x2 & a)
```

AST · строки 2062–2068

```
2064 Объявляет — __m128i a1 = _mm_cvtpd_epi32(a.val);
2065 Объявляет — __m128i mask = _mm_castpd_si128(_mm_cmpgt_pd(a.val, _mm_cvtepi32_pd(a1)));
2066 Записывает в mask значение _mm_srli_si128(_mm_slli_si128(mask, 4), 8)
2067 Возвращает v_int32x4(_mm_sub_epi32(a1, mask))
```

<a id="sym-706992"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2070 · function

```
v_int32x4 cv::v_trunc(const v_float64x2 & a)
```

AST · строки 2070–2071

```
2071 Возвращает v_int32x4(_mm_cvttpd_epi32(a.val))
```

<a id="sym-706993"></a>

## cv::OPENCV_HAL_IMPL_SSE_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2090 · function

```
cv::OPENCV_HAL_IMPL_SSE_TRANSPOSE4x4(v_uint32x4,epi32,OPENCV_HAL_NOP,OPENCV_HAL_NOP)
```

Границы Ctags · строки 2090–2111

```
2097 Объявляет — __m128i t00 = _mm_loadu_si128((const __m128i*)ptr);
2098 Объявляет — __m128i t01 = _mm_loadu_si128((const __m128i*)(ptr + 16));
2100 Объявляет — __m128i t10 = _mm_unpacklo_epi8(t00, t01);
2101 Объявляет — __m128i t11 = _mm_unpackhi_epi8(t00, t01);
2103 Объявляет — __m128i t20 = _mm_unpacklo_epi8(t10, t11);
2104 Объявляет — __m128i t21 = _mm_unpackhi_epi8(t10, t11);
2106 Объявляет — __m128i t30 = _mm_unpacklo_epi8(t20, t21);
2107 Объявляет — __m128i t31 = _mm_unpackhi_epi8(t20, t21);
2109 Записывает в a.val значение _mm_unpacklo_epi8(t30, t31)
2110 Записывает в b.val значение _mm_unpackhi_epi8(t30, t31)
```

<a id="sym-706994"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2113 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x16 & a,v_uint8x16 & b,v_uint8x16 & c)
```

AST · строки 2113–2175

```
2115 Ветка препроцессора — #if CV_SSE4_1
2116   Объявляет — const __m128i m0 = _mm_setr_epi8(0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0);
2117   Объявляет — const __m128i m1 = _mm_setr_epi8(0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0);
2118   Объявляет — __m128i s0 = _mm_loadu_si128((const __m128i*)ptr);
2119   Объявляет — __m128i s1 = _mm_loadu_si128((const __m128i*)(ptr + 16));
2120   Объявляет — __m128i s2 = _mm_loadu_si128((const __m128i*)(ptr + 32));
2121   Объявляет — __m128i a0 = _mm_blendv_epi8(_mm_blendv_epi8(s0, s1, m0), s2, m1);
2122   Объявляет — __m128i b0 = _mm_blendv_epi8(_mm_blendv_epi8(s1, s2, m0), s0, m1);
2123   Объявляет — __m128i c0 = _mm_blendv_epi8(_mm_blendv_epi8(s2, s0, m0), s1, m1);
2124   Объявляет — const __m128i sh_b = _mm_setr_epi8(0, 3, 6, 9, 12, 15, 2, 5, 8, 11, 14, 1, 4, 7, 10, 13);
2125   Объявляет — const __m128i sh_g = _mm_setr_epi8(1, 4, 7, 10, 13, 0, 3, 6, 9, 12, 15, 2, 5, 8, 11, 14);
2126   Объявляет — const __m128i sh_r = _mm_setr_epi8(2, 5, 8, 11, 14, 1, 4, 7, 10, 13, 0, 3, 6, 9, 12, 15);
2127   Записывает в a0 значение _mm_shuffle_epi8(a0, sh_b)
2128   Записывает в b0 значение _mm_shuffle_epi8(b0, sh_g)
2129   Записывает в c0 значение _mm_shuffle_epi8(c0, sh_r)
2130   Записывает в a.val значение a0
2131   Записывает в b.val значение b0
2132   Записывает в c.val значение c0
2133   Ветка препроцессора — #elif CV_SSSE3
2134     Объявляет — const __m128i m0 = _mm_setr_epi8(0, 3, 6, 9, 12, 15, 1, 4, 7, 10, 13, 2, 5, 8, 11, 14);
2135     Объявляет — const __m128i m1 = _mm_alignr_epi8(m0, m0, 11);
2136     Объявляет — const __m128i m2 = _mm_alignr_epi8(m0, m0, 6);
2138     Объявляет — __m128i t0 = _mm_loadu_si128((const __m128i*)ptr);
2139     Объявляет — __m128i t1 = _mm_loadu_si128((const __m128i*)(ptr + 16));
2140     Объявляет — __m128i t2 = _mm_loadu_si128((const __m128i*)(ptr + 32));
2142     Объявляет — __m128i s0 = _mm_shuffle_epi8(t0, m0);
2143     Объявляет — __m128i s1 = _mm_shuffle_epi8(t1, m1);
2144     Объявляет — __m128i s2 = _mm_shuffle_epi8(t2, m2);
2146     Записывает в t0 значение _mm_alignr_epi8(s1, _mm_slli_si128(s0, 10), 5)
2147     Записывает в a.val значение _mm_alignr_epi8(s2, t0, 5)
2149     Записывает в t1 значение _mm_alignr_epi8(_mm_srli_si128(s1, 5), _mm_slli_si128(s0, 5), 6)
2150     Записывает в b.val значение _mm_alignr_epi8(_mm_srli_si128(s2, 5), t1, 5)
2152     Записывает в t2 значение _mm_alignr_epi8(_mm_srli_si128(s2, 10), s1, 11)
2153     Записывает в c.val значение _mm_alignr_epi8(t2, s0, 11)
2154     Ветка препроцессора — #else
2155       Объявляет — __m128i t00 = _mm_loadu_si128((const __m128i*)ptr);
2156       Объявляет — __m128i t01 = _mm_loadu_si128((const __m128i*)(ptr + 16));
2157       Объявляет — __m128i t02 = _mm_loadu_si128((const __m128i*)(ptr + 32));
2159       Объявляет — __m128i t10 = _mm_unpacklo_epi8(t00, _mm_unpackhi_epi64(t01, t01));
2160       Объявляет — __m128i t11 = _mm_unpacklo_epi8(_mm_unpackhi_epi64(t00, t00), t02);
2161       Объявляет — __m128i t12 = _mm_unpacklo_epi8(t01, _mm_unpackhi_epi64(t02, t02));
2163       Объявляет — __m128i t20 = _mm_unpacklo_epi8(t10, _mm_unpackhi_epi64(t11, t11));
2164       Объявляет — __m128i t21 = _mm_unpacklo_epi8(_mm_unpackhi_epi64(t10, t10), t12);
2165       Объявляет — __m128i t22 = _mm_unpacklo_epi8(t11, _mm_unpackhi_epi64(t12, t12));
2167       Объявляет — __m128i t30 = _mm_unpacklo_epi8(t20, _mm_unpackhi_epi64(t21, t21));
2168       Объявляет — __m128i t31 = _mm_unpacklo_epi8(_mm_unpackhi_epi64(t20, t20), t22);
2169       Объявляет — __m128i t32 = _mm_unpacklo_epi8(t21, _mm_unpackhi_epi64(t22, t22));
2171       Записывает в a.val значение _mm_unpacklo_epi8(t30, _mm_unpackhi_epi64(t31, t31))
2172       Записывает в b.val значение _mm_unpacklo_epi8(_mm_unpackhi_epi64(t30, t30), t32)
2173       Записывает в c.val значение _mm_unpacklo_epi8(t31, _mm_unpackhi_epi64(t32, t32))
```

<a id="sym-706995"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2177 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x16 & a,v_uint8x16 & b,v_uint8x16 & c,v_uint8x16 & d)
```

AST · строки 2177–2203

```
2179 Объявляет — __m128i u0 = _mm_loadu_si128((const __m128i*)ptr);
2180 Объявляет — __m128i u1 = _mm_loadu_si128((const __m128i*)(ptr + 16));
2181 Объявляет — __m128i u2 = _mm_loadu_si128((const __m128i*)(ptr + 32));
2182 Объявляет — __m128i u3 = _mm_loadu_si128((const __m128i*)(ptr + 48));
2184 Объявляет — __m128i v0 = _mm_unpacklo_epi8(u0, u2);
2185 Объявляет — __m128i v1 = _mm_unpackhi_epi8(u0, u2);
2186 Объявляет — __m128i v2 = _mm_unpacklo_epi8(u1, u3);
2187 Объявляет — __m128i v3 = _mm_unpackhi_epi8(u1, u3);
2189 Записывает в u0 значение _mm_unpacklo_epi8(v0, v2)
2190 Записывает в u1 значение _mm_unpacklo_epi8(v1, v3)
2191 Записывает в u2 значение _mm_unpackhi_epi8(v0, v2)
2192 Записывает в u3 значение _mm_unpackhi_epi8(v1, v3)
2194 Записывает в v0 значение _mm_unpacklo_epi8(u0, u1)
2195 Записывает в v1 значение _mm_unpacklo_epi8(u2, u3)
2196 Записывает в v2 значение _mm_unpackhi_epi8(u0, u1)
2197 Записывает в v3 значение _mm_unpackhi_epi8(u2, u3)
2199 Записывает в a.val значение _mm_unpacklo_epi8(v0, v1)
2200 Записывает в b.val значение _mm_unpackhi_epi8(v0, v1)
2201 Записывает в c.val значение _mm_unpacklo_epi8(v2, v3)
2202 Записывает в d.val значение _mm_unpackhi_epi8(v2, v3)
```

<a id="sym-706996"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2205 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x8 & a,v_uint16x8 & b)
```

AST · строки 2205–2217

```
2207 Объявляет — __m128i v0 = _mm_loadu_si128((__m128i*)(ptr));
2208 Объявляет — __m128i v1 = _mm_loadu_si128((__m128i*)(ptr + 8));
2210 Объявляет — __m128i v2 = _mm_unpacklo_epi16(v0, v1);
2211 Объявляет — __m128i v3 = _mm_unpackhi_epi16(v0, v1);
2212 Объявляет — __m128i v4 = _mm_unpacklo_epi16(v2, v3);
2213 Объявляет — __m128i v5 = _mm_unpackhi_epi16(v2, v3);
2215 Записывает в a.val значение _mm_unpacklo_epi16(v4, v5)
2216 Записывает в b.val значение _mm_unpackhi_epi16(v4, v5)
```

<a id="sym-706997"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2219 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x8 & a,v_uint16x8 & b,v_uint16x8 & c)
```

AST · строки 2219–2256

```
2221 Ветка препроцессора — #if CV_SSE4_1
2222   Объявляет — __m128i v0 = _mm_loadu_si128((__m128i*)(ptr));
2223   Объявляет — __m128i v1 = _mm_loadu_si128((__m128i*)(ptr + 8));
2224   Объявляет — __m128i v2 = _mm_loadu_si128((__m128i*)(ptr + 16));
2225   Объявляет — __m128i a0 = _mm_blend_epi16(_mm_blend_epi16(v0, v1, 0x92), v2, 0x24);
2226   Объявляет — __m128i b0 = _mm_blend_epi16(_mm_blend_epi16(v2, v0, 0x92), v1, 0x24);
2227   Объявляет — __m128i c0 = _mm_blend_epi16(_mm_blend_epi16(v1, v2, 0x92), v0, 0x24);
2229   Объявляет — const __m128i sh_a = _mm_setr_epi8(0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11);
2230   Объявляет — const __m128i sh_b = _mm_setr_epi8(2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13);
2231   Объявляет — const __m128i sh_c = _mm_setr_epi8(4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15);
2232   Записывает в a0 значение _mm_shuffle_epi8(a0, sh_a)
2233   Записывает в b0 значение _mm_shuffle_epi8(b0, sh_b)
2234   Записывает в c0 значение _mm_shuffle_epi8(c0, sh_c)
2236   Записывает в a.val значение a0
2237   Записывает в b.val значение b0
2238   Записывает в c.val значение c0
2239   Ветка препроцессора — #else
2240     Объявляет — __m128i t00 = _mm_loadu_si128((const __m128i*)ptr);
2241     Объявляет — __m128i t01 = _mm_loadu_si128((const __m128i*)(ptr + 8));
2242     Объявляет — __m128i t02 = _mm_loadu_si128((const __m128i*)(ptr + 16));
2244     Объявляет — __m128i t10 = _mm_unpacklo_epi16(t00, _mm_unpackhi_epi64(t01, t01));
2245     Объявляет — __m128i t11 = _mm_unpacklo_epi16(_mm_unpackhi_epi64(t00, t00), t02);
2246     Объявляет — __m128i t12 = _mm_unpacklo_epi16(t01, _mm_unpackhi_epi64(t02, t02));
2248     Объявляет — __m128i t20 = _mm_unpacklo_epi16(t10, _mm_unpackhi_epi64(t11, t11));
2249     Объявляет — __m128i t21 = _mm_unpacklo_epi16(_mm_unpackhi_epi64(t10, t10), t12);
2250     Объявляет — __m128i t22 = _mm_unpacklo_epi16(t11, _mm_unpackhi_epi64(t12, t12));
2252     Записывает в a.val значение _mm_unpacklo_epi16(t20, _mm_unpackhi_epi64(t21, t21))
2253     Записывает в b.val значение _mm_unpacklo_epi16(_mm_unpackhi_epi64(t20, t20), t22)
2254     Записывает в c.val значение _mm_unpacklo_epi16(t21, _mm_unpackhi_epi64(t22, t22))
```

<a id="sym-706998"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2258 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x8 & a,v_uint16x8 & b,v_uint16x8 & c,v_uint16x8 & d)
```

AST · строки 2258–2279

```
2260 Объявляет — __m128i u0 = _mm_loadu_si128((const __m128i*)ptr);
2261 Объявляет — __m128i u1 = _mm_loadu_si128((const __m128i*)(ptr + 8));
2262 Объявляет — __m128i u2 = _mm_loadu_si128((const __m128i*)(ptr + 16));
2263 Объявляет — __m128i u3 = _mm_loadu_si128((const __m128i*)(ptr + 24));
2265 Объявляет — __m128i v0 = _mm_unpacklo_epi16(u0, u2);
2266 Объявляет — __m128i v1 = _mm_unpackhi_epi16(u0, u2);
2267 Объявляет — __m128i v2 = _mm_unpacklo_epi16(u1, u3);
2268 Объявляет — __m128i v3 = _mm_unpackhi_epi16(u1, u3);
2270 Записывает в u0 значение _mm_unpacklo_epi16(v0, v2)
2271 Записывает в u1 значение _mm_unpacklo_epi16(v1, v3)
2272 Записывает в u2 значение _mm_unpackhi_epi16(v0, v2)
2273 Записывает в u3 значение _mm_unpackhi_epi16(v1, v3)
2275 Записывает в a.val значение _mm_unpacklo_epi16(u0, u1)
2276 Записывает в b.val значение _mm_unpackhi_epi16(u0, u1)
2277 Записывает в c.val значение _mm_unpacklo_epi16(u2, u3)
2278 Записывает в d.val значение _mm_unpackhi_epi16(u2, u3)
```

<a id="sym-706999"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2281 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x4 & a,v_uint32x4 & b)
```

AST · строки 2281–2291

```
2283 Объявляет — __m128i v0 = _mm_loadu_si128((__m128i*)(ptr));
2284 Объявляет — __m128i v1 = _mm_loadu_si128((__m128i*)(ptr + 4));
2286 Объявляет — __m128i v2 = _mm_unpacklo_epi32(v0, v1);
2287 Объявляет — __m128i v3 = _mm_unpackhi_epi32(v0, v1);
2289 Записывает в a.val значение _mm_unpacklo_epi32(v2, v3)
2290 Записывает в b.val значение _mm_unpackhi_epi32(v2, v3)
```

<a id="sym-707000"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2293 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x4 & a,v_uint32x4 & b,v_uint32x4 & c)
```

AST · строки 2293–2306

```
2295 Объявляет — __m128i t00 = _mm_loadu_si128((const __m128i*)ptr);
2296 Объявляет — __m128i t01 = _mm_loadu_si128((const __m128i*)(ptr + 4));
2297 Объявляет — __m128i t02 = _mm_loadu_si128((const __m128i*)(ptr + 8));
2299 Объявляет — __m128i t10 = _mm_unpacklo_epi32(t00, _mm_unpackhi_epi64(t01, t01));
2300 Объявляет — __m128i t11 = _mm_unpacklo_epi32(_mm_unpackhi_epi64(t00, t00), t02);
2301 Объявляет — __m128i t12 = _mm_unpacklo_epi32(t01, _mm_unpackhi_epi64(t02, t02));
2303 Записывает в a.val значение _mm_unpacklo_epi32(t10, _mm_unpackhi_epi64(t11, t11))
2304 Записывает в b.val значение _mm_unpacklo_epi32(_mm_unpackhi_epi64(t10, t10), t12)
2305 Записывает в c.val значение _mm_unpacklo_epi32(t11, _mm_unpackhi_epi64(t12, t12))
```

