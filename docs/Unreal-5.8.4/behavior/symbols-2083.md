# Записи 2082001–2083000

[По модулям](README.md) · [Предыдущий том](symbols-2082.md) · [Следующий том](symbols-2084.md)

<a id="sym-2082001"></a>

## change_sign

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 270 · function

```
ASTCENC_SIMD_INLINE vfloat change_sign(vfloat a,vfloat b)
```

AST · строки 270–277

```
272 Объявляет — vint ia = float_as_int(a);
273 Объявляет — vint ib = float_as_int(b);
274 Объявляет — vint sign_mask(static_cast<int>(0x80000000));
275 Объявляет — vint r = ia ^ (ib & sign_mask);
276 Возвращает int_as_float(r)
```

<a id="sym-2082002"></a>

## atan

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 284 · function

```
ASTCENC_SIMD_INLINE vfloat atan(vfloat x)
```

AST · строки 284–291

```
286 Объявляет — vmask c = abs(x) > vfloat(1.0f);
287 Объявляет — vfloat z = change_sign(vfloat(astc::PI_OVER_TWO), x);
288 Объявляет — vfloat y = select(x, vfloat(1.0f) / x, c);
289 Записывает в y значение y / (y * y * vfloat(0.28f) + vfloat(1.0f))
290 Возвращает select(y, z - y, c)
```

<a id="sym-2082003"></a>

## atan2

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 296 · function

```
ASTCENC_SIMD_INLINE vfloat atan2(vfloat y,vfloat x)
```

AST · строки 296–301

```
298 Объявляет — vfloat z = atan(abs(y / x));
299 Объявляет — vmask xmask = x < vfloat::zero();
300 Возвращает change_sign(select(z, vfloat(astc::PI) - z, xmask), y)
```

<a id="sym-2082004"></a>

## unit4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 306 · function

```
ASTCENC_SIMD_INLINE vfloat4 unit4()
```

Возвращает результат vfloat4 с аргументами 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает vfloat4(0.5f)
```

<a id="sym-2082005"></a>

## unit3

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 314 · function

```
ASTCENC_SIMD_INLINE vfloat4 unit3()
```

AST · строки 314–318

```
316 Объявляет — float val = 0.577350258827209473f;
317 Возвращает vfloat4(val, val, val, 0.0f)
```

<a id="sym-2082006"></a>

## unit2

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 323 · function

```
ASTCENC_SIMD_INLINE vfloat4 unit2()
```

AST · строки 323–327

```
325 Объявляет — float val = 0.707106769084930420f;
326 Возвращает vfloat4(val, val, 0.0f, 0.0f)
```

<a id="sym-2082007"></a>

## vfloat3

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 332 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat3(float a,float b,float c)
```

Возвращает результат vfloat4 с аргументами a, b, c, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает vfloat4(a, b, c, 0.0f)
```

<a id="sym-2082008"></a>

## vfloat2

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 340 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat2(float a,float b)
```

Возвращает результат vfloat4 с аргументами a, b, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает vfloat4(a, b, 0.0f, 0.0f)
```

<a id="sym-2082009"></a>

## normalize

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 348 · function

```
ASTCENC_SIMD_INLINE vfloat4 normalize(vfloat4 a)
```

AST · строки 348–352

```
350 Объявляет — vfloat4 length = dot(a, a);
351 Возвращает a / sqrt(length)
```

<a id="sym-2082010"></a>

## normalize_safe

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 357 · function

```
ASTCENC_SIMD_INLINE vfloat4 normalize_safe(vfloat4 a,vfloat4 safe)
```

AST · строки 357–366

```
359 Объявляет — vfloat4 length = dot(a, a);
360 Если (length.lane<0>() != 0.0f)
362   Возвращает a / sqrt(length)
365 Возвращает safe
```

<a id="sym-2082011"></a>

## exp2

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 383 · function

```
ASTCENC_SIMD_INLINE vfloat4 exp2(vfloat4 x)
```

AST · строки 383–403

```
385 Записывает в x значение clamp(-126.99999f, 129.0f, x)
387 Объявляет — vint4 ipart = float_to_int(x - 0.5f);
388 Объявляет — vfloat4 fpart = x - int_to_float(ipart);
391 Объявляет — vfloat4 iexp = int_as_float(lsl<23>(ipart + 127));
394 Объявляет — vfloat4 fexp = POLY5(fpart, 9.9999994e-1f, 6.9315308e-1f, 2.4015361e-1f, 5.5826318e-2f, 8.9893397e-3f, 1.8775767e-3f);
402 Возвращает iexp * fexp
```

<a id="sym-2082012"></a>

## log2

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 411 · function

```
ASTCENC_SIMD_INLINE vfloat4 log2(vfloat4 x)
```

AST · строки 411–435

```
413 Объявляет — vint4 exp(0x7F800000);
414 Объявляет — vint4 mant(0x007FFFFF);
415 Объявляет — vint4 one(0x3F800000);
417 Объявляет — vint4 i = float_as_int(x);
419 Объявляет — vfloat4 e = int_to_float(lsr<23>(i & exp) - 127);
421 Объявляет — vfloat4 m = int_as_float((i & mant) | one);
424 Объявляет — vfloat4 p = POLY4(m, 2.8882704548164776201f, -2.52074962577807006663f, 1.48116647521213171641f, -0.465725644288844778798f, 0.0596515482674574969533f);
432 Записывает в p значение p * (m - 1.0f)
434 Возвращает p + e
```

<a id="sym-2082013"></a>

## pow

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 442 · function

```
ASTCENC_SIMD_INLINE vfloat4 pow(vfloat4 x,vfloat4 y)
```

AST · строки 442–449

```
444 Объявляет — vmask4 zero_mask = y == vfloat4(0.0f);
445 Объявляет — vfloat4 estimate = exp2(log2(x) * y);
448 Возвращает select(estimate, vfloat4(1.0f), zero_mask)
```

<a id="sym-2082014"></a>

## clz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 456 · function

```
ASTCENC_SIMD_INLINE vint4 clz(vint4 a)
```

AST · строки 456–471

```
463 Записывает в a значение (~lsr<8>(a)) & a
464 Записывает в a значение float_as_int(int_to_float(a))
467 Записывает в a значение vint4(127 + 31) - lsr<23>(a)
470 Возвращает clamp(0, 32, a)
```

<a id="sym-2082015"></a>

## two_to_the_n

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 478 · function

```
ASTCENC_SIMD_INLINE vint4 two_to_the_n(vint4 a)
```

AST · строки 478–493

```
481 Вызывает assert(all(a < vint4(31)))
487 Объявляет — vint4 exp = a + 127;
488 Записывает в exp значение lsl<23>(exp)
491 Объявляет — vfloat4 f = int_as_float(exp);
492 Возвращает float_to_int(f)
```

<a id="sym-2082016"></a>

## unorm16_to_sf16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 498 · function

```
ASTCENC_SIMD_INLINE vint4 unorm16_to_sf16(vint4 p)
```

AST · строки 498–528

```
500 Объявляет — vint4 fp16_one = vint4(0x3C00);
501 Объявляет — vint4 fp16_small = lsl<8>(p);
503 Объявляет — vmask4 is_one = p == vint4(0xFFFF);
504 Объявляет — vmask4 is_small = p < vint4(4);
507 Объявляет — vint4 fp32 = float_as_int(int_to_float(p));
522 Записывает в p значение fp32 + vint4((15 - 127 - 16) * (1 << 23))
523 Записывает в p значение lsr<13>(p)
525 Объявляет — vint4 r = select(p, fp16_one, is_one);
526 Записывает в r значение select(r, fp16_small, is_small)
527 Возвращает r
```

<a id="sym-2082017"></a>

## lns_to_sf16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 533 · function

```
ASTCENC_SIMD_INLINE vint4 lns_to_sf16(vint4 p)
```

AST · строки 533–552

```
535 Объявляет — vint4 mc = p & 0x7FF;
536 Объявляет — vint4 ec = lsr<11>(p);
538 Объявляет — vint4 mc_512 = mc * 3;
539 Объявляет — vmask4 mask_512 = mc < vint4(512);
541 Объявляет — vint4 mc_1536 = mc * 4 - 512;
542 Объявляет — vmask4 mask_1536 = mc < vint4(1536);
544 Объявляет — vint4 mc_else = mc * 5 - 2048;
546 Объявляет — vint4 mt = mc_else;
547 Записывает в mt значение select(mt, mc_1536, mask_1536)
548 Записывает в mt значение select(mt, mc_512, mask_512)
550 Объявляет — vint4 res = lsl<10>(ec) | lsr<3>(mt);
551 Возвращает min(res, vint4(0x7BFF))
```

<a id="sym-2082018"></a>

## frexp

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 562 · function

```
ASTCENC_SIMD_INLINE vfloat4 frexp(vfloat4 a,vint4 & exp)
```

AST · строки 562–573

```
565 Объявляет — vint4 ai = float_as_int(a);
568 Записывает в exp значение (lsr<23>(ai) & 0xFF) - 126
571 Объявляет — vint4 manti = (ai & static_cast<int>(0x807FFFFF)) | 0x3F000000;
572 Возвращает int_as_float(manti)
```

<a id="sym-2082019"></a>

## float_to_lns

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 578 · function

```
ASTCENC_SIMD_INLINE vfloat4 float_to_lns(vfloat4 a)
```

AST · строки 578–616

```
580 Объявляет — vint4 exp;
581 Объявляет — vfloat4 mant = frexp(a, exp);
584 Объявляет — vmask4 mask_underflow_nan = ~(a > vfloat4(1.0f / 67108864.0f));
585 Объявляет — vmask4 mask_infinity = a >= vfloat4(65536.0f);
588 Объявляет — vmask4 exp_lt_m13 = exp < vint4(-13);
590 Объявляет — vfloat4 a1a = a * 33554432.0f;
591 Объявляет — vint4 expa = vint4::zero();
593 Объявляет — vfloat4 a1b = (mant - 0.5f) * 4096;
594 Объявляет — vint4 expb = exp + 14;
596 Записывает в a значение select(a1b, a1a, exp_lt_m13)
597 Записывает в exp значение select(expb, expa, exp_lt_m13)
599 Объявляет — vmask4 a_lt_384 = a < vfloat4(384.0f);
600 Объявляет — vmask4 a_lt_1408 = a <= vfloat4(1408.0f);
602 Объявляет — vfloat4 a2a = a * (4.0f / 3.0f);
603 Объявляет — vfloat4 a2b = a + 128.0f;
604 Объявляет — vfloat4 a2c = (a + 512.0f) * (4.0f / 5.0f);
606 Записывает в a значение a2c
607 Записывает в a значение select(a, a2b, a_lt_1408)
608 Записывает в a значение select(a, a2a, a_lt_384)
610 Записывает в a значение a + (int_to_float(exp) * 2048.0f) + 1.0f
612 Записывает в a значение select(a, vfloat4(65535.0f), mask_infinity)
613 Записывает в a значение select(a, vfloat4::zero(), mask_underflow_nan)
615 Возвращает a
```

<a id="sym-2082020"></a>

## astc::pow

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib.h, строка 621 · function

```
ASTCENC_SIMD_INLINE float astc::pow(float x,float y)
```

AST · строки 621–624

```
623 Возвращает pow(vfloat4(x), vfloat4(y)).lane<0>()
```

<a id="sym-2082021"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 54 · prototype

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082022"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 62 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(const float * p)
```

AST · строки 62–65

```
64 Записывает в m значение _mm256_loadu_ps(p)
```

<a id="sym-2082023"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 72 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(float a)
```

AST · строки 72–75

```
74 Записывает в m значение _mm256_set1_ps(a)
```

<a id="sym-2082024"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 80 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(__m256 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в m значение a
```

<a id="sym-2082025"></a>

## vfloat8::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 88 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::zero()
```

AST · строки 88–91

```
90 Возвращает vfloat8(_mm256_setzero_ps())
```

<a id="sym-2082026"></a>

## vfloat8::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 96 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::load1(const float * p)
```

AST · строки 96–99

```
98 Возвращает vfloat8(_mm256_broadcast_ss(p))
```

<a id="sym-2082027"></a>

## vfloat8::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 104 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::loada(const float * p)
```

AST · строки 104–107

```
106 Возвращает vfloat8(_mm256_load_ps(p))
```

<a id="sym-2082028"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 127 · prototype

```
ASTCENC_SIMD_INLINE vint8::vint8()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082029"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 135 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(const int * p)
```

AST · строки 135–138

```
137 Записывает в m значение _mm256_loadu_si256(reinterpret_cast<const __m256i*>(p))
```

<a id="sym-2082030"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 143 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(const uint8_t * p)
```

AST · строки 143–147

```
146 Записывает в m значение _mm256_cvtepu8_epi32(_mm_cvtsi64_si128(*reinterpret_cast<const long long*>(p)))
```

<a id="sym-2082031"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 154 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(int a)
```

AST · строки 154–157

```
156 Записывает в m значение _mm256_set1_epi32(a)
```

<a id="sym-2082032"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 162 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(__m256i a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в m значение a
```

<a id="sym-2082033"></a>

## vint8::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 170 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::zero()
```

AST · строки 170–173

```
172 Возвращает vint8(_mm256_setzero_si256())
```

<a id="sym-2082034"></a>

## vint8::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 178 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::load1(const int * p)
```

AST · строки 178–182

```
180 Объявляет — __m128i a = _mm_set1_epi32(*p);
181 Возвращает vint8(_mm256_broadcastd_epi32(a))
```

<a id="sym-2082035"></a>

## vint8::load

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 187 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::load(const uint8_t * p)
```

AST · строки 187–190

```
189 Возвращает vint8(_mm256_lddqu_si256(reinterpret_cast<const __m256i*>(p)))
```

<a id="sym-2082036"></a>

## vint8::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 195 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::loada(const int * p)
```

AST · строки 195–198

```
197 Возвращает vint8(_mm256_load_si256(reinterpret_cast<const __m256i*>(p)))
```

<a id="sym-2082037"></a>

## vint8::lane_id

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 203 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::lane_id()
```

AST · строки 203–206

```
205 Возвращает vint8(_mm256_set_epi32(7, 6, 5, 4, 3, 2, 1, 0))
```

<a id="sym-2082038"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 226 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(__m256 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в m значение a
```

<a id="sym-2082039"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 234 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(__m256i a)
```

AST · строки 234–237

```
236 Записывает в m значение _mm256_castsi256_ps(a)
```

<a id="sym-2082040"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 242 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(bool a)
```

AST · строки 242–246

```
244 Объявляет — vint8 mask(a == false ? 0 : -1);
245 Записывает в m значение _mm256_castsi256_ps(mask.m)
```

<a id="sym-2082041"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 261 · function

```
ASTCENC_SIMD_INLINE vmask8 operator |(vmask8 a,vmask8 b)
```

AST · строки 261–264

```
263 Возвращает vmask8(_mm256_or_ps(a.m, b.m))
```

<a id="sym-2082042"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 269 · function

```
ASTCENC_SIMD_INLINE vmask8 operator &(vmask8 a,vmask8 b)
```

AST · строки 269–272

```
271 Возвращает vmask8(_mm256_and_ps(a.m, b.m))
```

<a id="sym-2082043"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 277 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ^(vmask8 a,vmask8 b)
```

AST · строки 277–280

```
279 Возвращает vmask8(_mm256_xor_ps(a.m, b.m))
```

<a id="sym-2082044"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 285 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ~(vmask8 a)
```

AST · строки 285–288

```
287 Возвращает vmask8(_mm256_xor_si256(_mm256_castps_si256(a.m), _mm256_set1_epi32(-1)))
```

<a id="sym-2082045"></a>

## mask

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 295 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask8 a)
```

AST · строки 295–298

```
297 Возвращает static_cast<unsigned int>(_mm256_movemask_ps(a.m))
```

<a id="sym-2082046"></a>

## any

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 303 · function

```
ASTCENC_SIMD_INLINE bool any(vmask8 a)
```

AST · строки 303–306

```
305 Возвращает mask(a) != 0
```

<a id="sym-2082047"></a>

## all

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 311 · function

```
ASTCENC_SIMD_INLINE bool all(vmask8 a)
```

AST · строки 311–314

```
313 Возвращает mask(a) == 0xFF
```

<a id="sym-2082048"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 322 · function

```
ASTCENC_SIMD_INLINE vint8 operator +(vint8 a,vint8 b)
```

AST · строки 322–325

```
324 Возвращает vint8(_mm256_add_epi32(a.m, b.m))
```

<a id="sym-2082049"></a>

## operator +=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 330 · function

```
ASTCENC_SIMD_INLINE vint8 & operator +=(vint8 & a,const vint8 & b)
```

Границы Ctags · строки 330–334

```
332 Записывает в a значение a + b
333 Возвращает a
```

<a id="sym-2082050"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 339 · function

```
ASTCENC_SIMD_INLINE vint8 operator -(vint8 a,vint8 b)
```

AST · строки 339–342

```
341 Возвращает vint8(_mm256_sub_epi32(a.m, b.m))
```

<a id="sym-2082051"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 347 · function

```
ASTCENC_SIMD_INLINE vint8 operator *(vint8 a,vint8 b)
```

AST · строки 347–350

```
349 Возвращает vint8(_mm256_mullo_epi32(a.m, b.m))
```

<a id="sym-2082052"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 355 · function

```
ASTCENC_SIMD_INLINE vint8 operator ~(vint8 a)
```

AST · строки 355–358

```
357 Возвращает vint8(_mm256_xor_si256(a.m, _mm256_set1_epi32(-1)))
```

<a id="sym-2082053"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 363 · function

```
ASTCENC_SIMD_INLINE vint8 operator |(vint8 a,vint8 b)
```

AST · строки 363–366

```
365 Возвращает vint8(_mm256_or_si256(a.m, b.m))
```

<a id="sym-2082054"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 371 · function

```
ASTCENC_SIMD_INLINE vint8 operator &(vint8 a,vint8 b)
```

AST · строки 371–374

```
373 Возвращает vint8(_mm256_and_si256(a.m, b.m))
```

<a id="sym-2082055"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 379 · function

```
ASTCENC_SIMD_INLINE vint8 operator ^(vint8 a,vint8 b)
```

AST · строки 379–382

```
381 Возвращает vint8(_mm256_xor_si256(a.m, b.m))
```

<a id="sym-2082056"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 387 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ==(vint8 a,vint8 b)
```

AST · строки 387–390

```
389 Возвращает vmask8(_mm256_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2082057"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 395 · function

```
ASTCENC_SIMD_INLINE vmask8 operator !=(vint8 a,vint8 b)
```

AST · строки 395–398

```
397 Возвращает ~vmask8(_mm256_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2082058"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 403 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <(vint8 a,vint8 b)
```

AST · строки 403–406

```
405 Возвращает vmask8(_mm256_cmpgt_epi32(b.m, a.m))
```

<a id="sym-2082059"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 411 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >(vint8 a,vint8 b)
```

AST · строки 411–414

```
413 Возвращает vmask8(_mm256_cmpgt_epi32(a.m, b.m))
```

<a id="sym-2082060"></a>

## lsl

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 419 · function

```
ASTCENC_SIMD_INLINE vint8 lsl(vint8 a)
```

AST · строки 419–422

```
421 Возвращает vint8(_mm256_slli_epi32(a.m, s))
```

<a id="sym-2082061"></a>

## asr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 427 · function

```
ASTCENC_SIMD_INLINE vint8 asr(vint8 a)
```

AST · строки 427–430

```
429 Возвращает vint8(_mm256_srai_epi32(a.m, s))
```

<a id="sym-2082062"></a>

## lsr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 435 · function

```
ASTCENC_SIMD_INLINE vint8 lsr(vint8 a)
```

AST · строки 435–438

```
437 Возвращает vint8(_mm256_srli_epi32(a.m, s))
```

<a id="sym-2082063"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 443 · function

```
ASTCENC_SIMD_INLINE vint8 min(vint8 a,vint8 b)
```

AST · строки 443–446

```
445 Возвращает vint8(_mm256_min_epi32(a.m, b.m))
```

<a id="sym-2082064"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 451 · function

```
ASTCENC_SIMD_INLINE vint8 max(vint8 a,vint8 b)
```

AST · строки 451–454

```
453 Возвращает vint8(_mm256_max_epi32(a.m, b.m))
```

<a id="sym-2082065"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 459 · function

```
ASTCENC_SIMD_INLINE vint8 hmin(vint8 a)
```

AST · строки 459–468

```
462 Объявляет — __m256i m = _mm256_min_epi32(a.m, _mm256_shuffle_epi32(a.m, _MM_SHUFFLE(2, 3, 0, 1)));
463 Записывает в m значение _mm256_min_epi32(m, _mm256_shuffle_epi32(m, _MM_SHUFFLE(1, 0, 3, 2)))
464 Записывает в m значение _mm256_min_epi32(m, _mm256_permute2x128_si256(m, m, 0x01))
466 Объявляет — vint8 vmin(m);
467 Возвращает vmin
```

<a id="sym-2082066"></a>

## hmin_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 473 · function

```
ASTCENC_SIMD_INLINE int hmin_s(vint8 a)
```

AST · строки 473–476

```
475 Возвращает _mm256_cvtsi256_si32(hmin(a).m)
```

<a id="sym-2082067"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 481 · function

```
ASTCENC_SIMD_INLINE vint8 hmax(vint8 a)
```

AST · строки 481–490

```
484 Объявляет — __m256i m = _mm256_max_epi32(a.m, _mm256_shuffle_epi32(a.m, _MM_SHUFFLE(2, 3, 0, 1)));
485 Записывает в m значение _mm256_max_epi32(m, _mm256_shuffle_epi32(m, _MM_SHUFFLE(1, 0, 3, 2)))
486 Записывает в m значение _mm256_max_epi32(m, _mm256_permute2x128_si256(m, m, 0x01))
488 Объявляет — vint8 vmax(m);
489 Возвращает vmax
```

<a id="sym-2082068"></a>

## hmax_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 495 · function

```
ASTCENC_SIMD_INLINE int hmax_s(vint8 a)
```

AST · строки 495–498

```
497 Возвращает _mm256_cvtsi256_si32(hmax(a).m)
```

<a id="sym-2082069"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 503 · function

```
ASTCENC_SIMD_INLINE void storea(vint8 a,int * p)
```

AST · строки 503–506

```
505 Вызывает _mm256_store_si256(reinterpret_cast<__m256i*>(p), a.m)
```

<a id="sym-2082070"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 511 · function

```
ASTCENC_SIMD_INLINE void store(vint8 a,int * p)
```

AST · строки 511–514

```
513 Вызывает _mm256_storeu_si256(reinterpret_cast<__m256i*>(p), a.m)
```

<a id="sym-2082071"></a>

## store_nbytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 519 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint8 a,uint8_t * p)
```

AST · строки 519–525

```
524 Вызывает _mm_storel_epi64(reinterpret_cast<__m128i*>(p), _mm256_extracti128_si256(a.m, 0))
```

<a id="sym-2082072"></a>

## pack_and_store_low_bytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 530 · function

```
ASTCENC_SIMD_INLINE void pack_and_store_low_bytes(vint8 v,uint8_t * p)
```

AST · строки 530–544

```
532 Объявляет — __m256i shuf = _mm256_set_epi8(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 28, 24, 20, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 8, 4, 0);
536 Объявляет — __m256i a = _mm256_shuffle_epi8(v.m, shuf);
537 Объявляет — __m128i a0 = _mm256_extracti128_si256(a, 0);
538 Объявляет — __m128i a1 = _mm256_extracti128_si256(a, 1);
539 Объявляет — __m128i b = _mm_unpacklo_epi32(a0, a1);
541 Объявляет — __m256i r = astcenc_mm256_set_m128i(b, b);
543 Вызывает store_nbytes(vint8(r), p)
```

<a id="sym-2082073"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 549 · function

```
ASTCENC_SIMD_INLINE vint8 select(vint8 a,vint8 b,vmask8 cond)
```

AST · строки 549–553

```
551 Объявляет — __m256i condi = _mm256_castps_si256(cond.m);
552 Возвращает vint8(_mm256_blendv_epi8(a.m, b.m, condi))
```

<a id="sym-2082074"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 562 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator +(vfloat8 a,vfloat8 b)
```

AST · строки 562–565

```
564 Возвращает vfloat8(_mm256_add_ps(a.m, b.m))
```

<a id="sym-2082075"></a>

## operator +=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 570 · function

```
ASTCENC_SIMD_INLINE vfloat8 & operator +=(vfloat8 & a,const vfloat8 & b)
```

Границы Ctags · строки 570–574

```
572 Записывает в a значение a + b
573 Возвращает a
```

<a id="sym-2082076"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 579 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator -(vfloat8 a,vfloat8 b)
```

AST · строки 579–582

```
581 Возвращает vfloat8(_mm256_sub_ps(a.m, b.m))
```

<a id="sym-2082077"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 587 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(vfloat8 a,vfloat8 b)
```

AST · строки 587–590

```
589 Возвращает vfloat8(_mm256_mul_ps(a.m, b.m))
```

<a id="sym-2082078"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 595 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(vfloat8 a,float b)
```

AST · строки 595–598

```
597 Возвращает vfloat8(_mm256_mul_ps(a.m, _mm256_set1_ps(b)))
```

<a id="sym-2082079"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 603 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(float a,vfloat8 b)
```

AST · строки 603–606

```
605 Возвращает vfloat8(_mm256_mul_ps(_mm256_set1_ps(a), b.m))
```

<a id="sym-2082080"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 611 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(vfloat8 a,vfloat8 b)
```

AST · строки 611–614

```
613 Возвращает vfloat8(_mm256_div_ps(a.m, b.m))
```

<a id="sym-2082081"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 619 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(vfloat8 a,float b)
```

AST · строки 619–622

```
621 Возвращает vfloat8(_mm256_div_ps(a.m, _mm256_set1_ps(b)))
```

<a id="sym-2082082"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 627 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(float a,vfloat8 b)
```

AST · строки 627–630

```
629 Возвращает vfloat8(_mm256_div_ps(_mm256_set1_ps(a), b.m))
```

<a id="sym-2082083"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 635 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ==(vfloat8 a,vfloat8 b)
```

AST · строки 635–638

```
637 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_EQ_OQ))
```

<a id="sym-2082084"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 643 · function

```
ASTCENC_SIMD_INLINE vmask8 operator !=(vfloat8 a,vfloat8 b)
```

AST · строки 643–646

```
645 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_NEQ_OQ))
```

<a id="sym-2082085"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 651 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <(vfloat8 a,vfloat8 b)
```

AST · строки 651–654

```
653 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_LT_OQ))
```

<a id="sym-2082086"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 659 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >(vfloat8 a,vfloat8 b)
```

AST · строки 659–662

```
661 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_GT_OQ))
```

<a id="sym-2082087"></a>

## operator <=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 667 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <=(vfloat8 a,vfloat8 b)
```

AST · строки 667–670

```
669 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_LE_OQ))
```

<a id="sym-2082088"></a>

## operator >=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 675 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >=(vfloat8 a,vfloat8 b)
```

AST · строки 675–678

```
677 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_GE_OQ))
```

<a id="sym-2082089"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 685 · function

```
ASTCENC_SIMD_INLINE vfloat8 min(vfloat8 a,vfloat8 b)
```

AST · строки 685–688

```
687 Возвращает vfloat8(_mm256_min_ps(a.m, b.m))
```

<a id="sym-2082090"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 695 · function

```
ASTCENC_SIMD_INLINE vfloat8 min(vfloat8 a,float b)
```

AST · строки 695–698

```
697 Возвращает min(a, vfloat8(b))
```

<a id="sym-2082091"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 705 · function

```
ASTCENC_SIMD_INLINE vfloat8 max(vfloat8 a,vfloat8 b)
```

AST · строки 705–708

```
707 Возвращает vfloat8(_mm256_max_ps(a.m, b.m))
```

<a id="sym-2082092"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 715 · function

```
ASTCENC_SIMD_INLINE vfloat8 max(vfloat8 a,float b)
```

AST · строки 715–718

```
717 Возвращает max(a, vfloat8(b))
```

<a id="sym-2082093"></a>

## clamp

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 726 · function

```
ASTCENC_SIMD_INLINE vfloat8 clamp(float min,float max,vfloat8 a)
```

AST · строки 726–732

```
729 Записывает в a.m значение _mm256_max_ps(a.m, _mm256_set1_ps(min))
730 Записывает в a.m значение _mm256_min_ps(a.m, _mm256_set1_ps(max))
731 Возвращает a
```

<a id="sym-2082094"></a>

## clampzo

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 739 · function

```
ASTCENC_SIMD_INLINE vfloat8 clampzo(vfloat8 a)
```

AST · строки 739–744

```
741 Записывает в a.m значение _mm256_max_ps(a.m, _mm256_setzero_ps())
742 Записывает в a.m значение _mm256_min_ps(a.m, _mm256_set1_ps(1.0f))
743 Возвращает a
```

<a id="sym-2082095"></a>

## abs

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 749 · function

```
ASTCENC_SIMD_INLINE vfloat8 abs(vfloat8 a)
```

AST · строки 749–753

```
751 Объявляет — __m256 msk = _mm256_castsi256_ps(_mm256_set1_epi32(0x7fffffff));
752 Возвращает vfloat8(_mm256_and_ps(a.m, msk))
```

<a id="sym-2082096"></a>

## round

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 758 · function

```
ASTCENC_SIMD_INLINE vfloat8 round(vfloat8 a)
```

AST · строки 758–762

```
760 Объявляет — constexpr int flags = _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC;
761 Возвращает vfloat8(_mm256_round_ps(a.m, flags))
```

<a id="sym-2082097"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 767 · function

```
ASTCENC_SIMD_INLINE vfloat8 hmin(vfloat8 a)
```

AST · строки 767–785

```
769 Объявляет — __m128 vlow = _mm256_castps256_ps128(a.m);
770 Объявляет — __m128 vhigh = _mm256_extractf128_ps(a.m, 1);
771 Записывает в vlow значение _mm_min_ps(vlow, vhigh)
774 Объявляет — __m128 shuf = _mm_shuffle_ps(vlow, vlow, _MM_SHUFFLE(2, 3, 0, 1));
775 Объявляет — __m128 mins = _mm_min_ps(vlow, shuf);
776 Записывает в shuf значение _mm_movehl_ps(shuf, mins)
777 Записывает в mins значение _mm_min_ss(mins, shuf)
782 Объявляет — __m256 r = _mm256_insertf128_ps(_mm256_castps128_ps256(mins), mins, 1);
784 Возвращает vfloat8(_mm256_permute_ps(r, 0))
```

<a id="sym-2082098"></a>

## hmin_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 790 · function

```
ASTCENC_SIMD_INLINE float hmin_s(vfloat8 a)
```

AST · строки 790–793

```
792 Возвращает _mm256_cvtss_f32(hmin(a).m)
```

<a id="sym-2082099"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 798 · function

```
ASTCENC_SIMD_INLINE vfloat8 hmax(vfloat8 a)
```

AST · строки 798–815

```
800 Объявляет — __m128 vlow = _mm256_castps256_ps128(a.m);
801 Объявляет — __m128 vhigh = _mm256_extractf128_ps(a.m, 1);
802 Записывает в vhigh значение _mm_max_ps(vlow, vhigh)
805 Объявляет — __m128 shuf = _mm_shuffle_ps(vhigh, vhigh, _MM_SHUFFLE(2, 3, 0, 1));
806 Объявляет — __m128 maxs = _mm_max_ps(vhigh, shuf);
807 Записывает в shuf значение _mm_movehl_ps(shuf,maxs)
808 Записывает в maxs значение _mm_max_ss(maxs, shuf)
813 Объявляет — __m256 r = _mm256_insertf128_ps(_mm256_castps128_ps256(maxs), maxs, 1);
814 Возвращает vfloat8(_mm256_permute_ps(r, 0))
```

<a id="sym-2082100"></a>

## hmax_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 820 · function

```
ASTCENC_SIMD_INLINE float hmax_s(vfloat8 a)
```

AST · строки 820–823

```
822 Возвращает _mm256_cvtss_f32(hmax(a).m)
```

<a id="sym-2082101"></a>

## hadd_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 828 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat8 a)
```

AST · строки 828–834

```
831 Объявляет — vfloat4 lo(_mm256_extractf128_ps(a.m, 0));
832 Объявляет — vfloat4 hi(_mm256_extractf128_ps(a.m, 1));
833 Возвращает hadd_s(lo) + hadd_s(hi)
```

<a id="sym-2082102"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 839 · function

```
ASTCENC_SIMD_INLINE vfloat8 select(vfloat8 a,vfloat8 b,vmask8 cond)
```

AST · строки 839–842

```
841 Возвращает vfloat8(_mm256_blendv_ps(a.m, b.m, cond.m))
```

<a id="sym-2082103"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 849 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat8 a)
```

AST · строки 849–856

```
851 Объявляет — vfloat4 lo(_mm256_extractf128_ps(a.m, 0));
852 Вызывает haccumulate(accum, lo)
854 Объявляет — vfloat4 hi(_mm256_extractf128_ps(a.m, 1));
855 Вызывает haccumulate(accum, hi)
```

<a id="sym-2082104"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 863 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat8 & accum,vfloat8 a)
```

AST · строки 863–866

```
865 Обновляет accum операцией += с a
```

<a id="sym-2082105"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 873 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat8 a,vmask8 m)
```

AST · строки 873–877

```
875 Записывает в a значение select(vfloat8::zero(), a, m)
876 Вызывает haccumulate(accum, a)
```

<a id="sym-2082106"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 884 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat8 & accum,vfloat8 a,vmask8 m)
```

AST · строки 884–888

```
886 Записывает в a значение select(vfloat8::zero(), a, m)
887 Вызывает haccumulate(accum, a)
```

<a id="sym-2082107"></a>

## sqrt

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 893 · function

```
ASTCENC_SIMD_INLINE vfloat8 sqrt(vfloat8 a)
```

AST · строки 893–896

```
895 Возвращает vfloat8(_mm256_sqrt_ps(a.m))
```

<a id="sym-2082108"></a>

## gatherf

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 901 · function

```
ASTCENC_SIMD_INLINE vfloat8 gatherf(const float * base,vint8 indices)
```

AST · строки 901–904

```
903 Возвращает vfloat8(_mm256_i32gather_ps(base, indices.m, 4))
```

<a id="sym-2082109"></a>

## gatherf_byte_inds

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 910 · function

```
ASTCENC_SIMD_INLINE vfloat8 gatherf_byte_inds(const float * base,const uint8_t * indices)
```

AST · строки 910–931

```
912 Ветка препроцессора — #if ASTCENC_X86_GATHERS == 0
917   Объявляет — __m256 m0 = _mm256_broadcast_ss(base + indices[0]);
918   Объявляет — __m256 m1 = _mm256_broadcast_ss(base + indices[1]);
919   Записывает в m0 значение _mm256_blend_ps(m0, _mm256_broadcast_ss(base + indices[2]), 1 << 2)
920   Записывает в m1 значение _mm256_blend_ps(m1, _mm256_broadcast_ss(base + indices[3]), 1 << 3)
921   Записывает в m0 значение _mm256_blend_ps(m0, _mm256_broadcast_ss(base + indices[4]), 1 << 4)
922   Записывает в m1 значение _mm256_blend_ps(m1, _mm256_broadcast_ss(base + indices[5]), 1 << 5)
923   Записывает в m0 значение _mm256_blend_ps(m0, _mm256_broadcast_ss(base + indices[6]), 1 << 6)
924   Записывает в m1 значение _mm256_blend_ps(m1, _mm256_broadcast_ss(base + indices[7]), 1 << 7)
926   Возвращает vfloat8(_mm256_blend_ps(m0, m1, 0xaa))
927   Ветка препроцессора — #else
928     Объявляет — vint8 inds(indices);
929     Возвращает gatherf(base, inds)
```

<a id="sym-2082110"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 936 · function

```
ASTCENC_SIMD_INLINE void store(vfloat8 a,float * p)
```

Передаёт управление _mm256_storeu_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 936–939

```
938 Вызывает _mm256_storeu_ps(p, a.m)
```

<a id="sym-2082111"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 944 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat8 a,float * p)
```

Передаёт управление _mm256_store_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 944–947

```
946 Вызывает _mm256_store_ps(p, a.m)
```

<a id="sym-2082112"></a>

## float_to_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 952 · function

```
ASTCENC_SIMD_INLINE vint8 float_to_int(vfloat8 a)
```

AST · строки 952–955

```
954 Возвращает vint8(_mm256_cvttps_epi32(a.m))
```

<a id="sym-2082113"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 960 · function

```
ASTCENC_SIMD_INLINE vint8 float_to_int_rtn(vfloat8 a)
```

AST · строки 960–964

```
962 Записывает в a значение a + vfloat8(0.5f)
963 Возвращает vint8(_mm256_cvttps_epi32(a.m))
```

<a id="sym-2082114"></a>

## int_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 970 · function

```
ASTCENC_SIMD_INLINE vfloat8 int_to_float(vint8 a)
```

AST · строки 970–973

```
972 Возвращает vfloat8(_mm256_cvtepi32_ps(a.m))
```

<a id="sym-2082115"></a>

## float_as_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 982 · function

```
ASTCENC_SIMD_INLINE vint8 float_as_int(vfloat8 a)
```

AST · строки 982–985

```
984 Возвращает vint8(_mm256_castps_si256(a.m))
```

<a id="sym-2082116"></a>

## int_as_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 994 · function

```
ASTCENC_SIMD_INLINE vfloat8 int_as_float(vint8 a)
```

AST · строки 994–997

```
996 Возвращает vfloat8(_mm256_castsi256_ps(a.m))
```

<a id="sym-2082117"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1027 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable8_16x8 & table,const uint8_t * data)
```

AST · строки 1027–1035

```
1032 Объявляет — vint4 d0 = vint4::load(data);
1034 Записывает в table.t0 значение vint8(astcenc_mm256_set_m128i(d0.m, d0.m))
```

<a id="sym-2082118"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1040 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable8_32x8 & table,const uint8_t * data)
```

AST · строки 1040–1053

```
1045 Объявляет — vint4 d0 = vint4::load(data);
1046 Объявляет — vint4 d1 = vint4::load(data + 16);
1048 Записывает в table.t0 значение vint8(astcenc_mm256_set_m128i(d0.m, d0.m))
1049 Записывает в table.t1 значение vint8(astcenc_mm256_set_m128i(d1.m, d1.m))
1052 Записывает в table.t1 значение table.t1 ^ table.t0
```

<a id="sym-2082119"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1058 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable8_64x8 & table,const uint8_t * data)
```

AST · строки 1058–1077

```
1063 Объявляет — vint4 d0 = vint4::load(data);
1064 Объявляет — vint4 d1 = vint4::load(data + 16);
1065 Объявляет — vint4 d2 = vint4::load(data + 32);
1066 Объявляет — vint4 d3 = vint4::load(data + 48);
1068 Записывает в table.t0 значение vint8(astcenc_mm256_set_m128i(d0.m, d0.m))
1069 Записывает в table.t1 значение vint8(astcenc_mm256_set_m128i(d1.m, d1.m))
1070 Записывает в table.t2 значение vint8(astcenc_mm256_set_m128i(d2.m, d2.m))
1071 Записывает в table.t3 значение vint8(astcenc_mm256_set_m128i(d3.m, d3.m))
1074 Записывает в table.t3 значение table.t3 ^ table.t2
1075 Записывает в table.t2 значение table.t2 ^ table.t1
1076 Записывает в table.t1 значение table.t1 ^ table.t0
```

<a id="sym-2082120"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1082 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_lookup_32bit(const vtable8_16x8 & tbl,vint8 idx)
```

AST · строки 1082–1091

```
1087 Объявляет — __m256i idxx = _mm256_or_si256(idx.m, _mm256_set1_epi32(static_cast<int>(0xFFFFFF00)));
1089 Объявляет — __m256i result = _mm256_shuffle_epi8(tbl.t0.m, idxx);
1090 Возвращает vint8(result)
```

<a id="sym-2082121"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1096 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_lookup_32bit(const vtable8_32x8 & tbl,vint8 idx)
```

AST · строки 1096–1109

```
1101 Объявляет — __m256i idxx = _mm256_or_si256(idx.m, _mm256_set1_epi32(static_cast<int>(0xFFFFFF00)));
1103 Объявляет — __m256i result = _mm256_shuffle_epi8(tbl.t0.m, idxx);
1104 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1106 Объявляет — __m256i result2 = _mm256_shuffle_epi8(tbl.t1.m, idxx);
1107 Записывает в result значение _mm256_xor_si256(result, result2)
1108 Возвращает vint8(result)
```

<a id="sym-2082122"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1114 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_lookup_32bit(const vtable8_64x8 & tbl,vint8 idx)
```

AST · строки 1114–1136

```
1119 Объявляет — __m256i idxx = _mm256_or_si256(idx.m, _mm256_set1_epi32(static_cast<int>(0xFFFFFF00)));
1121 Объявляет — __m256i result = _mm256_shuffle_epi8(tbl.t0.m, idxx);
1122 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1124 Объявляет — __m256i result2 = _mm256_shuffle_epi8(tbl.t1.m, idxx);
1125 Записывает в result значение _mm256_xor_si256(result, result2)
1126 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1128 Записывает в result2 значение _mm256_shuffle_epi8(tbl.t2.m, idxx)
1129 Записывает в result значение _mm256_xor_si256(result, result2)
1130 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1132 Записывает в result2 значение _mm256_shuffle_epi8(tbl.t3.m, idxx)
1133 Записывает в result значение _mm256_xor_si256(result, result2)
1135 Возвращает vint8(result)
```

<a id="sym-2082123"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1146 · function

```
ASTCENC_SIMD_INLINE vint8 interleave_rgba8(vint8 r,vint8 g,vint8 b,vint8 a)
```

AST · строки 1146–1149

```
1148 Возвращает r + lsl<8>(g) + lsl<16>(b) + lsl<24>(a)
```

<a id="sym-2082124"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1156 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(uint8_t * base,vint8 data,vmask8 mask)
```

AST · строки 1156–1159

```
1158 Вызывает _mm256_maskstore_epi32(reinterpret_cast<int*>(base), _mm256_castps_si256(mask.m), data.m)
```

<a id="sym-2082125"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1164 · function

```
ASTCENC_SIMD_INLINE void print(vint8 a)
```

AST · строки 1164–1170

```
1166 Объявляет — alignas(32) int v[8];
1167 Вызывает storea(a, v)
1168 Вызывает printf("v8_i32:\n  %8d %8d %8d %8d %8d %8d %8d %8d\n", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
```

<a id="sym-2082126"></a>

## printx

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1175 · function

```
ASTCENC_SIMD_INLINE void printx(vint8 a)
```

AST · строки 1175–1181

```
1177 Объявляет — alignas(32) int v[8];
1178 Вызывает storea(a, v)
1179 Вызывает printf("v8_i32:\n  %08x %08x %08x %08x %08x %08x %08x %08x\n", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
```

<a id="sym-2082127"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1186 · function

```
ASTCENC_SIMD_INLINE void print(vfloat8 a)
```

AST · строки 1186–1195

```
1188 Объявляет — alignas(32) float v[8];
1189 Вызывает storea(a, v)
1190 Вызывает printf("v8_f32:\n  %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f\n", static_cast<double>(v[0]), static_cast<double>(v[1]), static_cast<double>(v[2]), static_cast<double>(v[3]), static_cast<double>(v[4]), static_cast<double>(v[5]), static_cast<double>(v[6]), static_cast<double>(v[7]))
```

<a id="sym-2082128"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_avx2_8.h, строка 1200 · function

```
ASTCENC_SIMD_INLINE void print(vmask8 a)
```

AST · строки 1200–1203

```
1202 Вызывает print(select(vint8(0), vint8(1), a))
```

<a id="sym-2082129"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 42 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,int b)
```

AST · строки 42–45

```
44 Возвращает a + vint4(b)
```

<a id="sym-2082130"></a>

## operator +=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 50 · function

```
ASTCENC_SIMD_INLINE vint4 & operator +=(vint4 & a,const vint4 & b)
```

Границы Ctags · строки 50–54

```
52 Записывает в a значение a + b
53 Возвращает a
```

<a id="sym-2082131"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 59 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,int b)
```

AST · строки 59–62

```
61 Возвращает a - vint4(b)
```

<a id="sym-2082132"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 67 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,int b)
```

AST · строки 67–70

```
69 Возвращает a * vint4(b)
```

<a id="sym-2082133"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 75 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,int b)
```

AST · строки 75–78

```
77 Возвращает a | vint4(b)
```

<a id="sym-2082134"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 83 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,int b)
```

AST · строки 83–86

```
85 Возвращает a & vint4(b)
```

<a id="sym-2082135"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 91 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,int b)
```

AST · строки 91–94

```
93 Возвращает a ^ vint4(b)
```

<a id="sym-2082136"></a>

## clamp

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 99 · function

```
ASTCENC_SIMD_INLINE vint4 clamp(int minv,int maxv,vint4 a)
```

AST · строки 99–102

```
101 Возвращает min(max(a, vint4(minv)), vint4(maxv))
```

<a id="sym-2082137"></a>

## hadd_rgb_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 107 · function

```
ASTCENC_SIMD_INLINE int hadd_rgb_s(vint4 a)
```

AST · строки 107–110

```
109 Возвращает a.lane<0>() + a.lane<1>() + a.lane<2>()
```

<a id="sym-2082138"></a>

## hmin_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 115 · function

```
ASTCENC_SIMD_INLINE int hmin_s(vint4 a)
```

AST · строки 115–118

```
117 Возвращает hmin(a).lane<0>()
```

<a id="sym-2082139"></a>

## hmax_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 123 · function

```
ASTCENC_SIMD_INLINE int hmax_s(vint4 a)
```

AST · строки 123–126

```
125 Возвращает hmax(a).lane<0>()
```

<a id="sym-2082140"></a>

## operator +=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 135 · function

```
ASTCENC_SIMD_INLINE vfloat4 & operator +=(vfloat4 & a,const vfloat4 & b)
```

Границы Ctags · строки 135–139

```
137 Записывает в a значение a + b
138 Возвращает a
```

<a id="sym-2082141"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 144 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,float b)
```

AST · строки 144–147

```
146 Возвращает a + vfloat4(b)
```

<a id="sym-2082142"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 152 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,float b)
```

AST · строки 152–155

```
154 Возвращает a - vfloat4(b)
```

<a id="sym-2082143"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 160 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,float b)
```

AST · строки 160–163

```
162 Возвращает a * vfloat4(b)
```

<a id="sym-2082144"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 168 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(float a,vfloat4 b)
```

AST · строки 168–171

```
170 Возвращает vfloat4(a) * b
```

<a id="sym-2082145"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 176 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,float b)
```

AST · строки 176–179

```
178 Возвращает a / vfloat4(b)
```

<a id="sym-2082146"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 184 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(float a,vfloat4 b)
```

AST · строки 184–187

```
186 Возвращает vfloat4(a) / b
```

<a id="sym-2082147"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 194 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,float b)
```

AST · строки 194–197

```
196 Возвращает min(a, vfloat4(b))
```

<a id="sym-2082148"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 204 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,float b)
```

AST · строки 204–207

```
206 Возвращает max(a, vfloat4(b))
```

<a id="sym-2082149"></a>

## clamp

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 215 · function

```
ASTCENC_SIMD_INLINE vfloat4 clamp(float minv,float maxv,vfloat4 a)
```

AST · строки 215–219

```
218 Возвращает min(max(a, minv), maxv)
```

<a id="sym-2082150"></a>

## clampzo

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 226 · function

```
ASTCENC_SIMD_INLINE vfloat4 clampzo(vfloat4 a)
```

AST · строки 226–230

```
229 Возвращает min(max(a, vfloat4::zero()), 1.0f)
```

<a id="sym-2082151"></a>

## hmin_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 235 · function

```
ASTCENC_SIMD_INLINE float hmin_s(vfloat4 a)
```

AST · строки 235–238

```
237 Возвращает hmin(a).lane<0>()
```

<a id="sym-2082152"></a>

## hmin_rgb_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 243 · function

```
ASTCENC_SIMD_INLINE float hmin_rgb_s(vfloat4 a)
```

AST · строки 243–247

```
245 Операция — a.set_lane<3>(a.lane<0>())
246 Возвращает hmin_s(a)
```

<a id="sym-2082153"></a>

## hmax_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 252 · function

```
ASTCENC_SIMD_INLINE float hmax_s(vfloat4 a)
```

AST · строки 252–255

```
254 Возвращает hmax(a).lane<0>()
```

<a id="sym-2082154"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 260 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat4 a)
```

AST · строки 260–263

```
262 Записывает в accum значение accum + a
```

<a id="sym-2082155"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 268 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat4 a,vmask4 m)
```

AST · строки 268–272

```
270 Записывает в a значение select(vfloat4::zero(), a, m)
271 Вызывает haccumulate(accum, a)
```

<a id="sym-2082156"></a>

## hadd_rgb_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 277 · function

```
ASTCENC_SIMD_INLINE float hadd_rgb_s(vfloat4 a)
```

AST · строки 277–280

```
279 Возвращает a.lane<0>() + a.lane<1>() + a.lane<2>()
```

<a id="sym-2082157"></a>

## dot_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 287 · function

```
ASTCENC_SIMD_INLINE float dot_s(vfloat4 a,vfloat4 b)
```

AST · строки 287–291

```
289 Объявляет — vfloat4 m = a * b;
290 Возвращает hadd_s(m)
```

<a id="sym-2082158"></a>

## dot

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 296 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot(vfloat4 a,vfloat4 b)
```

AST · строки 296–300

```
298 Объявляет — vfloat4 m = a * b;
299 Возвращает vfloat4(hadd_s(m))
```

<a id="sym-2082159"></a>

## dot3_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 305 · function

```
ASTCENC_SIMD_INLINE float dot3_s(vfloat4 a,vfloat4 b)
```

AST · строки 305–309

```
307 Объявляет — vfloat4 m = a * b;
308 Возвращает hadd_rgb_s(m)
```

<a id="sym-2082160"></a>

## dot3

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 314 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot3(vfloat4 a,vfloat4 b)
```

AST · строки 314–319

```
316 Объявляет — vfloat4 m = a * b;
317 Объявляет — float d3 = hadd_rgb_s(m);
318 Возвращает vfloat4(d3, d3, d3, 0.0f)
```

<a id="sym-2082161"></a>

## popcount

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 332 · function

```
int popcount(uint64_t v)
```

AST · строки 332–344

```
334 Объявляет — uint64_t mask1 = 0x5555555555555555ULL;
335 Объявляет — uint64_t mask2 = 0x3333333333333333ULL;
336 Объявляет — uint64_t mask3 = 0x0F0F0F0F0F0F0F0FULL;
337 Обновляет v операцией -= с (v >> 1) & mask1
338 Записывает в v значение (v & mask2) + ((v >> 2) & mask2)
339 Обновляет v операцией += с v >> 4
340 Обновляет v операцией &= с mask3
341 Обновляет v операцией *= с 0x0101010101010101ULL
342 Обновляет v операцией >>= с 56
343 Возвращает static_cast<int>(v)
```

<a id="sym-2082162"></a>

## bit_transfer_signed

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 354 · function

```
ASTCENC_SIMD_INLINE void bit_transfer_signed(vint4 & input0,vint4 & input1)
```

AST · строки 354–363

```
358 Записывает в input1 значение lsr<1>(input1) | (input0 & 0x80)
359 Записывает в input0 значение lsr<1>(input0) & 0x3F
361 Объявляет — vmask4 mask = (input0 & 0x20) != vint4::zero();
362 Записывает в input0 значение select(input0, input0 - 0x40, mask)
```

<a id="sym-2082163"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 368 · function

```
ASTCENC_SIMD_INLINE void print(vint4 a)
```

AST с фрагментами · строки 368–374

```
370 Объявляет — ASTCENC_ALIGNAS int v[4];
371 Вызывает storea(a, v)
372 Вызывает printf("v4_i32:\n  %8d %8d %8d %8d\n", v[0], v[1], v[2], v[3])
```

<a id="sym-2082164"></a>

## printx

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 379 · function

```
ASTCENC_SIMD_INLINE void printx(vint4 a)
```

AST с фрагментами · строки 379–385

```
381 Объявляет — ASTCENC_ALIGNAS int v[4];
382 Вызывает storea(a, v)
383 Вызывает printf("v4_i32:\n  %08x %08x %08x %08x\n", v[0], v[1], v[2], v[3])
```

<a id="sym-2082165"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 390 · function

```
ASTCENC_SIMD_INLINE void print(vfloat4 a)
```

AST с фрагментами · строки 390–397

```
392 Объявляет — ASTCENC_ALIGNAS float v[4];
393 Вызывает storea(a, v)
394 Вызывает printf("v4_f32:\n  %0.4f %0.4f %0.4f %0.4f\n", static_cast<double>(v[0]), static_cast<double>(v[1]), static_cast<double>(v[2]), static_cast<double>(v[3]))
```

<a id="sym-2082166"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_common_4.h, строка 402 · function

```
ASTCENC_SIMD_INLINE void print(vmask4 a)
```

AST · строки 402–405

```
404 Вызывает print(select(vint4(0), vint4(1), a))
```

<a id="sym-2082167"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 55 · prototype

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082168"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 63 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(const float * p)
```

AST · строки 63–66

```
65 Записывает в m значение vld1q_f32(p)
```

<a id="sym-2082169"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 73 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a)
```

AST · строки 73–76

```
75 Записывает в m значение vdupq_n_f32(a)
```

<a id="sym-2082170"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 83 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a,float b,float c,float d)
```

AST · строки 83–87

```
85 Объявляет — float v[4] { a, b, c, d };
86 Записывает в m значение vld1q_f32(v)
```

<a id="sym-2082171"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 92 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float32x4_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в m значение a
```

<a id="sym-2082172"></a>

## vfloat4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 100 · function

```
ASTCENC_SIMD_INLINE float vfloat4::lane() const
```

Возвращает результат vgetq_lane_f32 с аргументами m, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает vgetq_lane_f32(m, l)
```

<a id="sym-2082173"></a>

## vfloat4::set_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 108 · function

```
ASTCENC_SIMD_INLINE void vfloat4::set_lane(float a)
```

AST · строки 108–111

```
110 Записывает в m значение vsetq_lane_f32(a, m, l)
```

<a id="sym-2082174"></a>

## vfloat4::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 116 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::zero()
```

Возвращает результат vfloat4 с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает vfloat4(0.0f)
```

<a id="sym-2082175"></a>

## vfloat4::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 124 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::load1(const float * p)
```

AST · строки 124–127

```
126 Возвращает vfloat4(vld1q_dup_f32(p))
```

<a id="sym-2082176"></a>

## vfloat4::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 132 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::loada(const float * p)
```

AST · строки 132–135

```
134 Возвращает vfloat4(vld1q_f32(p))
```

<a id="sym-2082177"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 140 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 140–143

```
142 Возвращает vfloat4(lane<l0>(), lane<l1>(), 0.0f, 0.0f)
```

<a id="sym-2082178"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 148 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 148–151

```
150 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), 0.0f)
```

<a id="sym-2082179"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 156 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 156–159

```
158 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), lane<l3>())
```

<a id="sym-2082180"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 179 · prototype

```
ASTCENC_SIMD_INLINE vint4::vint4()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082181"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 187 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const int * p)
```

AST · строки 187–190

```
189 Записывает в m значение vld1q_s32(p)
```

<a id="sym-2082182"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 195 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const uint8_t * p)
```

AST · строки 195–206

```
197 Ветка препроцессора — #if ASTCENC_SVE == 0
199   Объявляет — uint32x2_t t8 = vld1_dup_u32(reinterpret_cast<const uint32_t*>(p));
200   Объявляет — uint16x4_t t16 = vget_low_u16(vmovl_u8(vreinterpret_u8_u32(t8)));
201   Записывает в m значение vreinterpretq_s32_u32(vmovl_u16(t16))
202   Ветка препроцессора — #else
203     Объявляет — svint32_t data = svld1ub_s32(svptrue_pat_b32(SV_VL4), p);
204     Записывает в m значение svget_neonq(data)
```

<a id="sym-2082183"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 213 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a)
```

AST · строки 213–216

```
215 Записывает в m значение vdupq_n_s32(a)
```

<a id="sym-2082184"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 223 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a,int b,int c,int d)
```

AST · строки 223–227

```
225 Объявляет — int v[4] { a, b, c, d };
226 Записывает в m значение vld1q_s32(v)
```

<a id="sym-2082185"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 232 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int32x4_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в m значение a
```

<a id="sym-2082186"></a>

## vint4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 240 · function

```
ASTCENC_SIMD_INLINE int vint4::lane() const
```

Возвращает результат vgetq_lane_s32 с аргументами m, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает vgetq_lane_s32(m, l)
```

<a id="sym-2082187"></a>

## vint4::set_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 248 · function

```
ASTCENC_SIMD_INLINE void vint4::set_lane(int a)
```

AST · строки 248–251

```
250 Записывает в m значение vsetq_lane_s32(a, m, l)
```

<a id="sym-2082188"></a>

## vint4::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 256 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::zero()
```

Возвращает результат vint4 с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает vint4(0)
```

<a id="sym-2082189"></a>

## vint4::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 264 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load1(const int * p)
```

Возвращает результат vint4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает vint4(*p)
```

<a id="sym-2082190"></a>

## vint4::load

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 272 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load(const uint8_t * p)
```

AST · строки 272–277

```
274 Объявляет — vint4 data;
275 Вызывает std::memcpy(&data.m, p, 4 * sizeof(int))
276 Возвращает data
```

<a id="sym-2082191"></a>

## vint4::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 282 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::loada(const int * p)
```

Возвращает результат vint4 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает vint4(p)
```

<a id="sym-2082192"></a>

## vint4::lane_id

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 290 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::lane_id()
```

AST · строки 290–294

```
292 Объявляет — alignas(16) static const int data[4] { 0, 1, 2, 3 };
293 Возвращает vint4(vld1q_s32(data))
```

<a id="sym-2082193"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 314 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(uint32x4_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–317

```
316 Записывает в m значение a
```

<a id="sym-2082194"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 323 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(int32x4_t a)
```

AST · строки 323–326

```
325 Записывает в m значение vreinterpretq_u32_s32(a)
```

<a id="sym-2082195"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 332 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a)
```

AST · строки 332–335

```
334 Записывает в m значение vreinterpretq_u32_s32(vdupq_n_s32(a == true ? -1 : 0))
```

<a id="sym-2082196"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 342 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a,bool b,bool c,bool d)
```

AST · строки 342–353

```
344 Объявляет — int v[4] { a == true ? -1 : 0, b == true ? -1 : 0, c == true ? -1 : 0, d == true ? -1 : 0 };
351 Объявляет — int32x4_t ms = vld1q_s32(v);
352 Записывает в m значение vreinterpretq_u32_s32(ms)
```

<a id="sym-2082197"></a>

## vmask4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 358 · function

```
ASTCENC_SIMD_INLINE bool vmask4::lane() const
```

AST · строки 358–361

```
360 Возвращает vgetq_lane_u32(m, l) != 0
```

<a id="sym-2082198"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 376 · function

```
ASTCENC_SIMD_INLINE vmask4 operator |(vmask4 a,vmask4 b)
```

AST · строки 376–379

```
378 Возвращает vmask4(vorrq_u32(a.m, b.m))
```

<a id="sym-2082199"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 384 · function

```
ASTCENC_SIMD_INLINE vmask4 operator &(vmask4 a,vmask4 b)
```

AST · строки 384–387

```
386 Возвращает vmask4(vandq_u32(a.m, b.m))
```

<a id="sym-2082200"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 392 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ^(vmask4 a,vmask4 b)
```

AST · строки 392–395

```
394 Возвращает vmask4(veorq_u32(a.m, b.m))
```

<a id="sym-2082201"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 400 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ~(vmask4 a)
```

AST · строки 400–403

```
402 Возвращает vmask4(vmvnq_u32(a.m))
```

<a id="sym-2082202"></a>

## mask

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 410 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask4 a)
```

AST · строки 410–417

```
412 Объявляет — static const int shifta[4] { 0, 1, 2, 3 };
413 Объявляет — static const int32x4_t shift = vld1q_s32(shifta);
415 Объявляет — uint32x4_t tmp = vshrq_n_u32(a.m, 31);
416 Возвращает vaddvq_u32(vshlq_u32(tmp, shift))
```

<a id="sym-2082203"></a>

## any

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 422 · function

```
ASTCENC_SIMD_INLINE bool any(vmask4 a)
```

AST · строки 422–425

```
424 Возвращает vmaxvq_u32(a.m) != 0
```

<a id="sym-2082204"></a>

## all

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 430 · function

```
ASTCENC_SIMD_INLINE bool all(vmask4 a)
```

AST · строки 430–433

```
432 Возвращает vminvq_u32(a.m) != 0
```

<a id="sym-2082205"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 442 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,vint4 b)
```

AST · строки 442–445

```
444 Возвращает vint4(vaddq_s32(a.m, b.m))
```

<a id="sym-2082206"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 450 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,vint4 b)
```

AST · строки 450–453

```
452 Возвращает vint4(vsubq_s32(a.m, b.m))
```

<a id="sym-2082207"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 458 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,vint4 b)
```

AST · строки 458–461

```
460 Возвращает vint4(vmulq_s32(a.m, b.m))
```

<a id="sym-2082208"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 466 · function

```
ASTCENC_SIMD_INLINE vint4 operator ~(vint4 a)
```

AST · строки 466–469

```
468 Возвращает vint4(vmvnq_s32(a.m))
```

<a id="sym-2082209"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 474 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,vint4 b)
```

AST · строки 474–477

```
476 Возвращает vint4(vorrq_s32(a.m, b.m))
```

<a id="sym-2082210"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 482 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,vint4 b)
```

AST · строки 482–485

```
484 Возвращает vint4(vandq_s32(a.m, b.m))
```

<a id="sym-2082211"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 490 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,vint4 b)
```

AST · строки 490–493

```
492 Возвращает vint4(veorq_s32(a.m, b.m))
```

<a id="sym-2082212"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 498 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vint4 a,vint4 b)
```

AST · строки 498–501

```
500 Возвращает vmask4(vceqq_s32(a.m, b.m))
```

<a id="sym-2082213"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 506 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vint4 a,vint4 b)
```

AST · строки 506–509

```
508 Возвращает ~vmask4(vceqq_s32(a.m, b.m))
```

<a id="sym-2082214"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 514 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vint4 a,vint4 b)
```

AST · строки 514–517

```
516 Возвращает vmask4(vcltq_s32(a.m, b.m))
```

<a id="sym-2082215"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 522 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vint4 a,vint4 b)
```

AST · строки 522–525

```
524 Возвращает vmask4(vcgtq_s32(a.m, b.m))
```

<a id="sym-2082216"></a>

## lsl

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 530 · function

```
ASTCENC_SIMD_INLINE vint4 lsl(vint4 a)
```

AST · строки 530–533

```
532 Возвращает vint4(vshlq_s32(a.m, vdupq_n_s32(s)))
```

<a id="sym-2082217"></a>

## lsr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 538 · function

```
ASTCENC_SIMD_INLINE vint4 lsr(vint4 a)
```

AST · строки 538–543

```
540 Объявляет — uint32x4_t ua = vreinterpretq_u32_s32(a.m);
541 Записывает в ua значение vshlq_u32(ua, vdupq_n_s32(-s))
542 Возвращает vint4(vreinterpretq_s32_u32(ua))
```

<a id="sym-2082218"></a>

## asr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 548 · function

```
ASTCENC_SIMD_INLINE vint4 asr(vint4 a)
```

AST · строки 548–551

```
550 Возвращает vint4(vshlq_s32(a.m, vdupq_n_s32(-s)))
```

<a id="sym-2082219"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 556 · function

```
ASTCENC_SIMD_INLINE vint4 min(vint4 a,vint4 b)
```

AST · строки 556–559

```
558 Возвращает vint4(vminq_s32(a.m, b.m))
```

<a id="sym-2082220"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 564 · function

```
ASTCENC_SIMD_INLINE vint4 max(vint4 a,vint4 b)
```

AST · строки 564–567

```
566 Возвращает vint4(vmaxq_s32(a.m, b.m))
```

<a id="sym-2082221"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 572 · function

```
ASTCENC_SIMD_INLINE vint4 hmin(vint4 a)
```

AST · строки 572–575

```
574 Возвращает vint4(vminvq_s32(a.m))
```

<a id="sym-2082222"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 580 · function

```
ASTCENC_SIMD_INLINE vint4 hmax(vint4 a)
```

AST · строки 580–583

```
582 Возвращает vint4(vmaxvq_s32(a.m))
```

<a id="sym-2082223"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 588 · function

```
ASTCENC_SIMD_INLINE void storea(vint4 a,int * p)
```

Передаёт управление vst1q_s32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 588–591

```
590 Вызывает vst1q_s32(p, a.m)
```

<a id="sym-2082224"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 596 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,int * p)
```

Передаёт управление vst1q_s32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 596–599

```
598 Вызывает vst1q_s32(p, a.m)
```

<a id="sym-2082225"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 604 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,uint8_t * p)
```

AST · строки 604–607

```
606 Вызывает std::memcpy(p, &a.m, sizeof(int) * 4)
```

<a id="sym-2082226"></a>

## store_nbytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 612 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint4 a,uint8_t * p)
```

AST · строки 612–615

```
614 Вызывает vst1q_lane_s32(reinterpret_cast<int32_t*>(p), a.m, 0)
```

<a id="sym-2082227"></a>

## pack_and_store_low_bytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 620 · function

```
ASTCENC_SIMD_INLINE void pack_and_store_low_bytes(vint4 a,uint8_t * data)
```

AST · строки 620–629

```
622 Объявляет — alignas(16) uint8_t shuf[16] { 0, 4, 8, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
625 Объявляет — uint8x16_t idx = vld1q_u8(shuf);
626 Объявляет — int8x16_t av = vreinterpretq_s8_s32(a.m);
627 Записывает в a значение vint4(vreinterpretq_s32_s8(vqtbl1q_s8(av, idx)))
628 Вызывает store_nbytes(a, data)
```

<a id="sym-2082228"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 634 · function

```
ASTCENC_SIMD_INLINE vint4 select(vint4 a,vint4 b,vmask4 cond)
```

AST · строки 634–637

```
636 Возвращает vint4(vbslq_s32(cond.m, b.m, a.m))
```

<a id="sym-2082229"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 646 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,vfloat4 b)
```

AST · строки 646–649

```
648 Возвращает vfloat4(vaddq_f32(a.m, b.m))
```

<a id="sym-2082230"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 654 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,vfloat4 b)
```

AST · строки 654–657

```
656 Возвращает vfloat4(vsubq_f32(a.m, b.m))
```

<a id="sym-2082231"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 662 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,vfloat4 b)
```

AST · строки 662–665

```
664 Возвращает vfloat4(vmulq_f32(a.m, b.m))
```

<a id="sym-2082232"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 670 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,vfloat4 b)
```

AST · строки 670–673

```
672 Возвращает vfloat4(vdivq_f32(a.m, b.m))
```

<a id="sym-2082233"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 678 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vfloat4 a,vfloat4 b)
```

AST · строки 678–681

```
680 Возвращает vmask4(vceqq_f32(a.m, b.m))
```

<a id="sym-2082234"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 686 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vfloat4 a,vfloat4 b)
```

AST · строки 686–689

```
688 Возвращает vmask4(vmvnq_u32(vceqq_f32(a.m, b.m)))
```

<a id="sym-2082235"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 694 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vfloat4 a,vfloat4 b)
```

AST · строки 694–697

```
696 Возвращает vmask4(vcltq_f32(a.m, b.m))
```

<a id="sym-2082236"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 702 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vfloat4 a,vfloat4 b)
```

AST · строки 702–705

```
704 Возвращает vmask4(vcgtq_f32(a.m, b.m))
```

<a id="sym-2082237"></a>

## operator <=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 710 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <=(vfloat4 a,vfloat4 b)
```

AST · строки 710–713

```
712 Возвращает vmask4(vcleq_f32(a.m, b.m))
```

<a id="sym-2082238"></a>

## operator >=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 718 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >=(vfloat4 a,vfloat4 b)
```

AST · строки 718–721

```
720 Возвращает vmask4(vcgeq_f32(a.m, b.m))
```

<a id="sym-2082239"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 728 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,vfloat4 b)
```

AST · строки 728–732

```
731 Возвращает vfloat4(vminnmq_f32(a.m, b.m))
```

<a id="sym-2082240"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 739 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,vfloat4 b)
```

AST · строки 739–743

```
742 Возвращает vfloat4(vmaxnmq_f32(a.m, b.m))
```

<a id="sym-2082241"></a>

## abs

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 748 · function

```
ASTCENC_SIMD_INLINE vfloat4 abs(vfloat4 a)
```

AST · строки 748–753

```
750 Объявляет — float32x4_t zero = vdupq_n_f32(0.0f);
751 Объявляет — float32x4_t inv = vsubq_f32(zero, a.m);
752 Возвращает vfloat4(vmaxq_f32(a.m, inv))
```

<a id="sym-2082242"></a>

## round

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 758 · function

```
ASTCENC_SIMD_INLINE vfloat4 round(vfloat4 a)
```

AST · строки 758–761

```
760 Возвращает vfloat4(vrndnq_f32(a.m))
```

<a id="sym-2082243"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 766 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmin(vfloat4 a)
```

AST · строки 766–769

```
768 Возвращает vfloat4(vminvq_f32(a.m))
```

<a id="sym-2082244"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 774 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmax(vfloat4 a)
```

AST · строки 774–777

```
776 Возвращает vfloat4(vmaxvq_f32(a.m))
```

<a id="sym-2082245"></a>

## hadd_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 782 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat4 a)
```

AST · строки 782–788

```
786 Объявляет — float32x2_t t = vadd_f32(vget_high_f32(a.m), vget_low_f32(a.m));
787 Возвращает vget_lane_f32(vpadd_f32(t, t), 0)
```

<a id="sym-2082246"></a>

## sqrt

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 793 · function

```
ASTCENC_SIMD_INLINE vfloat4 sqrt(vfloat4 a)
```

AST · строки 793–796

```
795 Возвращает vfloat4(vsqrtq_f32(a.m))
```

<a id="sym-2082247"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 801 · function

```
ASTCENC_SIMD_INLINE vfloat4 select(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 801–804

```
803 Возвращает vfloat4(vbslq_f32(cond.m, b.m, a.m))
```

<a id="sym-2082248"></a>

## gatherf

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 809 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf(const float * base,vint4 indices)
```

AST · строки 809–825

```
811 Ветка препроцессора — #if ASTCENC_SVE == 0
812   Объявляет — alignas(16) int idx[4];
813   Вызывает storea(indices, idx)
814   Объявляет — alignas(16) float vals[4];
815   Записывает в vals[0] значение base[idx[0]]
816   Записывает в vals[1] значение base[idx[1]]
817   Записывает в vals[2] значение base[idx[2]]
818   Записывает в vals[3] значение base[idx[3]]
819   Возвращает vfloat4(vals)
820   Ветка препроцессора — #else
821     Объявляет — svint32_t offsets = svset_neonq_s32(svundef_s32(), indices.m);
822     Объявляет — svfloat32_t data = svld1_gather_s32index_f32(svptrue_pat_b32(SV_VL4), base, offsets);
823     Возвращает vfloat4(svget_neonq_f32(data))
```

<a id="sym-2082249"></a>

## gatherf_byte_inds

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 831 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf_byte_inds(const float * base,const uint8_t * indices)
```

AST · строки 831–845

```
833 Ветка препроцессора — #if ASTCENC_SVE == 0
834   Объявляет — alignas(16) float vals[4];
835   Записывает в vals[0] значение base[indices[0]]
836   Записывает в vals[1] значение base[indices[1]]
837   Записывает в vals[2] значение base[indices[2]]
838   Записывает в vals[3] значение base[indices[3]]
839   Возвращает vfloat4(vals)
840   Ветка препроцессора — #else
841     Объявляет — svint32_t offsets = svld1ub_s32(svptrue_pat_b32(SV_VL4), indices);
842     Объявляет — svfloat32_t data = svld1_gather_s32index_f32(svptrue_pat_b32(SV_VL4), base, offsets);
843     Возвращает vfloat4(svget_neonq_f32(data))
```

<a id="sym-2082250"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 849 · function

```
ASTCENC_SIMD_INLINE void store(vfloat4 a,float * p)
```

Передаёт управление vst1q_f32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 849–852

```
851 Вызывает vst1q_f32(p, a.m)
```

<a id="sym-2082251"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 857 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat4 a,float * p)
```

Передаёт управление vst1q_f32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 857–860

```
859 Вызывает vst1q_f32(p, a.m)
```

<a id="sym-2082252"></a>

## float_to_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 865 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int(vfloat4 a)
```

AST · строки 865–868

```
867 Возвращает vint4(vcvtq_s32_f32(a.m))
```

<a id="sym-2082253"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 873 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int_rtn(vfloat4 a)
```

AST · строки 873–877

```
875 Записывает в a значение a + vfloat4(0.5f)
876 Возвращает vint4(vcvtq_s32_f32(a.m))
```

<a id="sym-2082254"></a>

## int_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 882 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_to_float(vint4 a)
```

AST · строки 882–885

```
884 Возвращает vfloat4(vcvtq_f32_s32(a.m))
```

<a id="sym-2082255"></a>

## float_to_float16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 890 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_float16(vfloat4 a)
```

AST · строки 890–899

```
893 Объявляет — float16x4_t f16 = vcvt_f16_f32(a.m);
896 Объявляет — uint16x4_t u16 = vreinterpret_u16_f16(f16);
897 Объявляет — uint32x4_t u32 = vmovl_u16(u16);
898 Возвращает vint4(vreinterpretq_s32_u32(u32))
```

<a id="sym-2082256"></a>

## float_to_float16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 904 · function

```
uint16_t float_to_float16(float a)
```

AST · строки 904–908

```
906 Объявляет — vfloat4 av(a);
907 Возвращает static_cast<uint16_t>(float_to_float16(av).lane<0>())
```

<a id="sym-2082257"></a>

## float16_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 913 · function

```
ASTCENC_SIMD_INLINE vfloat4 float16_to_float(vint4 a)
```

AST · строки 913–922

```
916 Объявляет — uint32x4_t u32 = vreinterpretq_u32_s32(a.m);
917 Объявляет — uint16x4_t u16 = vmovn_u32(u32);
918 Объявляет — float16x4_t f16 = vreinterpret_f16_u16(u16);
921 Возвращает vfloat4(vcvt_f32_f16(f16))
```

<a id="sym-2082258"></a>

## float16_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 927 · function

```
ASTCENC_SIMD_INLINE float float16_to_float(uint16_t a)
```

AST · строки 927–931

```
929 Объявляет — vint4 av(a);
930 Возвращает float16_to_float(av).lane<0>()
```

<a id="sym-2082259"></a>

## float_as_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 940 · function

```
ASTCENC_SIMD_INLINE vint4 float_as_int(vfloat4 a)
```

AST · строки 940–943

```
942 Возвращает vint4(vreinterpretq_s32_f32(a.m))
```

<a id="sym-2082260"></a>

## int_as_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 952 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_as_float(vint4 v)
```

AST · строки 952–955

```
954 Возвращает vfloat4(vreinterpretq_f32_s32(v.m))
```

<a id="sym-2082261"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 981 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_16x8 & table,const uint8_t * data)
```

AST · строки 981–986

```
985 Записывает в table.t0 значение vld1q_u8(data)
```

<a id="sym-2082262"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 991 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_32x8 & table,const uint8_t * data)
```

AST · строки 991–999

```
995 Записывает в table.t01 значение uint8x16x2_t { vld1q_u8(data), vld1q_u8(data + 16) }
```

<a id="sym-2082263"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1004 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_64x8 & table,const uint8_t * data)
```

AST · строки 1004–1014

```
1008 Записывает в table.t0123 значение uint8x16x4_t { vld1q_u8(data), vld1q_u8(data + 16), vld1q_u8(data + 32), vld1q_u8(data + 48) }
```

<a id="sym-2082264"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1019 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_16x8 & tbl,vint4 idx)
```

AST · строки 1019–1028

```
1024 Объявляет — int32x4_t idx_masked = vorrq_s32(idx.m, vdupq_n_s32(0xFFFFFF00));
1025 Объявляет — uint8x16_t idx_bytes = vreinterpretq_u8_s32(idx_masked);
1027 Возвращает vint4(vreinterpretq_s32_u8(vqtbl1q_u8(tbl.t0, idx_bytes)))
```

<a id="sym-2082265"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1033 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_32x8 & tbl,vint4 idx)
```

AST · строки 1033–1042

```
1038 Объявляет — int32x4_t idx_masked = vorrq_s32(idx.m, vdupq_n_s32(0xFFFFFF00));
1039 Объявляет — uint8x16_t idx_bytes = vreinterpretq_u8_s32(idx_masked);
1041 Возвращает vint4(vreinterpretq_s32_u8(vqtbl2q_u8(tbl.t01, idx_bytes)))
```

<a id="sym-2082266"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1047 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_64x8 & tbl,vint4 idx)
```

AST · строки 1047–1056

```
1052 Объявляет — int32x4_t idx_masked = vorrq_s32(idx.m, vdupq_n_s32(0xFFFFFF00));
1053 Объявляет — uint8x16_t idx_bytes = vreinterpretq_u8_s32(idx_masked);
1055 Возвращает vint4(vreinterpretq_s32_u8(vqtbl4q_u8(tbl.t0123, idx_bytes)))
```

<a id="sym-2082267"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1066 · function

```
ASTCENC_SIMD_INLINE vint4 interleave_rgba8(vint4 r,vint4 g,vint4 b,vint4 a)
```

AST · строки 1066–1069

```
1068 Возвращает r + lsl<8>(g) + lsl<16>(b) + lsl<24>(a)
```

<a id="sym-2082268"></a>

## store_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1074 · function

```
ASTCENC_SIMD_INLINE void store_lane(uint8_t * base,int data)
```

AST · строки 1074–1077

```
1076 Вызывает std::memcpy(base, &data, sizeof(int))
```

<a id="sym-2082269"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1084 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(uint8_t * base,vint4 data,vmask4 mask)
```

AST · строки 1084–1105

```
1086 Если (mask.lane<3>())
1088   Вызывает store(data, base)
1090 Иначе
1090   Если (mask.lane<2>() != 0.0f)
1092     Вызывает store_lane(base + 0, data.lane<0>())
1093     Вызывает store_lane(base + 4, data.lane<1>())
1094     Вызывает store_lane(base + 8, data.lane<2>())
1096   Иначе
1096     Если (mask.lane<1>() != 0.0f)
1098       Вызывает store_lane(base + 0, data.lane<0>())
1099       Вызывает store_lane(base + 4, data.lane<1>())
1101     Иначе
1101       Если (mask.lane<0>() != 0.0f)
1103         Вызывает store_lane(base + 0, data.lane<0>())
```

<a id="sym-2082270"></a>

## popcount

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_neon_4.h, строка 1116 · function

```
ASTCENC_SIMD_INLINE int popcount(uint64_t v)
```

AST · строки 1116–1119

```
1118 Возвращает static_cast<int>(vaddlv_u8(vcnt_u8(vcreate_u8(v))))
```

<a id="sym-2082271"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 60 · prototype

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082272"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 68 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(const float * p)
```

AST · строки 68–74

```
70 Записывает в m[0] значение p[0]
71 Записывает в m[1] значение p[1]
72 Записывает в m[2] значение p[2]
73 Записывает в m[3] значение p[3]
```

<a id="sym-2082273"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 81 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a)
```

AST · строки 81–87

```
83 Записывает в m[0] значение a
84 Записывает в m[1] значение a
85 Записывает в m[2] значение a
86 Записывает в m[3] значение a
```

<a id="sym-2082274"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 94 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a,float b,float c,float d)
```

AST · строки 94–100

```
96 Записывает в m[0] значение a
97 Записывает в m[1] значение b
98 Записывает в m[2] значение c
99 Записывает в m[3] значение d
```

<a id="sym-2082275"></a>

## vfloat4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 105 · function

```
ASTCENC_SIMD_INLINE float vfloat4::lane() const
```

Возвращает результат индексирования m значением l. Проверка допустимости индекса внутри оператора [] зависит от типа m.

AST · строки 105–108

```
107 Возвращает m[l]
```

<a id="sym-2082276"></a>

## vfloat4::set_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 113 · function

```
ASTCENC_SIMD_INLINE void vfloat4::set_lane(float a)
```

AST · строки 113–116

```
115 Записывает в m[l] значение a
```

<a id="sym-2082277"></a>

## vfloat4::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 121 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::zero()
```

Возвращает результат vfloat4 с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает vfloat4(0.0f)
```

<a id="sym-2082278"></a>

## vfloat4::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 129 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::load1(const float * p)
```

Возвращает результат vfloat4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает vfloat4(*p)
```

<a id="sym-2082279"></a>

## vfloat4::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 137 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::loada(const float * p)
```

Возвращает результат vfloat4 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает vfloat4(p)
```

<a id="sym-2082280"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 145 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 145–148

```
147 Возвращает vfloat4(lane<l0>(), lane<l1>(), 0.0f, 0.0f)
```

<a id="sym-2082281"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 153 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 153–156

```
155 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), 0.0f)
```

<a id="sym-2082282"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 161 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 161–164

```
163 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), lane<l3>())
```

<a id="sym-2082283"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 184 · prototype

```
ASTCENC_SIMD_INLINE vint4::vint4()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082284"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 192 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const int * p)
```

AST · строки 192–198

```
194 Записывает в m[0] значение p[0]
195 Записывает в m[1] значение p[1]
196 Записывает в m[2] значение p[2]
197 Записывает в m[3] значение p[3]
```

<a id="sym-2082285"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 203 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const uint8_t * p)
```

AST · строки 203–209

```
205 Записывает в m[0] значение p[0]
206 Записывает в m[1] значение p[1]
207 Записывает в m[2] значение p[2]
208 Записывает в m[3] значение p[3]
```

<a id="sym-2082286"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 216 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a,int b,int c,int d)
```

AST · строки 216–222

```
218 Записывает в m[0] значение a
219 Записывает в m[1] значение b
220 Записывает в m[2] значение c
221 Записывает в m[3] значение d
```

<a id="sym-2082287"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 230 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a)
```

AST · строки 230–236

```
232 Записывает в m[0] значение a
233 Записывает в m[1] значение a
234 Записывает в m[2] значение a
235 Записывает в m[3] значение a
```

<a id="sym-2082288"></a>

## vint4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 241 · function

```
ASTCENC_SIMD_INLINE int vint4::lane() const
```

Возвращает результат индексирования m значением l. Проверка допустимости индекса внутри оператора [] зависит от типа m.

AST · строки 241–244

```
243 Возвращает m[l]
```

<a id="sym-2082289"></a>

## vint4::set_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 249 · function

```
ASTCENC_SIMD_INLINE void vint4::set_lane(int a)
```

AST · строки 249–252

```
251 Записывает в m[l] значение a
```

<a id="sym-2082290"></a>

## vint4::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 257 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::zero()
```

Возвращает результат vint4 с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает vint4(0)
```

<a id="sym-2082291"></a>

## vint4::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 265 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load1(const int * p)
```

Возвращает результат vint4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает vint4(*p)
```

<a id="sym-2082292"></a>

## vint4::load

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 273 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load(const uint8_t * p)
```

AST · строки 273–278

```
275 Объявляет — vint4 data;
276 Вызывает std::memcpy(&data.m, p, 4 * sizeof(int))
277 Возвращает data
```

<a id="sym-2082293"></a>

## vint4::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 283 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::loada(const int * p)
```

Возвращает результат vint4 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает vint4(p)
```

<a id="sym-2082294"></a>

## vint4::lane_id

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 291 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::lane_id()
```

Возвращает результат vint4 с аргументами 0, 1, 2, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает vint4(0, 1, 2, 3)
```

<a id="sym-2082295"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 314 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(int * p)
```

AST · строки 314–320

```
316 Записывает в m[0] значение p[0]
317 Записывает в m[1] значение p[1]
318 Записывает в m[2] значение p[2]
319 Записывает в m[3] значение p[3]
```

<a id="sym-2082296"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 325 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a)
```

AST · строки 325–331

```
327 Записывает в m[0] значение a == false ? 0 : -1
328 Записывает в m[1] значение a == false ? 0 : -1
329 Записывает в m[2] значение a == false ? 0 : -1
330 Записывает в m[3] значение a == false ? 0 : -1
```

<a id="sym-2082297"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 338 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a,bool b,bool c,bool d)
```

AST · строки 338–344

```
340 Записывает в m[0] значение a == false ? 0 : -1
341 Записывает в m[1] значение b == false ? 0 : -1
342 Записывает в m[2] значение c == false ? 0 : -1
343 Записывает в m[3] значение d == false ? 0 : -1
```

<a id="sym-2082298"></a>

## vmask4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 349 · function

```
ASTCENC_SIMD_INLINE bool vmask4::lane() const
```

AST · строки 349–352

```
351 Возвращает m[l] != 0
```

<a id="sym-2082299"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 367 · function

```
ASTCENC_SIMD_INLINE vmask4 operator |(vmask4 a,vmask4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–373

```
369 Возвращает vmask4(a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3])
```

<a id="sym-2082300"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 378 · function

```
ASTCENC_SIMD_INLINE vmask4 operator &(vmask4 a,vmask4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–384

```
380 Возвращает vmask4(a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3])
```

<a id="sym-2082301"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 389 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ^(vmask4 a,vmask4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–395

```
391 Возвращает vmask4(a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3])
```

<a id="sym-2082302"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 400 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ~(vmask4 a)
```

Возвращает результат vmask4 с аргументами ~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–406

```
402 Возвращает vmask4(~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3])
```

<a id="sym-2082303"></a>

## mask

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 413 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask4 a)
```

AST · строки 413–419

```
415 Возвращает ((a.m[0] >> 31) & 0x1) | ((a.m[1] >> 30) & 0x2) | ((a.m[2] >> 29) & 0x4) | ((a.m[3] >> 28) & 0x8)
```

<a id="sym-2082304"></a>

## any

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 424 · function

```
ASTCENC_SIMD_INLINE bool any(vmask4 a)
```

AST · строки 424–427

```
426 Возвращает mask(a) != 0
```

<a id="sym-2082305"></a>

## all

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 432 · function

```
ASTCENC_SIMD_INLINE bool all(vmask4 a)
```

AST · строки 432–435

```
434 Возвращает mask(a) == 0xF
```

<a id="sym-2082306"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 444 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–450

```
446 Возвращает vint4(a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3])
```

<a id="sym-2082307"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 455 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–461

```
457 Возвращает vint4(a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3])
```

<a id="sym-2082308"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 466 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–472

```
468 Возвращает vint4(a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3])
```

<a id="sym-2082309"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 477 · function

```
ASTCENC_SIMD_INLINE vint4 operator ~(vint4 a)
```

Возвращает результат vint4 с аргументами ~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–483

```
479 Возвращает vint4(~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3])
```

<a id="sym-2082310"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 488 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–494

```
490 Возвращает vint4(a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3])
```

<a id="sym-2082311"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 499 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–505

```
501 Возвращает vint4(a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3])
```

<a id="sym-2082312"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 510 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–516

```
512 Возвращает vint4(a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3])
```

<a id="sym-2082313"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 521 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–527

```
523 Возвращает vmask4(a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3])
```

<a id="sym-2082314"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 532 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–538

```
534 Возвращает vmask4(a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3])
```

<a id="sym-2082315"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 543 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–549

```
545 Возвращает vmask4(a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3])
```

<a id="sym-2082316"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 554 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–560

```
556 Возвращает vmask4(a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3])
```

<a id="sym-2082317"></a>

## lsl

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 565 · function

```
ASTCENC_SIMD_INLINE vint4 lsl(vint4 a)
```

AST · строки 565–577

```
568 Объявляет — unsigned int as0 = static_cast<unsigned int>(a.m[0]) << s;
569 Объявляет — unsigned int as1 = static_cast<unsigned int>(a.m[1]) << s;
570 Объявляет — unsigned int as2 = static_cast<unsigned int>(a.m[2]) << s;
571 Объявляет — unsigned int as3 = static_cast<unsigned int>(a.m[3]) << s;
573 Возвращает vint4(static_cast<int>(as0), static_cast<int>(as1), static_cast<int>(as2), static_cast<int>(as3))
```

<a id="sym-2082318"></a>

## lsr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 582 · function

```
ASTCENC_SIMD_INLINE vint4 lsr(vint4 a)
```

AST · строки 582–594

```
585 Объявляет — unsigned int as0 = static_cast<unsigned int>(a.m[0]) >> s;
586 Объявляет — unsigned int as1 = static_cast<unsigned int>(a.m[1]) >> s;
587 Объявляет — unsigned int as2 = static_cast<unsigned int>(a.m[2]) >> s;
588 Объявляет — unsigned int as3 = static_cast<unsigned int>(a.m[3]) >> s;
590 Возвращает vint4(static_cast<int>(as0), static_cast<int>(as1), static_cast<int>(as2), static_cast<int>(as3))
```

<a id="sym-2082319"></a>

## asr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 599 · function

```
ASTCENC_SIMD_INLINE vint4 asr(vint4 a)
```

Возвращает результат vint4 с аргументами a.m[0] >> s, a.m[1] >> s, a.m[2] >> s, a.m[3] >> s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–605

```
601 Возвращает vint4(a.m[0] >> s, a.m[1] >> s, a.m[2] >> s, a.m[3] >> s)
```

<a id="sym-2082320"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 610 · function

```
ASTCENC_SIMD_INLINE vint4 min(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–616

```
612 Возвращает vint4(a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2082321"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 621 · function

```
ASTCENC_SIMD_INLINE vint4 max(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–627

```
623 Возвращает vint4(a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2082322"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 632 · function

```
ASTCENC_SIMD_INLINE vint4 hmin(vint4 a)
```

AST · строки 632–637

```
634 Объявляет — int b = std::min(a.m[0], a.m[1]);
635 Объявляет — int c = std::min(a.m[2], a.m[3]);
636 Возвращает vint4(std::min(b, c))
```

<a id="sym-2082323"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 642 · function

```
ASTCENC_SIMD_INLINE vint4 hmax(vint4 a)
```

AST · строки 642–647

```
644 Объявляет — int b = std::max(a.m[0], a.m[1]);
645 Объявляет — int c = std::max(a.m[2], a.m[3]);
646 Возвращает vint4(std::max(b, c))
```

<a id="sym-2082324"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 652 · function

```
ASTCENC_SIMD_INLINE void storea(vint4 a,int * p)
```

AST · строки 652–658

```
654 Записывает в p[0] значение a.m[0]
655 Записывает в p[1] значение a.m[1]
656 Записывает в p[2] значение a.m[2]
657 Записывает в p[3] значение a.m[3]
```

<a id="sym-2082325"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 663 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,int * p)
```

AST · строки 663–669

```
665 Записывает в p[0] значение a.m[0]
666 Записывает в p[1] значение a.m[1]
667 Записывает в p[2] значение a.m[2]
668 Записывает в p[3] значение a.m[3]
```

<a id="sym-2082326"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 674 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,uint8_t * p)
```

AST · строки 674–677

```
676 Вызывает std::memcpy(p, a.m, sizeof(int) * 4)
```

<a id="sym-2082327"></a>

## store_nbytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 682 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint4 a,uint8_t * p)
```

AST · строки 682–685

```
684 Вызывает std::memcpy(p, a.m, sizeof(uint8_t) * 4)
```

<a id="sym-2082328"></a>

## pack_and_store_low_bytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 690 · function

```
ASTCENC_SIMD_INLINE void pack_and_store_low_bytes(vint4 a,uint8_t * p)
```

AST · строки 690–700

```
692 Объявляет — int b0 = a.m[0] & 0xFF;
693 Объявляет — int b1 = a.m[1] & 0xFF;
694 Объявляет — int b2 = a.m[2] & 0xFF;
695 Объявляет — int b3 = a.m[3] & 0xFF;
697 Объявляет — int b = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
698 Записывает в a значение vint4(b, 0, 0, 0)
699 Вызывает store_nbytes(a, p)
```

<a id="sym-2082329"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 705 · function

```
ASTCENC_SIMD_INLINE vint4 select(vint4 a,vint4 b,vmask4 cond)
```

AST · строки 705–711

```
707 Возвращает vint4((cond.m[0] & static_cast<int>(0x80000000)) ? b.m[0] : a.m[0], (cond.m[1] & static_cast<int>(0x80000000)) ? b.m[1] : a.m[1], (cond.m[2] & static_cast<int>(0x80000000)) ? b.m[2] : a.m[2], (cond.m[3] & static_cast<int>(0x80000000)) ? b.m[3] : a.m[3])
```

<a id="sym-2082330"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 720 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–726

```
722 Возвращает vfloat4(a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3])
```

<a id="sym-2082331"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 731 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–737

```
733 Возвращает vfloat4(a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3])
```

<a id="sym-2082332"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 742 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–748

```
744 Возвращает vfloat4(a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3])
```

<a id="sym-2082333"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 753 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] / b.m[0], a.m[1] / b.m[1], a.m[2] / b.m[2], a.m[3] / b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–759

```
755 Возвращает vfloat4(a.m[0] / b.m[0], a.m[1] / b.m[1], a.m[2] / b.m[2], a.m[3] / b.m[3])
```

<a id="sym-2082334"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 764 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–770

```
766 Возвращает vmask4(a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3])
```

<a id="sym-2082335"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 775 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–781

```
777 Возвращает vmask4(a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3])
```

<a id="sym-2082336"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 786 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–792

```
788 Возвращает vmask4(a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3])
```

<a id="sym-2082337"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 797 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–803

```
799 Возвращает vmask4(a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3])
```

<a id="sym-2082338"></a>

## operator <=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 808 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <=(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] <= b.m[0], a.m[1] <= b.m[1], a.m[2] <= b.m[2], a.m[3] <= b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–814

```
810 Возвращает vmask4(a.m[0] <= b.m[0], a.m[1] <= b.m[1], a.m[2] <= b.m[2], a.m[3] <= b.m[3])
```

<a id="sym-2082339"></a>

## operator >=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 819 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >=(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] >= b.m[0], a.m[1] >= b.m[1], a.m[2] >= b.m[2], a.m[3] >= b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–825

```
821 Возвращает vmask4(a.m[0] >= b.m[0], a.m[1] >= b.m[1], a.m[2] >= b.m[2], a.m[3] >= b.m[3])
```

<a id="sym-2082340"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 832 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–838

```
834 Возвращает vfloat4(a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2082341"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 845 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 845–851

```
847 Возвращает vfloat4(a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2082342"></a>

## abs

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 856 · function

```
ASTCENC_SIMD_INLINE vfloat4 abs(vfloat4 a)
```

AST · строки 856–862

```
858 Возвращает vfloat4(std::abs(a.m[0]), std::abs(a.m[1]), std::abs(a.m[2]), std::abs(a.m[3]))
```

<a id="sym-2082343"></a>

## round

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 867 · function

```
ASTCENC_SIMD_INLINE vfloat4 round(vfloat4 a)
```

AST · строки 867–874

```
869 Вызывает assert(std::fegetround() == FE_TONEAREST)
870 Возвращает vfloat4(std::nearbyint(a.m[0]), std::nearbyint(a.m[1]), std::nearbyint(a.m[2]), std::nearbyint(a.m[3]))
```

<a id="sym-2082344"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 879 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmin(vfloat4 a)
```

AST · строки 879–884

```
881 Объявляет — float tmp1 = std::min(a.m[0], a.m[1]);
882 Объявляет — float tmp2 = std::min(a.m[2], a.m[3]);
883 Возвращает vfloat4(std::min(tmp1, tmp2))
```

<a id="sym-2082345"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 889 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmax(vfloat4 a)
```

AST · строки 889–894

```
891 Объявляет — float tmp1 = std::max(a.m[0], a.m[1]);
892 Объявляет — float tmp2 = std::max(a.m[2], a.m[3]);
893 Возвращает vfloat4(std::max(tmp1, tmp2))
```

<a id="sym-2082346"></a>

## hadd_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 899 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat4 a)
```

AST · строки 899–903

```
902 Возвращает (a.m[0] + a.m[2]) + (a.m[1] + a.m[3])
```

<a id="sym-2082347"></a>

## sqrt

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 908 · function

```
ASTCENC_SIMD_INLINE vfloat4 sqrt(vfloat4 a)
```

AST · строки 908–914

```
910 Возвращает vfloat4(std::sqrt(a.m[0]), std::sqrt(a.m[1]), std::sqrt(a.m[2]), std::sqrt(a.m[3]))
```

<a id="sym-2082348"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 919 · function

```
ASTCENC_SIMD_INLINE vfloat4 select(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 919–925

```
921 Возвращает vfloat4((cond.m[0] & static_cast<int>(0x80000000)) ? b.m[0] : a.m[0], (cond.m[1] & static_cast<int>(0x80000000)) ? b.m[1] : a.m[1], (cond.m[2] & static_cast<int>(0x80000000)) ? b.m[2] : a.m[2], (cond.m[3] & static_cast<int>(0x80000000)) ? b.m[3] : a.m[3])
```

<a id="sym-2082349"></a>

## gatherf

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 930 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf(const float * base,vint4 indices)
```

Возвращает результат vfloat4 с аргументами base[indices.m[0]], base[indices.m[1]], base[indices.m[2]], base[indices.m[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–936

```
932 Возвращает vfloat4(base[indices.m[0]], base[indices.m[1]], base[indices.m[2]], base[indices.m[3]])
```

<a id="sym-2082350"></a>

## gatherf_byte_inds

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 942 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf_byte_inds(const float * base,const uint8_t * indices)
```

Возвращает результат vfloat4 с аргументами base[indices[0]], base[indices[1]], base[indices[2]], base[indices[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–948

```
944 Возвращает vfloat4(base[indices[0]], base[indices[1]], base[indices[2]], base[indices[3]])
```

<a id="sym-2082351"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 953 · function

```
ASTCENC_SIMD_INLINE void store(vfloat4 a,float * ptr)
```

AST · строки 953–959

```
955 Записывает в ptr[0] значение a.m[0]
956 Записывает в ptr[1] значение a.m[1]
957 Записывает в ptr[2] значение a.m[2]
958 Записывает в ptr[3] значение a.m[3]
```

<a id="sym-2082352"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 964 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat4 a,float * ptr)
```

AST · строки 964–970

```
966 Записывает в ptr[0] значение a.m[0]
967 Записывает в ptr[1] значение a.m[1]
968 Записывает в ptr[2] значение a.m[2]
969 Записывает в ptr[3] значение a.m[3]
```

<a id="sym-2082353"></a>

## float_to_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 975 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int(vfloat4 a)
```

AST · строки 975–981

```
977 Возвращает vint4(static_cast<int>(a.m[0]), static_cast<int>(a.m[1]), static_cast<int>(a.m[2]), static_cast<int>(a.m[3]))
```

<a id="sym-2082354"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 986 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int_rtn(vfloat4 a)
```

AST · строки 986–993

```
988 Записывает в a значение a + vfloat4(0.5f)
989 Возвращает vint4(static_cast<int>(a.m[0]), static_cast<int>(a.m[1]), static_cast<int>(a.m[2]), static_cast<int>(a.m[3]))
```

<a id="sym-2082355"></a>

## int_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 998 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_to_float(vint4 a)
```

AST · строки 998–1004

```
1000 Возвращает vfloat4(static_cast<float>(a.m[0]), static_cast<float>(a.m[1]), static_cast<float>(a.m[2]), static_cast<float>(a.m[3]))
```

<a id="sym-2082356"></a>

## float_to_float16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1009 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_float16(vfloat4 a)
```

AST · строки 1009–1016

```
1011 Возвращает vint4( float_to_sf16(a.lane<0>()), float_to_sf16(a.lane<1>()), float_to_sf16(a.lane<2>()), float_to_sf16(a.lane<3>()))
```

<a id="sym-2082357"></a>

## float_to_float16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1021 · function

```
uint16_t float_to_float16(float a)
```

Возвращает результат float_to_sf16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает float_to_sf16(a)
```

<a id="sym-2082358"></a>

## float16_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1029 · function

```
ASTCENC_SIMD_INLINE vfloat4 float16_to_float(vint4 a)
```

AST · строки 1029–1036

```
1031 Возвращает vfloat4( sf16_to_float(static_cast<uint16_t>(a.lane<0>())), sf16_to_float(static_cast<uint16_t>(a.lane<1>())), sf16_to_float(static_cast<uint16_t>(a.lane<2>())), sf16_to_float(static_cast<uint16_t>(a.lane<3>())))
```

<a id="sym-2082359"></a>

## float16_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1041 · function

```
ASTCENC_SIMD_INLINE float float16_to_float(uint16_t a)
```

Возвращает результат sf16_to_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1044

```
1043 Возвращает sf16_to_float(a)
```

<a id="sym-2082360"></a>

## float_as_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1053 · function

```
ASTCENC_SIMD_INLINE vint4 float_as_int(vfloat4 a)
```

AST · строки 1053–1058

```
1055 Объявляет — vint4 r;
1056 Вызывает std::memcpy(r.m, a.m, 4 * 4)
1057 Возвращает r
```

<a id="sym-2082361"></a>

## int_as_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1067 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_as_float(vint4 a)
```

AST · строки 1067–1072

```
1069 Объявляет — vfloat4 r;
1070 Вызывает std::memcpy(r.m, a.m, 4 * 4)
1071 Возвращает r
```

<a id="sym-2082362"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1098 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_16x8 & table,const uint8_t * data)
```

Выполняет присваивание table.data из data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1098–1103

```
1102 Записывает в table.data значение data
```

<a id="sym-2082363"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1108 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_32x8 & table,const uint8_t * data)
```

Выполняет присваивание table.data из data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1108–1113

```
1112 Записывает в table.data значение data
```

<a id="sym-2082364"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1118 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_64x8 & table,const uint8_t * data)
```

Выполняет присваивание table.data из data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1118–1123

```
1122 Записывает в table.data значение data
```

<a id="sym-2082365"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1128 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_16x8 & table,vint4 idx)
```

AST · строки 1128–1136

```
1132 Возвращает vint4(table.data[idx.lane<0>()], table.data[idx.lane<1>()], table.data[idx.lane<2>()], table.data[idx.lane<3>()])
```

<a id="sym-2082366"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1141 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_32x8 & table,vint4 idx)
```

AST · строки 1141–1149

```
1145 Возвращает vint4(table.data[idx.lane<0>()], table.data[idx.lane<1>()], table.data[idx.lane<2>()], table.data[idx.lane<3>()])
```

<a id="sym-2082367"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1154 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_64x8 & table,vint4 idx)
```

AST · строки 1154–1162

```
1158 Возвращает vint4(table.data[idx.lane<0>()], table.data[idx.lane<1>()], table.data[idx.lane<2>()], table.data[idx.lane<3>()])
```

<a id="sym-2082368"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1172 · function

```
ASTCENC_SIMD_INLINE vint4 interleave_rgba8(vint4 r,vint4 g,vint4 b,vint4 a)
```

AST · строки 1172–1175

```
1174 Возвращает r + lsl<8>(g) + lsl<16>(b) + lsl<24>(a)
```

<a id="sym-2082369"></a>

## store_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1180 · function

```
ASTCENC_SIMD_INLINE void store_lane(uint8_t * base,int data)
```

AST · строки 1180–1183

```
1182 Вызывает std::memcpy(base, &data, sizeof(int))
```

<a id="sym-2082370"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_none_4.h, строка 1191 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(uint8_t * base,vint4 data,vmask4 mask)
```

AST · строки 1191–1212

```
1193 Если (mask.m[3])
1195   Вызывает store(data, base)
1197 Иначе
1197   Если (mask.m[2])
1199     Вызывает store_lane(base + 0, data.lane<0>())
1200     Вызывает store_lane(base + 4, data.lane<1>())
1201     Вызывает store_lane(base + 8, data.lane<2>())
1203   Иначе
1203     Если (mask.m[1])
1205       Вызывает store_lane(base + 0, data.lane<0>())
1206       Вызывает store_lane(base + 4, data.lane<1>())
1208     Иначе
1208       Если (mask.m[0])
1210         Вызывает store_lane(base + 0, data.lane<0>())
```

<a id="sym-2082371"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 56 · prototype

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082372"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 64 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(const float * p)
```

AST · строки 64–67

```
66 Записывает в m значение _mm_loadu_ps(p)
```

<a id="sym-2082373"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 74 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a)
```

AST · строки 74–77

```
76 Записывает в m значение _mm_set1_ps(a)
```

<a id="sym-2082374"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 84 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a,float b,float c,float d)
```

AST · строки 84–87

```
86 Записывает в m значение _mm_set_ps(d, c, b, a)
```

<a id="sym-2082375"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 92 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(__m128 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в m значение a
```

<a id="sym-2082376"></a>

## vfloat4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 100 · function

```
ASTCENC_SIMD_INLINE float vfloat4::lane() const
```

AST · строки 100–103

```
102 Возвращает _mm_cvtss_f32(_mm_shuffle_ps(m, m, l))
```

<a id="sym-2082377"></a>

## vfloat4::set_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 108 · function

```
ASTCENC_SIMD_INLINE void vfloat4::set_lane(float a)
```

AST · строки 108–119

```
110 Ветка препроцессора — #if ASTCENC_SSE >= 41
111   Объявляет — __m128 v = _mm_set1_ps(a);
112   Записывает в m значение _mm_insert_ps(m, v, l << 6 | l << 4)
113   Ветка препроцессора — #else
114     Объявляет — alignas(16) float idx[4];
115     Вызывает _mm_store_ps(idx, m)
116     Записывает в idx[l] значение a
117     Записывает в m значение _mm_load_ps(idx)
```

<a id="sym-2082378"></a>

## vfloat4::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 124 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::zero()
```

AST · строки 124–127

```
126 Возвращает vfloat4(_mm_setzero_ps())
```

<a id="sym-2082379"></a>

## vfloat4::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 132 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::load1(const float * p)
```

AST · строки 132–135

```
134 Возвращает vfloat4(_mm_load_ps1(p))
```

<a id="sym-2082380"></a>

## vfloat4::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 140 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::loada(const float * p)
```

AST · строки 140–143

```
142 Возвращает vfloat4(_mm_load_ps(p))
```

<a id="sym-2082381"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 148 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 148–154

```
150 Объявляет — vfloat4 result(_mm_shuffle_ps(m, m, l0 | l1 << 2));
151 Операция — result.set_lane<2>(0.0f)
152 Операция — result.set_lane<3>(0.0f)
153 Возвращает result
```

<a id="sym-2082382"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 159 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 159–164

```
161 Объявляет — vfloat4 result(_mm_shuffle_ps(m, m, l0 | l1 << 2 | l2 << 4));
162 Операция — result.set_lane<3>(0.0f)
163 Возвращает result
```

<a id="sym-2082383"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 169 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 169–172

```
171 Возвращает vfloat4(_mm_shuffle_ps(m, m, l0 | l1 << 2 | l2 << 4 | l3 << 6))
```

<a id="sym-2082384"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 192 · prototype

```
ASTCENC_SIMD_INLINE vint4::vint4()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082385"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 200 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const int * p)
```

AST · строки 200–203

```
202 Записывает в m значение _mm_loadu_si128(reinterpret_cast<const __m128i*>(p))
```

<a id="sym-2082386"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 208 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const uint8_t * p)
```

AST · строки 208–219

```
211 Объявляет — __m128i t = _mm_cvtsi32_si128(*reinterpret_cast<const int*>(p));
213 Ветка препроцессора — #if ASTCENC_SSE >= 41
214   Записывает в m значение _mm_cvtepu8_epi32(t)
215   Ветка препроцессора — #else
216     Записывает в t значение _mm_unpacklo_epi8(t, _mm_setzero_si128())
217     Записывает в m значение _mm_unpacklo_epi16(t, _mm_setzero_si128())
```

<a id="sym-2082387"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 226 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a)
```

AST · строки 226–229

```
228 Записывает в m значение _mm_set1_epi32(a)
```

<a id="sym-2082388"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 236 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a,int b,int c,int d)
```

AST · строки 236–239

```
238 Записывает в m значение _mm_set_epi32(d, c, b, a)
```

<a id="sym-2082389"></a>

## vint4::vint4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 244 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(__m128i a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–247

```
246 Записывает в m значение a
```

<a id="sym-2082390"></a>

## vint4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 252 · function

```
ASTCENC_SIMD_INLINE int vint4::lane() const
```

AST · строки 252–255

```
254 Возвращает _mm_cvtsi128_si32(_mm_shuffle_epi32(m, l))
```

<a id="sym-2082391"></a>

## vint4::set_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 260 · function

```
ASTCENC_SIMD_INLINE void vint4::set_lane(int a)
```

AST · строки 260–270

```
262 Ветка препроцессора — #if ASTCENC_SSE >= 41
263   Записывает в m значение _mm_insert_epi32(m, a, l)
264   Ветка препроцессора — #else
265     Объявляет — alignas(16) int idx[4];
266     Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(idx), m)
267     Записывает в idx[l] значение a
268     Записывает в m значение _mm_load_si128(reinterpret_cast<const __m128i*>(idx))
```

<a id="sym-2082392"></a>

## vint4::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 275 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::zero()
```

AST · строки 275–278

```
277 Возвращает vint4(_mm_setzero_si128())
```

<a id="sym-2082393"></a>

## vint4::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 283 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load1(const int * p)
```

Возвращает результат vint4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает vint4(*p)
```

<a id="sym-2082394"></a>

## vint4::load

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 291 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load(const uint8_t * p)
```

AST · строки 291–298

```
293 Ветка препроцессора — #if ASTCENC_SSE >= 41
294   Возвращает vint4(_mm_lddqu_si128(reinterpret_cast<const __m128i*>(p)))
295   Ветка препроцессора — #else
296     Возвращает vint4(_mm_loadu_si128(reinterpret_cast<const __m128i*>(p)))
```

<a id="sym-2082395"></a>

## vint4::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 303 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::loada(const int * p)
```

AST · строки 303–306

```
305 Возвращает vint4(_mm_load_si128(reinterpret_cast<const __m128i*>(p)))
```

<a id="sym-2082396"></a>

## vint4::lane_id

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 311 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::lane_id()
```

AST · строки 311–314

```
313 Возвращает vint4(_mm_set_epi32(3, 2, 1, 0))
```

<a id="sym-2082397"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 334 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(__m128 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в m значение a
```

<a id="sym-2082398"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 342 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(__m128i a)
```

AST · строки 342–345

```
344 Записывает в m значение _mm_castsi128_ps(a)
```

<a id="sym-2082399"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 350 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a)
```

AST · строки 350–354

```
352 Объявляет — vint4 mask(a == false ? 0 : -1);
353 Записывает в m значение _mm_castsi128_ps(mask.m)
```

<a id="sym-2082400"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 361 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a,bool b,bool c,bool d)
```

AST · строки 361–369

```
363 Объявляет — vint4 mask(a == false ? 0 : -1, b == false ? 0 : -1, c == false ? 0 : -1, d == false ? 0 : -1);
368 Записывает в m значение _mm_castsi128_ps(mask.m)
```

<a id="sym-2082401"></a>

## vmask4::lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 374 · function

```
ASTCENC_SIMD_INLINE bool vmask4::lane() const
```

AST · строки 374–377

```
376 Возвращает _mm_cvtss_f32(_mm_shuffle_ps(m, m, l)) != 0.0f
```

<a id="sym-2082402"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 392 · function

```
ASTCENC_SIMD_INLINE vmask4 operator |(vmask4 a,vmask4 b)
```

AST · строки 392–395

```
394 Возвращает vmask4(_mm_or_ps(a.m, b.m))
```

<a id="sym-2082403"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 400 · function

```
ASTCENC_SIMD_INLINE vmask4 operator &(vmask4 a,vmask4 b)
```

AST · строки 400–403

```
402 Возвращает vmask4(_mm_and_ps(a.m, b.m))
```

<a id="sym-2082404"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 408 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ^(vmask4 a,vmask4 b)
```

AST · строки 408–411

```
410 Возвращает vmask4(_mm_xor_ps(a.m, b.m))
```

<a id="sym-2082405"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 416 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ~(vmask4 a)
```

AST · строки 416–419

```
418 Возвращает vmask4(_mm_xor_si128(_mm_castps_si128(a.m), _mm_set1_epi32(-1)))
```

<a id="sym-2082406"></a>

## mask

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 426 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask4 a)
```

AST · строки 426–429

```
428 Возвращает static_cast<unsigned int>(_mm_movemask_ps(a.m))
```

<a id="sym-2082407"></a>

## any

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 434 · function

```
ASTCENC_SIMD_INLINE bool any(vmask4 a)
```

AST · строки 434–437

```
436 Возвращает mask(a) != 0
```

<a id="sym-2082408"></a>

## all

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 442 · function

```
ASTCENC_SIMD_INLINE bool all(vmask4 a)
```

AST · строки 442–445

```
444 Возвращает mask(a) == 0xF
```

<a id="sym-2082409"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 454 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,vint4 b)
```

AST · строки 454–457

```
456 Возвращает vint4(_mm_add_epi32(a.m, b.m))
```

<a id="sym-2082410"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 462 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,vint4 b)
```

AST · строки 462–465

```
464 Возвращает vint4(_mm_sub_epi32(a.m, b.m))
```

<a id="sym-2082411"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 470 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,vint4 b)
```

AST · строки 470–484

```
472 Ветка препроцессора — #if ASTCENC_SSE >= 41
473   Возвращает vint4(_mm_mullo_epi32 (a.m, b.m))
474   Ветка препроцессора — #else
475     Объявляет — __m128i t1 = _mm_mul_epu32(a.m, b.m);
476     Объявляет — __m128i t2 = _mm_mul_epu32( _mm_srli_si128(a.m, 4), _mm_srli_si128(b.m, 4));
479     Объявляет — __m128i r = _mm_unpacklo_epi32( _mm_shuffle_epi32(t1, _MM_SHUFFLE (0, 0, 2, 0)), _mm_shuffle_epi32(t2, _MM_SHUFFLE (0, 0, 2, 0)));
482     Возвращает vint4(r)
```

<a id="sym-2082412"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 489 · function

```
ASTCENC_SIMD_INLINE vint4 operator ~(vint4 a)
```

AST · строки 489–492

```
491 Возвращает vint4(_mm_xor_si128(a.m, _mm_set1_epi32(-1)))
```

<a id="sym-2082413"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 497 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,vint4 b)
```

AST · строки 497–500

```
499 Возвращает vint4(_mm_or_si128(a.m, b.m))
```

<a id="sym-2082414"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 505 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,vint4 b)
```

AST · строки 505–508

```
507 Возвращает vint4(_mm_and_si128(a.m, b.m))
```

<a id="sym-2082415"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 513 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,vint4 b)
```

AST · строки 513–516

```
515 Возвращает vint4(_mm_xor_si128(a.m, b.m))
```

<a id="sym-2082416"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 521 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vint4 a,vint4 b)
```

AST · строки 521–524

```
523 Возвращает vmask4(_mm_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2082417"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 529 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vint4 a,vint4 b)
```

AST · строки 529–532

```
531 Возвращает ~vmask4(_mm_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2082418"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 537 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vint4 a,vint4 b)
```

AST · строки 537–540

```
539 Возвращает vmask4(_mm_cmplt_epi32(a.m, b.m))
```

<a id="sym-2082419"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 545 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vint4 a,vint4 b)
```

AST · строки 545–548

```
547 Возвращает vmask4(_mm_cmpgt_epi32(a.m, b.m))
```

<a id="sym-2082420"></a>

## lsl

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 553 · function

```
ASTCENC_SIMD_INLINE vint4 lsl(vint4 a)
```

AST · строки 553–556

```
555 Возвращает vint4(_mm_slli_epi32(a.m, s))
```

<a id="sym-2082421"></a>

## lsr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 561 · function

```
ASTCENC_SIMD_INLINE vint4 lsr(vint4 a)
```

AST · строки 561–564

```
563 Возвращает vint4(_mm_srli_epi32(a.m, s))
```

<a id="sym-2082422"></a>

## asr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 569 · function

```
ASTCENC_SIMD_INLINE vint4 asr(vint4 a)
```

AST · строки 569–572

```
571 Возвращает vint4(_mm_srai_epi32(a.m, s))
```

<a id="sym-2082423"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 577 · function

```
ASTCENC_SIMD_INLINE vint4 min(vint4 a,vint4 b)
```

AST · строки 577–587

```
579 Ветка препроцессора — #if ASTCENC_SSE >= 41
580   Возвращает vint4(_mm_min_epi32(a.m, b.m))
581   Ветка препроцессора — #else
582     Объявляет — vmask4 d = a < b;
583     Объявляет — __m128i ap = _mm_and_si128(_mm_castps_si128(d.m), a.m);
584     Объявляет — __m128i bp = _mm_andnot_si128(_mm_castps_si128(d.m), b.m);
585     Возвращает vint4(_mm_or_si128(ap,bp))
```

<a id="sym-2082424"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 592 · function

```
ASTCENC_SIMD_INLINE vint4 max(vint4 a,vint4 b)
```

AST · строки 592–602

```
594 Ветка препроцессора — #if ASTCENC_SSE >= 41
595   Возвращает vint4(_mm_max_epi32(a.m, b.m))
596   Ветка препроцессора — #else
597     Объявляет — vmask4 d = a > b;
598     Объявляет — __m128i ap = _mm_and_si128(_mm_castps_si128(d.m), a.m);
599     Объявляет — __m128i bp = _mm_andnot_si128(_mm_castps_si128(d.m), b.m);
600     Возвращает vint4(_mm_or_si128(ap,bp))
```

<a id="sym-2082425"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 607 · function

```
ASTCENC_SIMD_INLINE vint4 hmin(vint4 a)
```

AST · строки 607–612

```
609 Записывает в a значение min(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(2, 3, 0, 1))))
610 Записывает в a значение min(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(1, 0, 3, 2))))
611 Возвращает a
```

<a id="sym-2082426"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 617 · function

```
ASTCENC_SIMD_INLINE vint4 hmax(vint4 a)
```

AST · строки 617–622

```
619 Записывает в a значение max(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(2, 3, 0, 1))))
620 Записывает в a значение max(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(1, 0, 3, 2))))
621 Возвращает a
```

<a id="sym-2082427"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 627 · function

```
ASTCENC_SIMD_INLINE void storea(vint4 a,int * p)
```

AST · строки 627–630

```
629 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(p), a.m)
```

<a id="sym-2082428"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 635 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,int * p)
```

AST · строки 635–639

```
638 Вызывает _mm_storeu_ps(reinterpret_cast<float*>(p), _mm_castsi128_ps(a.m))
```

<a id="sym-2082429"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 644 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,uint8_t * p)
```

AST · строки 644–647

```
646 Вызывает std::memcpy(p, &a.m, sizeof(int) * 4)
```

<a id="sym-2082430"></a>

## store_nbytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 652 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint4 a,uint8_t * p)
```

AST · строки 652–656

```
655 Вызывает _mm_store_ss(reinterpret_cast<float*>(p), _mm_castsi128_ps(a.m))
```

<a id="sym-2082431"></a>

## pack_and_store_low_bytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 661 · function

```
ASTCENC_SIMD_INLINE void pack_and_store_low_bytes(vint4 a,uint8_t * p)
```

AST · строки 661–673

```
663 Ветка препроцессора — #if ASTCENC_SSE >= 41
664   Объявляет — __m128i shuf = _mm_set_epi8(0,0,0,0, 0,0,0,0, 0,0,0,0, 12,8,4,0);
665   Записывает в a значение vint4(_mm_shuffle_epi8(a.m, shuf))
666   Вызывает store_nbytes(a, p)
667   Ветка препроцессора — #else
668     Объявляет — __m128i va = _mm_unpacklo_epi8(a.m, _mm_shuffle_epi32(a.m, _MM_SHUFFLE(1,1,1,1)));
669     Объявляет — __m128i vb = _mm_unpackhi_epi8(a.m, _mm_shuffle_epi32(a.m, _MM_SHUFFLE(3,3,3,3)));
670     Записывает в a значение vint4(_mm_unpacklo_epi16(va, vb))
671     Вызывает store_nbytes(a, p)
```

<a id="sym-2082432"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 678 · function

```
ASTCENC_SIMD_INLINE vint4 select(vint4 a,vint4 b,vmask4 cond)
```

AST · строки 678–687

```
680 Объявляет — __m128i condi = _mm_castps_si128(cond.m);
682 Ветка препроцессора — #if ASTCENC_SSE >= 41
683   Возвращает vint4(_mm_blendv_epi8(a.m, b.m, condi))
684   Ветка препроцессора — #else
685     Возвращает vint4(_mm_or_si128(_mm_and_si128(condi, b.m), _mm_andnot_si128(condi, a.m)))
```

<a id="sym-2082433"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 696 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,vfloat4 b)
```

AST · строки 696–699

```
698 Возвращает vfloat4(_mm_add_ps(a.m, b.m))
```

<a id="sym-2082434"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 704 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,vfloat4 b)
```

AST · строки 704–707

```
706 Возвращает vfloat4(_mm_sub_ps(a.m, b.m))
```

<a id="sym-2082435"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 712 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,vfloat4 b)
```

AST · строки 712–715

```
714 Возвращает vfloat4(_mm_mul_ps(a.m, b.m))
```

<a id="sym-2082436"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 720 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,vfloat4 b)
```

AST · строки 720–723

```
722 Возвращает vfloat4(_mm_div_ps(a.m, b.m))
```

<a id="sym-2082437"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 728 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vfloat4 a,vfloat4 b)
```

AST · строки 728–731

```
730 Возвращает vmask4(_mm_cmpeq_ps(a.m, b.m))
```

<a id="sym-2082438"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 736 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vfloat4 a,vfloat4 b)
```

AST · строки 736–739

```
738 Возвращает vmask4(_mm_cmpneq_ps(a.m, b.m))
```

<a id="sym-2082439"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 744 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vfloat4 a,vfloat4 b)
```

AST · строки 744–747

```
746 Возвращает vmask4(_mm_cmplt_ps(a.m, b.m))
```

<a id="sym-2082440"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 752 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vfloat4 a,vfloat4 b)
```

AST · строки 752–755

```
754 Возвращает vmask4(_mm_cmpgt_ps(a.m, b.m))
```

<a id="sym-2082441"></a>

## operator <=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 760 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <=(vfloat4 a,vfloat4 b)
```

AST · строки 760–763

```
762 Возвращает vmask4(_mm_cmple_ps(a.m, b.m))
```

<a id="sym-2082442"></a>

## operator >=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 768 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >=(vfloat4 a,vfloat4 b)
```

AST · строки 768–771

```
770 Возвращает vmask4(_mm_cmpge_ps(a.m, b.m))
```

<a id="sym-2082443"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 778 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,vfloat4 b)
```

AST · строки 778–782

```
781 Возвращает vfloat4(_mm_min_ps(a.m, b.m))
```

<a id="sym-2082444"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 789 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,vfloat4 b)
```

AST · строки 789–793

```
792 Возвращает vfloat4(_mm_max_ps(a.m, b.m))
```

<a id="sym-2082445"></a>

## abs

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 798 · function

```
ASTCENC_SIMD_INLINE vfloat4 abs(vfloat4 a)
```

AST · строки 798–801

```
800 Возвращает vfloat4(_mm_max_ps(_mm_sub_ps(_mm_setzero_ps(), a.m), a.m))
```

<a id="sym-2082446"></a>

## round

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 806 · function

```
ASTCENC_SIMD_INLINE vfloat4 round(vfloat4 a)
```

AST · строки 806–826

```
808 Ветка препроцессора — #if ASTCENC_SSE >= 41
809   Объявляет — constexpr int flags = _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC;
810   Возвращает vfloat4(_mm_round_ps(a.m, flags))
811   Ветка препроцессора — #else
812     Объявляет — __m128 v = a.m;
813     Объявляет — __m128 neg_zero = _mm_castsi128_ps(_mm_set1_epi32(static_cast<int>(0x80000000)));
814     Объявляет — __m128 no_fraction = _mm_set1_ps(8388608.0f);
815     Объявляет — __m128 abs_mask = _mm_castsi128_ps(_mm_set1_epi32(0x7FFFFFFF));
816     Объявляет — __m128 sign = _mm_and_ps(v, neg_zero);
817     Объявляет — __m128 s_magic = _mm_or_ps(no_fraction, sign);
818     Объявляет — __m128 r1 = _mm_add_ps(v, s_magic);
819     Записывает в r1 значение _mm_sub_ps(r1, s_magic)
820     Объявляет — __m128 r2 = _mm_and_ps(v, abs_mask);
821     Объявляет — __m128 mask = _mm_cmple_ps(r2, no_fraction);
822     Записывает в r2 значение _mm_andnot_ps(mask, v)
823     Записывает в r1 значение _mm_and_ps(r1, mask)
824     Возвращает vfloat4(_mm_xor_ps(r1, r2))
```

<a id="sym-2082447"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 831 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmin(vfloat4 a)
```

AST · строки 831–836

```
833 Записывает в a значение min(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 3, 2))))
834 Записывает в a значение min(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 1))))
835 Возвращает vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 0)))
```

<a id="sym-2082448"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 841 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmax(vfloat4 a)
```

AST · строки 841–846

```
843 Записывает в a значение max(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 3, 2))))
844 Записывает в a значение max(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 1))))
845 Возвращает vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 0)))
```

<a id="sym-2082449"></a>

## hadd_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 851 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat4 a)
```

AST · строки 851–860

```
854 Объявляет — __m128 t = _mm_add_ps(a.m, _mm_movehl_ps(a.m, a.m));
857 Записывает в t значение _mm_add_ss(t, _mm_shuffle_ps(t, t, 0x55))
859 Возвращает _mm_cvtss_f32(t)
```

<a id="sym-2082450"></a>

## sqrt

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 865 · function

```
ASTCENC_SIMD_INLINE vfloat4 sqrt(vfloat4 a)
```

AST · строки 865–868

```
867 Возвращает vfloat4(_mm_sqrt_ps(a.m))
```

<a id="sym-2082451"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 873 · function

```
ASTCENC_SIMD_INLINE vfloat4 select(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 873–880

```
875 Ветка препроцессора — #if ASTCENC_SSE >= 41
876   Возвращает vfloat4(_mm_blendv_ps(a.m, b.m, cond.m))
877   Ветка препроцессора — #else
878     Возвращает vfloat4(_mm_or_ps(_mm_and_ps(cond.m, b.m), _mm_andnot_ps(cond.m, a.m)))
```

<a id="sym-2082452"></a>

## gatherf

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 885 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf(const float * base,vint4 indices)
```

AST · строки 885–894

```
887 Ветка препроцессора — #if ASTCENC_AVX >= 2 && ASTCENC_X86_GATHERS != 0
888   Возвращает vfloat4(_mm_i32gather_ps(base, indices.m, 4))
889   Ветка препроцессора — #else
890     Объявляет — alignas(16) int idx[4];
891     Вызывает storea(indices, idx)
892     Возвращает vfloat4(base[idx[0]], base[idx[1]], base[idx[2]], base[idx[3]])
```

<a id="sym-2082453"></a>

## gatherf_byte_inds

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 900 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf_byte_inds(const float * base,const uint8_t * indices)
```

Возвращает результат vfloat4 с аргументами base[indices[0]], base[indices[1]], base[indices[2]], base[indices[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–911

```
910 Возвращает vfloat4(base[indices[0]], base[indices[1]], base[indices[2]], base[indices[3]])
```

<a id="sym-2082454"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 916 · function

```
ASTCENC_SIMD_INLINE void store(vfloat4 a,float * p)
```

Передаёт управление _mm_storeu_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 916–919

```
918 Вызывает _mm_storeu_ps(p, a.m)
```

<a id="sym-2082455"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 924 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat4 a,float * p)
```

Передаёт управление _mm_store_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 924–927

```
926 Вызывает _mm_store_ps(p, a.m)
```

<a id="sym-2082456"></a>

## float_to_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 932 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int(vfloat4 a)
```

AST · строки 932–935

```
934 Возвращает vint4(_mm_cvttps_epi32(a.m))
```

<a id="sym-2082457"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 940 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int_rtn(vfloat4 a)
```

AST · строки 940–944

```
942 Записывает в a значение a + vfloat4(0.5f)
943 Возвращает vint4(_mm_cvttps_epi32(a.m))
```

<a id="sym-2082458"></a>

## int_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 949 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_to_float(vint4 a)
```

AST · строки 949–952

```
951 Возвращает vfloat4(_mm_cvtepi32_ps(a.m))
```

<a id="sym-2082459"></a>

## float_to_float16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 957 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_float16(vfloat4 a)
```

AST · строки 957–970

```
959 Ветка препроцессора — #if ASTCENC_F16C >= 1
960   Объявляет — __m128i packedf16 = _mm_cvtps_ph(a.m, 0);
961   Объявляет — __m128i f16 = _mm_cvtepu16_epi32(packedf16);
962   Возвращает vint4(f16)
963   Ветка препроцессора — #else
964     Возвращает vint4( float_to_sf16(a.lane<0>()), float_to_sf16(a.lane<1>()), float_to_sf16(a.lane<2>()), float_to_sf16(a.lane<3>()))
```

<a id="sym-2082460"></a>

## float_to_float16

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 975 · function

```
uint16_t float_to_float16(float a)
```

AST · строки 975–983

```
977 Ветка препроцессора — #if ASTCENC_F16C >= 1
978   Объявляет — __m128i f16 = _mm_cvtps_ph(_mm_set1_ps(a), 0);
979   Возвращает static_cast<uint16_t>(_mm_cvtsi128_si32(f16))
980   Ветка препроцессора — #else
981     Возвращает float_to_sf16(a)
```

<a id="sym-2082461"></a>

## float16_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 988 · function

```
ASTCENC_SIMD_INLINE vfloat4 float16_to_float(vint4 a)
```

AST · строки 988–1001

```
990 Ветка препроцессора — #if ASTCENC_F16C >= 1
991   Объявляет — __m128i packed = _mm_packs_epi32(a.m, a.m);
992   Объявляет — __m128 f32 = _mm_cvtph_ps(packed);
993   Возвращает vfloat4(f32)
994   Ветка препроцессора — #else
995     Возвращает vfloat4( sf16_to_float(static_cast<uint16_t>(a.lane<0>())), sf16_to_float(static_cast<uint16_t>(a.lane<1>())), sf16_to_float(static_cast<uint16_t>(a.lane<2>())), sf16_to_float(static_cast<uint16_t>(a.lane<3>())))
```

<a id="sym-2082462"></a>

## float16_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1006 · function

```
ASTCENC_SIMD_INLINE float float16_to_float(uint16_t a)
```

AST · строки 1006–1015

```
1008 Ветка препроцессора — #if ASTCENC_F16C >= 1
1009   Объявляет — __m128i packed = _mm_set1_epi16(static_cast<short>(a));
1010   Объявляет — __m128 f32 = _mm_cvtph_ps(packed);
1011   Возвращает _mm_cvtss_f32(f32)
1012   Ветка препроцессора — #else
1013     Возвращает sf16_to_float(a)
```

<a id="sym-2082463"></a>

## float_as_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1024 · function

```
ASTCENC_SIMD_INLINE vint4 float_as_int(vfloat4 a)
```

AST · строки 1024–1027

```
1026 Возвращает vint4(_mm_castps_si128(a.m))
```

<a id="sym-2082464"></a>

## int_as_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1036 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_as_float(vint4 v)
```

AST · строки 1036–1039

```
1038 Возвращает vfloat4(_mm_castsi128_ps(v.m))
```

<a id="sym-2082465"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1081 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_16x8 & table,const uint8_t * data)
```

AST · строки 1081–1090

```
1085 Ветка препроцессора — #if ASTCENC_SSE >= 41
1086   Записывает в table.t0 значение vint4::load(data)
1087   Ветка препроцессора — #else
1088     Записывает в table.data значение data
```

<a id="sym-2082466"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1095 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_32x8 & table,const uint8_t * data)
```

AST · строки 1095–1107

```
1099 Ветка препроцессора — #if ASTCENC_SSE >= 41
1100   Записывает в table.t0 значение vint4::load(data)
1101   Записывает в table.t1 значение vint4::load(data + 16)
1103   Записывает в table.t1 значение table.t1 ^ table.t0
1104   Ветка препроцессора — #else
1105     Записывает в table.data значение data
```

<a id="sym-2082467"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1112 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable4_64x8 & table,const uint8_t * data)
```

AST · строки 1112–1128

```
1116 Ветка препроцессора — #if ASTCENC_SSE >= 41
1117   Записывает в table.t0 значение vint4::load(data)
1118   Записывает в table.t1 значение vint4::load(data + 16)
1119   Записывает в table.t2 значение vint4::load(data + 32)
1120   Записывает в table.t3 значение vint4::load(data + 48)
1122   Записывает в table.t3 значение table.t3 ^ table.t2
1123   Записывает в table.t2 значение table.t2 ^ table.t1
1124   Записывает в table.t1 значение table.t1 ^ table.t0
1125   Ветка препроцессора — #else
1126     Записывает в table.data значение data
```

<a id="sym-2082468"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1133 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_16x8 & tbl,vint4 idx)
```

AST · строки 1133–1149

```
1137 Ветка препроцессора — #if ASTCENC_SSE >= 41
1139   Объявляет — __m128i idxx = _mm_or_si128(idx.m, _mm_set1_epi32(static_cast<int>(0xFFFFFF00)));
1141   Объявляет — __m128i result = _mm_shuffle_epi8(tbl.t0.m, idxx);
1142   Возвращает vint4(result)
1143   Ветка препроцессора — #else
1144     Возвращает vint4(tbl.data[idx.lane<0>()], tbl.data[idx.lane<1>()], tbl.data[idx.lane<2>()], tbl.data[idx.lane<3>()])
```

<a id="sym-2082469"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1154 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_32x8 & tbl,vint4 idx)
```

AST · строки 1154–1175

```
1158 Ветка препроцессора — #if ASTCENC_SSE >= 41
1160   Объявляет — __m128i idxx = _mm_or_si128(idx.m, _mm_set1_epi32(static_cast<int>(0xFFFFFF00)));
1162   Объявляет — __m128i result = _mm_shuffle_epi8(tbl.t0.m, idxx);
1163   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1165   Объявляет — __m128i result2 = _mm_shuffle_epi8(tbl.t1.m, idxx);
1166   Записывает в result значение _mm_xor_si128(result, result2)
1168   Возвращает vint4(result)
1169   Ветка препроцессора — #else
1170     Возвращает vint4(tbl.data[idx.lane<0>()], tbl.data[idx.lane<1>()], tbl.data[idx.lane<2>()], tbl.data[idx.lane<3>()])
```

<a id="sym-2082470"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1180 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_lookup_32bit(const vtable4_64x8 & tbl,vint4 idx)
```

AST · строки 1180–1209

```
1184 Ветка препроцессора — #if ASTCENC_SSE >= 41
1186   Объявляет — __m128i idxx = _mm_or_si128(idx.m, _mm_set1_epi32(static_cast<int>(0xFFFFFF00)));
1188   Объявляет — __m128i result = _mm_shuffle_epi8(tbl.t0.m, idxx);
1189   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1191   Объявляет — __m128i result2 = _mm_shuffle_epi8(tbl.t1.m, idxx);
1192   Записывает в result значение _mm_xor_si128(result, result2)
1193   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1195   Записывает в result2 значение _mm_shuffle_epi8(tbl.t2.m, idxx)
1196   Записывает в result значение _mm_xor_si128(result, result2)
1197   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1199   Записывает в result2 значение _mm_shuffle_epi8(tbl.t3.m, idxx)
1200   Записывает в result значение _mm_xor_si128(result, result2)
1202   Возвращает vint4(result)
1203   Ветка препроцессора — #else
1204     Возвращает vint4(tbl.data[idx.lane<0>()], tbl.data[idx.lane<1>()], tbl.data[idx.lane<2>()], tbl.data[idx.lane<3>()])
```

<a id="sym-2082471"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1219 · function

```
ASTCENC_SIMD_INLINE vint4 interleave_rgba8(vint4 r,vint4 g,vint4 b,vint4 a)
```

AST · строки 1219–1236

```
1223 Ветка препроцессора — #if defined(__APPLE__)
1224   Объявляет — __m128i value = r.m;
1225   Записывает в value значение _mm_add_epi32(value, _mm_bslli_si128(g.m, 1))
1226   Записывает в value значение _mm_add_epi32(value, _mm_bslli_si128(b.m, 2))
1227   Записывает в value значение _mm_add_epi32(value, _mm_bslli_si128(a.m, 3))
1228   Возвращает vint4(value)
1229   Ветка препроцессора — #else
1230     Объявляет — __m128i value = r.m;
1231     Записывает в value значение _mm_add_epi32(value, _mm_slli_epi32(g.m, 8))
1232     Записывает в value значение _mm_add_epi32(value, _mm_slli_epi32(b.m, 16))
1233     Записывает в value значение _mm_add_epi32(value, _mm_slli_epi32(a.m, 24))
1234     Возвращает vint4(value)
```

<a id="sym-2082472"></a>

## store_lane

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1241 · function

```
ASTCENC_SIMD_INLINE void store_lane(uint8_t * base,int data)
```

AST · строки 1241–1244

```
1243 Вызывает std::memcpy(base, &data, sizeof(int))
```

<a id="sym-2082473"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1251 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(uint8_t * base,vint4 data,vmask4 mask)
```

AST · строки 1251–1278

```
1253 Ветка препроцессора — #if ASTCENC_AVX >= 2
1254   Вызывает _mm_maskstore_epi32(reinterpret_cast<int*>(base), _mm_castps_si128(mask.m), data.m)
1255   Ветка препроцессора — #else
1258     Если (mask.lane<3>() != 0.0f)
1260       Вызывает store(data, base)
1262     Иначе
1262       Если (mask.lane<2>() != 0.0f)
1264         Вызывает store_lane(base + 0, data.lane<0>())
1265         Вызывает store_lane(base + 4, data.lane<1>())
1266         Вызывает store_lane(base + 8, data.lane<2>())
1268       Иначе
1268         Если (mask.lane<1>() != 0.0f)
1270           Вызывает store_lane(base + 0, data.lane<0>())
1271           Вызывает store_lane(base + 4, data.lane<1>())
1273         Иначе
1273           Если (mask.lane<0>() != 0.0f)
1275             Вызывает store_lane(base + 0, data.lane<0>())
```

<a id="sym-2082474"></a>

## dot_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1287 · function

```
ASTCENC_SIMD_INLINE float dot_s(vfloat4 a,vfloat4 b)
```

AST · строки 1287–1290

```
1289 Возвращает _mm_cvtss_f32(_mm_dp_ps(a.m, b.m, 0xFF))
```

<a id="sym-2082475"></a>

## dot

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1295 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot(vfloat4 a,vfloat4 b)
```

AST · строки 1295–1298

```
1297 Возвращает vfloat4(_mm_dp_ps(a.m, b.m, 0xFF))
```

<a id="sym-2082476"></a>

## dot3_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1303 · function

```
ASTCENC_SIMD_INLINE float dot3_s(vfloat4 a,vfloat4 b)
```

AST · строки 1303–1306

```
1305 Возвращает _mm_cvtss_f32(_mm_dp_ps(a.m, b.m, 0x77))
```

<a id="sym-2082477"></a>

## dot3

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1311 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot3(vfloat4 a,vfloat4 b)
```

AST · строки 1311–1314

```
1313 Возвращает vfloat4(_mm_dp_ps(a.m, b.m, 0x77))
```

<a id="sym-2082478"></a>

## popcount

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sse_4.h, строка 1329 · function

```
ASTCENC_SIMD_INLINE int popcount(uint64_t v)
```

AST · строки 1329–1336

```
1331 Ветка препроцессора — #if !defined(__x86_64__) && !defined(_M_AMD64)
1332   Возвращает static_cast<int>(__builtin_popcountll(v))
1333   Ветка препроцессора — #else
1334     Возвращает static_cast<int>(_mm_popcnt_u64(v))
```

<a id="sym-2082479"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 58 · prototype

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082480"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 66 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(const float * p)
```

AST · строки 66–69

```
68 Записывает в m значение svld1_f32(svptrue_b32(), p)
```

<a id="sym-2082481"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 76 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(float a)
```

AST · строки 76–79

```
78 Записывает в m значение svdup_f32(a)
```

<a id="sym-2082482"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 84 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(svfloat32_8_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в m значение a
```

<a id="sym-2082483"></a>

## vfloat8::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 92 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::zero()
```

Возвращает результат vfloat8 с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает vfloat8(0.0f)
```

<a id="sym-2082484"></a>

## vfloat8::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 100 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::load1(const float * p)
```

Возвращает результат vfloat8 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает vfloat8(*p)
```

<a id="sym-2082485"></a>

## vfloat8::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 108 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::loada(const float * p)
```

Возвращает результат vfloat8 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает vfloat8(p)
```

<a id="sym-2082486"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 131 · prototype

```
ASTCENC_SIMD_INLINE vint8::vint8()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2082487"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 139 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(const int * p)
```

AST · строки 139–142

```
141 Записывает в m значение svld1_s32(svptrue_b32(), p)
```

<a id="sym-2082488"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 147 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(const uint8_t * p)
```

AST · строки 147–151

```
150 Записывает в m значение svld1ub_s32(svptrue_b32(), p)
```

<a id="sym-2082489"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 158 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(int a)
```

AST · строки 158–161

```
160 Записывает в m значение svdup_s32(a)
```

<a id="sym-2082490"></a>

## vint8::vint8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 166 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(svint32_8_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в m значение a
```

<a id="sym-2082491"></a>

## vint8::zero

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 174 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::zero()
```

Возвращает результат vint8 с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает vint8(0.0f)
```

<a id="sym-2082492"></a>

## vint8::load1

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 182 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::load1(const int * p)
```

Возвращает результат vint8 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает vint8(*p)
```

<a id="sym-2082493"></a>

## vint8::load

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 190 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::load(const uint8_t * p)
```

AST · строки 190–194

```
192 Объявляет — svuint8_8_t data = svld1_u8(svptrue_b8(), p);
193 Возвращает vint8(svreinterpret_s32_u8(data))
```

<a id="sym-2082494"></a>

## vint8::loada

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 199 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::loada(const int * p)
```

Возвращает результат vint8 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает vint8(p)
```

<a id="sym-2082495"></a>

## vint8::lane_id

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 207 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::lane_id()
```

AST · строки 207–210

```
209 Возвращает vint8(svindex_s32(0, 1))
```

<a id="sym-2082496"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 230 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(svbool_8_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в m значение a
```

<a id="sym-2082497"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 238 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(bool a)
```

AST · строки 238–241

```
240 Записывает в m значение svdup_b32(a)
```

<a id="sym-2082498"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 256 · function

```
ASTCENC_SIMD_INLINE vmask8 operator |(vmask8 a,vmask8 b)
```

AST · строки 256–259

```
258 Возвращает vmask8(svorr_z(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082499"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 264 · function

```
ASTCENC_SIMD_INLINE vmask8 operator &(vmask8 a,vmask8 b)
```

AST · строки 264–267

```
266 Возвращает vmask8(svand_z(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082500"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 272 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ^(vmask8 a,vmask8 b)
```

AST · строки 272–275

```
274 Возвращает vmask8(sveor_z(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082501"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 280 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ~(vmask8 a)
```

AST · строки 280–283

```
282 Возвращает vmask8(svnot_z(svptrue_b32(), a.m))
```

<a id="sym-2082502"></a>

## mask

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 290 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask8 a)
```

AST · строки 290–296

```
292 Объявляет — alignas(32) const int shifta[8] { 0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80 };
293 Объявляет — svint32_8_t template_vals = svld1_s32(svptrue_b32(), shifta);
294 Объявляет — svint32_8_t active_vals = svsel_s32(a.m, template_vals, svdup_s32(0));
295 Возвращает static_cast<unsigned int>(svaddv_s32(svptrue_b32(), active_vals))
```

<a id="sym-2082503"></a>

## any

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 301 · function

```
ASTCENC_SIMD_INLINE bool any(vmask8 a)
```

AST · строки 301–304

```
303 Возвращает svptest_any(svptrue_b32(), a.m)
```

<a id="sym-2082504"></a>

## all

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 309 · function

```
ASTCENC_SIMD_INLINE bool all(vmask8 a)
```

AST · строки 309–312

```
311 Возвращает !svptest_any(svptrue_b32(), (~a).m)
```

<a id="sym-2082505"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 320 · function

```
ASTCENC_SIMD_INLINE vint8 operator +(vint8 a,vint8 b)
```

AST · строки 320–323

```
322 Возвращает vint8(svadd_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082506"></a>

## operator +=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 328 · function

```
ASTCENC_SIMD_INLINE vint8 & operator +=(vint8 & a,const vint8 & b)
```

Границы Ctags · строки 328–332

```
330 Записывает в a значение a + b
331 Возвращает a
```

<a id="sym-2082507"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 337 · function

```
ASTCENC_SIMD_INLINE vint8 operator -(vint8 a,vint8 b)
```

AST · строки 337–340

```
339 Возвращает vint8(svsub_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082508"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 345 · function

```
ASTCENC_SIMD_INLINE vint8 operator *(vint8 a,vint8 b)
```

AST · строки 345–348

```
347 Возвращает vint8(svmul_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082509"></a>

## operator ~

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 353 · function

```
ASTCENC_SIMD_INLINE vint8 operator ~(vint8 a)
```

AST · строки 353–356

```
355 Возвращает vint8(svnot_s32_x(svptrue_b32(), a.m))
```

<a id="sym-2082510"></a>

## operator |

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 361 · function

```
ASTCENC_SIMD_INLINE vint8 operator |(vint8 a,vint8 b)
```

AST · строки 361–364

```
363 Возвращает vint8(svorr_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082511"></a>

## operator &

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 369 · function

```
ASTCENC_SIMD_INLINE vint8 operator &(vint8 a,vint8 b)
```

AST · строки 369–372

```
371 Возвращает vint8(svand_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082512"></a>

## operator ^

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 377 · function

```
ASTCENC_SIMD_INLINE vint8 operator ^(vint8 a,vint8 b)
```

AST · строки 377–380

```
379 Возвращает vint8(sveor_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082513"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 385 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ==(vint8 a,vint8 b)
```

AST · строки 385–388

```
387 Возвращает vmask8(svcmpeq_s32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082514"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 393 · function

```
ASTCENC_SIMD_INLINE vmask8 operator !=(vint8 a,vint8 b)
```

AST · строки 393–396

```
395 Возвращает vmask8(svcmpne_s32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082515"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 401 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <(vint8 a,vint8 b)
```

AST · строки 401–404

```
403 Возвращает vmask8(svcmplt_s32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082516"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 409 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >(vint8 a,vint8 b)
```

AST · строки 409–412

```
411 Возвращает vmask8(svcmpgt_s32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082517"></a>

## lsl

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 417 · function

```
ASTCENC_SIMD_INLINE vint8 lsl(vint8 a)
```

AST · строки 417–420

```
419 Возвращает vint8(svlsl_n_s32_x(svptrue_b32(), a.m, s))
```

<a id="sym-2082518"></a>

## asr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 425 · function

```
ASTCENC_SIMD_INLINE vint8 asr(vint8 a)
```

AST · строки 425–428

```
427 Возвращает vint8(svasr_n_s32_x(svptrue_b32(), a.m, s))
```

<a id="sym-2082519"></a>

## lsr

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 433 · function

```
ASTCENC_SIMD_INLINE vint8 lsr(vint8 a)
```

AST · строки 433–438

```
435 Объявляет — svuint32_8_t r = svreinterpret_u32_s32(a.m);
436 Записывает в r значение svlsr_n_u32_x(svptrue_b32(), r, s)
437 Возвращает vint8(svreinterpret_s32_u32(r))
```

<a id="sym-2082520"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 443 · function

```
ASTCENC_SIMD_INLINE vint8 min(vint8 a,vint8 b)
```

AST · строки 443–446

```
445 Возвращает vint8(svmin_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082521"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 451 · function

```
ASTCENC_SIMD_INLINE vint8 max(vint8 a,vint8 b)
```

AST · строки 451–454

```
453 Возвращает vint8(svmax_s32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082522"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 459 · function

```
ASTCENC_SIMD_INLINE vint8 hmin(vint8 a)
```

AST · строки 459–462

```
461 Возвращает vint8(svminv_s32(svptrue_b32(), a.m))
```

<a id="sym-2082523"></a>

## hmin_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 467 · function

```
ASTCENC_SIMD_INLINE int hmin_s(vint8 a)
```

AST · строки 467–470

```
469 Возвращает svminv_s32(svptrue_b32(), a.m)
```

<a id="sym-2082524"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 475 · function

```
ASTCENC_SIMD_INLINE vint8 hmax(vint8 a)
```

AST · строки 475–478

```
477 Возвращает vint8(svmaxv_s32(svptrue_b32(), a.m))
```

<a id="sym-2082525"></a>

## hmax_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 483 · function

```
ASTCENC_SIMD_INLINE int hmax_s(vint8 a)
```

AST · строки 483–486

```
485 Возвращает svmaxv_s32(svptrue_b32(), a.m)
```

<a id="sym-2082526"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 491 · function

```
ASTCENC_SIMD_INLINE void storea(vint8 a,int * p)
```

AST · строки 491–494

```
493 Вызывает svst1_s32(svptrue_b32(), p, a.m)
```

<a id="sym-2082527"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 499 · function

```
ASTCENC_SIMD_INLINE void store(vint8 a,int * p)
```

AST · строки 499–502

```
501 Вызывает svst1_s32(svptrue_b32(), p, a.m)
```

<a id="sym-2082528"></a>

## store_nbytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 507 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint8 a,uint8_t * p)
```

AST · строки 507–511

```
509 Объявляет — svuint8_8_t r = svreinterpret_u8_s32(a.m);
510 Вызывает svst1_u8(svptrue_pat_b8(SV_VL8), p, r)
```

<a id="sym-2082529"></a>

## pack_and_store_low_bytes

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 516 · function

```
ASTCENC_SIMD_INLINE void pack_and_store_low_bytes(vint8 v,uint8_t * p)
```

AST · строки 516–520

```
518 Объявляет — svuint32_8_t data = svreinterpret_u32_s32(v.m);
519 Вызывает svst1b_u32(svptrue_b32(), p, data)
```

<a id="sym-2082530"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 525 · function

```
ASTCENC_SIMD_INLINE vint8 select(vint8 a,vint8 b,vmask8 cond)
```

AST · строки 525–528

```
527 Возвращает vint8(svsel_s32(cond.m, b.m, a.m))
```

<a id="sym-2082531"></a>

## operator +

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 537 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator +(vfloat8 a,vfloat8 b)
```

AST · строки 537–540

```
539 Возвращает vfloat8(svadd_f32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082532"></a>

## operator +=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 545 · function

```
ASTCENC_SIMD_INLINE vfloat8 & operator +=(vfloat8 & a,const vfloat8 & b)
```

Границы Ctags · строки 545–549

```
547 Записывает в a значение a + b
548 Возвращает a
```

<a id="sym-2082533"></a>

## operator -

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 554 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator -(vfloat8 a,vfloat8 b)
```

AST · строки 554–557

```
556 Возвращает vfloat8(svsub_f32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082534"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 562 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(vfloat8 a,vfloat8 b)
```

AST · строки 562–565

```
564 Возвращает vfloat8(svmul_f32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082535"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 570 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(vfloat8 a,float b)
```

AST · строки 570–573

```
572 Возвращает vfloat8(svmul_f32_x(svptrue_b32(), a.m, svdup_f32(b)))
```

<a id="sym-2082536"></a>

## operator *

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 578 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(float a,vfloat8 b)
```

AST · строки 578–581

```
580 Возвращает vfloat8(svmul_f32_x(svptrue_b32(), svdup_f32(a), b.m))
```

<a id="sym-2082537"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 586 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(vfloat8 a,vfloat8 b)
```

AST · строки 586–589

```
588 Возвращает vfloat8(svdiv_f32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082538"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 594 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(vfloat8 a,float b)
```

AST · строки 594–597

```
596 Возвращает vfloat8(svdiv_f32_x(svptrue_b32(), a.m, svdup_f32(b)))
```

<a id="sym-2082539"></a>

## operator /

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 602 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(float a,vfloat8 b)
```

AST · строки 602–605

```
604 Возвращает vfloat8(svdiv_f32_x(svptrue_b32(), svdup_f32(a), b.m))
```

<a id="sym-2082540"></a>

## operator ==

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 610 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ==(vfloat8 a,vfloat8 b)
```

AST · строки 610–613

```
612 Возвращает vmask8(svcmpeq_f32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082541"></a>

## operator !=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 618 · function

```
ASTCENC_SIMD_INLINE vmask8 operator !=(vfloat8 a,vfloat8 b)
```

AST · строки 618–621

```
620 Возвращает vmask8(svcmpne_f32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082542"></a>

## operator <

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 626 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <(vfloat8 a,vfloat8 b)
```

AST · строки 626–629

```
628 Возвращает vmask8(svcmplt_f32(svptrue_b32(), a.m, b.m))
628 Операция — ;
```

<a id="sym-2082543"></a>

## operator >

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 634 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >(vfloat8 a,vfloat8 b)
```

AST · строки 634–637

```
636 Возвращает vmask8(svcmpgt_f32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082544"></a>

## operator <=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 642 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <=(vfloat8 a,vfloat8 b)
```

AST · строки 642–645

```
644 Возвращает vmask8(svcmple_f32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082545"></a>

## operator >=

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 650 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >=(vfloat8 a,vfloat8 b)
```

AST · строки 650–653

```
652 Возвращает vmask8(svcmpge_f32(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082546"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 660 · function

```
ASTCENC_SIMD_INLINE vfloat8 min(vfloat8 a,vfloat8 b)
```

AST · строки 660–663

```
662 Возвращает vfloat8(svminnm_f32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082547"></a>

## min

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 670 · function

```
ASTCENC_SIMD_INLINE vfloat8 min(vfloat8 a,float b)
```

AST · строки 670–673

```
672 Возвращает min(a, vfloat8(b))
```

<a id="sym-2082548"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 680 · function

```
ASTCENC_SIMD_INLINE vfloat8 max(vfloat8 a,vfloat8 b)
```

AST · строки 680–683

```
682 Возвращает vfloat8(svmaxnm_f32_x(svptrue_b32(), a.m, b.m))
```

<a id="sym-2082549"></a>

## max

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 690 · function

```
ASTCENC_SIMD_INLINE vfloat8 max(vfloat8 a,float b)
```

AST · строки 690–693

```
692 Возвращает max(a, vfloat8(b))
```

<a id="sym-2082550"></a>

## clamp

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 701 · function

```
ASTCENC_SIMD_INLINE vfloat8 clamp(float minv,float maxv,vfloat8 a)
```

AST · строки 701–704

```
703 Возвращает min(max(a, minv), maxv)
```

<a id="sym-2082551"></a>

## clampzo

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 711 · function

```
ASTCENC_SIMD_INLINE vfloat8 clampzo(vfloat8 a)
```

Возвращает результат clamp с аргументами 0.0f, 1.0f, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–714

```
713 Возвращает clamp(0.0f, 1.0f, a)
```

<a id="sym-2082552"></a>

## abs

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 719 · function

```
ASTCENC_SIMD_INLINE vfloat8 abs(vfloat8 a)
```

AST · строки 719–722

```
721 Возвращает vfloat8(svabs_f32_x(svptrue_b32(), a.m))
```

<a id="sym-2082553"></a>

## round

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 727 · function

```
ASTCENC_SIMD_INLINE vfloat8 round(vfloat8 a)
```

AST · строки 727–730

```
729 Возвращает vfloat8(svrintn_f32_x(svptrue_b32(), a.m))
```

<a id="sym-2082554"></a>

## hmin

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 735 · function

```
ASTCENC_SIMD_INLINE vfloat8 hmin(vfloat8 a)
```

AST · строки 735–738

```
737 Возвращает vfloat8(svminnmv_f32(svptrue_b32(), a.m))
```

<a id="sym-2082555"></a>

## hmin_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 743 · function

```
ASTCENC_SIMD_INLINE float hmin_s(vfloat8 a)
```

AST · строки 743–746

```
745 Возвращает svminnmv_f32(svptrue_b32(), a.m)
```

<a id="sym-2082556"></a>

## hmax

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 751 · function

```
ASTCENC_SIMD_INLINE vfloat8 hmax(vfloat8 a)
```

AST · строки 751–754

```
753 Возвращает vfloat8(svmaxnmv_f32(svptrue_b32(), a.m))
```

<a id="sym-2082557"></a>

## hmax_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 759 · function

```
ASTCENC_SIMD_INLINE float hmax_s(vfloat8 a)
```

AST · строки 759–762

```
761 Возвращает svmaxnmv_f32(svptrue_b32(), a.m)
```

<a id="sym-2082558"></a>

## hadd_s

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 767 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat8 a)
```

AST · строки 767–773

```
770 Объявляет — vfloat4 lo(svget_neonq_f32(a.m));
771 Объявляет — vfloat4 hi(svget_neonq_f32(svext_f32(a.m, a.m, 4)));
772 Возвращает hadd_s(lo) + hadd_s(hi)
```

<a id="sym-2082559"></a>

## select

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 778 · function

```
ASTCENC_SIMD_INLINE vfloat8 select(vfloat8 a,vfloat8 b,vmask8 cond)
```

AST · строки 778–781

```
780 Возвращает vfloat8(svsel_f32(cond.m, b.m, a.m))
```

<a id="sym-2082560"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 788 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat8 a)
```

AST · строки 788–795

```
790 Объявляет — vfloat4 lo(svget_neonq_f32(a.m));
791 Вызывает haccumulate(accum, lo)
793 Объявляет — vfloat4 hi(svget_neonq_f32(svext_f32(a.m, a.m, 4)));
794 Вызывает haccumulate(accum, hi)
```

<a id="sym-2082561"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 802 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat8 & accum,vfloat8 a)
```

AST · строки 802–805

```
804 Обновляет accum операцией += с a
```

<a id="sym-2082562"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 812 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat8 a,vmask8 m)
```

AST · строки 812–816

```
814 Записывает в a значение select(vfloat8::zero(), a, m)
815 Вызывает haccumulate(accum, a)
```

<a id="sym-2082563"></a>

## haccumulate

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 823 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat8 & accum,vfloat8 a,vmask8 m)
```

AST · строки 823–826

```
825 Записывает в accum.m значение svadd_f32_m(m.m, accum.m, a.m)
```

<a id="sym-2082564"></a>

## sqrt

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 831 · function

```
ASTCENC_SIMD_INLINE vfloat8 sqrt(vfloat8 a)
```

AST · строки 831–834

```
833 Возвращает vfloat8(svsqrt_f32_x(svptrue_b32(), a.m))
```

<a id="sym-2082565"></a>

## gatherf

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 839 · function

```
ASTCENC_SIMD_INLINE vfloat8 gatherf(const float * base,vint8 indices)
```

AST · строки 839–842

```
841 Возвращает vfloat8(svld1_gather_s32index_f32(svptrue_b32(), base, indices.m))
```

<a id="sym-2082566"></a>

## gatherf_byte_inds

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 848 · function

```
ASTCENC_SIMD_INLINE vfloat8 gatherf_byte_inds(const float * base,const uint8_t * indices)
```

AST · строки 848–852

```
850 Объявляет — svint32_t offsets = svld1ub_s32(svptrue_b32(), indices);
851 Возвращает vfloat8(svld1_gather_s32index_f32(svptrue_b32(), base, offsets))
```

<a id="sym-2082567"></a>

## store

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 857 · function

```
ASTCENC_SIMD_INLINE void store(vfloat8 a,float * p)
```

AST · строки 857–860

```
859 Вызывает svst1_f32(svptrue_b32(), p, a.m)
```

<a id="sym-2082568"></a>

## storea

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 865 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat8 a,float * p)
```

AST · строки 865–868

```
867 Вызывает svst1_f32(svptrue_b32(), p, a.m)
```

<a id="sym-2082569"></a>

## float_to_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 873 · function

```
ASTCENC_SIMD_INLINE vint8 float_to_int(vfloat8 a)
```

AST · строки 873–876

```
875 Возвращает vint8(svcvt_s32_f32_x(svptrue_b32(), a.m))
```

<a id="sym-2082570"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 881 · function

```
ASTCENC_SIMD_INLINE vint8 float_to_int_rtn(vfloat8 a)
```

AST · строки 881–885

```
883 Записывает в a значение a + vfloat8(0.5f)
884 Возвращает vint8(svcvt_s32_f32_x(svptrue_b32(), a.m))
```

<a id="sym-2082571"></a>

## int_to_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 890 · function

```
ASTCENC_SIMD_INLINE vfloat8 int_to_float(vint8 a)
```

AST · строки 890–893

```
892 Возвращает vfloat8(svcvt_f32_s32_x(svptrue_b32(), a.m))
```

<a id="sym-2082572"></a>

## float_as_int

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 902 · function

```
ASTCENC_SIMD_INLINE vint8 float_as_int(vfloat8 a)
```

AST · строки 902–905

```
904 Возвращает vint8(svreinterpret_s32_f32(a.m))
```

<a id="sym-2082573"></a>

## int_as_float

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 914 · function

```
ASTCENC_SIMD_INLINE vfloat8 int_as_float(vint8 a)
```

AST · строки 914–917

```
916 Возвращает vfloat8(svreinterpret_f32_s32(a.m))
```

<a id="sym-2082574"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 944 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable8_16x8 & table,const uint8_t * data)
```

AST · строки 944–950

```
949 Записывает в table.t0 значение svld1_u8(svptrue_pat_b8(SV_VL16), data)
```

<a id="sym-2082575"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 955 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable8_32x8 & table,const uint8_t * data)
```

AST · строки 955–960

```
959 Записывает в table.t0 значение svld1_u8(svptrue_b8(), data)
```

<a id="sym-2082576"></a>

## vtable_prepare

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 965 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vtable8_64x8 & table,const uint8_t * data)
```

AST · строки 965–971

```
969 Записывает в table.t0 значение svld1_u8(svptrue_b8(), data)
970 Записывает в table.t1 значение svld1_u8(svptrue_b8(), data + 32)
```

<a id="sym-2082577"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 976 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_lookup_32bit(const vtable8_16x8 & tbl,vint8 idx)
```

AST · строки 976–986

```
981 Объявляет — svint32_8_t idx_masked = svorr_s32_x(svptrue_b32(), idx.m, svdup_s32(0xFFFFFF00));
982 Объявляет — svuint8_8_t idx_bytes = svreinterpret_u8_s32(idx_masked);
984 Объявляет — svuint8_8_t result = svtbl_u8(tbl.t0, idx_bytes);
985 Возвращает vint8(svreinterpret_s32_u8(result))
```

<a id="sym-2082578"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 991 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_lookup_32bit(const vtable8_32x8 & tbl,vint8 idx)
```

AST · строки 991–1001

```
996 Объявляет — svint32_8_t idx_masked = svorr_s32_x(svptrue_b32(), idx.m, svdup_s32(0xFFFFFF00));
997 Объявляет — svuint8_8_t idx_bytes = svreinterpret_u8_s32(idx_masked);
999 Объявляет — svuint8_8_t result = svtbl_u8(tbl.t0, idx_bytes);
1000 Возвращает vint8(svreinterpret_s32_u8(result))
```

<a id="sym-2082579"></a>

## vtable_lookup_32bit

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 1008 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_lookup_32bit(const vtable8_64x8 & tbl,vint8 idx)
```

AST · строки 1008–1023

```
1013 Объявляет — svint32_8_t idxm = svorr_s32_x(svptrue_b32(), idx.m, svdup_s32(0xFFFFFF00));
1015 Объявляет — svuint8_8_t idxm8 = svreinterpret_u8_s32(idxm);
1016 Объявляет — svuint8_8_t t0_lookup = svtbl_u8(tbl.t0, idxm8);
1018 Записывает в idxm8 значение svsub_u8_x(svptrue_b8(), idxm8, svdup_u8(32))
1019 Объявляет — svuint8_8_t t1_lookup = svtbl_u8(tbl.t1, idxm8);
1021 Объявляет — svuint8_8_t result = svorr_u8_x(svptrue_b32(), t0_lookup, t1_lookup);
1022 Возвращает vint8(svreinterpret_s32_u8(result))
```

<a id="sym-2082580"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 1033 · function

```
ASTCENC_SIMD_INLINE vint8 interleave_rgba8(vint8 r,vint8 g,vint8 b,vint8 a)
```

AST · строки 1033–1036

```
1035 Возвращает r + lsl<8>(g) + lsl<16>(b) + lsl<24>(a)
```

<a id="sym-2082581"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 1043 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(uint8_t * base,vint8 data,vmask8 mask)
```

AST · строки 1043–1046

```
1045 Вызывает svst1_s32(mask.m, reinterpret_cast<int32_t*>(base), data.m)
```

<a id="sym-2082582"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 1051 · function

```
ASTCENC_SIMD_INLINE void print(vint8 a)
```

AST · строки 1051–1057

```
1053 Объявляет — alignas(32) int v[8];
1054 Вызывает storea(a, v)
1055 Вызывает printf("v8_i32:\n  %8d %8d %8d %8d %8d %8d %8d %8d\n", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
```

<a id="sym-2082583"></a>

## printx

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 1062 · function

```
ASTCENC_SIMD_INLINE void printx(vint8 a)
```

AST · строки 1062–1068

```
1064 Объявляет — alignas(32) int v[8];
1065 Вызывает storea(a, v)
1066 Вызывает printf("v8_i32:\n  %08x %08x %08x %08x %08x %08x %08x %08x\n", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
```

<a id="sym-2082584"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 1073 · function

```
ASTCENC_SIMD_INLINE void print(vfloat8 a)
```

AST · строки 1073–1082

```
1075 Объявляет — alignas(32) float v[8];
1076 Вызывает storea(a, v)
1077 Вызывает printf("v8_f32:\n  %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f\n", static_cast<double>(v[0]), static_cast<double>(v[1]), static_cast<double>(v[2]), static_cast<double>(v[3]), static_cast<double>(v[4]), static_cast<double>(v[5]), static_cast<double>(v[6]), static_cast<double>(v[7]))
```

<a id="sym-2082585"></a>

## print

Source/ThirdParty/astcenc/5.0.1/Source/astcenc_vecmathlib_sve_8.h, строка 1087 · function

```
ASTCENC_SIMD_INLINE void print(vmask8 a)
```

AST · строки 1087–1090

```
1089 Вызывает print(select(vint8(0), vint8(1), a))
```

<a id="sym-2082586"></a>

## print_error

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 102 · function

```
void print_error(const char * format)
```

Передаёт управление fprintf с аргументами stderr, "%s", format. Сам вызов записан как отдельная инструкция.

AST · строки 102–106

```
105 Вызывает fprintf(stderr, "%s", format)
```

<a id="sym-2082587"></a>

## print_error

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 112 · function

```
void print_error(const char * format,_Args...args)
```

Передаёт управление fprintf с аргументами stderr, format, args.... Сам вызов записан как отдельная инструкция.

AST · строки 112–117

```
116 Вызывает fprintf(stderr, format, args...)
```

<a id="sym-2082588"></a>

## load_ncimage

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 129 · prototype

```
astcenc_image * load_ncimage(const char * filename,bool y_flip,bool & is_hdr,unsigned int & component_count)
```

Комментарий исходника

```
@brief Load uncompressed image.

@param filename               The file path on disk.
@param y_flip                 Should this image be Y flipped?
@param[out] is_hdr            Is the loaded image HDR?
@param[out] component_count   The number of components in the loaded image.

@return The astc image file, or nullptr on error.
```

<a id="sym-2082589"></a>

## load_png_with_wuffs

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 145 · prototype

```
astcenc_image * load_png_with_wuffs(const char * filename,bool y_flip,bool & is_hdr,unsigned int & component_count)
```

Комментарий исходника

```
@brief Load uncompressed PNG image.

@param filename               The file path on disk.
@param y_flip                 Should this image be Y flipped?
@param[out] is_hdr            Is the loaded image HDR?
@param[out] component_count   The number of components in the loaded image.

@return The astc image file, or nullptr on error.
```

<a id="sym-2082590"></a>

## store_ncimage

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 160 · prototype

```
bool store_ncimage(const astcenc_image * img,const char * filename,int y_flip)
```

Комментарий исходника

```
@brief Save an uncompressed image.

@param img        The source data for the image.
@param filename   The name of the file to save.
@param y_flip     Should the image be vertically flipped?

@return @c true if the image saved OK, @c false on error.
```

<a id="sym-2082591"></a>

## get_output_filename_enforced_bitness

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 176 · prototype

```
int get_output_filename_enforced_bitness(const char * filename)
```

Комментарий исходника

```
@brief Check if the output file type requires a specific bitness.

@param filename The file name, containing hte extension to check.

@return Valid values are:
    * -1 - error - unknown file type.
    *  0 - no enforced bitness.
    *  8 - enforced 8-bit UNORM.
    * 16 - enforced 16-bit FP16.
```

<a id="sym-2082592"></a>

## alloc_image

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 191 · prototype

```
astcenc_image * alloc_image(unsigned int bitness,unsigned int dim_x,unsigned int dim_y,unsigned int dim_z)
```

Комментарий исходника

```
@brief Allocate a new image in a canonical format.

Allocated images must be freed with a @c free_image() call.

@param bitness   The number of bits per component (8, 16, or 32).
@param dim_x     The width of the image, in texels.
@param dim_y     The height of the image, in texels.
@param dim_z     The depth of the image, in texels.

@return The allocated image, or @c nullptr on error.
```

<a id="sym-2082593"></a>

## free_image

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 202 · prototype

```
void free_image(astcenc_image * img)
```

Комментарий исходника

```
@brief Free an image.

@param img   The image to free.
```

<a id="sym-2082594"></a>

## determine_image_components

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 212 · prototype

```
int determine_image_components(const astcenc_image * img)
```

Комментарий исходника

```
@brief Determine the number of active components in an image.

@param img   The image to analyze.

@return The number of active components in the image.
```

<a id="sym-2082595"></a>

## load_cimage

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 223 · prototype

```
int load_cimage(const char * filename,astc_compressed_image & img)
```

Комментарий исходника

```
@brief Load a compressed .astc image.

@param filename   The file to load.
@param img        The image to populate with loaded data.

@return Non-zero on error, zero on success.
```

<a id="sym-2082596"></a>

## store_cimage

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 235 · prototype

```
int store_cimage(const astc_compressed_image & img,const char * filename)
```

Комментарий исходника

```
@brief Store a compressed .astc image.

@param img        The image to store.
@param filename   The file to save.

@return Non-zero on error, zero on success.
```

<a id="sym-2082597"></a>

## load_ktx_compressed_image

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 248 · prototype

```
bool load_ktx_compressed_image(const char * filename,bool & is_srgb,astc_compressed_image & img)
```

Комментарий исходника

```
@brief Load a compressed .ktx image.

@param filename   The file to load.
@param is_srgb    Is this an sRGB encoded file?
@param img        The image to populate with loaded data.

@return Non-zero on error, zero on success.
```

<a id="sym-2082598"></a>

## store_ktx_compressed_image

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 262 · prototype

```
bool store_ktx_compressed_image(const astc_compressed_image & img,const char * filename,bool is_srgb)
```

Комментарий исходника

```
@brief Store a compressed .ktx image.

@param img        The image to store.
@param filename   The file to store.
@param is_srgb    Is this an sRGB encoded file?

@return Non-zero on error, zero on success.
```

<a id="sym-2082599"></a>

## astc_img_from_floatx4_array

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 277 · prototype

```
astcenc_image * astc_img_from_floatx4_array(const float * data,unsigned int dim_x,unsigned int dim_y,bool y_flip)
```

Комментарий исходника

```
@brief Create an image from a 2D float data array.

@param data     The raw input data.
@param dim_x    The width of the image, in texels.
@param dim_y    The height of the image, in texels.
@param y_flip   Should this image be vertically flipped?

@return The populated image.
```

<a id="sym-2082600"></a>

## astc_img_from_unorm8x4_array

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 293 · prototype

```
astcenc_image * astc_img_from_unorm8x4_array(const uint8_t * data,unsigned int dim_x,unsigned int dim_y,bool y_flip)
```

Комментарий исходника

```
@brief Create an image from a 2D byte data array.

@param data     The raw input data.
@param dim_x    The width of the image, in texels.
@param dim_y    The height of the image, in texels.
@param y_flip   Should this image be vertically flipped?

@return The populated image.
```

<a id="sym-2082601"></a>

## floatx4_array_from_astc_img

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 310 · prototype

```
float * floatx4_array_from_astc_img(const astcenc_image * img,bool y_flip,unsigned int z_index)
```

Комментарий исходника

```
@brief Create a flattened RGBA FLOAT32 data array for a single slice from an image structure.

The returned data array is allocated with @c new[] and must be freed with a @c delete[] call.

@param img       The input image.
@param y_flip    Should the data in the array be Y flipped?
@param z_index   The slice index to convert.

@return The data array.
```

<a id="sym-2082602"></a>

## unorm8x4_array_from_astc_img

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 325 · prototype

```
uint8_t * unorm8x4_array_from_astc_img(const astcenc_image * img,bool y_flip)
```

Комментарий исходника

```
@brief Create a flattened RGBA UNORM8 data array from an image structure.

The returned data array is allocated with @c new[] and must be freed with a @c delete[] call.

@param img      The input image.
@param y_flip   Should the data in the array be Y flipped?

@return The data array.
```

<a id="sym-2082603"></a>

## astcenc_print_header

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 336 · prototype

```
void astcenc_print_header()
```

Комментарий исходника

```
@brief Print the tool copyright and version header to stdout.
```

<a id="sym-2082604"></a>

## astcenc_print_shorthelp

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 341 · prototype

```
void astcenc_print_shorthelp()
```

Комментарий исходника

```
@brief Print the tool copyright, version, and short-form help to stdout.
```

<a id="sym-2082605"></a>

## astcenc_print_longhelp

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 346 · prototype

```
void astcenc_print_longhelp()
```

Комментарий исходника

```
@brief Print the tool copyright, version, and long-form help to stdout.
```

<a id="sym-2082606"></a>

## compute_error_metrics

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 359 · prototype

```
void compute_error_metrics(bool compute_hdr_metrics,bool compute_normal_metrics,int input_components,const astcenc_image * img1,const astcenc_image * img2,int fstop_lo,int fstop_hi)
```

Комментарий исходника

```
@brief Compute error metrics comparing two images.

@param compute_hdr_metrics      True if HDR metrics should be computed.
@param compute_normal_metrics   True if normal map metrics should be computed.
@param input_components         The number of input color components.
@param img1                     The original image.
@param img2                     The compressed image.
@param fstop_lo                 The low exposure fstop (HDR only).
@param fstop_hi                 The high exposure fstop (HDR only).
```

<a id="sym-2082607"></a>

## get_time

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 373 · prototype

```
double get_time()
```

Комментарий исходника

```
@brief Get the current time.

@return The current time in seconds since arbitrary epoch.
```

<a id="sym-2082608"></a>

## get_cpu_count

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 380 · prototype

```
int get_cpu_count()
```

Комментарий исходника

```
@brief Get the number of CPU cores.

@return The number of online or onlineable CPU cores in the system.
```

<a id="sym-2082609"></a>

## launch_threads

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 394 · prototype

```
void launch_threads(const char * operation,int thread_count,void (* func)(int,int,void *),void * payload)
```

Комментарий исходника

```
@brief Launch N worker threads and wait for them to complete.

All threads run the same thread function, and have the same thread payload, but are given a
unique thread ID (0 .. N-1) as a parameter to the run function to allow thread-specific behavior.

@param operation      The name of the operation for this async task.
@param thread_count   The number of threads to spawn.
@param func           The function to execute. Must have the signature:
                      void (int thread_count, int thread_id, void* payload)
@param payload        Pointer to an opaque thread payload object.
```

<a id="sym-2082610"></a>

## set_thread_name

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 407 · prototype

```
void set_thread_name(const char * name)
```

Комментарий исходника

```
@brief Set the current thread name to a string value.

For portability strings should be no longer than 16 characters.

@param name   The thread name.
```

<a id="sym-2082611"></a>

## astcenc_main

Source/ThirdParty/astcenc/5.0.1/Source/astcenccli_internal.h, строка 418 · prototype

```
int astcenc_main(int argc,char ** argv)
```

Комментарий исходника

```
@brief The main entry point.

@param argc   The number of arguments.
@param argv   The vector of arguments.

@return 0 on success, non-zero otherwise.
```

<a id="sym-2082612"></a>

## operator |=

Source/ThirdParty/astcenc/astc_thunk.h, строка 57 · function

```
EAstcEncThunk_Flags & operator |=(EAstcEncThunk_Flags & Lhs,EAstcEncThunk_Flags Rhs)
```

Границы Ctags · строки 57–60

```
59 Возвращает Lhs = (EAstcEncThunk_Flags)((__underlying_type(EAstcEncThunk_Flags))Lhs | (__underlying_type(EAstcEncThunk_Flags))Rhs)
```

<a id="sym-2082613"></a>

## operator &

Source/ThirdParty/astcenc/astc_thunk.h, строка 62 · function

```
bool operator &(EAstcEncThunk_Flags Lhs,EAstcEncThunk_Flags Rhs)
```

AST · строки 62–65

```
64 Возвращает ((__underlying_type(EAstcEncThunk_Flags))Lhs & (__underlying_type(EAstcEncThunk_Flags))Rhs) != 0
```

<a id="sym-2082614"></a>

## AstcEncThunk_SetAllocators

Source/ThirdParty/astcenc/astc_thunk.h, строка 133 · prototype

```
EXTERNC EXPORTDLL void AstcEncThunk_SetAllocators(AstcThunk_MallocFnType * MallocFn,AstcThunk_FreeFnType * FreeFn)
```

Комментарий исходника

```
Should be called once before any other calls.
```

<a id="sym-2082615"></a>

## AstcEncThunk_Create

Source/ThirdParty/astcenc/astc_thunk.h, строка 136 · prototype

```
EXTERNC EXPORTDLL char const * AstcEncThunk_Create(const FAstcEncThunk_CreateParams & CreateParams,AstcEncThunk_Context * OutContext)
```

Комментарий исходника

```
Returns the underlying string representation of the ASTC error on failure, or nullptr on success.
```

<a id="sym-2082616"></a>

## AstcEncThunk_DoWork

Source/ThirdParty/astcenc/astc_thunk.h, строка 139 · prototype

```
EXTERNC EXPORTDLL char const * AstcEncThunk_DoWork(AstcEncThunk_Context Context,uint32_t TaskIndex)
```

Комментарий исходника

```
Returns the underlying string representation of the ASTC error on failure, or nullptr on success.
```

<a id="sym-2082617"></a>

## AstcEncThunk_Destroy

Source/ThirdParty/astcenc/astc_thunk.h, строка 142 · prototype

```
EXTERNC EXPORTDLL void AstcEncThunk_Destroy(AstcEncThunk_Context Context)
```

Комментарий исходника

```
Frees the context created by AstcEncThunk_Create. Valid (nop) to pass nullptr.
```

<a id="sym-2082618"></a>

## xmp_create_context

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 290 · prototype

```
EXPORT xmp_context xmp_create_context(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082619"></a>

## xmp_free_context

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 291 · prototype

```
EXPORT void xmp_free_context(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082620"></a>

## xmp_test_module

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 292 · prototype

```
EXPORT int xmp_test_module(char *,struct xmp_test_info *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082621"></a>

## xmp_load_module

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 293 · prototype

```
EXPORT int xmp_load_module(xmp_context,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082622"></a>

## xmp_scan_module

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 294 · prototype

```
EXPORT void xmp_scan_module(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082623"></a>

## xmp_release_module

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 295 · prototype

```
EXPORT void xmp_release_module(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082624"></a>

## xmp_start_player

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 296 · prototype

```
EXPORT int xmp_start_player(xmp_context,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082625"></a>

## xmp_play_frame

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 297 · prototype

```
EXPORT int xmp_play_frame(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082626"></a>

## xmp_play_buffer

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 298 · prototype

```
EXPORT int xmp_play_buffer(xmp_context,void *,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082627"></a>

## xmp_get_frame_info

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 299 · prototype

```
EXPORT void xmp_get_frame_info(xmp_context,struct xmp_frame_info *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082628"></a>

## xmp_end_player

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 300 · prototype

```
EXPORT void xmp_end_player(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082629"></a>

## xmp_inject_event

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 301 · prototype

```
EXPORT void xmp_inject_event(xmp_context,int,struct xmp_event *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082630"></a>

## xmp_get_module_info

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 302 · prototype

```
EXPORT void xmp_get_module_info(xmp_context,struct xmp_module_info *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082631"></a>

## xmp_get_format_list

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 303 · prototype

```
EXPORT char ** xmp_get_format_list(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082632"></a>

## xmp_next_position

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 304 · prototype

```
EXPORT int xmp_next_position(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082633"></a>

## xmp_prev_position

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 305 · prototype

```
EXPORT int xmp_prev_position(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082634"></a>

## xmp_set_position

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 306 · prototype

```
EXPORT int xmp_set_position(xmp_context,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082635"></a>

## xmp_stop_module

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 307 · prototype

```
EXPORT void xmp_stop_module(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082636"></a>

## xmp_restart_module

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 308 · prototype

```
EXPORT void xmp_restart_module(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082637"></a>

## xmp_seek_time

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 309 · prototype

```
EXPORT int xmp_seek_time(xmp_context,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082638"></a>

## xmp_channel_mute

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 310 · prototype

```
EXPORT int xmp_channel_mute(xmp_context,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082639"></a>

## xmp_channel_vol

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 311 · prototype

```
EXPORT int xmp_channel_vol(xmp_context,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082640"></a>

## xmp_set_player

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 312 · prototype

```
EXPORT int xmp_set_player(xmp_context,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082641"></a>

## xmp_get_player

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 313 · prototype

```
EXPORT int xmp_get_player(xmp_context,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082642"></a>

## xmp_set_instrument_path

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 314 · prototype

```
EXPORT int xmp_set_instrument_path(xmp_context,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082643"></a>

## xmp_load_module_from_memory

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 315 · prototype

```
EXPORT int xmp_load_module_from_memory(xmp_context,void *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082644"></a>

## xmp_start_smix

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 318 · prototype

```
EXPORT int xmp_start_smix(xmp_context,int,int)
```

Комментарий исходника

```
External sample mixer API
```

<a id="sym-2082645"></a>

## xmp_end_smix

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 319 · prototype

```
EXPORT void xmp_end_smix(xmp_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082646"></a>

## xmp_smix_play_instrument

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 320 · prototype

```
EXPORT int xmp_smix_play_instrument(xmp_context,int,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082647"></a>

## xmp_smix_play_sample

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 321 · prototype

```
EXPORT int xmp_smix_play_sample(xmp_context,int,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082648"></a>

## xmp_smix_channel_pan

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 322 · prototype

```
EXPORT int xmp_smix_channel_pan(xmp_context,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082649"></a>

## xmp_smix_load_sample

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 323 · prototype

```
EXPORT int xmp_smix_load_sample(xmp_context,int,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082650"></a>

## xmp_smix_release_sample

Source/ThirdParty/coremod/coremod-4.2.6/include/coremod/xmp.h, строка 324 · prototype

```
EXPORT int xmp_smix_release_sample(xmp_context,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082651"></a>

## FMP3Decoder::FMP3Decoder

Source/ThirdParty/dr_libs/dr_libs/include/dr_libs_mp3decoder.h, строка 6 · prototype

```
FMP3Decoder::FMP3Decoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082652"></a>

## FMP3Decoder::~FMP3Decoder

Source/ThirdParty/dr_libs/dr_libs/include/dr_libs_mp3decoder.h, строка 7 · prototype

```
FMP3Decoder::~FMP3Decoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082653"></a>

## FMP3Decoder::Decode

Source/ThirdParty/dr_libs/dr_libs/include/dr_libs_mp3decoder.h, строка 18 · prototype

```
int FMP3Decoder::Decode(FFrameInfo * OutFrameInfo,float * OutDecodedPCM,int InOutDecodedPCMSize,const unsigned char * InCompressedData,int InCompressedDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082654"></a>

## FMP3Decoder::Reset

Source/ThirdParty/dr_libs/dr_libs/include/dr_libs_mp3decoder.h, строка 19 · prototype

```
void FMP3Decoder::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082655"></a>

## Etc::Encode

Source/ThirdParty/etc2comp/EtcLib/Etc/Etc.h, строка 44 · prototype

```
void Etc::Encode(float * a_pafSourceRGBA,unsigned int a_uiSourceWidth,unsigned int a_uiSourceHeight,Image::Format a_format,ErrorMetric a_eErrMetric,float a_fEffort,unsigned int a_uiJobs,unsigned int a_uimaxJobs,unsigned char ** a_ppaucEncodingBits,unsigned int * a_puiEncodingBitsBytes,unsigned int * a_puiExtendedWidth,unsigned int * a_puiExtendedHeight,int * a_piEncodingTime_ms,bool a_bVerboseOutput=false)
```

Комментарий исходника

```
C-style inteface to the encoder
```

<a id="sym-2082656"></a>

## Etc::EncodeMipmaps

Source/ThirdParty/etc2comp/EtcLib/Etc/Etc.h, строка 58 · prototype

```
void Etc::EncodeMipmaps(float * a_pafSourceRGBA,unsigned int a_uiSourceWidth,unsigned int a_uiSourceHeight,Image::Format a_format,ErrorMetric a_eErrMetric,float a_fEffort,unsigned int a_uiJobs,unsigned int a_uiMaxJobs,unsigned int a_uiMaxMipmaps,unsigned int a_uiMipFilterFlags,RawImage * a_pMipmaps,int * a_piEncodingTime_ms,bool a_bVerboseOutput=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082657"></a>

## Etc::LogToLinear

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColor.h, строка 24 · function

```
float Etc::LogToLinear(float a_fLog)
```

AST · строки 24–37

```
26 Объявляет — static const float ALPHA = 0.055f;
27 Объявляет — static const float ONE_PLUS_ALPHA = 1.0f + ALPHA;
29 Если (a_fLog <= 0.04045f)
31   Возвращает a_fLog / 12.92f
33 Иначе
35   Возвращает powf((a_fLog + ALPHA) / ONE_PLUS_ALPHA, 2.4f)
```

<a id="sym-2082658"></a>

## Etc::LinearToLog

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColor.h, строка 39 · function

```
float Etc::LinearToLog(float & a_fLinear)
```

AST · строки 39–52

```
41 Объявляет — static const float ALPHA = 0.055f;
42 Объявляет — static const float ONE_PLUS_ALPHA = 1.0f + ALPHA;
44 Если (a_fLinear <= 0.0031308f)
46   Возвращает 12.92f * a_fLinear
48 Иначе
50   Возвращает ONE_PLUS_ALPHA * powf(a_fLinear, (1.0f/2.4f)) - ALPHA
```

<a id="sym-2082659"></a>

## Etc::ColorFloatRGBA::ColorFloatRGBA

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 31 · function

```
Etc::ColorFloatRGBA::ColorFloatRGBA(void)
```

AST · строки 31–34

```
33 Записывает в fR значение fG = fB = fA = 0.0f
```

<a id="sym-2082660"></a>

## Etc::ColorFloatRGBA::ColorFloatRGBA

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 36 · function

```
Etc::ColorFloatRGBA::ColorFloatRGBA(float a_fR,float a_fG,float a_fB,float a_fA)
```

AST · строки 36–42

```
38 Записывает в fR значение a_fR
39 Записывает в fG значение a_fG
40 Записывает в fB значение a_fB
41 Записывает в fA значение a_fA
```

<a id="sym-2082661"></a>

## Etc::ColorFloatRGBA::operator +

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 44 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::operator +(ColorFloatRGBA & a_rfrgba)
```

AST · строки 44–52

```
46 Объявляет — ColorFloatRGBA frgba;
47 Записывает в frgba.fR значение fR + a_rfrgba.fR
48 Записывает в frgba.fG значение fG + a_rfrgba.fG
49 Записывает в frgba.fB значение fB + a_rfrgba.fB
50 Записывает в frgba.fA значение fA + a_rfrgba.fA
51 Возвращает frgba
```

<a id="sym-2082662"></a>

## Etc::ColorFloatRGBA::operator +

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 54 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::operator +(float a_f)
```

AST · строки 54–62

```
56 Объявляет — ColorFloatRGBA frgba;
57 Записывает в frgba.fR значение fR + a_f
58 Записывает в frgba.fG значение fG + a_f
59 Записывает в frgba.fB значение fB + a_f
60 Записывает в frgba.fA значение fA
61 Возвращает frgba
```

<a id="sym-2082663"></a>

## Etc::ColorFloatRGBA::operator -

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 64 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::operator -(float a_f)
```

AST · строки 64–72

```
66 Объявляет — ColorFloatRGBA frgba;
67 Записывает в frgba.fR значение fR - a_f
68 Записывает в frgba.fG значение fG - a_f
69 Записывает в frgba.fB значение fB - a_f
70 Записывает в frgba.fA значение fA
71 Возвращает frgba
```

<a id="sym-2082664"></a>

## Etc::ColorFloatRGBA::operator -

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 74 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::operator -(ColorFloatRGBA & a_rfrgba)
```

AST · строки 74–82

```
76 Объявляет — ColorFloatRGBA frgba;
77 Записывает в frgba.fR значение fR - a_rfrgba.fR
78 Записывает в frgba.fG значение fG - a_rfrgba.fG
79 Записывает в frgba.fB значение fB - a_rfrgba.fB
80 Записывает в frgba.fA значение fA - a_rfrgba.fA
81 Возвращает frgba
```

<a id="sym-2082665"></a>

## Etc::ColorFloatRGBA::operator *

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 84 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::operator *(float a_f)
```

AST · строки 84–93

```
86 Объявляет — ColorFloatRGBA frgba;
87 Записывает в frgba.fR значение fR * a_f
88 Записывает в frgba.fG значение fG * a_f
89 Записывает в frgba.fB значение fB * a_f
90 Записывает в frgba.fA значение fA
92 Возвращает frgba
```

<a id="sym-2082666"></a>

## Etc::ColorFloatRGBA::ScaleRGB

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 95 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ScaleRGB(float a_f)
```

AST · строки 95–104

```
97 Объявляет — ColorFloatRGBA frgba;
98 Записывает в frgba.fR значение a_f * fR
99 Записывает в frgba.fG значение a_f * fG
100 Записывает в frgba.fB значение a_f * fB
101 Записывает в frgba.fA значение fA
103 Возвращает frgba
```

<a id="sym-2082667"></a>

## Etc::ColorFloatRGBA::RoundRGB

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 106 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::RoundRGB(void)
```

AST · строки 106–114

```
108 Объявляет — ColorFloatRGBA frgba;
109 Записывает в frgba.fR значение roundf(fR)
110 Записывает в frgba.fG значение roundf(fG)
111 Записывает в frgba.fB значение roundf(fB)
113 Возвращает frgba
```

<a id="sym-2082668"></a>

## Etc::ColorFloatRGBA::ToLinear

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 116 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ToLinear()
```

AST · строки 116–125

```
118 Объявляет — ColorFloatRGBA frgbaLinear;
119 Записывает в frgbaLinear.fR значение LogToLinear(fR)
120 Записывает в frgbaLinear.fG значение LogToLinear(fG)
121 Записывает в frgbaLinear.fB значение LogToLinear(fB)
122 Записывает в frgbaLinear.fA значение fA
124 Возвращает frgbaLinear
```

<a id="sym-2082669"></a>

## Etc::ColorFloatRGBA::ToLog

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 127 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ToLog(void)
```

AST · строки 127–136

```
129 Объявляет — ColorFloatRGBA frgbaLog;
130 Записывает в frgbaLog.fR значение LinearToLog(fR)
131 Записывает в frgbaLog.fG значение LinearToLog(fG)
132 Записывает в frgbaLog.fB значение LinearToLog(fB)
133 Записывает в frgbaLog.fA значение fA
135 Возвращает frgbaLog
```

<a id="sym-2082670"></a>

## Etc::ColorFloatRGBA::ConvertFromRGBA8

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 138 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ConvertFromRGBA8(unsigned char a_ucR,unsigned char a_ucG,unsigned char a_ucB,unsigned char a_ucA)
```

AST · строки 138–149

```
141 Объявляет — ColorFloatRGBA frgba;
143 Записывает в frgba.fR значение (float)a_ucR / 255.0f
144 Записывает в frgba.fG значение (float)a_ucG / 255.0f
145 Записывает в frgba.fB значение (float)a_ucB / 255.0f
146 Записывает в frgba.fA значение (float)a_ucA / 255.0f
148 Возвращает frgba
```

<a id="sym-2082671"></a>

## Etc::ColorFloatRGBA::ConvertFromRGB4

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 151 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ConvertFromRGB4(unsigned char a_ucR4,unsigned char a_ucG4,unsigned char a_ucB4)
```

AST · строки 151–167

```
155 Объявляет — ColorFloatRGBA frgba;
157 Объявляет — unsigned char ucR8 = (unsigned char)((a_ucR4 << 4) + a_ucR4);
158 Объявляет — unsigned char ucG8 = (unsigned char)((a_ucG4 << 4) + a_ucG4);
159 Объявляет — unsigned char ucB8 = (unsigned char)((a_ucB4 << 4) + a_ucB4);
161 Записывает в frgba.fR значение (float)ucR8 / 255.0f
162 Записывает в frgba.fG значение (float)ucG8 / 255.0f
163 Записывает в frgba.fB значение (float)ucB8 / 255.0f
164 Записывает в frgba.fA значение 1.0f
166 Возвращает frgba
```

<a id="sym-2082672"></a>

## Etc::ColorFloatRGBA::ConvertFromRGB5

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 169 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ConvertFromRGB5(unsigned char a_ucR5,unsigned char a_ucG5,unsigned char a_ucB5)
```

AST · строки 169–185

```
173 Объявляет — ColorFloatRGBA frgba;
175 Объявляет — unsigned char ucR8 = (unsigned char)((a_ucR5 << 3) + (a_ucR5 >> 2));
176 Объявляет — unsigned char ucG8 = (unsigned char)((a_ucG5 << 3) + (a_ucG5 >> 2));
177 Объявляет — unsigned char ucB8 = (unsigned char)((a_ucB5 << 3) + (a_ucB5 >> 2));
179 Записывает в frgba.fR значение (float)ucR8 / 255.0f
180 Записывает в frgba.fG значение (float)ucG8 / 255.0f
181 Записывает в frgba.fB значение (float)ucB8 / 255.0f
182 Записывает в frgba.fA значение 1.0f
184 Возвращает frgba
```

<a id="sym-2082673"></a>

## Etc::ColorFloatRGBA::ConvertFromR6G7B6

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 187 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ConvertFromR6G7B6(unsigned char a_ucR6,unsigned char a_ucG7,unsigned char a_ucB6)
```

AST · строки 187–203

```
191 Объявляет — ColorFloatRGBA frgba;
193 Объявляет — unsigned char ucR8 = (unsigned char)((a_ucR6 << 2) + (a_ucR6 >> 4));
194 Объявляет — unsigned char ucG8 = (unsigned char)((a_ucG7 << 1) + (a_ucG7 >> 6));
195 Объявляет — unsigned char ucB8 = (unsigned char)((a_ucB6 << 2) + (a_ucB6 >> 4));
197 Записывает в frgba.fR значение (float)ucR8 / 255.0f
198 Записывает в frgba.fG значение (float)ucG8 / 255.0f
199 Записывает в frgba.fB значение (float)ucB8 / 255.0f
200 Записывает в frgba.fA значение 1.0f
202 Возвращает frgba
```

<a id="sym-2082674"></a>

## Etc::ColorFloatRGBA::QuantizeR4G4B4

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 206 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::QuantizeR4G4B4(void) const
```

AST · строки 206–224

```
208 Объявляет — ColorFloatRGBA frgba = *this;
211 Записывает в frgba значение frgba.ClampRGB().ScaleRGB(15.0f).RoundRGB()
212 Объявляет — unsigned int uiR4 = (unsigned int)frgba.fR;
213 Объявляет — unsigned int uiG4 = (unsigned int)frgba.fG;
214 Объявляет — unsigned int uiB4 = (unsigned int)frgba.fB;
217 Записывает в frgba.fR значение (float) ((uiR4 << 4) + uiR4)
218 Записывает в frgba.fG значение (float) ((uiG4 << 4) + uiG4)
219 Записывает в frgba.fB значение (float) ((uiB4 << 4) + uiB4)
221 Записывает в frgba значение frgba.ScaleRGB(1.0f/255.0f)
223 Возвращает frgba
```

<a id="sym-2082675"></a>

## Etc::ColorFloatRGBA::QuantizeR5G5B5

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 227 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::QuantizeR5G5B5(void) const
```

AST · строки 227–245

```
229 Объявляет — ColorFloatRGBA frgba = *this;
232 Записывает в frgba значение frgba.ClampRGB().ScaleRGB(31.0f).RoundRGB()
233 Объявляет — unsigned int uiR5 = (unsigned int)frgba.fR;
234 Объявляет — unsigned int uiG5 = (unsigned int)frgba.fG;
235 Объявляет — unsigned int uiB5 = (unsigned int)frgba.fB;
238 Записывает в frgba.fR значение (float)((uiR5 << 3) + (uiR5 >> 2))
239 Записывает в frgba.fG значение (float)((uiG5 << 3) + (uiG5 >> 2))
240 Записывает в frgba.fB значение (float)((uiB5 << 3) + (uiB5 >> 2))
242 Записывает в frgba значение frgba.ScaleRGB(1.0f / 255.0f)
244 Возвращает frgba
```

<a id="sym-2082676"></a>

## Etc::ColorFloatRGBA::QuantizeR6G7B6

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 248 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::QuantizeR6G7B6(void) const
```

AST · строки 248–267

```
250 Объявляет — ColorFloatRGBA frgba = *this;
253 Объявляет — ColorFloatRGBA frgba6 = frgba.ClampRGB().ScaleRGB(63.0f).RoundRGB();
254 Объявляет — ColorFloatRGBA frgba7 = frgba.ClampRGB().ScaleRGB(127.0f).RoundRGB();
255 Объявляет — unsigned int uiR6 = (unsigned int)frgba6.fR;
256 Объявляет — unsigned int uiG7 = (unsigned int)frgba7.fG;
257 Объявляет — unsigned int uiB6 = (unsigned int)frgba6.fB;
260 Записывает в frgba.fR значение (float)((uiR6 << 2) + (uiR6 >> 4))
261 Записывает в frgba.fG значение (float)((uiG7 << 1) + (uiG7 >> 6))
262 Записывает в frgba.fB значение (float)((uiB6 << 2) + (uiB6 >> 4))
264 Записывает в frgba значение frgba.ScaleRGB(1.0f / 255.0f)
266 Возвращает frgba
```

<a id="sym-2082677"></a>

## Etc::ColorFloatRGBA::ClampRGB

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 269 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ClampRGB(void)
```

AST · строки 269–280

```
271 Объявляет — ColorFloatRGBA frgba = *this;
272 Если (frgba.fR < 0.0f)
272   Записывает в frgba.fR значение 0.0f
273 Если (frgba.fR > 1.0f)
273   Записывает в frgba.fR значение 1.0f
274 Если (frgba.fG < 0.0f)
274   Записывает в frgba.fG значение 0.0f
275 Если (frgba.fG > 1.0f)
275   Записывает в frgba.fG значение 1.0f
276 Если (frgba.fB < 0.0f)
276   Записывает в frgba.fB значение 0.0f
277 Если (frgba.fB > 1.0f)
277   Записывает в frgba.fB значение 1.0f
279 Возвращает frgba
```

<a id="sym-2082678"></a>

## Etc::ColorFloatRGBA::ClampRGBA

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 282 · function

```
ColorFloatRGBA Etc::ColorFloatRGBA::ClampRGBA(void)
```

AST · строки 282–295

```
284 Объявляет — ColorFloatRGBA frgba = *this;
285 Если (frgba.fR < 0.0f)
285   Записывает в frgba.fR значение 0.0f
286 Если (frgba.fR > 1.0f)
286   Записывает в frgba.fR значение 1.0f
287 Если (frgba.fG < 0.0f)
287   Записывает в frgba.fG значение 0.0f
288 Если (frgba.fG > 1.0f)
288   Записывает в frgba.fG значение 1.0f
289 Если (frgba.fB < 0.0f)
289   Записывает в frgba.fB значение 0.0f
290 Если (frgba.fB > 1.0f)
290   Записывает в frgba.fB значение 1.0f
291 Если (frgba.fA < 0.0f)
291   Записывает в frgba.fA значение 0.0f
292 Если (frgba.fA > 1.0f)
292   Записывает в frgba.fA значение 1.0f
294 Возвращает frgba
```

<a id="sym-2082679"></a>

## Etc::ColorFloatRGBA::IntRed

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 297 · function

```
int Etc::ColorFloatRGBA::IntRed(float a_fScale)
```

AST · строки 297–300

```
299 Возвращает (int)roundf(fR * a_fScale)
```

<a id="sym-2082680"></a>

## Etc::ColorFloatRGBA::IntGreen

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 302 · function

```
int Etc::ColorFloatRGBA::IntGreen(float a_fScale)
```

AST · строки 302–305

```
304 Возвращает (int)roundf(fG * a_fScale)
```

<a id="sym-2082681"></a>

## Etc::ColorFloatRGBA::IntBlue

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 307 · function

```
int Etc::ColorFloatRGBA::IntBlue(float a_fScale)
```

AST · строки 307–310

```
309 Возвращает (int)roundf(fB * a_fScale)
```

<a id="sym-2082682"></a>

## Etc::ColorFloatRGBA::IntAlpha

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcColorFloatRGBA.h, строка 312 · function

```
int Etc::ColorFloatRGBA::IntAlpha(float a_fScale)
```

AST · строки 312–315

```
314 Возвращает (int)roundf(fA * a_fScale)
```

<a id="sym-2082683"></a>

## Etc::FilterBox

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 37 · prototype

```
double Etc::FilterBox(double t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082684"></a>

## Etc::FilterLinear

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 38 · prototype

```
double Etc::FilterLinear(double t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082685"></a>

## Etc::FilterLanczos3

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 39 · prototype

```
double Etc::FilterLanczos3(double t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082686"></a>

## Etc::FilterTwoPass

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 41 · prototype

```
int Etc::FilterTwoPass(RGBCOLOR * pSrcImage,int srcWidth,int srcHeight,RGBCOLOR * pDestImage,int destWidth,int destHeight,unsigned int wrapFlags,double (* FilterProc)(double))
```

Реализация для этой записи пока не установлена.

<a id="sym-2082687"></a>

## Etc::FilterResample

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 43 · prototype

```
void Etc::FilterResample(RGBCOLOR * pSrcImage,int srcWidth,int srcHeight,RGBCOLOR * pDstImage,int dstWidth,int dstHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082688"></a>

## Etc::CalcContributions

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 47 · prototype

```
void Etc::CalcContributions(int srcSize,int destSize,double filterSize,bool wrap,double (* FilterProc)(double),FilterWeights contrib[])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 169](symbols-2083.md#sym-2082690)

<a id="sym-2082689"></a>

## Etc::FilterResample

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 50 · function

```
void Etc::FilterResample(T * pSrcImage,int srcWidth,int srcHeight,T * pDstImage,int dstWidth,int dstHeight)
```

AST · строки 50–126

```
52 Объявляет — float xScale;
53 Объявляет — float yScale;
55 Объявляет — T *pSrcPixel;
56 Объявляет — T *pDstPixel;
58 Записывает в xScale значение (float)srcWidth / dstWidth
59 Записывает в yScale значение (float)srcHeight / dstHeight
61 Цикл — for (int iRow = 0; iRow < dstHeight; iRow++)
63   Цикл — for (int iCol = 0; iCol < dstWidth; iCol++)
65     Объявляет — int samples;
66     Объявляет — int iFirstSampleRow;
67     Объявляет — int iFirstSampleCol;
68     Объявляет — int iLastSampleRow;
69     Объявляет — int iLastSampleCol;
70     Объявляет — float red;
71     Объявляет — float green;
72     Объявляет — float blue;
73     Объявляет — float alpha;
75     Записывает в iFirstSampleRow значение (int)(iRow * yScale)
76     Записывает в iLastSampleRow значение (int)ceil(iFirstSampleRow + yScale - 1)
77     Если (iLastSampleRow >= srcHeight)
79       Записывает в iLastSampleRow значение srcHeight - 1
82     Записывает в iFirstSampleCol значение (int)(iCol * xScale)
83     Записывает в iLastSampleCol значение (int)ceil(iFirstSampleCol + xScale - 1)
84     Если (iLastSampleCol >= srcWidth)
86       Записывает в iLastSampleCol значение srcWidth - 1
89     Записывает в samples значение 0
90     Записывает в red значение 0.f
91     Записывает в green значение 0.f
92     Записывает в blue значение 0.f
93     Записывает в alpha значение 0.f
94     Цикл — for (int iSampleRow = iFirstSampleRow; iSampleRow <= iLastSampleRow; iSampleRow++)
96       Цикл — for (int iSampleCol = iFirstSampleCol; iSampleCol <= iLastSampleCol; iSampleCol++)
98         Записывает в pSrcPixel значение pSrcImage + (iSampleRow * srcWidth + iSampleCol) * 4
99         Обновляет red операцией += с static_cast<float>(pSrcPixel[0])
100         Обновляет green операцией += с static_cast<float>(pSrcPixel[1])
101         Обновляет blue операцией += с static_cast<float>(pSrcPixel[2])
102         Обновляет alpha операцией += с static_cast<float>(pSrcPixel[3])
104         Операция — samples++
108     Записывает в pDstPixel значение pDstImage + (iRow * dstWidth + iCol) * 4
109     Если (samples > 0)
111       Записывает в pDstPixel[0] значение static_cast<T>(red / samples)
112       Записывает в pDstPixel[1] значение static_cast<T>(green / samples)
113       Записывает в pDstPixel[2] значение static_cast<T>(blue / samples)
114       Записывает в pDstPixel[3] значение static_cast<T>(alpha / samples)
116     Иначе
118       Записывает в pDstPixel[0] значение static_cast<T>(red)
119       Записывает в pDstPixel[1] значение static_cast<T>(green)
120       Записывает в pDstPixel[2] значение static_cast<T>(blue)
121       Записывает в pDstPixel[3] значение static_cast<T>(alpha)
```

<a id="sym-2082690"></a>

## Etc::FilterTwoPass

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcFilter.h, строка 140 · function

```
int Etc::FilterTwoPass(T * pSrcImage,int srcWidth,int srcHeight,T * pDestImage,int destWidth,int destHeight,unsigned int wrapFlags,double (* FilterProc)(double))
```

AST · строки 140–241

```
143 Объявляет — const int numComponents = 4;
144 Объявляет — FilterWeights *contrib;
145 Объявляет — T *pPixel;
146 Объявляет — T *pTempImage;
147 Объявляет — double dRed;
148 Объявляет — double dGreen;
149 Объявляет — double dBlue;
150 Объявляет — double dAlpha;
151 Объявляет — double filterSize = 3.0;
153 Объявляет — int maxDim = (srcWidth>srcHeight) ? srcWidth : srcHeight;
154 Записывает в contrib значение new FilterWeights[maxDim]
159 Записывает в pTempImage значение new T[destWidth * srcHeight * numComponents]
160 Если (pTempImage == NULL)
162   Возвращает 0
168 Объявляет — bool bWrapHorizontal = !!(wrapFlags&FILTER_WRAP_X);
169 Вызывает CalcContributions(srcWidth, destWidth, filterSize, bWrapHorizontal, FilterProc, contrib)
170 Цикл — for (int iRow = 0; iRow < srcHeight; iRow++)
172   Цикл — for (int iCol = 0; iCol < destWidth; iCol++)
174     Записывает в dRed значение 0
175     Записывает в dGreen значение 0
176     Записывает в dBlue значение 0
177     Записывает в dAlpha значение 0
179     Цикл — for (int iWeight = 0; iWeight < contrib[iCol].numWeights; iWeight++)
181       Объявляет — int iSrcCol = iWeight + contrib[iCol].first;
182       Если (bWrapHorizontal)
184         Записывает в iSrcCol значение (iSrcCol < 0)?(srcWidth+iSrcCol):(iSrcCol >= srcWidth)?(iSrcCol-srcWidth):iSrcCol
186       Объявляет — T* pSrcPixel = pSrcImage + ((iRow * srcWidth) + iSrcCol)*numComponents;
187       Обновляет dRed операцией += с contrib[iCol].weight[iWeight] * pSrcPixel[0]
188       Обновляет dGreen операцией += с contrib[iCol].weight[iWeight] * pSrcPixel[1]
189       Обновляет dBlue операцией += с contrib[iCol].weight[iWeight] * pSrcPixel[2]
190       Обновляет dAlpha операцией += с contrib[iCol].weight[iWeight] * pSrcPixel[3]
193     Записывает в pPixel значение pTempImage + ((iRow * destWidth) + iCol)*numComponents
194     Записывает в pPixel[0] значение static_cast<T>(std::max(0.0, std::min(255.0, dRed)))
195     Записывает в pPixel[1] значение static_cast<T>(std::max(0.0, std::min(255.0, dGreen)))
196     Записывает в pPixel[2] значение static_cast<T>(std::max(0.0, std::min(255.0, dBlue)))
197     Записывает в pPixel[3] значение static_cast<T>(std::max(0.0, std::min(255.0, dAlpha)))
204 Объявляет — bool bWrapVertical = !!(wrapFlags&FILTER_WRAP_Y);
205 Вызывает CalcContributions(srcHeight, destHeight, filterSize, bWrapVertical, FilterProc, contrib)
206 Цикл — for (int iCol = 0; iCol < destWidth; iCol++)
208   Цикл — for (int iRow = 0; iRow < destHeight; iRow++)
210     Записывает в dRed значение 0
211     Записывает в dGreen значение 0
212     Записывает в dBlue значение 0
213     Записывает в dAlpha значение 0
215     Цикл — for (int iWeight = 0; iWeight < contrib[iRow].numWeights; iWeight++)
217       Объявляет — int iSrcRow = iWeight + contrib[iRow].first;
218       Если (bWrapVertical)
220         Записывает в iSrcRow значение (iSrcRow < 0) ? (srcHeight + iSrcRow) : (iSrcRow >= srcHeight) ? (iSrcRow - srcHeight) : iSrcRow
222       Объявляет — T* pSrcPixel = pTempImage + ((iSrcRow * destWidth) + iCol)*numComponents;
223       Обновляет dRed операцией += с contrib[iRow].weight[iWeight] * pSrcPixel[0]
224       Обновляет dGreen операцией += с contrib[iRow].weight[iWeight] * pSrcPixel[1]
225       Обновляет dBlue операцией += с contrib[iRow].weight[iWeight] * pSrcPixel[2]
226       Обновляет dAlpha операцией += с contrib[iRow].weight[iWeight] * pSrcPixel[3]
229     Записывает в pPixel значение pDestImage + ((iRow * destWidth) + iCol)*numComponents
230     Записывает в pPixel[0] значение static_cast<T>(std::max(0.0, std::min(255.0, dRed)))
231     Записывает в pPixel[1] значение static_cast<T>(std::max(0.0, std::min(255.0, dGreen)))
232     Записывает в pPixel[2] значение static_cast<T>(std::max(0.0, std::min(255.0, dBlue)))
233     Записывает в pPixel[3] значение static_cast<T>(std::max(0.0, std::min(255.0, dAlpha)))
237 Операция — delete[] pTempImage
238 Операция — delete[] contrib
240 Возвращает 1
```

<a id="sym-2082691"></a>

## Etc::Image::Image

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 84 · prototype

```
Etc::Image::Image(float * a_pafSourceRGBA,unsigned int a_uiSourceWidth,unsigned int a_uiSourceHeight,ErrorMetric a_errormetric)
```

Комментарий исходника

```
constructor using source image
```

<a id="sym-2082692"></a>

## Etc::Image::Image

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 89 · prototype

```
Etc::Image::Image(Format a_format,unsigned int a_uiSourceWidth,unsigned int a_uiSourceHeight,unsigned char * a_paucEncidingBits,unsigned int a_uiEncodingBitsBytes,Image * a_pimageSource,ErrorMetric a_errormetric)
```

Комментарий исходника

```
constructor using encoding bits
```

<a id="sym-2082693"></a>

## Etc::Image::~Image

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 95 · prototype

```
Etc::Image::~Image(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082694"></a>

## Etc::Image::Encode

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 97 · prototype

```
EncodingStatus Etc::Image::Encode(Format a_format,ErrorMetric a_errormetric,float a_fEffort,unsigned int a_uiJobs,unsigned int a_uiMaxJobs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082695"></a>

## Etc::Image::AddToEncodingStatus

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 100 · function

```
void Etc::Image::AddToEncodingStatus(EncodingStatus a_encStatus)
```

AST · строки 100–103

```
102 Записывает в m_encodingStatus значение (EncodingStatus)((unsigned int)m_encodingStatus | (unsigned int)a_encStatus)
```

<a id="sym-2082696"></a>

## Etc::Image::GetSourceWidth

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 105 · function

```
unsigned int Etc::Image::GetSourceWidth(void)
```

AST · строки 105–108

```
107 Возвращает m_uiSourceWidth
```

<a id="sym-2082697"></a>

## Etc::Image::GetSourceHeight

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 110 · function

```
unsigned int Etc::Image::GetSourceHeight(void)
```

AST · строки 110–113

```
112 Возвращает m_uiSourceHeight
```

<a id="sym-2082698"></a>

## Etc::Image::GetExtendedWidth

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 115 · function

```
unsigned int Etc::Image::GetExtendedWidth(void)
```

AST · строки 115–118

```
117 Возвращает m_uiExtendedWidth
```

<a id="sym-2082699"></a>

## Etc::Image::GetExtendedHeight

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 120 · function

```
unsigned int Etc::Image::GetExtendedHeight(void)
```

AST · строки 120–123

```
122 Возвращает m_uiExtendedHeight
```

<a id="sym-2082700"></a>

## Etc::Image::GetNumberOfBlocks

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 125 · function

```
unsigned int Etc::Image::GetNumberOfBlocks()
```

AST · строки 125–128

```
127 Возвращает m_uiBlockColumns * m_uiBlockRows
```

<a id="sym-2082701"></a>

## Etc::Image::GetBlocks

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 130 · function

```
Block4x4 * Etc::Image::GetBlocks()
```

AST · строки 130–133

```
132 Возвращает m_pablock
```

<a id="sym-2082702"></a>

## Etc::Image::GetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 135 · function

```
unsigned char * Etc::Image::GetEncodingBits(void)
```

AST · строки 135–138

```
137 Возвращает m_paucEncodingBits
```

<a id="sym-2082703"></a>

## Etc::Image::GetEncodingBitsBytes

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 140 · function

```
unsigned int Etc::Image::GetEncodingBitsBytes(void)
```

AST · строки 140–143

```
142 Возвращает m_uiEncodingBitsBytes
```

<a id="sym-2082704"></a>

## Etc::Image::GetEncodingTimeMs

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 145 · function

```
int Etc::Image::GetEncodingTimeMs(void)
```

AST · строки 145–148

```
147 Возвращает m_iEncodeTime_ms
```

<a id="sym-2082705"></a>

## Etc::Image::GetError

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 150 · prototype

```
float Etc::Image::GetError(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082706"></a>

## Etc::Image::GetSourcePixel

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 152 · function

```
ColorFloatRGBA * Etc::Image::GetSourcePixel(unsigned int a_uiH,unsigned int a_uiV)
```

AST · строки 152–160

```
154 Если (a_uiH >= m_uiSourceWidth || a_uiV >= m_uiSourceHeight)
156   Возвращает nullptr
159 Возвращает &m_pafrgbaSource[a_uiV*m_uiSourceWidth + a_uiH]
```

<a id="sym-2082707"></a>

## Etc::Image::GetFormat

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 162 · function

```
Format Etc::Image::GetFormat(void)
```

AST · строки 162–165

```
164 Возвращает m_format
```

<a id="sym-2082708"></a>

## Etc::Image::DetermineEncodingBitsFormat

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 167 · prototype

```
Block4x4EncodingBits::Format Etc::Image::DetermineEncodingBitsFormat(Format a_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082709"></a>

## Etc::Image::CalcExtendedDimension

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 169 · function

```
unsigned short Etc::Image::CalcExtendedDimension(unsigned short a_ushOriginalDimension)
```

AST · строки 169–172

```
171 Возвращает (unsigned short)((a_ushOriginalDimension + 3) & ~3)
```

<a id="sym-2082710"></a>

## Etc::Image::GetErrorMetric

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 174 · function

```
ErrorMetric Etc::Image::GetErrorMetric(void)
```

AST · строки 174–177

```
176 Возвращает m_errormetric
```

<a id="sym-2082711"></a>

## Etc::Image::EncodingFormatToString

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 179 · prototype

```
const char * Etc::Image::EncodingFormatToString(Image::Format a_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082712"></a>

## Etc::Image::EncodingFormatToString

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 180 · prototype

```
const char * Etc::Image::EncodingFormatToString(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082713"></a>

## Etc::Image::TrackEncodingWarning

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 192 · function

```
void Etc::Image::TrackEncodingWarning(EncodingStatus a_encStatus)
```

AST · строки 192–195

```
194 Записывает в m_warningsToCapture значение (EncodingStatus)((unsigned int)m_warningsToCapture | (unsigned int)a_encStatus)
```

<a id="sym-2082714"></a>

## Etc::Image::AddToEncodingStatusIfSignfigant

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 198 · function

```
void Etc::Image::AddToEncodingStatusIfSignfigant(EncodingStatus a_encStatus)
```

AST · строки 198–204

```
200 Если ((EncodingStatus)((unsigned int)m_warningsToCapture & (unsigned int)a_encStatus) == a_encStatus)
202   Вызывает AddToEncodingStatus(a_encStatus)
```

<a id="sym-2082715"></a>

## Etc::Image::Image

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 206 · prototype

```
Etc::Image::Image(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082716"></a>

## Etc::Image::FindEncodingWarningTypesForCurFormat

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 207 · prototype

```
void Etc::Image::FindEncodingWarningTypesForCurFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082717"></a>

## Etc::Image::FindAndSetEncodingWarnings

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 208 · prototype

```
void Etc::Image::FindAndSetEncodingWarnings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082718"></a>

## Etc::Image::InitBlocksAndBlockSorter

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 210 · prototype

```
void Etc::Image::InitBlocksAndBlockSorter(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082719"></a>

## Etc::Image::RunFirstPass

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 212 · prototype

```
void Etc::Image::RunFirstPass(unsigned int a_uiMultithreadingOffset,unsigned int a_uiMultithreadingStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082720"></a>

## Etc::Image::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 215 · prototype

```
void Etc::Image::SetEncodingBits(unsigned int a_uiMultithreadingOffset,unsigned int a_uiMultithreadingStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082721"></a>

## Etc::Image::IterateThroughWorstBlocks

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcImage.h, строка 218 · prototype

```
unsigned int Etc::Image::IterateThroughWorstBlocks(unsigned int a_uiMaxBlocks,unsigned int a_uiMultithreadingOffset,unsigned int a_uiMultithreadingStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082722"></a>

## Etc::Regression

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcMath.h, строка 26 · prototype

```
bool Etc::Regression(float a_afX[],float a_afY[],unsigned int a_Points,float * a_fSlope,float * a_fOffset)
```

Комментарий исходника

```
----------------------------------------------------------------------------------------------------
return true if vertical line
```

<a id="sym-2082723"></a>

## Etc::ConvertMSEToPSNR

Source/ThirdParty/etc2comp/EtcLib/Etc/EtcMath.h, строка 29 · function

```
float Etc::ConvertMSEToPSNR(float a_fMSE)
```

AST · строки 29–37

```
31 Если (a_fMSE == 0.0f)
33   Возвращает INFINITY
36 Возвращает 10.0f * log10f(1.0f / a_fMSE)
```

<a id="sym-2082724"></a>

## Etc::Block4x4::Block4x4

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 49 · prototype

```
Etc::Block4x4::Block4x4(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082725"></a>

## Etc::Block4x4::~Block4x4

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 50 · prototype

```
Etc::Block4x4::~Block4x4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082726"></a>

## Etc::Block4x4::InitFromSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 51 · prototype

```
void Etc::Block4x4::InitFromSource(Image * a_pimageSource,unsigned int a_uiSourceH,unsigned int a_uiSourceV,unsigned char * a_paucEncodingBits,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082727"></a>

## Etc::Block4x4::InitFromEtcEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 57 · prototype

```
void Etc::Block4x4::InitFromEtcEncodingBits(Image::Format a_imageformat,unsigned int a_uiSourceH,unsigned int a_uiSourceV,unsigned char * a_paucEncodingBits,Image * a_pimageSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082728"></a>

## Etc::Block4x4::PerformEncodingIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 65 · function

```
void Etc::Block4x4::PerformEncodingIteration(float a_fEffort)
```

Передаёт управление m_pencoding->PerformIteration с аргументами a_fEffort. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает m_pencoding->PerformIteration(a_fEffort)
```

<a id="sym-2082729"></a>

## Etc::Block4x4::SetEncodingBitsFromEncoding

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 70 · function

```
void Etc::Block4x4::SetEncodingBitsFromEncoding(void)
```

Передаёт управление m_pencoding->SetEncodingBits без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает m_pencoding->SetEncodingBits()
```

<a id="sym-2082730"></a>

## Etc::Block4x4::GetSourceH

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 75 · function

```
unsigned int Etc::Block4x4::GetSourceH(void)
```

AST · строки 75–78

```
77 Возвращает m_uiSourceH
```

<a id="sym-2082731"></a>

## Etc::Block4x4::GetSourceV

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 80 · function

```
unsigned int Etc::Block4x4::GetSourceV(void)
```

AST · строки 80–83

```
82 Возвращает m_uiSourceV
```

<a id="sym-2082732"></a>

## Etc::Block4x4::GetError

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 85 · function

```
float Etc::Block4x4::GetError(void)
```

Возвращает результат m_pencoding->GetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает m_pencoding->GetError()
```

<a id="sym-2082733"></a>

## Etc::Block4x4::GetDecodedColors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 92 · function

```
ColorFloatRGBA * Etc::Block4x4::GetDecodedColors(void)
```

Возвращает результат m_pencoding->GetDecodedColors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает m_pencoding->GetDecodedColors()
```

<a id="sym-2082734"></a>

## Etc::Block4x4::GetDecodedAlphas

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 97 · function

```
float * Etc::Block4x4::GetDecodedAlphas(void)
```

Возвращает результат m_pencoding->GetDecodedAlphas без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает m_pencoding->GetDecodedAlphas()
```

<a id="sym-2082735"></a>

## Etc::Block4x4::GetEncodingMode

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 102 · function

```
Block4x4Encoding::Mode Etc::Block4x4::GetEncodingMode(void)
```

Возвращает результат m_pencoding->GetMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает m_pencoding->GetMode()
```

<a id="sym-2082736"></a>

## Etc::Block4x4::GetFlip

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 107 · function

```
bool Etc::Block4x4::GetFlip(void)
```

Возвращает результат m_pencoding->GetFlip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает m_pencoding->GetFlip()
```

<a id="sym-2082737"></a>

## Etc::Block4x4::IsDifferential

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 112 · function

```
bool Etc::Block4x4::IsDifferential(void)
```

Возвращает результат m_pencoding->IsDifferential без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает m_pencoding->IsDifferential()
```

<a id="sym-2082738"></a>

## Etc::Block4x4::GetSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 117 · function

```
ColorFloatRGBA * Etc::Block4x4::GetSource()
```

AST · строки 117–120

```
119 Возвращает m_afrgbaSource
```

<a id="sym-2082739"></a>

## Etc::Block4x4::GetErrorMetric

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 122 · function

```
ErrorMetric Etc::Block4x4::GetErrorMetric()
```

AST · строки 122–125

```
124 Возвращает m_errormetric
```

<a id="sym-2082740"></a>

## Etc::Block4x4::GetEncodingModeName

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 127 · prototype

```
const char * Etc::Block4x4::GetEncodingModeName(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082741"></a>

## Etc::Block4x4::GetEncoding

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 129 · function

```
Block4x4Encoding * Etc::Block4x4::GetEncoding(void)
```

AST · строки 129–132

```
131 Возвращает m_pencoding
```

<a id="sym-2082742"></a>

## Etc::Block4x4::GetSourceAlphaMix

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 134 · function

```
SourceAlphaMix Etc::Block4x4::GetSourceAlphaMix(void)
```

AST · строки 134–137

```
136 Возвращает m_sourcealphamix
```

<a id="sym-2082743"></a>

## Etc::Block4x4::GetImageSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 139 · function

```
Image * Etc::Block4x4::GetImageSource(void)
```

AST · строки 139–142

```
141 Возвращает m_pimageSource
```

<a id="sym-2082744"></a>

## Etc::Block4x4::HasBorderPixels

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 144 · function

```
bool Etc::Block4x4::HasBorderPixels(void)
```

AST · строки 144–147

```
146 Возвращает m_boolBorderPixels
```

<a id="sym-2082745"></a>

## Etc::Block4x4::HasPunchThroughPixels

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 149 · function

```
bool Etc::Block4x4::HasPunchThroughPixels(void)
```

AST · строки 149–152

```
151 Возвращает m_boolPunchThroughPixels
```

<a id="sym-2082746"></a>

## Etc::Block4x4::SetSourcePixels

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4.h, строка 156 · prototype

```
void Etc::Block4x4::SetSourcePixels(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082747"></a>

## Etc::Block4x4Encoding::Block4x4Encoding

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 55 · prototype

```
Etc::Block4x4Encoding::Block4x4Encoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082748"></a>

## Etc::Block4x4Encoding::~Block4x4Encoding

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 57 · function

```
Etc::Block4x4Encoding::~Block4x4Encoding(void)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-2082749"></a>

## Etc::Block4x4Encoding::InitFromSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 58 · prototype

```
void Etc::Block4x4Encoding::InitFromSource(Block4x4 * a_pblockParent,ColorFloatRGBA * a_pafrgbaSource,unsigned char * a_paucEncodingBits,ErrorMetric a_errormetric)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082750"></a>

## Etc::Block4x4Encoding::InitFromEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 63 · prototype

```
void Etc::Block4x4Encoding::InitFromEncodingBits(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082751"></a>

## Etc::Block4x4Encoding::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 71 · prototype

```
void Etc::Block4x4Encoding::PerformIteration(float a_fEffort)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082752"></a>

## Etc::Block4x4Encoding::CalcBlockError

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 73 · prototype

```
void Etc::Block4x4Encoding::CalcBlockError(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082753"></a>

## Etc::Block4x4Encoding::GetError

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 75 · function

```
float Etc::Block4x4Encoding::GetError(void)
```

AST · строки 75–80

```
77 Вызывает assert(m_fError >= 0.0f)
79 Возвращает m_fError
```

<a id="sym-2082754"></a>

## Etc::Block4x4Encoding::GetDecodedColors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 82 · function

```
ColorFloatRGBA * Etc::Block4x4Encoding::GetDecodedColors(void)
```

AST · строки 82–85

```
84 Возвращает m_afrgbaDecodedColors
```

<a id="sym-2082755"></a>

## Etc::Block4x4Encoding::GetDecodedAlphas

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 87 · function

```
float * Etc::Block4x4Encoding::GetDecodedAlphas(void)
```

AST · строки 87–90

```
89 Возвращает m_afDecodedAlphas
```

<a id="sym-2082756"></a>

## Etc::Block4x4Encoding::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 92 · prototype

```
void Etc::Block4x4Encoding::SetEncodingBits(void)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082757"></a>

## Etc::Block4x4Encoding::GetFlip

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 94 · prototype

```
bool Etc::Block4x4Encoding::GetFlip(void)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082758"></a>

## Etc::Block4x4Encoding::IsDifferential

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 96 · prototype

```
bool Etc::Block4x4Encoding::IsDifferential(void)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082759"></a>

## Etc::Block4x4Encoding::HasSeverelyBentDifferentialColors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 98 · prototype

```
bool Etc::Block4x4Encoding::HasSeverelyBentDifferentialColors(void) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082760"></a>

## Etc::Block4x4Encoding::GetMode

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 100 · function

```
Mode Etc::Block4x4Encoding::GetMode(void)
```

AST · строки 100–103

```
102 Возвращает m_mode
```

<a id="sym-2082761"></a>

## Etc::Block4x4Encoding::IsDone

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 105 · function

```
bool Etc::Block4x4Encoding::IsDone(void)
```

AST · строки 105–108

```
107 Возвращает m_boolDone
```

<a id="sym-2082762"></a>

## Etc::Block4x4Encoding::SetDoneIfPerfect

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 110 · function

```
void Etc::Block4x4Encoding::SetDoneIfPerfect()
```

AST · строки 110–116

```
112 Если (GetError() == 0.0f)
114   Записывает в m_boolDone значение true
```

<a id="sym-2082763"></a>

## Etc::Block4x4Encoding::CalcPixelError

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 118 · prototype

```
float Etc::Block4x4Encoding::CalcPixelError(ColorFloatRGBA a_frgbaDecodedColor,float a_fDecodedAlpha,ColorFloatRGBA a_frgbaSourcePixel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082764"></a>

## Etc::Block4x4Encoding::Init

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding.h, строка 123 · prototype

```
void Etc::Block4x4Encoding::Init(Block4x4 * a_pblockParent,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082765"></a>

## Etc::Block4x4EncodingBits::GetBytesPerBlock

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4EncodingBits.h, строка 46 · function

```
unsigned int Etc::Block4x4EncodingBits::GetBytesPerBlock(Format a_format)
```

AST · строки 46–66

```
48 Выбор ветви — switch (a_format)
50   Ветка Format::RGB8
51   Ветка Format::R11
52   Ветка Format::RGB8A1
53     Возвращает 8
54     Выходит из ближайшего цикла или switch — break;
56   Ветка Format::RGBA8
57   Ветка Format::RG11
58     Возвращает 16
59     Выходит из ближайшего цикла или switch — break;
61   Ветка default
62     Возвращает 0
63     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2082766"></a>

## Etc::Block4x4EncodingBits_RGB8::Block4x4EncodingBits_RGB8

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4EncodingBits.h, строка 81 · function

```
Etc::Block4x4EncodingBits_RGB8::Block4x4EncodingBits_RGB8(void)
```

AST · строки 81–90

```
83 Вызывает assert(sizeof(Block4x4EncodingBits_RGB8) == BYTES_PER_BLOCK)
85 Цикл — for (unsigned int uiByte = 0; uiByte < BYTES_PER_BLOCK; uiByte++)
87   Записывает в auc[uiByte] значение 0
```

<a id="sym-2082767"></a>

## Etc::Block4x4Encoding_ETC1::Block4x4Encoding_ETC1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 32 · prototype

```
Etc::Block4x4Encoding_ETC1::Block4x4Encoding_ETC1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082768"></a>

## Etc::Block4x4Encoding_ETC1::~Block4x4Encoding_ETC1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 33 · prototype

```
Etc::Block4x4Encoding_ETC1::~Block4x4Encoding_ETC1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082769"></a>

## Etc::Block4x4Encoding_ETC1::InitFromSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 35 · prototype

```
void Etc::Block4x4Encoding_ETC1::InitFromSource(Block4x4 * a_pblockParent,ColorFloatRGBA * a_pafrgbaSource,unsigned char * a_paucEncodingBits,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082770"></a>

## Etc::Block4x4Encoding_ETC1::InitFromEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 41 · prototype

```
void Etc::Block4x4Encoding_ETC1::InitFromEncodingBits(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082771"></a>

## Etc::Block4x4Encoding_ETC1::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 47 · prototype

```
void Etc::Block4x4Encoding_ETC1::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082772"></a>

## Etc::Block4x4Encoding_ETC1::GetFlip

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 49 · function

```
bool Etc::Block4x4Encoding_ETC1::GetFlip(void)
```

AST · строки 49–52

```
51 Возвращает m_boolFlip
```

<a id="sym-2082773"></a>

## Etc::Block4x4Encoding_ETC1::IsDifferential

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 54 · function

```
bool Etc::Block4x4Encoding_ETC1::IsDifferential(void)
```

AST · строки 54–57

```
56 Возвращает m_boolDiff
```

<a id="sym-2082774"></a>

## Etc::Block4x4Encoding_ETC1::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 59 · prototype

```
void Etc::Block4x4Encoding_ETC1::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082775"></a>

## Etc::Block4x4Encoding_ETC1::Decode

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 61 · prototype

```
void Etc::Block4x4Encoding_ETC1::Decode(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082776"></a>

## Etc::Block4x4Encoding_ETC1::GetColor1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 63 · function

```
ColorFloatRGBA Etc::Block4x4Encoding_ETC1::GetColor1(void) const
```

AST · строки 63–66

```
65 Возвращает m_frgbaColor1
```

<a id="sym-2082777"></a>

## Etc::Block4x4Encoding_ETC1::GetColor2

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 68 · function

```
ColorFloatRGBA Etc::Block4x4Encoding_ETC1::GetColor2(void) const
```

AST · строки 68–71

```
70 Возвращает m_frgbaColor2
```

<a id="sym-2082778"></a>

## Etc::Block4x4Encoding_ETC1::GetSelectors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 73 · function

```
const unsigned int * Etc::Block4x4Encoding_ETC1::GetSelectors(void) const
```

AST · строки 73–76

```
75 Возвращает m_auiSelectors
```

<a id="sym-2082779"></a>

## Etc::Block4x4Encoding_ETC1::GetCW1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 78 · function

```
unsigned int Etc::Block4x4Encoding_ETC1::GetCW1(void) const
```

AST · строки 78–81

```
80 Возвращает m_uiCW1
```

<a id="sym-2082780"></a>

## Etc::Block4x4Encoding_ETC1::GetCW2

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 83 · function

```
unsigned int Etc::Block4x4Encoding_ETC1::GetCW2(void) const
```

AST · строки 83–86

```
85 Возвращает m_uiCW2
```

<a id="sym-2082781"></a>

## Etc::Block4x4Encoding_ETC1::HasSeverelyBentDifferentialColors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 88 · function

```
bool Etc::Block4x4Encoding_ETC1::HasSeverelyBentDifferentialColors(void) const
```

AST · строки 88–91

```
90 Возвращает m_boolSeverelyBentDifferentialColors
```

<a id="sym-2082782"></a>

## Etc::Block4x4Encoding_ETC1::InitFromEncodingBits_Selectors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 116 · prototype

```
void Etc::Block4x4Encoding_ETC1::InitFromEncodingBits_Selectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082783"></a>

## Etc::Block4x4Encoding_ETC1::PerformFirstIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 118 · prototype

```
void Etc::Block4x4Encoding_ETC1::PerformFirstIteration(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082784"></a>

## Etc::Block4x4Encoding_ETC1::CalculateMostLikelyFlip

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 119 · prototype

```
void Etc::Block4x4Encoding_ETC1::CalculateMostLikelyFlip(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082785"></a>

## Etc::Block4x4Encoding_ETC1::TryDifferential

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 121 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryDifferential(bool a_boolFlip,unsigned int a_uiRadius,int a_iGrayOffset1,int a_iGrayOffset2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082786"></a>

## Etc::Block4x4Encoding_ETC1::TryDifferentialHalf

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 123 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryDifferentialHalf(DifferentialTrys::Half * a_phalf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082787"></a>

## Etc::Block4x4Encoding_ETC1::TryIndividual

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 125 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryIndividual(bool a_boolFlip,unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082788"></a>

## Etc::Block4x4Encoding_ETC1::TryIndividualHalf

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 126 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryIndividualHalf(IndividualTrys::Half * a_phalf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082789"></a>

## Etc::Block4x4Encoding_ETC1::TryDegenerates1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 128 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryDegenerates1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082790"></a>

## Etc::Block4x4Encoding_ETC1::TryDegenerates2

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 129 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryDegenerates2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082791"></a>

## Etc::Block4x4Encoding_ETC1::TryDegenerates3

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 130 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryDegenerates3(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082792"></a>

## Etc::Block4x4Encoding_ETC1::TryDegenerates4

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 131 · prototype

```
void Etc::Block4x4Encoding_ETC1::TryDegenerates4(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082793"></a>

## Etc::Block4x4Encoding_ETC1::CalculateSelectors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 133 · prototype

```
void Etc::Block4x4Encoding_ETC1::CalculateSelectors()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082794"></a>

## Etc::Block4x4Encoding_ETC1::CalculateHalfOfTheSelectors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 134 · prototype

```
void Etc::Block4x4Encoding_ETC1::CalculateHalfOfTheSelectors(unsigned int a_uiHalf,const unsigned int * pauiPixelMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082795"></a>

## Etc::Block4x4Encoding_ETC1::CalcGrayDistance2

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 138 · function

```
float Etc::Block4x4Encoding_ETC1::CalcGrayDistance2(ColorFloatRGBA & r_frgbaPixel,ColorFloatRGBA & r_frgbaTarget)
```

AST · строки 138–152

```
141 Объявляет — float fDeltaGray = ((r_frgbaPixel.fR - r_frgbaTarget.fR) + (r_frgbaPixel.fG - r_frgbaTarget.fG) + (r_frgbaPixel.fB - r_frgbaTarget.fB)) / 3.0f;
145 Объявляет — ColorFloatRGBA frgbaPointOnGrayLine = (r_frgbaTarget + fDeltaGray).ClampRGB();
147 Объявляет — float fDR = r_frgbaPixel.fR - frgbaPointOnGrayLine.fR;
148 Объявляет — float fDG = r_frgbaPixel.fG - frgbaPointOnGrayLine.fG;
149 Объявляет — float fDB = r_frgbaPixel.fB - frgbaPointOnGrayLine.fB;
151 Возвращает (fDR*fDR) + (fDG*fDG) + (fDB*fDB)
```

<a id="sym-2082796"></a>

## Etc::Block4x4Encoding_ETC1::SetEncodingBits_Selectors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 154 · prototype

```
void Etc::Block4x4Encoding_ETC1::SetEncodingBits_Selectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082797"></a>

## Etc::Block4x4Encoding_ETC1::CalculateSourceAverages

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_ETC1.h, строка 182 · prototype

```
void Etc::Block4x4Encoding_ETC1::CalculateSourceAverages(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082798"></a>

## Etc::Block4x4Encoding_R11::Block4x4Encoding_R11

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 33 · prototype

```
Etc::Block4x4Encoding_R11::Block4x4Encoding_R11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082799"></a>

## Etc::Block4x4Encoding_R11::~Block4x4Encoding_R11

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 34 · prototype

```
Etc::Block4x4Encoding_R11::~Block4x4Encoding_R11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082800"></a>

## Etc::Block4x4Encoding_R11::InitFromSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 36 · prototype

```
void Etc::Block4x4Encoding_R11::InitFromSource(Block4x4 * a_pblockParent,ColorFloatRGBA * a_pafrgbaSource,unsigned char * a_paucEncodingBits,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082801"></a>

## Etc::Block4x4Encoding_R11::InitFromEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 40 · prototype

```
void Etc::Block4x4Encoding_R11::InitFromEncodingBits(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082802"></a>

## Etc::Block4x4Encoding_R11::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 45 · prototype

```
void Etc::Block4x4Encoding_R11::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082803"></a>

## Etc::Block4x4Encoding_R11::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 47 · prototype

```
void Etc::Block4x4Encoding_R11::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082804"></a>

## Etc::Block4x4Encoding_R11::GetRedBase

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 49 · function

```
float Etc::Block4x4Encoding_R11::GetRedBase(void) const
```

AST · строки 49–52

```
51 Возвращает m_fRedBase
```

<a id="sym-2082805"></a>

## Etc::Block4x4Encoding_R11::GetRedMultiplier

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 54 · function

```
float Etc::Block4x4Encoding_R11::GetRedMultiplier(void) const
```

AST · строки 54–57

```
56 Возвращает m_fRedMultiplier
```

<a id="sym-2082806"></a>

## Etc::Block4x4Encoding_R11::GetRedTableIndex

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 59 · function

```
int Etc::Block4x4Encoding_R11::GetRedTableIndex(void) const
```

AST · строки 59–62

```
61 Возвращает m_uiRedModifierTableIndex
```

<a id="sym-2082807"></a>

## Etc::Block4x4Encoding_R11::GetRedSelectors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 64 · function

```
const unsigned int * Etc::Block4x4Encoding_R11::GetRedSelectors(void) const
```

AST · строки 64–67

```
66 Возвращает m_auiRedSelectors
```

<a id="sym-2082808"></a>

## Etc::Block4x4Encoding_R11::CalculateR11

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 77 · prototype

```
void Etc::Block4x4Encoding_R11::CalculateR11(unsigned int a_uiSelectorsUsed,float a_fBaseRadius,float a_fMultiplierRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082809"></a>

## Etc::Block4x4Encoding_R11::DecodePixelRed

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_R11.h, строка 83 · function

```
float Etc::Block4x4Encoding_R11::DecodePixelRed(float a_fBase,float a_fMultiplier,unsigned int a_uiTableIndex,unsigned int a_uiSelector)
```

AST · строки 83–106

```
86 Объявляет — float fMultiplier = a_fMultiplier;
87 Если (fMultiplier <= 0.0f)
89   Записывает в fMultiplier значение 1.0f / 8.0f
92 Объявляет — float fPixelRed = a_fBase * 8 + 4 + 8 * fMultiplier*s_aafModifierTable[a_uiTableIndex][a_uiSelector]*255;
94 Обновляет fPixelRed операцией /= с 2047.0f
96 Если (fPixelRed < 0.0f)
98   Записывает в fPixelRed значение 0.0f
100 Иначе
100   Если (fPixelRed > 1.0f)
102     Записывает в fPixelRed значение 1.0f
105 Возвращает fPixelRed
```

<a id="sym-2082810"></a>

## Etc::Block4x4Encoding_RG11::Block4x4Encoding_RG11

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 39 · prototype

```
Etc::Block4x4Encoding_RG11::Block4x4Encoding_RG11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082811"></a>

## Etc::Block4x4Encoding_RG11::~Block4x4Encoding_RG11

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 40 · prototype

```
Etc::Block4x4Encoding_RG11::~Block4x4Encoding_RG11(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082812"></a>

## Etc::Block4x4Encoding_RG11::InitFromSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 42 · prototype

```
void Etc::Block4x4Encoding_RG11::InitFromSource(Block4x4 * a_pblockParent,ColorFloatRGBA * a_pafrgbaSource,unsigned char * a_paucEncodingBits,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082813"></a>

## Etc::Block4x4Encoding_RG11::InitFromEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 47 · prototype

```
void Etc::Block4x4Encoding_RG11::InitFromEncodingBits(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082814"></a>

## Etc::Block4x4Encoding_RG11::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 53 · prototype

```
void Etc::Block4x4Encoding_RG11::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082815"></a>

## Etc::Block4x4Encoding_RG11::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 55 · prototype

```
void Etc::Block4x4Encoding_RG11::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082816"></a>

## Etc::Block4x4Encoding_RG11::CalculateG11

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 59 · prototype

```
void Etc::Block4x4Encoding_RG11::CalculateG11(unsigned int a_uiSelectorsUsed,float a_fBaseRadius,float a_fMultiplierRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082817"></a>

## Etc::Block4x4Encoding_RG11::GetGrnBase

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 61 · function

```
float Etc::Block4x4Encoding_RG11::GetGrnBase(void) const
```

AST · строки 61–64

```
63 Возвращает m_fGrnBase
```

<a id="sym-2082818"></a>

## Etc::Block4x4Encoding_RG11::GetGrnMultiplier

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 66 · function

```
float Etc::Block4x4Encoding_RG11::GetGrnMultiplier(void) const
```

AST · строки 66–69

```
68 Возвращает m_fGrnMultiplier
```

<a id="sym-2082819"></a>

## Etc::Block4x4Encoding_RG11::GetGrnTableIndex

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 71 · function

```
int Etc::Block4x4Encoding_RG11::GetGrnTableIndex(void) const
```

AST · строки 71–74

```
73 Возвращает m_uiGrnModifierTableIndex
```

<a id="sym-2082820"></a>

## Etc::Block4x4Encoding_RG11::GetGrnSelectors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RG11.h, строка 76 · function

```
const unsigned int * Etc::Block4x4Encoding_RG11::GetGrnSelectors(void) const
```

AST · строки 76–79

```
78 Возвращает m_auiGrnSelectors
```

<a id="sym-2082821"></a>

## Etc::Block4x4Encoding_RGB8::Block4x4Encoding_RGB8

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 28 · prototype

```
Etc::Block4x4Encoding_RGB8::Block4x4Encoding_RGB8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082822"></a>

## Etc::Block4x4Encoding_RGB8::~Block4x4Encoding_RGB8

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 29 · prototype

```
Etc::Block4x4Encoding_RGB8::~Block4x4Encoding_RGB8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082823"></a>

## Etc::Block4x4Encoding_RGB8::InitFromEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 31 · prototype

```
void Etc::Block4x4Encoding_RGB8::InitFromEncodingBits(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082824"></a>

## Etc::Block4x4Encoding_RGB8::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 37 · prototype

```
void Etc::Block4x4Encoding_RGB8::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082825"></a>

## Etc::Block4x4Encoding_RGB8::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 39 · prototype

```
void Etc::Block4x4Encoding_RGB8::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082826"></a>

## Etc::Block4x4Encoding_RGB8::GetColor3

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 41 · function

```
ColorFloatRGBA Etc::Block4x4Encoding_RGB8::GetColor3(void) const
```

AST · строки 41–44

```
43 Возвращает m_frgbaColor3
```

<a id="sym-2082827"></a>

## Etc::Block4x4Encoding_RGB8::TryPlanar

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 54 · prototype

```
void Etc::Block4x4Encoding_RGB8::TryPlanar(unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082828"></a>

## Etc::Block4x4Encoding_RGB8::TryTAndH

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 55 · prototype

```
void Etc::Block4x4Encoding_RGB8::TryTAndH(unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082829"></a>

## Etc::Block4x4Encoding_RGB8::InitFromEncodingBits_Planar

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 57 · prototype

```
void Etc::Block4x4Encoding_RGB8::InitFromEncodingBits_Planar(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082830"></a>

## Etc::Block4x4Encoding_RGB8::SetEncodingBits_T

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 61 · prototype

```
void Etc::Block4x4Encoding_RGB8::SetEncodingBits_T(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082831"></a>

## Etc::Block4x4Encoding_RGB8::SetEncodingBits_H

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 62 · prototype

```
void Etc::Block4x4Encoding_RGB8::SetEncodingBits_H(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082832"></a>

## Etc::Block4x4Encoding_RGB8::SetEncodingBits_Planar

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 63 · prototype

```
void Etc::Block4x4Encoding_RGB8::SetEncodingBits_Planar(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082833"></a>

## Etc::Block4x4Encoding_RGB8::CalculateBaseColorsForTAndH

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 69 · prototype

```
void Etc::Block4x4Encoding_RGB8::CalculateBaseColorsForTAndH(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082834"></a>

## Etc::Block4x4Encoding_RGB8::TryT

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 70 · prototype

```
void Etc::Block4x4Encoding_RGB8::TryT(unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082835"></a>

## Etc::Block4x4Encoding_RGB8::TryT_BestSelectorCombination

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 71 · prototype

```
void Etc::Block4x4Encoding_RGB8::TryT_BestSelectorCombination(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082836"></a>

## Etc::Block4x4Encoding_RGB8::TryH

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 72 · prototype

```
void Etc::Block4x4Encoding_RGB8::TryH(unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082837"></a>

## Etc::Block4x4Encoding_RGB8::TryH_BestSelectorCombination

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 73 · prototype

```
void Etc::Block4x4Encoding_RGB8::TryH_BestSelectorCombination(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082838"></a>

## Etc::Block4x4Encoding_RGB8::InitFromEncodingBits_T

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 77 · prototype

```
void Etc::Block4x4Encoding_RGB8::InitFromEncodingBits_T(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082839"></a>

## Etc::Block4x4Encoding_RGB8::InitFromEncodingBits_H

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 78 · prototype

```
void Etc::Block4x4Encoding_RGB8::InitFromEncodingBits_H(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082840"></a>

## Etc::Block4x4Encoding_RGB8::CalculatePlanarCornerColors

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 80 · prototype

```
void Etc::Block4x4Encoding_RGB8::CalculatePlanarCornerColors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082841"></a>

## Etc::Block4x4Encoding_RGB8::ColorRegression

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 82 · prototype

```
void Etc::Block4x4Encoding_RGB8::ColorRegression(ColorFloatRGBA * a_pafrgbaPixels,unsigned int a_uiPixels,ColorFloatRGBA * a_pfrgbaSlope,ColorFloatRGBA * a_pfrgbaOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082842"></a>

## Etc::Block4x4Encoding_RGB8::TwiddlePlanar

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 85 · prototype

```
bool Etc::Block4x4Encoding_RGB8::TwiddlePlanar(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082843"></a>

## Etc::Block4x4Encoding_RGB8::TwiddlePlanarR

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 86 · prototype

```
bool Etc::Block4x4Encoding_RGB8::TwiddlePlanarR()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082844"></a>

## Etc::Block4x4Encoding_RGB8::TwiddlePlanarG

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 87 · prototype

```
bool Etc::Block4x4Encoding_RGB8::TwiddlePlanarG()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082845"></a>

## Etc::Block4x4Encoding_RGB8::TwiddlePlanarB

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 88 · prototype

```
bool Etc::Block4x4Encoding_RGB8::TwiddlePlanarB()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082846"></a>

## Etc::Block4x4Encoding_RGB8::DecodePixels_T

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 90 · prototype

```
void Etc::Block4x4Encoding_RGB8::DecodePixels_T(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082847"></a>

## Etc::Block4x4Encoding_RGB8::DecodePixels_H

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 91 · prototype

```
void Etc::Block4x4Encoding_RGB8::DecodePixels_H(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082848"></a>

## Etc::Block4x4Encoding_RGB8::DecodePixels_Planar

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8.h, строка 92 · prototype

```
void Etc::Block4x4Encoding_RGB8::DecodePixels_Planar(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082849"></a>

## Etc::Block4x4Encoding_RGB8A1::Block4x4Encoding_RGB8A1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 37 · prototype

```
Etc::Block4x4Encoding_RGB8A1::Block4x4Encoding_RGB8A1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082850"></a>

## Etc::Block4x4Encoding_RGB8A1::~Block4x4Encoding_RGB8A1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 38 · prototype

```
Etc::Block4x4Encoding_RGB8A1::~Block4x4Encoding_RGB8A1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082851"></a>

## Etc::Block4x4Encoding_RGB8A1::InitFromSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 40 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::InitFromSource(Block4x4 * a_pblockParent,ColorFloatRGBA * a_pafrgbaSource,unsigned char * a_paucEncodingBits,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082852"></a>

## Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 45 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082853"></a>

## Etc::Block4x4Encoding_RGB8A1::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 50 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082854"></a>

## Etc::Block4x4Encoding_RGB8A1::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 52 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082855"></a>

## Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits_ETC1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 54 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits_ETC1(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082856"></a>

## Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits_T

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 59 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits_T(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082857"></a>

## Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits_H

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 60 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::InitFromEncodingBits_H(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082858"></a>

## Etc::Block4x4Encoding_RGB8A1::PerformFirstIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 62 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::PerformFirstIteration(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082859"></a>

## Etc::Block4x4Encoding_RGB8A1::Decode_ETC1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 64 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::Decode_ETC1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082860"></a>

## Etc::Block4x4Encoding_RGB8A1::DecodePixels_T

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 65 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::DecodePixels_T(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082861"></a>

## Etc::Block4x4Encoding_RGB8A1::DecodePixels_H

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 66 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::DecodePixels_H(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082862"></a>

## Etc::Block4x4Encoding_RGB8A1::SetEncodingBits_ETC1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 67 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::SetEncodingBits_ETC1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082863"></a>

## Etc::Block4x4Encoding_RGB8A1::SetEncodingBits_T

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 68 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::SetEncodingBits_T(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082864"></a>

## Etc::Block4x4Encoding_RGB8A1::SetEncodingBits_H

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 69 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::SetEncodingBits_H(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082865"></a>

## Etc::Block4x4Encoding_RGB8A1::TryDifferential

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 81 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryDifferential(bool a_boolFlip,unsigned int a_uiRadius,int a_iGrayOffset1,int a_iGrayOffset2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082866"></a>

## Etc::Block4x4Encoding_RGB8A1::TryDifferentialHalf

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 83 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryDifferentialHalf(DifferentialTrys::Half * a_phalf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082867"></a>

## Etc::Block4x4Encoding_RGB8A1::TryT

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 85 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryT(unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082868"></a>

## Etc::Block4x4Encoding_RGB8A1::TryT_BestSelectorCombination

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 86 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryT_BestSelectorCombination(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082869"></a>

## Etc::Block4x4Encoding_RGB8A1::TryH

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 87 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryH(unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082870"></a>

## Etc::Block4x4Encoding_RGB8A1::TryH_BestSelectorCombination

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 88 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryH_BestSelectorCombination(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082871"></a>

## Etc::Block4x4Encoding_RGB8A1::TryDegenerates1

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 90 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryDegenerates1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082872"></a>

## Etc::Block4x4Encoding_RGB8A1::TryDegenerates2

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 91 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryDegenerates2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082873"></a>

## Etc::Block4x4Encoding_RGB8A1::TryDegenerates3

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 92 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryDegenerates3(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082874"></a>

## Etc::Block4x4Encoding_RGB8A1::TryDegenerates4

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 93 · prototype

```
void Etc::Block4x4Encoding_RGB8A1::TryDegenerates4(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082875"></a>

## Etc::Block4x4Encoding_RGB8A1_Opaque::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 106 · prototype

```
void Etc::Block4x4Encoding_RGB8A1_Opaque::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082876"></a>

## Etc::Block4x4Encoding_RGB8A1_Opaque::PerformFirstIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 108 · prototype

```
void Etc::Block4x4Encoding_RGB8A1_Opaque::PerformFirstIteration(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082877"></a>

## Etc::Block4x4Encoding_RGB8A1_Transparent::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGB8A1.h, строка 123 · prototype

```
void Etc::Block4x4Encoding_RGB8A1_Transparent::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082878"></a>

## Etc::Block4x4Encoding_RGBA8::Block4x4Encoding_RGBA8

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 34 · prototype

```
Etc::Block4x4Encoding_RGBA8::Block4x4Encoding_RGBA8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082879"></a>

## Etc::Block4x4Encoding_RGBA8::~Block4x4Encoding_RGBA8

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 35 · prototype

```
Etc::Block4x4Encoding_RGBA8::~Block4x4Encoding_RGBA8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082880"></a>

## Etc::Block4x4Encoding_RGBA8::InitFromSource

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 37 · prototype

```
void Etc::Block4x4Encoding_RGBA8::InitFromSource(Block4x4 * a_pblockParent,ColorFloatRGBA * a_pafrgbaSource,unsigned char * a_paucEncodingBits,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082881"></a>

## Etc::Block4x4Encoding_RGBA8::InitFromEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 41 · prototype

```
void Etc::Block4x4Encoding_RGBA8::InitFromEncodingBits(Block4x4 * a_pblockParent,unsigned char * a_paucEncodingBits,ColorFloatRGBA * a_pafrgbaSource,ErrorMetric a_errormetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082882"></a>

## Etc::Block4x4Encoding_RGBA8::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 46 · prototype

```
void Etc::Block4x4Encoding_RGBA8::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082883"></a>

## Etc::Block4x4Encoding_RGBA8::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 48 · prototype

```
void Etc::Block4x4Encoding_RGBA8::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082884"></a>

## Etc::Block4x4Encoding_RGBA8::CalculateA8

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 58 · prototype

```
void Etc::Block4x4Encoding_RGBA8::CalculateA8(float a_fRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082885"></a>

## Etc::Block4x4Encoding_RGBA8::DecodePixelAlpha

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 69 · function

```
float Etc::Block4x4Encoding_RGBA8::DecodePixelAlpha(float a_fBase,float a_fMultiplier,unsigned int a_uiTableIndex,unsigned int a_uiSelector)
```

AST · строки 69–84

```
72 Объявляет — float fPixelAlpha = a_fBase + a_fMultiplier*s_aafModifierTable[a_uiTableIndex][a_uiSelector];
74 Если (fPixelAlpha < 0.0f)
76   Записывает в fPixelAlpha значение 0.0f
78 Иначе
78   Если (fPixelAlpha > 1.0f)
80     Записывает в fPixelAlpha значение 1.0f
83 Возвращает fPixelAlpha
```

<a id="sym-2082886"></a>

## Etc::Block4x4Encoding_RGBA8_Opaque::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 97 · prototype

```
void Etc::Block4x4Encoding_RGBA8_Opaque::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082887"></a>

## Etc::Block4x4Encoding_RGBA8_Opaque::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 99 · prototype

```
void Etc::Block4x4Encoding_RGBA8_Opaque::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082888"></a>

## Etc::Block4x4Encoding_RGBA8_Transparent::PerformIteration

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 112 · prototype

```
void Etc::Block4x4Encoding_RGBA8_Transparent::PerformIteration(float a_fEffort)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082889"></a>

## Etc::Block4x4Encoding_RGBA8_Transparent::SetEncodingBits

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcBlock4x4Encoding_RGBA8.h, строка 114 · prototype

```
void Etc::Block4x4Encoding_RGBA8_Transparent::SetEncodingBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082890"></a>

## Etc::DifferentialTrys::DifferentialTrys

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcDifferentialTrys.h, строка 30 · prototype

```
Etc::DifferentialTrys::DifferentialTrys(ColorFloatRGBA a_frgbaColor1,ColorFloatRGBA a_frgbaColor2,const unsigned int * a_pauiPixelMapping1,const unsigned int * a_pauiPixelMapping2,unsigned int a_uiRadius,int a_iGrayOffset1,int a_iGrayOffset2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082891"></a>

## Etc::DifferentialTrys::MoveAwayFromEdge

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcDifferentialTrys.h, строка 37 · function

```
int Etc::DifferentialTrys::MoveAwayFromEdge(int a_i,int a_iDistance)
```

AST · строки 37–49

```
39 Если (a_i < (0+ a_iDistance))
41   Возвращает (0 + a_iDistance)
43 Иначе
43   Если (a_i > (31- a_iDistance))
45     Возвращает (31 - a_iDistance)
48 Возвращает a_i
```

<a id="sym-2082892"></a>

## Etc::DifferentialTrys::Half::Init

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcDifferentialTrys.h, строка 70 · prototype

```
void Etc::DifferentialTrys::Half::Init(int a_iRed,int a_iGreen,int a_iBlue,const unsigned int * a_pauiPixelMapping,unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082893"></a>

## Etc::ErrorMetricToString

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcErrorMetric.h, строка 35 · function

```
const char * Etc::ErrorMetricToString(ErrorMetric errorMetric)
```

AST · строки 35–53

```
37 Выбор ветви — switch (errorMetric)
39   Ветка RGBA
40     Возвращает "RGBA"
41   Ветка RGBX
42     Возвращает "RGBX"
43   Ветка REC709
44     Возвращает "REC709"
45   Ветка NUMERIC
46     Возвращает "NUMERIC"
47   Ветка NORMALXYZ
48     Возвращает "NORMALXYZ"
49   Ветка ERROR_METRICS
50   Ветка default
51     Возвращает "UNKNOWN"
```

<a id="sym-2082894"></a>

## Etc::IndividualTrys::IndividualTrys

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcIndividualTrys.h, строка 30 · prototype

```
Etc::IndividualTrys::IndividualTrys(ColorFloatRGBA a_frgbaColor1,ColorFloatRGBA a_frgbaColor2,const unsigned int * a_pauiPixelMapping1,const unsigned int * a_pauiPixelMapping2,unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082895"></a>

## Etc::IndividualTrys::MoveAwayFromEdge

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcIndividualTrys.h, строка 36 · function

```
int Etc::IndividualTrys::MoveAwayFromEdge(int a_i,int a_iDistance)
```

AST · строки 36–48

```
38 Если (a_i < (0+ a_iDistance))
40   Возвращает (0 + a_iDistance)
42 Иначе
42   Если (a_i > (15- a_iDistance))
44     Возвращает (15 - a_iDistance)
47 Возвращает a_i
```

<a id="sym-2082896"></a>

## Etc::IndividualTrys::Half::Init

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcIndividualTrys.h, строка 69 · prototype

```
void Etc::IndividualTrys::Half::Init(int a_iRed,int a_iGreen,int a_iBlue,const unsigned int * a_pauiPixelMapping,unsigned int a_uiRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082897"></a>

## Etc::SortedBlockList::Link::Init

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 31 · function

```
void Etc::SortedBlockList::Link::Init(Block4x4 * a_pblock)
```

AST · строки 31–35

```
33 Записывает в m_pblock значение a_pblock
34 Записывает в m_plinkNext значение nullptr
```

<a id="sym-2082898"></a>

## Etc::SortedBlockList::Link::GetBlock

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 37 · function

```
Block4x4 * Etc::SortedBlockList::Link::GetBlock(void)
```

AST · строки 37–40

```
39 Возвращает m_pblock
```

<a id="sym-2082899"></a>

## Etc::SortedBlockList::Link::SetNext

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 42 · function

```
void Etc::SortedBlockList::Link::SetNext(Link * a_plinkNext)
```

Выполняет присваивание m_plinkNext из a_plinkNext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в m_plinkNext значение a_plinkNext
```

<a id="sym-2082900"></a>

## Etc::SortedBlockList::Link::GetNext

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 47 · function

```
Link * Etc::SortedBlockList::Link::GetNext(void)
```

AST · строки 47–50

```
49 Возвращает m_plinkNext
```

<a id="sym-2082901"></a>

## Etc::SortedBlockList::Link::Advance

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 52 · function

```
Link * Etc::SortedBlockList::Link::Advance(unsigned int a_uiSteps=1)
```

AST · строки 52–67

```
54 Объявляет — Link *plink = this;
56 Цикл — for (unsigned int uiStep = 0; uiStep < a_uiSteps; uiStep++)
58   Если (plink == nullptr)
60     Выходит из ближайшего цикла или switch — break;
63   Записывает в plink значение plink->m_plinkNext
66 Возвращает plink
```

<a id="sym-2082902"></a>

## Etc::SortedBlockList::SortedBlockList

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 75 · prototype

```
Etc::SortedBlockList::SortedBlockList(unsigned int a_uiImageBlocks,unsigned int a_uiBuckets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082903"></a>

## Etc::SortedBlockList::~SortedBlockList

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 76 · prototype

```
Etc::SortedBlockList::~SortedBlockList(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082904"></a>

## Etc::SortedBlockList::AddBlock

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 78 · prototype

```
void Etc::SortedBlockList::AddBlock(Block4x4 * a_pblock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082905"></a>

## Etc::SortedBlockList::Sort

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 80 · prototype

```
void Etc::SortedBlockList::Sort(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082906"></a>

## Etc::SortedBlockList::GetLinkToFirstBlock

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 82 · function

```
Link * Etc::SortedBlockList::GetLinkToFirstBlock(void)
```

AST · строки 82–85

```
84 Возвращает m_plinkFirst
```

<a id="sym-2082907"></a>

## Etc::SortedBlockList::GetNumberOfAddedBlocks

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 87 · function

```
unsigned int Etc::SortedBlockList::GetNumberOfAddedBlocks(void)
```

AST · строки 87–90

```
89 Возвращает m_uiAddedBlocks
```

<a id="sym-2082908"></a>

## Etc::SortedBlockList::GetNumberOfSortedBlocks

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 92 · function

```
unsigned int Etc::SortedBlockList::GetNumberOfSortedBlocks(void)
```

AST · строки 92–95

```
94 Возвращает m_uiSortedBlocks
```

<a id="sym-2082909"></a>

## Etc::SortedBlockList::Print

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 97 · prototype

```
void Etc::SortedBlockList::Print(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082910"></a>

## Etc::SortedBlockList::InitBuckets

Source/ThirdParty/etc2comp/EtcLib/EtcCodec/EtcSortedBlockList.h, строка 101 · prototype

```
void Etc::SortedBlockList::InitBuckets(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082911"></a>

## AHeapProfileEnableCallbackInfo_getSamplingInterval

Source/ThirdParty/heapprofd/heap_profile.h, строка 95 · prototype

```
uint64_t AHeapProfileEnableCallbackInfo_getSamplingInterval(const AHeapProfileEnableCallbackInfo * _Nonnull session_info)
```

Комментарий исходника

```
Get sampling interval (in bytes) of the profiling session that was started.
```

<a id="sym-2082912"></a>

## AHeapInfo_create

Source/ThirdParty/heapprofd/heap_profile.h, строка 111 · prototype

```
AHeapInfo * _Nullable AHeapInfo_create(const char * _Nonnull heap_name)
```

Комментарий исходника

```
Create new AHeapInfo, a struct describing a heap.

Takes name of the heap, up to 64 bytes including null terminator. To
guarantee uniqueness, this should include the caller's domain name,
e.g. "dev.perfetto.largeobjects".

On error, returns NULL.
Errors are:
* Empty or too long (larger than 64 bytes including null terminator)
heap_name.
* Too many heaps have been registered in this process already.

Must eventually be passed to AHeapProfile_registerHeap.
```

<a id="sym-2082913"></a>

## AHeapInfo_setEnabledCallback

Source/ThirdParty/heapprofd/heap_profile.h, строка 119 · prototype

```
AHeapInfo * _Nullable AHeapInfo_setEnabledCallback(AHeapInfo * _Nullable info,AHeapInfo_EnableCallback callback,void * _Nullable data)
```

Комментарий исходника

```
Set enabled callback in AHeapInfo.

If info is NULL, do nothing.

After this AHeapInfo is registered via AHeapProfile_registerHeap,
this callback is called when profiling of the heap is requested.
```

<a id="sym-2082914"></a>

## AHeapInfo_setDisabledCallback

Source/ThirdParty/heapprofd/heap_profile.h, строка 130 · prototype

```
AHeapInfo * _Nullable AHeapInfo_setDisabledCallback(AHeapInfo * _Nullable info,AHeapInfo_DisableCallback callback,void * _Nullable data)
```

Комментарий исходника

```
Set disabled callback in AHeapInfo.

If info is NULL, do nothing.

After this AHeapInfo is registered via AHeapProfile_registerHeap,
this callback is called when profiling of the heap ends.
```

<a id="sym-2082915"></a>

## AHeapProfile_registerHeap

Source/ThirdParty/heapprofd/heap_profile.h, строка 143 · prototype

```
uint32_t AHeapProfile_registerHeap(AHeapInfo * _Nullable info)
```

Комментарий исходника

```
Register heap described in AHeapInfo.

If info is NULL, return a no-op heap_id.

The returned heap_id can be used in AHeapProfile_reportAllocation and
AHeapProfile_reportFree.

Takes ownership of |info|.
```

<a id="sym-2082916"></a>

## AHeapProfile_reportAllocation

Source/ThirdParty/heapprofd/heap_profile.h, строка 156 · prototype

```
bool AHeapProfile_reportAllocation(uint32_t heap_id,uint64_t alloc_id,uint64_t size)
```

Комментарий исходника

```
Reports an allocation of |size| on the given |heap_id|.

The |alloc_id| needs to be a unique identifier for the allocation, and can
can be used in AHeapProfile_reportFree to report the allocation has been
freed.

If a profiling session is active, this function decides whether the reported
allocation should be sampled. If the allocation is sampled, it will be
associated to the current callstack in the profile.

Returns whether the allocation was sampled.
```

<a id="sym-2082917"></a>

## AHeapProfile_reportSample

Source/ThirdParty/heapprofd/heap_profile.h, строка 173 · prototype

```
bool AHeapProfile_reportSample(uint32_t heap_id,uint64_t alloc_id,uint64_t size)
```

Комментарий исходника

```
Reports a sample of |size| on the given |heap_id|.

If a profiling session is active, this function associates the sample with
the current callstack in the profile.

Returns whether the profiling session was active.

THIS IS GENERALLY NOT WHAT YOU WANT. THIS IS ONLY NEEDED IF YOU NEED TO
DO THE SAMPLING YOURSELF FOR PERFORMANCE REASONS.
USE AHeapProfile_reportAllocation TO REPORT AN ALLOCATION AND LET
HEAPPROFD DO THE SAMPLING.

TODO(fmayer): Make this unavailable to non-Mainline.
```

<a id="sym-2082918"></a>

## AHeapProfile_reportFree

Source/ThirdParty/heapprofd/heap_profile.h, строка 186 · prototype

```
void AHeapProfile_reportFree(uint32_t heap_id,uint64_t alloc_id)
```

Комментарий исходника

```
Report allocation was freed on the given heap.

If |alloc_id| was sampled in a previous call to
AHeapProfile_reportAllocation, this allocation is marked as freed in the
profile.

It is allowed to call with an |alloc_id| that was either not sampled or never
passed to AHeapProfile_reportAllocation, in which case the call will not
change the output.
```

<a id="sym-2082919"></a>

## IRDump

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 6 · prototype

```
void IRDump(struct exec_list * ir,struct _mesa_glsl_parse_state * State=0,const char * Header="")
```

Реализация для этой записи пока не установлена.

<a id="sym-2082920"></a>

## IRDump

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 7 · prototype

```
void IRDump(ir_instruction * ir)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082921"></a>

## IRDump

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 8 · prototype

```
void IRDump(ir_instruction * IRFirst,ir_instruction * IRLast)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082922"></a>

## DebugPrintVisitor::DebugPrintVisitor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 13 · prototype

```
DebugPrintVisitor::DebugPrintVisitor(bool bSingleEntry=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082923"></a>

## DebugPrintVisitor::~DebugPrintVisitor

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 14 · prototype

```
DebugPrintVisitor::~DebugPrintVisitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082924"></a>

## DebugPrintVisitor::Indent

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 16 · prototype

```
void DebugPrintVisitor::Indent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2082925"></a>

## DebugPrintVisitor::Dump

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 18 · prototype

```
void DebugPrintVisitor::Dump(exec_list * List,_mesa_glsl_parse_state * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082926"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 28 · prototype

```
void DebugPrintVisitor::visit(ir_rvalue *)
```

Комментарий исходника

```
@{
```

<a id="sym-2082927"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 29 · prototype

```
void DebugPrintVisitor::visit(ir_variable *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082928"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 30 · prototype

```
void DebugPrintVisitor::visit(ir_function_signature *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082929"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 31 · prototype

```
void DebugPrintVisitor::visit(ir_function *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082930"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 32 · prototype

```
void DebugPrintVisitor::visit(ir_expression *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082931"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 33 · prototype

```
void DebugPrintVisitor::visit(ir_texture *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082932"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 34 · prototype

```
void DebugPrintVisitor::visit(ir_swizzle *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082933"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 35 · prototype

```
void DebugPrintVisitor::visit(ir_dereference_variable *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082934"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 36 · prototype

```
void DebugPrintVisitor::visit(ir_dereference_array *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082935"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 37 · prototype

```
void DebugPrintVisitor::visit(ir_dereference_image *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082936"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 38 · prototype

```
void DebugPrintVisitor::visit(ir_dereference_record *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082937"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 39 · prototype

```
void DebugPrintVisitor::visit(ir_assignment *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082938"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 40 · prototype

```
void DebugPrintVisitor::visit(ir_constant *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082939"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 41 · prototype

```
void DebugPrintVisitor::visit(ir_call *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082940"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 42 · prototype

```
void DebugPrintVisitor::visit(ir_return *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082941"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 43 · prototype

```
void DebugPrintVisitor::visit(ir_discard *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082942"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 44 · prototype

```
void DebugPrintVisitor::visit(ir_if *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082943"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 45 · prototype

```
void DebugPrintVisitor::visit(ir_loop *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082944"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 46 · prototype

```
void DebugPrintVisitor::visit(ir_loop_jump *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082945"></a>

## DebugPrintVisitor::visit

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 47 · prototype

```
void DebugPrintVisitor::visit(ir_atomic *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082946"></a>

## DebugPrintVisitor::PrintID

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 51 · prototype

```
void DebugPrintVisitor::PrintID(ir_instruction * ir)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082947"></a>

## DebugPrintVisitor::PrintIDVar

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 52 · prototype

```
void DebugPrintVisitor::PrintIDVar(ir_instruction * ir,ir_variable * Var)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082948"></a>

## DebugPrintVisitor::PrintType

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 53 · prototype

```
void DebugPrintVisitor::PrintType(const glsl_type * Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082949"></a>

## DebugPrintVisitor::GetVarName

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 54 · prototype

```
std::string DebugPrintVisitor::GetVarName(ir_variable * var)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082950"></a>

## DebugPrintVisitor::PrintBlockWithScope

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/IRDump.h, строка 55 · prototype

```
void DebugPrintVisitor::PrintBlockWithScope(exec_list & ir)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082951"></a>

## ILanguageSpec::~ILanguageSpec

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 11 · function

```
ILanguageSpec::~ILanguageSpec()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-2082952"></a>

## ILanguageSpec::SupportsDeterminantIntrinsic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 14 · prototype

```
bool ILanguageSpec::SupportsDeterminantIntrinsic() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082953"></a>

## ILanguageSpec::SupportsTransposeIntrinsic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 15 · prototype

```
bool ILanguageSpec::SupportsTransposeIntrinsic() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082954"></a>

## ILanguageSpec::SupportsIntegerModulo

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 16 · prototype

```
bool ILanguageSpec::SupportsIntegerModulo() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082955"></a>

## ILanguageSpec::SupportsFusedMultiplyAdd

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 19 · function

```
bool ILanguageSpec::SupportsFusedMultiplyAdd() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-2082956"></a>

## ILanguageSpec::LowerSubToAddNeg

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 21 · function

```
bool ILanguageSpec::LowerSubToAddNeg() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-2082957"></a>

## ILanguageSpec::SupportsMatrixConversions

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 24 · prototype

```
bool ILanguageSpec::SupportsMatrixConversions() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082958"></a>

## ILanguageSpec::SetupLanguageIntrinsics

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 25 · prototype

```
void ILanguageSpec::SetupLanguageIntrinsics(_mesa_glsl_parse_state * State,exec_list * ir)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082959"></a>

## ILanguageSpec::AllowsSharingSamplers

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 28 · prototype

```
bool ILanguageSpec::AllowsSharingSamplers() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2082960"></a>

## ILanguageSpec::CanConvertBetweenHalfAndFloat

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 31 · function

```
bool ILanguageSpec::CanConvertBetweenHalfAndFloat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-2082961"></a>

## ILanguageSpec::NeedsAtomicLoadStore

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 34 · function

```
bool ILanguageSpec::NeedsAtomicLoadStore() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-2082962"></a>

## ILanguageSpec::UseSamplerInnerType

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 37 · function

```
bool ILanguageSpec::UseSamplerInnerType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-2082963"></a>

## ILanguageSpec::SplitInputVariableStructs

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 40 · function

```
bool ILanguageSpec::SplitInputVariableStructs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-2082964"></a>

## ILanguageSpec::SupportsSaturateIntrinsic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 43 · function

```
bool ILanguageSpec::SupportsSaturateIntrinsic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-2082965"></a>

## ILanguageSpec::SupportsSinCosIntrinsic

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 46 · function

```
bool ILanguageSpec::SupportsSinCosIntrinsic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-2082966"></a>

## ILanguageSpec::SupportsMatrixIntrinsics

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 49 · function

```
bool ILanguageSpec::SupportsMatrixIntrinsics() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-2082967"></a>

## ILanguageSpec::AllowsImageLoadsForNonScalar

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 52 · function

```
bool ILanguageSpec::AllowsImageLoadsForNonScalar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-2082968"></a>

## ILanguageSpec::AllowsAllTextureOperationsOnDepthTextures

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 55 · function

```
bool ILanguageSpec::AllowsAllTextureOperationsOnDepthTextures() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-2082969"></a>

## ILanguageSpec::AllowsInvariantBufferTypes

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 58 · function

```
bool ILanguageSpec::AllowsInvariantBufferTypes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-2082970"></a>

## ILanguageSpec::RequiresNegateDDY

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 61 · function

```
bool ILanguageSpec::RequiresNegateDDY() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-2082971"></a>

## ILanguageSpec::EmulateStructuredWithTypedBuffers

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 65 · function

```
bool ILanguageSpec::EmulateStructuredWithTypedBuffers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-2082972"></a>

## make_intrinsic_genType

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/LanguageSpec.h, строка 104 · prototype

```
void make_intrinsic_genType(exec_list * ir,_mesa_glsl_parse_state * state,const char * name,int op,unsigned flags,unsigned num_args,unsigned min_vec=1,unsigned max_vec=4)
```

Реализация для этой записи пока не установлена.

<a id="sym-2082973"></a>

## LocalValueNumbering

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/OptValueNumbering.h, строка 7 · prototype

```
bool LocalValueNumbering(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Комментарий исходника

```
Replaces equivalent texture fetches into one variable; return true if any change was made
```

<a id="sym-2082974"></a>

## ExpandSubexpressions

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/OptValueNumbering.h, строка 12 · prototype

```
bool ExpandSubexpressions(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Комментарий исходника

```
Converts complex expressions to simpler ones with more temp variables:
x = a * b + c - d * (1 - e * f);
t0 = e * f; t1 = 1 - t0; t2 = d * t1; t3 = c - t2; t4 = a * b; x = t4 + t3;
```

<a id="sym-2082975"></a>

## FixRedundantCasts

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 36 · prototype

```
void FixRedundantCasts(exec_list * IR)
```

Комментарий исходника

```
Remove typeA(typeB(typeA(x)) to typeA(x)
```

<a id="sym-2082976"></a>

## RemovePackedUniformBufferReferences

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 49 · prototype

```
void RemovePackedUniformBufferReferences(exec_list * Instructions,_mesa_glsl_parse_state * ParseState,TVarVarMap & UniformMap)
```

Комментарий исходника

```
After packing, you might get code like this
vec4 t9[4];
t9[0] = _pu[4];
t9[1] = _pu[5];
t9[2] = _pu[6];
t9[3] = _pu[7];
[...]
vec4 z = t9[i] + t9[2];
Ideally we want to convert it to:
vec4 z = _pu[4 + i] + _pu[6];
This requires the UniformMap generated by PackUniforms()
```

<a id="sym-2082977"></a>

## FlattenUniformBufferStructures

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 70 · prototype

```
void FlattenUniformBufferStructures(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Комментарий исходника

```
Flattens structures inside a uniform buffer into uniform variables; from:
cbuffer CB
{
float4 Value0;
struct
{
float4 Member0;
float3 Member1;
} S;
float4 Value1;
};
to:
cbuffer CB
{
float4 Value;
float4 S_Member0;
float3 S_Member1;
float4 Value1;
};
```

<a id="sym-2082978"></a>

## ExpandUniformBufferArrays

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 84 · prototype

```
void ExpandUniformBufferArrays(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Комментарий исходника

```
Expands arrays inside a uniform buffer into uniform variables
cbuffer CB
{
float4 Values[3];
};
to:
cbuffer CB
{
float4 Value_0;
float4 Value_1;
float4 Value_2;
}
```

<a id="sym-2082979"></a>

## PackUniforms

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 94 · prototype

```
void PackUniforms(uint32 HLSLCCFlags,exec_list * Instructions,_mesa_glsl_parse_state * ParseState,TVarVarMap & OutUniformMap)
```

Комментарий исходника

```
Pack uniforms in to typed arrays.
@param Instructions - The IR for which to pack uniforms.
@param ParseState - Parse state.
@param HLSLCCFlags - Bitfield of EHlslCompileFlag.
@param OutUniformMap - Mapping table used during backend code gen for cross referencing source/packed uniforms
```

<a id="sym-2082980"></a>

## ExpandArrayAssignments

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 97 · prototype

```
bool ExpandArrayAssignments(exec_list * ir,_mesa_glsl_parse_state * State)
```

Комментарий исходника

```
Expand any full assignments (a = b) to per element (a[0] = b[0]; a[1] = b[1]; etc) so the array can be split
```

<a id="sym-2082981"></a>

## ExtractSamplerStatesNameInformation

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 100 · prototype

```
bool ExtractSamplerStatesNameInformation(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Комментарий исходника

```
Removes the SamplerStates from hlsl while making a map for the textures it references
```

<a id="sym-2082982"></a>

## ExpandMatricesIntoArrays

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 103 · prototype

```
bool ExpandMatricesIntoArrays(exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

Комментарий исходника

```
Expands matrices to arrays to help on some cases (e.g., non-square matrices on ES 2)
```

<a id="sym-2082983"></a>

## FindAtomicVariables

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 106 · prototype

```
void FindAtomicVariables(exec_list * ir,TIRVarSet & OutAtomicVariables)
```

Комментарий исходника

```
Find all variables that are at any point used by an atomic instruction
```

<a id="sym-2082984"></a>

## FixAtomicReferences

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/PackUniformBuffers.h, строка 109 · prototype

```
void FixAtomicReferences(exec_list * ir,_mesa_glsl_parse_state * State,TIRVarSet & AtomicVariables)
```

Комментарий исходника

```
Find all variables that are at any point used by an atomic instruction
```

<a id="sym-2082985"></a>

## isalpha

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 32 · function

```
bool isalpha(char c)
```

AST · строки 32–35

```
34 Возвращает ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z'))
```

<a id="sym-2082986"></a>

## TArray::Add

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 49 · function

```
void TArray::Add(const ElementType & Element)
```

Передаёт управление Vector.push_back с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Vector.push_back(Element)
```

<a id="sym-2082987"></a>

## TArray::PushFront

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 54 · function

```
void TArray::PushFront(const ElementType & Element)
```

AST · строки 54–57

```
56 Вызывает Vector.insert(Vector.begin(), Element)
```

<a id="sym-2082988"></a>

## TArray::Num

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 59 · function

```
int TArray::Num() const
```

AST · строки 59–62

```
61 Возвращает (int)Vector.size()
```

<a id="sym-2082989"></a>

## TArray::operator []

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 64 · function

```
ElementType & TArray::operator [](int Index)
```

Возвращает результат индексирования Vector значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Vector.

Границы Ctags · строки 64–67

```
66 Возвращает Vector[Index]
```

<a id="sym-2082990"></a>

## TArray::operator []

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 69 · function

```
const ElementType & TArray::operator [](int Index) const
```

Возвращает результат индексирования Vector значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Vector.

Границы Ctags · строки 69–72

```
71 Возвращает Vector[Index]
```

<a id="sym-2082991"></a>

## TArray::begin

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 74 · function

```
TSTLVector::iterator TArray::begin()
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Vector.begin()
```

<a id="sym-2082992"></a>

## TArray::end

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 79 · function

```
TSTLVector::iterator TArray::end()
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Vector.end()
```

<a id="sym-2082993"></a>

## TArray::begin

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 84 · function

```
TSTLVector::const_iterator TArray::begin() const
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Vector.begin()
```

<a id="sym-2082994"></a>

## TArray::end

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 89 · function

```
TSTLVector::const_iterator TArray::end() const
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Vector.end()
```

<a id="sym-2082995"></a>

## TArray::Reset

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 94 · function

```
void TArray::Reset(int NewSize)
```

AST · строки 94–98

```
96 Вызывает Vector.clear()
97 Вызывает Vector.reserve(NewSize)
```

<a id="sym-2082996"></a>

## TArray::AddZeroed

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 100 · function

```
void TArray::AddZeroed(int Count)
```

AST · строки 100–103

```
102 Вызывает Vector.resize(Vector.size() + Count, (ElementType)0)
```

<a id="sym-2082997"></a>

## Exchange

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ShaderCompilerCommon.h, строка 110 · function

```
void Exchange(TArray<T> & A,TArray<T> & B)
```

Передаёт управление A.Vector.swap с аргументами B.Vector. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает A.Vector.swap(B.Vector)
```

<a id="sym-2082998"></a>

## ast_node::operator new

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 62 · function

```
void * ast_node::operator new(size_t size,void * ctx)
```

AST · строки 62–70

```
64 Объявляет — void *node;
66 Записывает в node значение rzalloc_size(ctx, size)
67 Вызывает check(node != NULL)
69 Возвращает node
```

<a id="sym-2082999"></a>

## ast_node::operator delete

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 74 · function

```
void ast_node::operator delete(void * table)
```

Передаёт управление ralloc_free с аргументами table. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ralloc_free(table)
```

<a id="sym-2083000"></a>

## ast_node::print

Source/ThirdParty/hlslcc/hlslcc/src/hlslcc_lib/ast.h, строка 82 · prototype

```
void ast_node::print(void) const
```

Комментарий исходника

```
Print an AST node in something approximating the original GLSL code
```

