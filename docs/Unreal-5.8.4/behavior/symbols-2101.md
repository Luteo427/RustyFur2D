# Записи 2100001–2101000

[По модулям](README.md) · [Предыдущий том](symbols-2100.md) · [Следующий том](symbols-2102.md)

<a id="sym-2100001"></a>

## simde_vmaxvq_u8

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vmaxvq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 327–343

```
328 Объявляет — uint8_t r;
330 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
331   Записывает в r значение vmaxvq_u8(a)
332   Ветка препроцессора — #else
333     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
335     Записывает в r значение 0
336     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
337     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
338       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
342 Возвращает r
```

<a id="sym-2100002"></a>

## simde_vmaxvq_u16

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 351 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vmaxvq_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 351–367

```
352 Объявляет — uint16_t r;
354 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
355   Записывает в r значение vmaxvq_u16(a)
356   Ветка препроцессора — #else
357     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
359     Записывает в r значение 0
360     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
361     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
362       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
366 Возвращает r
```

<a id="sym-2100003"></a>

## simde_vmaxvq_u32

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 375 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vmaxvq_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 375–391

```
376 Объявляет — uint32_t r;
378 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
379   Записывает в r значение vmaxvq_u32(a)
380   Ветка препроцессора — #else
381     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
383     Записывает в r значение 0
384     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
385     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
386       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
390 Возвращает r
```

<a id="sym-2100004"></a>

## simde_vmin_f32

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 41 · function

```
simde_vmin_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 41–75

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmin_f32(a, b)
44   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(64)
45     Объявляет — simde_float32x2_t r = simde_vbsl_f32(simde_vcgt_f32(b, a), a, b);
47     Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
48       Записывает в r значение simde_vbsl_f32(simde_vceq_f32(a, a), simde_vbsl_f32(simde_vceq_f32(b, b), r, b), a)
51     Возвращает r
52     Ветка препроцессора — #else
53       Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
58       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
59       Фрагмент с неоднозначным синтаксисом — i++)
60       Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
61         Если (simde_math_isnanf(a_.values[i]))
62           Записывает в r_.values[i] значение a_.values[i]
63         Иначе
63           Если (simde_math_isnanf(b_.values[i]))
64             Записывает в r_.values[i] значение b_.values[i]
65           Иначе
66             Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
68         Ветка препроцессора — #else
69           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
73       Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100005"></a>

## simde_vmin_f64

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmin_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 83–117

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
85   Возвращает vmin_f64(a, b)
86   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(64)
87     Объявляет — simde_float64x1_t r = simde_vbsl_f64(simde_vcgt_f64(b, a), a, b);
89     Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
90       Записывает в r значение simde_vbsl_f64(simde_vceq_f64(a, a), simde_vbsl_f64(simde_vceq_f64(b, b), r, b), a)
93     Возвращает r
94     Ветка препроцессора — #else
95       Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
100       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
101       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
101       Фрагмент с неоднозначным синтаксисом — i++)
102       Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
103         Если (simde_math_isnan(a_.values[i]))
104           Записывает в r_.values[i] значение a_.values[i]
105         Иначе
105           Если (simde_math_isnan(b_.values[i]))
106             Записывает в r_.values[i] значение b_.values[i]
107           Иначе
108             Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
110         Ветка препроцессора — #else
111           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
115       Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100006"></a>

## simde_vmin_s8

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vmin_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 125–143

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127   Возвращает vmin_s8(a, b)
128   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
129     Возвращает simde_vbsl_s8(simde_vcgt_s8(b, a), a, b)
130     Ветка препроцессора — #else
131       Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
136       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
137       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
137       Фрагмент с неоднозначным синтаксисом — i++)
138       Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
141       Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100007"></a>

## simde_vmin_s16

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmin_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 151–173

```
152 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
153   Возвращает vmin_s16(a, b)
154   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
155     Возвращает simde_vbsl_s16(simde_vcgt_s16(b, a), a, b)
156     Ветка препроцессора — #else
157       Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
162       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
163         Записывает в r_.m64 значение _mm_sub_pi16(a_.m64, _mm_subs_pu16(b_.m64))
164         Ветка препроцессора — #else
165           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
166           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
166           Фрагмент с неоднозначным синтаксисом — i++)
167           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
171       Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100008"></a>

## simde_vmin_s32

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmin_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 181–199

```
182 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
183   Возвращает vmin_s32(a, b)
184   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
185     Возвращает simde_vbsl_s32(simde_vcgt_s32(b, a), a, b)
186     Ветка препроцессора — #else
187       Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
192       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
193       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
193       Фрагмент с неоднозначным синтаксисом — i++)
194       Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
197       Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100009"></a>

## simde_x_vmin_s64

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 207 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_x_vmin_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 207–223

```
208 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE > 0
209   Возвращает simde_vbsl_s64(simde_vcgt_s64(b, a), a, b)
210   Ветка препроцессора — #else
211     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
216     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
217     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
217     Фрагмент с неоднозначным синтаксисом — i++)
218     Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
221     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100010"></a>

## simde_vmin_u8

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 227 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vmin_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 227–245

```
228 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
229   Возвращает vmin_u8(a, b)
230   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
231     Возвращает simde_vbsl_u8(simde_vcgt_u8(b, a), a, b)
232     Ветка препроцессора — #else
233       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
238       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
239       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
239       Фрагмент с неоднозначным синтаксисом — i++)
240       Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
243       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100011"></a>

## simde_vmin_u16

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmin_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 253–276

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
255   Возвращает vmin_u16(a, b)
256   Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0) && !defined(SIMDE_X86_SSE2_NATIVE)
257     Возвращает simde_vbsl_u16(simde_vcgt_u16(b, a), a, b)
258     Ветка препроцессора — #else
259       Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
264       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
266         Записывает в r_.m64 значение _mm_sub_pi16(a_.m64, _mm_subs_pu16(a_.m64, b_.m64))
267         Ветка препроцессора — #else
268           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
269           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
269           Фрагмент с неоднозначным синтаксисом — i++)
270           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
274       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100012"></a>

## simde_vmin_u32

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmin_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 284–302

```
285 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
286   Возвращает vmin_u32(a, b)
287   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
288     Возвращает simde_vbsl_u32(simde_vcgt_u32(b, a), a, b)
289     Ветка препроцессора — #else
290       Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
295       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
296       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
296       Фрагмент с неоднозначным синтаксисом — i++)
297       Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
300       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100013"></a>

## simde_x_vmin_u64

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_x_vmin_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 310–326

```
311 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE > 0
312   Возвращает simde_vbsl_u64(simde_vcgt_u64(b, a), a, b)
313   Ветка препроцессора — #else
314     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
319     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
320     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
320     Фрагмент с неоднозначным синтаксисом — i++)
321     Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
324     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100014"></a>

## simde_vminq_f32

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vminq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 330–366

```
331 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
332   Возвращает vminq_f32(a, b)
333   Ветка препроцессора — #elif (defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)) && defined(SIMDE_FAST_NANS)
334     Возвращает vec_min(a, b)
335     Ветка препроцессора — #else
336       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
341       Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE) && defined(SIMDE_FAST_NANS)
342         Записывает в r_.m128 значение _mm_min_ps(a_.m128, b_.m128)
343         Ветка препроцессора — #elif defined(SIMDE_X86_SSE4_1_NATIVE)
344           Записывает в r_.m128 значение _mm_blendv_ps(_mm_set1_ps(SIMDE_MATH_NANF), _mm_min_ps(a_.m128, b_.m128), _mm_cmpord_ps(a_.m128, b_.m128))
345           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
346             Записывает в r_.v128 значение wasm_f32x4_min(a_.v128, b_.v128)
347             Ветка препроцессора — #else
348               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
349               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
349               Фрагмент с неоднозначным синтаксисом — i++)
350               Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
351                 Если (simde_math_isnanf(a_.values[i]))
352                   Записывает в r_.values[i] значение a_.values[i]
353                 Иначе
353                   Если (simde_math_isnanf(b_.values[i]))
354                     Записывает в r_.values[i] значение b_.values[i]
355                   Иначе
356                     Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
358                 Ветка препроцессора — #else
359                   Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
364       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100015"></a>

## simde_vminq_f64

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 374 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vminq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 374–410

```
375 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
376   Возвращает vminq_f64(a, b)
377   Ветка препроцессора — #elif (defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)) && defined(SIMDE_FAST_NANS)
378     Возвращает vec_min(a, b)
379     Ветка препроцессора — #else
380       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
385       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_FAST_NANS)
386         Записывает в r_.m128d значение _mm_min_pd(a_.m128d, b_.m128d)
387         Ветка препроцессора — #elif defined(SIMDE_X86_SSE4_1_NATIVE)
388           Записывает в r_.m128d значение _mm_blendv_pd(_mm_set1_pd(SIMDE_MATH_NAN), _mm_min_pd(a_.m128d, b_.m128d), _mm_cmpord_pd(a_.m128d, b_.m128d))
389           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
390             Записывает в r_.v128 значение wasm_f64x2_min(a_.v128, b_.v128)
391             Ветка препроцессора — #else
392               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
393               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
393               Фрагмент с неоднозначным синтаксисом — i++)
394               Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
395                 Если (simde_math_isnan(a_.values[i]))
396                   Записывает в r_.values[i] значение a_.values[i]
397                 Иначе
397                   Если (simde_math_isnan(b_.values[i]))
398                     Записывает в r_.values[i] значение b_.values[i]
399                   Иначе
400                     Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
402                 Ветка препроцессора — #else
403                   Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
408       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100016"></a>

## simde_vminq_s8

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 418 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vminq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 418–442

```
419 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
420   Возвращает vminq_s8(a, b)
421   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
422     Возвращает vec_min(a, b)
423     Ветка препроцессора — #else
424       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
429       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
430         Записывает в r_.m128i значение _mm_min_epi8(a_.m128i, b_.m128i)
431         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
432           Записывает в r_.v128 значение wasm_i8x16_min(a_.v128, b_.v128)
433           Ветка препроцессора — #else
434             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
435             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
435             Фрагмент с неоднозначным синтаксисом — i++)
436             Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
440       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100017"></a>

## simde_vminq_s16

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 450 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vminq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 450–474

```
451 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
452   Возвращает vminq_s16(a, b)
453   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
454     Возвращает vec_min(a, b)
455     Ветка препроцессора — #else
456       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
461       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
462         Записывает в r_.m128i значение _mm_min_epi16(a_.m128i, b_.m128i)
463         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
464           Записывает в r_.v128 значение wasm_i16x8_min(a_.v128, b_.v128)
465           Ветка препроцессора — #else
466             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
467             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
467             Фрагмент с неоднозначным синтаксисом — i++)
468             Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
472       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100018"></a>

## simde_vminq_s32

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 482 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vminq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 482–506

```
483 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
484   Возвращает vminq_s32(a, b)
485   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
486     Возвращает vec_min(a, b)
487     Ветка препроцессора — #else
488       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
493       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
494         Записывает в r_.m128i значение _mm_min_epi32(a_.m128i, b_.m128i)
495         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
496           Записывает в r_.v128 значение wasm_i32x4_min(a_.v128, b_.v128)
497           Ветка препроцессора — #else
498             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
499             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
499             Фрагмент с неоднозначным синтаксисом — i++)
500             Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
504       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100019"></a>

## simde_x_vminq_s64

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 514 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_x_vminq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 514–534

```
515 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
516   Возвращает vec_min(a, b)
517   Ветка препроцессора — #else
518     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
523     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
524       Записывает в r_.m128i значение _mm_min_epi64(a_.m128i, b_.m128i)
525       Ветка препроцессора — #else
526         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
527         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
527         Фрагмент с неоднозначным синтаксисом — i++)
528         Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
532     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100020"></a>

## simde_vminq_u8

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 538 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vminq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 538–562

```
539 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
540   Возвращает vminq_u8(a, b)
541   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
542     Возвращает vec_min(a, b)
543     Ветка препроцессора — #else
544       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
549       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
550         Записывает в r_.m128i значение _mm_min_epu8(a_.m128i, b_.m128i)
551         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
552           Записывает в r_.v128 значение wasm_u8x16_min(a_.v128, b_.v128)
553           Ветка препроцессора — #else
554             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
555             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
555             Фрагмент с неоднозначным синтаксисом — i++)
556             Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
560       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100021"></a>

## simde_vminq_u16

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 570 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vminq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 570–597

```
571 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
572   Возвращает vminq_u16(a, b)
573   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
574     Возвращает vec_min(a, b)
575     Ветка препроцессора — #else
576       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
581       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
582         Записывает в r_.m128i значение _mm_min_epu16(a_.m128i, b_.m128i)
583         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
585           Записывает в r_.m128i значение _mm_sub_epi16(a_.m128i, _mm_subs_epu16(a_.m128i, b_.m128i))
586           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
587             Записывает в r_.v128 значение wasm_u16x8_min(a_.v128, b_.v128)
588             Ветка препроцессора — #else
589               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
590               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
590               Фрагмент с неоднозначным синтаксисом — i++)
591               Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
595       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100022"></a>

## simde_vminq_u32

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 605 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vminq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 605–652

```
606 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
607   Возвращает vminq_u32(a, b)
608   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
609     Возвращает vec_min(a, b)
610     Ветка препроцессора — #else
611       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
616       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
617         Записывает в r_.m128i значение _mm_min_epu32(a_.m128i, b_.m128i)
618         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
619           Объявляет — const __m128i i32_min = _mm_set1_epi32(INT32_MIN);
620           Объявляет — const __m128i difference = _mm_sub_epi32(a_.m128i, b_.m128i);
621           Объявляет — __m128i m = _mm_cmpeq_epi32( /* _mm_subs_epu32(a_.sse_m128i, b_.sse_m128i) */ _mm_and_si128( difference, _mm_xor_si128( _mm_cmpgt_epi32( _mm_xor_si128(difference, i32_min), _mm_xor_si128(a_.m128i, i32_min) ), _mm_set1_epi32(~INT32_C(0)) ) ), _mm_setzero_si128() );
636           Записывает в r_.m128i значение _mm_or_si128( _mm_and_si128(m, a_.m128i), _mm_andnot_si128(m, b_.m128i) )
641           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
642             Записывает в r_.v128 значение wasm_u32x4_min(a_.v128, b_.v128)
643             Ветка препроцессора — #else
644               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
645               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
645               Фрагмент с неоднозначным синтаксисом — i++)
646               Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
650       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100023"></a>

## simde_x_vminq_u64

Source/ThirdParty/simde/include/simde/arm/neon/min.h, строка 660 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_x_vminq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 660–676

```
661 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
662   Возвращает vec_min(a, b)
663   Ветка препроцессора — #else
664     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
669     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
670     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
670     Фрагмент с неоднозначным синтаксисом — i++)
671     Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? a_.values[i] : b_.values[i]
674     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100024"></a>

## simde_vminnm_f32

Source/ThirdParty/simde/include/simde/arm/neon/minnm.h, строка 40 · function

```
simde_vminnm_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 40–68

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && (__ARM_NEON_FP >= 6)
42   Возвращает vminnm_f32(a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Ветка препроцессора — #if defined(simde_math_fminf)
52       Записывает в r_.values[i] значение simde_math_fminf(a_.values[i], b_.values[i])
53       Ветка препроцессора — #else
54         Если (a_.values[i] < b_.values[i])
55           Записывает в r_.values[i] значение a_.values[i]
56         Иначе
56           Если (a_.values[i] > b_.values[i])
57             Записывает в r_.values[i] значение b_.values[i]
58           Иначе
58             Если (a_.values[i] == a_.values[i])
59               Записывает в r_.values[i] значение a_.values[i]
60             Иначе
61               Записывает в r_.values[i] значение b_.values[i]
66     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100025"></a>

## simde_vminnm_f64

Source/ThirdParty/simde/include/simde/arm/neon/minnm.h, строка 76 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vminnm_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 76–104

```
77 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
78   Возвращает vminnm_f64(a, b)
79   Ветка препроцессора — #else
80     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
85     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
86     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
86     Фрагмент с неоднозначным синтаксисом — i++)
87     Ветка препроцессора — #if defined(simde_math_fmin)
88       Записывает в r_.values[i] значение simde_math_fmin(a_.values[i], b_.values[i])
89       Ветка препроцессора — #else
90         Если (a_.values[i] < b_.values[i])
91           Записывает в r_.values[i] значение a_.values[i]
92         Иначе
92           Если (a_.values[i] > b_.values[i])
93             Записывает в r_.values[i] значение b_.values[i]
94           Иначе
94             Если (a_.values[i] == a_.values[i])
95               Записывает в r_.values[i] значение a_.values[i]
96             Иначе
97               Записывает в r_.values[i] значение b_.values[i]
102     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100026"></a>

## simde_vminnmq_f32

Source/ThirdParty/simde/include/simde/arm/neon/minnm.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vminnmq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 112–157

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && (__ARM_NEON_FP >= 6)
114   Возвращает vminnmq_f32(a, b)
115   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_FAST_NANS)
116     Возвращает simde_vbslq_f32(simde_vcleq_f32(a, b), a, b)
117     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
118       Возвращает vec_min(a, b)
119       Ветка препроцессора — #else
120         Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
125         Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
126           Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
127             Объявляет — __m128 r = _mm_min_ps(a_.m128, b_.m128);
128             Объявляет — __m128 bnan = _mm_cmpunord_ps(b_.m128, b_.m128);
129             Записывает в r значение _mm_andnot_ps(bnan, r)
130             Записывает в r_.m128 значение _mm_or_ps(r, _mm_and_ps(a_.m128, bnan))
131             Ветка препроцессора — #else
132               Записывает в r_.m128 значение _mm_min_ps(a_.m128, b_.m128)
134           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE) && defined(SIMDE_FAST_NANS)
135             Записывает в r_.v128 значение wasm_f32x4_min(a_.v128, b_.v128)
136             Ветка препроцессора — #else
137               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
138               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
138               Фрагмент с неоднозначным синтаксисом — i++)
139               Ветка препроцессора — #if defined(simde_math_fminf)
140                 Записывает в r_.values[i] значение simde_math_fminf(a_.values[i], b_.values[i])
141                 Ветка препроцессора — #else
142                   Если (a_.values[i] < b_.values[i])
143                     Записывает в r_.values[i] значение a_.values[i]
144                   Иначе
144                     Если (a_.values[i] > b_.values[i])
145                       Записывает в r_.values[i] значение b_.values[i]
146                     Иначе
146                       Если (a_.values[i] == a_.values[i])
147                         Записывает в r_.values[i] значение a_.values[i]
148                       Иначе
149                         Записывает в r_.values[i] значение b_.values[i]
155         Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100027"></a>

## simde_vminnmq_f64

Source/ThirdParty/simde/include/simde/arm/neon/minnm.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vminnmq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 165–210

```
166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
167   Возвращает vminnmq_f64(a, b)
168   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_FAST_NANS)
169     Возвращает simde_vbslq_f64(simde_vcleq_f64(a, b), a, b)
170     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
171       Возвращает vec_min(a, b)
172       Ветка препроцессора — #else
173         Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
178         Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
179           Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
180             Объявляет — __m128d r = _mm_min_pd(a_.m128d, b_.m128d);
181             Объявляет — __m128d bnan = _mm_cmpunord_pd(b_.m128d, b_.m128d);
182             Записывает в r значение _mm_andnot_pd(bnan, r)
183             Записывает в r_.m128d значение _mm_or_pd(r, _mm_and_pd(a_.m128d, bnan))
184             Ветка препроцессора — #else
185               Записывает в r_.m128d значение _mm_min_pd(a_.m128d, b_.m128d)
187           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE) && defined(SIMDE_FAST_NANS)
188             Записывает в r_.v128 значение wasm_f64x2_min(a_.v128, b_.v128)
189             Ветка препроцессора — #else
190               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
191               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
191               Фрагмент с неоднозначным синтаксисом — i++)
192               Ветка препроцессора — #if defined(simde_math_fmin)
193                 Записывает в r_.values[i] значение simde_math_fmin(a_.values[i], b_.values[i])
194                 Ветка препроцессора — #else
195                   Если (a_.values[i] < b_.values[i])
196                     Записывает в r_.values[i] значение a_.values[i]
197                   Иначе
197                     Если (a_.values[i] > b_.values[i])
198                       Записывает в r_.values[i] значение b_.values[i]
199                     Иначе
199                       Если (a_.values[i] == a_.values[i])
200                         Записывает в r_.values[i] значение a_.values[i]
201                       Иначе
202                         Записывает в r_.values[i] значение b_.values[i]
208         Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100028"></a>

## simde_vminv_f32

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 39 · function

```
simde_vminv_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 39–63

```
40 Объявляет — simde_float32_t r;
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Записывает в r значение vminv_f32(a)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
47     Записывает в r значение SIMDE_MATH_INFINITYF
48     Ветка препроцессора — #if defined(SIMDE_FAST_NANS)
49       Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
50       Ветка препроцессора — #else
51         Операция — SIMDE_VECTORIZE
53     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
54       Ветка препроцессора — #if defined(SIMDE_FAST_NANS)
55         Записывает в r значение a_.values[i] < r ? a_.values[i] : r
56         Ветка препроцессора — #else
57           Записывает в r значение (a_.values[i] < r) ? a_.values[i] : ((a_.values[i] >= r) ? r : ((a_.values[i] == a_.values[i]) ? r : a_.values[i]))
62 Возвращает r
```

<a id="sym-2100029"></a>

## simde_vminv_s8

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vminv_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 71–87

```
72 Объявляет — int8_t r;
74 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
75   Записывает в r значение vminv_s8(a)
76   Ветка препроцессора — #else
77     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
79     Записывает в r значение INT8_MAX
80     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
81     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
82       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
86 Возвращает r
```

<a id="sym-2100030"></a>

## simde_vminv_s16

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vminv_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 95–111

```
96 Объявляет — int16_t r;
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
99   Записывает в r значение vminv_s16(a)
100   Ветка препроцессора — #else
101     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
103     Записывает в r значение INT16_MAX
104     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
105     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
106       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
110 Возвращает r
```

<a id="sym-2100031"></a>

## simde_vminv_s32

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 119 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vminv_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 119–135

```
120 Объявляет — int32_t r;
122 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
123   Записывает в r значение vminv_s32(a)
124   Ветка препроцессора — #else
125     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
127     Записывает в r значение INT32_MAX
128     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
129     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
130       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
134 Возвращает r
```

<a id="sym-2100032"></a>

## simde_vminv_u8

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vminv_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 143–159

```
144 Объявляет — uint8_t r;
146 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
147   Записывает в r значение vminv_u8(a)
148   Ветка препроцессора — #else
149     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
151     Записывает в r значение UINT8_MAX
152     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
153     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
154       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
158 Возвращает r
```

<a id="sym-2100033"></a>

## simde_vminv_u16

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vminv_u16(simde_uint16x4_t a)
```

AST с фрагментами · строки 167–183

```
168 Объявляет — uint16_t r;
170 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
171   Записывает в r значение vminv_u16(a)
172   Ветка препроцессора — #else
173     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
175     Записывает в r значение UINT16_MAX
176     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
177     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
178       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
182 Возвращает r
```

<a id="sym-2100034"></a>

## simde_vminv_u32

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vminv_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 191–207

```
192 Объявляет — uint32_t r;
194 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
195   Записывает в r значение vminv_u32(a)
196   Ветка препроцессора — #else
197     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
199     Записывает в r значение UINT32_MAX
200     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
201     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
202       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
206 Возвращает r
```

<a id="sym-2100035"></a>

## simde_vminvq_f32

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 215 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vminvq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 215–239

```
216 Объявляет — simde_float32_t r;
218 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
219   Записывает в r значение vminvq_f32(a)
220   Ветка препроцессора — #else
221     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
223     Записывает в r значение SIMDE_MATH_INFINITYF
224     Ветка препроцессора — #if defined(SIMDE_FAST_NANS)
225       Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
226       Ветка препроцессора — #else
227         Операция — SIMDE_VECTORIZE
229     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
230       Ветка препроцессора — #if defined(SIMDE_FAST_NANS)
231         Записывает в r значение a_.values[i] < r ? a_.values[i] : r
232         Ветка препроцессора — #else
233           Записывает в r значение (a_.values[i] < r) ? a_.values[i] : ((a_.values[i] >= r) ? r : ((a_.values[i] == a_.values[i]) ? r : a_.values[i]))
238 Возвращает r
```

<a id="sym-2100036"></a>

## simde_vminvq_f64

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vminvq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 247–271

```
248 Объявляет — simde_float64_t r;
250 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
251   Записывает в r значение vminvq_f64(a)
252   Ветка препроцессора — #else
253     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
255     Записывает в r значение SIMDE_MATH_INFINITY
256     Ветка препроцессора — #if defined(SIMDE_FAST_NANS)
257       Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
258       Ветка препроцессора — #else
259         Операция — SIMDE_VECTORIZE
261     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
262       Ветка препроцессора — #if defined(SIMDE_FAST_NANS)
263         Записывает в r значение a_.values[i] < r ? a_.values[i] : r
264         Ветка препроцессора — #else
265           Записывает в r значение (a_.values[i] < r) ? a_.values[i] : ((a_.values[i] >= r) ? r : ((a_.values[i] == a_.values[i]) ? r : a_.values[i]))
270 Возвращает r
```

<a id="sym-2100037"></a>

## simde_vminvq_s8

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vminvq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 279–295

```
280 Объявляет — int8_t r;
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
283   Записывает в r значение vminvq_s8(a)
284   Ветка препроцессора — #else
285     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
287     Записывает в r значение INT8_MAX
288     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
289     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
290       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
294 Возвращает r
```

<a id="sym-2100038"></a>

## simde_vminvq_s16

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vminvq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 303–319

```
304 Объявляет — int16_t r;
306 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
307   Записывает в r значение vminvq_s16(a)
308   Ветка препроцессора — #else
309     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
311     Записывает в r значение INT16_MAX
312     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
313     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
314       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
318 Возвращает r
```

<a id="sym-2100039"></a>

## simde_vminvq_s32

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vminvq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 327–343

```
328 Объявляет — int32_t r;
330 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
331   Записывает в r значение vminvq_s32(a)
332   Ветка препроцессора — #else
333     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
335     Записывает в r значение INT32_MAX
336     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
337     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
338       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
342 Возвращает r
```

<a id="sym-2100040"></a>

## simde_vminvq_u8

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 351 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vminvq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 351–367

```
352 Объявляет — uint8_t r;
354 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
355   Записывает в r значение vminvq_u8(a)
356   Ветка препроцессора — #else
357     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
359     Записывает в r значение UINT8_MAX
360     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
361     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
362       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
366 Возвращает r
```

<a id="sym-2100041"></a>

## simde_vminvq_u16

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 375 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vminvq_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 375–391

```
376 Объявляет — uint16_t r;
378 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
379   Записывает в r значение vminvq_u16(a)
380   Ветка препроцессора — #else
381     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
383     Записывает в r значение UINT16_MAX
384     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
385     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
386       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
390 Возвращает r
```

<a id="sym-2100042"></a>

## simde_vminvq_u32

Source/ThirdParty/simde/include/simde/arm/neon/minv.h, строка 399 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vminvq_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 399–415

```
400 Объявляет — uint32_t r;
402 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
403   Записывает в r значение vminvq_u32(a)
404   Ветка препроцессора — #else
405     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
407     Записывает в r значение UINT32_MAX
408     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
409     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
410       Записывает в r значение a_.values[i] < r ? a_.values[i] : r
414 Возвращает r
```

<a id="sym-2100043"></a>

## simde_vmla_f32

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 41 · function

```
simde_vmla_f32(simde_float32x2_t a,simde_float32x2_t b,simde_float32x2_t c)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmla_f32(a, b, c)
44   Ветка препроцессора — #else
45     Возвращает simde_vadd_f32(simde_vmul_f32(b, c), a)
```

<a id="sym-2100044"></a>

## simde_vmla_f64

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmla_f64(simde_float64x1_t a,simde_float64x1_t b,simde_float64x1_t c)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает vmla_f64(a, b, c)
58   Ветка препроцессора — #else
59     Возвращает simde_vadd_f64(simde_vmul_f64(b, c), a)
```

<a id="sym-2100045"></a>

## simde_vmla_s8

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vmla_s8(simde_int8x8_t a,simde_int8x8_t b,simde_int8x8_t c)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vmla_s8(a, b, c)
72   Ветка препроцессора — #else
73     Возвращает simde_vadd_s8(simde_vmul_s8(b, c), a)
```

<a id="sym-2100046"></a>

## simde_vmla_s16

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmla_s16(simde_int16x4_t a,simde_int16x4_t b,simde_int16x4_t c)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
85   Возвращает vmla_s16(a, b, c)
86   Ветка препроцессора — #else
87     Возвращает simde_vadd_s16(simde_vmul_s16(b, c), a)
```

<a id="sym-2100047"></a>

## simde_vmla_s32

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmla_s32(simde_int32x2_t a,simde_int32x2_t b,simde_int32x2_t c)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
99   Возвращает vmla_s32(a, b, c)
100   Ветка препроцессора — #else
101     Возвращает simde_vadd_s32(simde_vmul_s32(b, c), a)
```

<a id="sym-2100048"></a>

## simde_vmla_u8

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vmla_u8(simde_uint8x8_t a,simde_uint8x8_t b,simde_uint8x8_t c)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
113   Возвращает vmla_u8(a, b, c)
114   Ветка препроцессора — #else
115     Возвращает simde_vadd_u8(simde_vmul_u8(b, c), a)
```

<a id="sym-2100049"></a>

## simde_vmla_u16

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmla_u16(simde_uint16x4_t a,simde_uint16x4_t b,simde_uint16x4_t c)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127   Возвращает vmla_u16(a, b, c)
128   Ветка препроцессора — #else
129     Возвращает simde_vadd_u16(simde_vmul_u16(b, c), a)
```

<a id="sym-2100050"></a>

## simde_vmla_u32

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmla_u32(simde_uint32x2_t a,simde_uint32x2_t b,simde_uint32x2_t c)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
141   Возвращает vmla_u32(a, b, c)
142   Ветка препроцессора — #else
143     Возвращает simde_vadd_u32(simde_vmul_u32(b, c), a)
```

<a id="sym-2100051"></a>

## simde_vmlaq_f32

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmlaq_f32(simde_float32x4_t a,simde_float32x4_t b,simde_float32x4_t c)
```

AST · строки 153–174

```
154 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
155   Возвращает vmlaq_f32(a, b, c)
156   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
157     Возвращает vec_madd(b, c, a)
158     Ветка препроцессора — #elif \
159       Операция — defined(SIMDE_X86_FMA_NATIVE)
160       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b), c_ = simde_float32x4_to_private(c);
166       Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
167         Записывает в r_.m128 значение _mm_fmadd_ps(b_.m128, c_.m128, a_.m128)
170       Возвращает simde_float32x4_from_private(r_)
171       Ветка препроцессора — #else
172         Возвращает simde_vaddq_f32(simde_vmulq_f32(b, c), a)
```

<a id="sym-2100052"></a>

## simde_vmlaq_f64

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmlaq_f64(simde_float64x2_t a,simde_float64x2_t b,simde_float64x2_t c)
```

AST · строки 182–203

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
184   Возвращает vmlaq_f64(a, b, c)
185   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
186     Возвращает vec_madd(b, c, a)
187     Ветка препроцессора — #elif \
188       Операция — defined(SIMDE_X86_FMA_NATIVE)
189       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b), c_ = simde_float64x2_to_private(c);
195       Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
196         Записывает в r_.m128d значение _mm_fmadd_pd(b_.m128d, c_.m128d, a_.m128d)
199       Возвращает simde_float64x2_from_private(r_)
200       Ветка препроцессора — #else
201         Возвращает simde_vaddq_f64(simde_vmulq_f64(b, c), a)
```

<a id="sym-2100053"></a>

## simde_vmlaq_s8

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 211 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vmlaq_s8(simde_int8x16_t a,simde_int8x16_t b,simde_int8x16_t c)
```

AST · строки 211–217

```
212 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
213   Возвращает vmlaq_s8(a, b, c)
214   Ветка препроцессора — #else
215     Возвращает simde_vaddq_s8(simde_vmulq_s8(b, c), a)
```

<a id="sym-2100054"></a>

## simde_vmlaq_s16

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 225 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmlaq_s16(simde_int16x8_t a,simde_int16x8_t b,simde_int16x8_t c)
```

AST · строки 225–231

```
226 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
227   Возвращает vmlaq_s16(a, b, c)
228   Ветка препроцессора — #else
229     Возвращает simde_vaddq_s16(simde_vmulq_s16(b, c), a)
```

<a id="sym-2100055"></a>

## simde_vmlaq_s32

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 239 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlaq_s32(simde_int32x4_t a,simde_int32x4_t b,simde_int32x4_t c)
```

AST · строки 239–245

```
240 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
241   Возвращает vmlaq_s32(a, b, c)
242   Ветка препроцессора — #else
243     Возвращает simde_vaddq_s32(simde_vmulq_s32(b, c), a)
```

<a id="sym-2100056"></a>

## simde_vmlaq_u8

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vmlaq_u8(simde_uint8x16_t a,simde_uint8x16_t b,simde_uint8x16_t c)
```

AST · строки 253–259

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
255   Возвращает vmlaq_u8(a, b, c)
256   Ветка препроцессора — #else
257     Возвращает simde_vaddq_u8(simde_vmulq_u8(b, c), a)
```

<a id="sym-2100057"></a>

## simde_vmlaq_u16

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 267 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlaq_u16(simde_uint16x8_t a,simde_uint16x8_t b,simde_uint16x8_t c)
```

AST · строки 267–273

```
268 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
269   Возвращает vmlaq_u16(a, b, c)
270   Ветка препроцессора — #else
271     Возвращает simde_vaddq_u16(simde_vmulq_u16(b, c), a)
```

<a id="sym-2100058"></a>

## simde_vmlaq_u32

Source/ThirdParty/simde/include/simde/arm/neon/mla.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlaq_u32(simde_uint32x4_t a,simde_uint32x4_t b,simde_uint32x4_t c)
```

AST · строки 281–287

```
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
283   Возвращает vmlaq_u32(a, b, c)
284   Ветка препроцессора — #else
285     Возвращает simde_vaddq_u32(simde_vmulq_u32(b, c), a)
```

<a id="sym-2100059"></a>

## simde_vmla_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 42 · function

```
simde_vmla_n_f32(simde_float32x2_t a,simde_float32x2_t b,simde_float32 c)
```

AST с фрагментами · строки 42–62

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Возвращает vmla_n_f32(a, b, c)
45   Ветка препроцессора — #else
46     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
51     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_53784)
52       Записывает в r_.values значение (b_.values * c) + a_.values
53       Ветка препроцессора — #else
54         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
55         Фрагмент с неоднозначным синтаксисом — i++)
56         Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
60     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100060"></a>

## simde_vmla_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmla_n_s16(simde_int16x4_t a,simde_int16x4_t b,int16_t c)
```

AST с фрагментами · строки 70–90

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vmla_n_s16(a, b, c)
73   Ветка препроцессора — #else
74     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
79     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_53784) && !defined(SIMDE_BUG_GCC_100762)
80       Записывает в r_.values значение (b_.values * c) + a_.values
81       Ветка препроцессора — #else
82         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
83         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
83         Фрагмент с неоднозначным синтаксисом — i++)
84         Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
88     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100061"></a>

## simde_vmla_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmla_n_s32(simde_int32x2_t a,simde_int32x2_t b,int32_t c)
```

AST с фрагментами · строки 98–118

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vmla_n_s32(a, b, c)
101   Ветка препроцессора — #else
102     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
107     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
108       Записывает в r_.values значение (b_.values * c) + a_.values
109       Ветка препроцессора — #else
110         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
111         Фрагмент с неоднозначным синтаксисом — i++)
112         Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
116     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100062"></a>

## simde_vmla_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmla_n_u16(simde_uint16x4_t a,simde_uint16x4_t b,uint16_t c)
```

AST с фрагментами · строки 126–146

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vmla_n_u16(a, b, c)
129   Ветка препроцессора — #else
130     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
135     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
136       Записывает в r_.values значение (b_.values * c) + a_.values
137       Ветка препроцессора — #else
138         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
139         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
139         Фрагмент с неоднозначным синтаксисом — i++)
140         Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
144     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100063"></a>

## simde_vmla_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmla_n_u32(simde_uint32x2_t a,simde_uint32x2_t b,uint32_t c)
```

AST с фрагментами · строки 154–174

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
156   Возвращает vmla_n_u32(a, b, c)
157   Ветка препроцессора — #else
158     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
163     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
164       Записывает в r_.values значение (b_.values * c) + a_.values
165       Ветка препроцессора — #else
166         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
167         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
167         Фрагмент с неоднозначным синтаксисом — i++)
168         Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
172     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100064"></a>

## simde_vmlaq_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmlaq_n_f32(simde_float32x4_t a,simde_float32x4_t b,simde_float32 c)
```

AST с фрагментами · строки 182–204

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
184   Возвращает vmlaq_n_f32(a, b, c)
185   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
186     Возвращает simde_vaddq_f32(simde_vmulq_n_f32(b, c), a)
187     Ветка препроцессора — #else
188       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
193       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_53784)
194         Записывает в r_.values значение (b_.values * c) + a_.values
195         Ветка препроцессора — #else
196           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
197           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
197           Фрагмент с неоднозначным синтаксисом — i++)
198           Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
202       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100065"></a>

## simde_vmlaq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmlaq_n_s16(simde_int16x8_t a,simde_int16x8_t b,int16_t c)
```

AST с фрагментами · строки 212–234

```
213 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
214   Возвращает vmlaq_n_s16(a, b, c)
215   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
216     Возвращает simde_vaddq_s16(simde_vmulq_n_s16(b, c), a)
217     Ветка препроцессора — #else
218       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
223       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_53784)
224         Записывает в r_.values значение (b_.values * c) + a_.values
225         Ветка препроцессора — #else
226           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
227           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
227           Фрагмент с неоднозначным синтаксисом — i++)
228           Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
232       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100066"></a>

## simde_vmlaq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 242 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlaq_n_s32(simde_int32x4_t a,simde_int32x4_t b,int32_t c)
```

AST с фрагментами · строки 242–264

```
243 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
244   Возвращает vmlaq_n_s32(a, b, c)
245   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
246     Возвращает simde_vaddq_s32(simde_vmulq_n_s32(b, c), a)
247     Ветка препроцессора — #else
248       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
253       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
254         Записывает в r_.values значение (b_.values * c) + a_.values
255         Ветка препроцессора — #else
256           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
257           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
257           Фрагмент с неоднозначным синтаксисом — i++)
258           Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
262       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100067"></a>

## simde_vmlaq_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 272 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlaq_n_u16(simde_uint16x8_t a,simde_uint16x8_t b,uint16_t c)
```

AST с фрагментами · строки 272–294

```
273 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
274   Возвращает vmlaq_n_u16(a, b, c)
275   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
276     Возвращает simde_vaddq_u16(simde_vmulq_n_u16(b, c), a)
277     Ветка препроцессора — #else
278       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
283       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
284         Записывает в r_.values значение (b_.values * c) + a_.values
285         Ветка препроцессора — #else
286           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
287           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
287           Фрагмент с неоднозначным синтаксисом — i++)
288           Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
292       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100068"></a>

## simde_vmlaq_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mla_n.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlaq_n_u32(simde_uint32x4_t a,simde_uint32x4_t b,uint32_t c)
```

AST с фрагментами · строки 302–324

```
303 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
304   Возвращает vmlaq_n_u32(a, b, c)
305   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
306     Возвращает simde_vaddq_u32(simde_vmulq_n_u32(b, c), a)
307     Ветка препроцессора — #else
308       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
313       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
314         Записывает в r_.values значение (b_.values * c) + a_.values
315         Ветка препроцессора — #else
316           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
317           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
317           Фрагмент с неоднозначным синтаксисом — i++)
318           Записывает в r_.values[i] значение (b_.values[i] * c) + a_.values[i]
322       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100069"></a>

## simde_vmlal_s8

Source/ThirdParty/simde/include/simde/arm/neon/mlal.h, строка 41 · function

```
simde_vmlal_s8(simde_int16x8_t a,simde_int8x8_t b,simde_int8x8_t c)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmlal_s8(a, b, c)
44   Ветка препроцессора — #else
45     Возвращает simde_vmlaq_s16(a, simde_vmovl_s8(b), simde_vmovl_s8(c))
```

<a id="sym-2100070"></a>

## simde_vmlal_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlal.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlal_s16(simde_int32x4_t a,simde_int16x4_t b,simde_int16x4_t c)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
57   Возвращает vmlal_s16(a, b, c)
58   Ветка препроцессора — #else
59     Возвращает simde_vmlaq_s32(a, simde_vmovl_s16(b), simde_vmovl_s16(c))
```

<a id="sym-2100071"></a>

## simde_vmlal_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlal.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlal_s32(simde_int64x2_t a,simde_int32x2_t b,simde_int32x2_t c)
```

AST с фрагментами · строки 69–90

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vmlal_s32(a, b, c)
72   Ветка препроцессора — #else
73     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(simde_vmovl_s32(b)), c_ = simde_int64x2_to_private(simde_vmovl_s32(c));
79     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
80       Записывает в r_.values значение (b_.values * c_.values) + a_.values
81       Ветка препроцессора — #else
82         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
83         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
83         Фрагмент с неоднозначным синтаксисом — i++)
84         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
88     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100072"></a>

## simde_vmlal_u8

Source/ThirdParty/simde/include/simde/arm/neon/mlal.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlal_u8(simde_uint16x8_t a,simde_uint8x8_t b,simde_uint8x8_t c)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vmlal_u8(a, b, c)
101   Ветка препроцессора — #else
102     Возвращает simde_vmlaq_u16(a, simde_vmovl_u8(b), simde_vmovl_u8(c))
```

<a id="sym-2100073"></a>

## simde_vmlal_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlal.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlal_u16(simde_uint32x4_t a,simde_uint16x4_t b,simde_uint16x4_t c)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vmlal_u16(a, b, c)
115   Ветка препроцессора — #else
116     Возвращает simde_vmlaq_u32(a, simde_vmovl_u16(b), simde_vmovl_u16(c))
```

<a id="sym-2100074"></a>

## simde_vmlal_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlal.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlal_u32(simde_uint64x2_t a,simde_uint32x2_t b,simde_uint32x2_t c)
```

AST с фрагментами · строки 126–147

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vmlal_u32(a, b, c)
129   Ветка препроцессора — #else
130     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(simde_vmovl_u32(b)), c_ = simde_uint64x2_to_private(simde_vmovl_u32(c));
136     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
137       Записывает в r_.values значение (b_.values * c_.values) + a_.values
138       Ветка препроцессора — #else
139         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
140         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
140         Фрагмент с неоднозначным синтаксисом — i++)
141         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
145     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100075"></a>

## simde_vmlal_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high.h, строка 41 · function

```
simde_vmlal_high_s8(simde_int16x8_t a,simde_int8x16_t b,simde_int8x16_t c)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает vmlal_high_s8(a, b, c)
44   Ветка препроцессора — #else
45     Возвращает simde_vmlaq_s16(a, simde_vmovl_high_s8(b), simde_vmovl_high_s8(c))
```

<a id="sym-2100076"></a>

## simde_vmlal_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlal_high_s16(simde_int32x4_t a,simde_int16x8_t b,simde_int16x8_t c)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает vmlal_high_s16(a, b, c)
58   Ветка препроцессора — #else
59     Возвращает simde_vmlaq_s32(a, simde_vmovl_high_s16(b), simde_vmovl_high_s16(c))
```

<a id="sym-2100077"></a>

## simde_vmlal_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlal_high_s32(simde_int64x2_t a,simde_int32x4_t b,simde_int32x4_t c)
```

AST с фрагментами · строки 69–90

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает vmlal_high_s32(a, b, c)
72   Ветка препроцессора — #else
73     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(simde_vmovl_high_s32(b)), c_ = simde_int64x2_to_private(simde_vmovl_high_s32(c));
79     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
80       Записывает в r_.values значение (b_.values * c_.values) + a_.values
81       Ветка препроцессора — #else
82         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
83         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
83         Фрагмент с неоднозначным синтаксисом — i++)
84         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
88     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100078"></a>

## simde_vmlal_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlal_high_u8(simde_uint16x8_t a,simde_uint8x16_t b,simde_uint8x16_t c)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Возвращает vmlal_high_u8(a, b, c)
101   Ветка препроцессора — #else
102     Возвращает simde_vmlaq_u16(a, simde_vmovl_high_u8(b), simde_vmovl_high_u8(c))
```

<a id="sym-2100079"></a>

## simde_vmlal_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlal_high_u16(simde_uint32x4_t a,simde_uint16x8_t b,simde_uint16x8_t c)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
114   Возвращает vmlal_high_u16(a, b, c)
115   Ветка препроцессора — #else
116     Возвращает simde_vmlaq_u32(a, simde_vmovl_high_u16(b), simde_vmovl_high_u16(c))
```

<a id="sym-2100080"></a>

## simde_vmlal_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlal_high_u32(simde_uint64x2_t a,simde_uint32x4_t b,simde_uint32x4_t c)
```

AST с фрагментами · строки 126–147

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
128   Возвращает vmlal_high_u32(a, b, c)
129   Ветка препроцессора — #else
130     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(simde_vmovl_high_u32(b)), c_ = simde_uint64x2_to_private(simde_vmovl_high_u32(c));
136     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
137       Записывает в r_.values значение (b_.values * c_.values) + a_.values
138       Ветка препроцессора — #else
139         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
140         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
140         Фрагмент с неоднозначным синтаксисом — i++)
141         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
145     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100081"></a>

## simde_vmlal_high_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high_n.h, строка 41 · function

```
simde_vmlal_high_n_s16(simde_int32x4_t a,simde_int16x8_t b,int16_t c)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает vmlal_high_n_s16(a, b, c)
44   Ветка препроцессора — #else
45     Возвращает simde_vmlaq_s32(a, simde_vmovl_high_s16(b), simde_vdupq_n_s32(c))
```

<a id="sym-2100082"></a>

## simde_vmlal_high_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high_n.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlal_high_n_s32(simde_int64x2_t a,simde_int32x4_t b,int32_t c)
```

AST с фрагментами · строки 55–76

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает vmlal_high_n_s32(a, b, c)
58   Ветка препроцессора — #else
59     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(simde_vmovl_high_s32(b)), c_ = simde_int64x2_to_private(simde_vdupq_n_s64(c));
65     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
66       Записывает в r_.values значение (b_.values * c_.values) + a_.values
67       Ветка препроцессора — #else
68         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
69         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
69         Фрагмент с неоднозначным синтаксисом — i++)
70         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
74     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100083"></a>

## simde_vmlal_high_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high_n.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlal_high_n_u16(simde_uint32x4_t a,simde_uint16x8_t b,uint16_t c)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
86   Возвращает vmlal_high_n_u16(a, b, c)
87   Ветка препроцессора — #else
88     Возвращает simde_vmlaq_u32(a, simde_vmovl_high_u16(b), simde_vdupq_n_u32(c))
```

<a id="sym-2100084"></a>

## simde_vmlal_high_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlal_high_n.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlal_high_n_u32(simde_uint64x2_t a,simde_uint32x4_t b,uint32_t c)
```

AST с фрагментами · строки 98–119

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Возвращает vmlal_high_n_u32(a, b, c)
101   Ветка препроцессора — #else
102     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(simde_vmovl_high_u32(b)), c_ = simde_uint64x2_to_private(simde_vdupq_n_u64(c));
108     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
109       Записывает в r_.values значение (b_.values * c_.values) + a_.values
110       Ветка препроцессора — #else
111         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
112         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
112         Фрагмент с неоднозначным синтаксисом — i++)
113         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
117     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100085"></a>

## simde_vmlal_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlal_n.h, строка 41 · function

```
simde_vmlal_n_s16(simde_int32x4_t a,simde_int16x4_t b,int16_t c)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmlal_n_s16(a, b, c)
44   Ветка препроцессора — #else
45     Возвращает simde_vmlaq_s32(a, simde_vmovl_s16(b), simde_vdupq_n_s32(c))
```

<a id="sym-2100086"></a>

## simde_vmlal_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlal_n.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlal_n_s32(simde_int64x2_t a,simde_int32x2_t b,int32_t c)
```

AST с фрагментами · строки 55–76

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
57   Возвращает vmlal_n_s32(a, b, c)
58   Ветка препроцессора — #else
59     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(simde_vmovl_s32(b)), c_ = simde_int64x2_to_private(simde_vdupq_n_s64(c));
65     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
66       Записывает в r_.values значение (b_.values * c_.values) + a_.values
67       Ветка препроцессора — #else
68         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
69         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
69         Фрагмент с неоднозначным синтаксисом — i++)
70         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
74     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100087"></a>

## simde_vmlal_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlal_n.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlal_n_u16(simde_uint32x4_t a,simde_uint16x4_t b,uint16_t c)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
86   Возвращает vmlal_n_u16(a, b, c)
87   Ветка препроцессора — #else
88     Возвращает simde_vmlaq_u32(a, simde_vmovl_u16(b), simde_vdupq_n_u32(c))
```

<a id="sym-2100088"></a>

## simde_vmlal_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlal_n.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlal_n_u32(simde_uint64x2_t a,simde_uint32x2_t b,uint32_t c)
```

AST с фрагментами · строки 98–119

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vmlal_n_u32(a, b, c)
101   Ветка препроцессора — #else
102     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(simde_vmovl_u32(b)), c_ = simde_uint64x2_to_private(simde_vdupq_n_u64(c));
108     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
109       Записывает в r_.values значение (b_.values * c_.values) + a_.values
110       Ветка препроцессора — #else
111         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
112         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
112         Фрагмент с неоднозначным синтаксисом — i++)
113         Записывает в r_.values[i] значение (b_.values[i] * c_.values[i]) + a_.values[i]
117     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100089"></a>

## simde_vmls_f32

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 39 · function

```
simde_vmls_f32(simde_float32x2_t a,simde_float32x2_t b,simde_float32x2_t c)
```

AST · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vmls_f32(a, b, c)
42   Ветка препроцессора — #else
43     Возвращает simde_vsub_f32(a, simde_vmul_f32(b, c))
```

<a id="sym-2100090"></a>

## simde_vmls_f64

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmls_f64(simde_float64x1_t a,simde_float64x1_t b,simde_float64x1_t c)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
55   Возвращает vmls_f64(a, b, c)
56   Ветка препроцессора — #else
57     Возвращает simde_vsub_f64(a, simde_vmul_f64(b, c))
```

<a id="sym-2100091"></a>

## simde_vmls_s8

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vmls_s8(simde_int8x8_t a,simde_int8x8_t b,simde_int8x8_t c)
```

AST · строки 67–73

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
69   Возвращает vmls_s8(a, b, c)
70   Ветка препроцессора — #else
71     Возвращает simde_vsub_s8(a, simde_vmul_s8(b, c))
```

<a id="sym-2100092"></a>

## simde_vmls_s16

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmls_s16(simde_int16x4_t a,simde_int16x4_t b,simde_int16x4_t c)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
83   Возвращает vmls_s16(a, b, c)
84   Ветка препроцессора — #else
85     Возвращает simde_vsub_s16(a, simde_vmul_s16(b, c))
```

<a id="sym-2100093"></a>

## simde_vmls_s32

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmls_s32(simde_int32x2_t a,simde_int32x2_t b,simde_int32x2_t c)
```

AST · строки 95–101

```
96 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
97   Возвращает vmls_s32(a, b, c)
98   Ветка препроцессора — #else
99     Возвращает simde_vsub_s32(a, simde_vmul_s32(b, c))
```

<a id="sym-2100094"></a>

## simde_vmls_u8

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vmls_u8(simde_uint8x8_t a,simde_uint8x8_t b,simde_uint8x8_t c)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111   Возвращает vmls_u8(a, b, c)
112   Ветка препроцессора — #else
113     Возвращает simde_vsub_u8(a, simde_vmul_u8(b, c))
```

<a id="sym-2100095"></a>

## simde_vmls_u16

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmls_u16(simde_uint16x4_t a,simde_uint16x4_t b,simde_uint16x4_t c)
```

AST · строки 123–129

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
125   Возвращает vmls_u16(a, b, c)
126   Ветка препроцессора — #else
127     Возвращает simde_vsub_u16(a, simde_vmul_u16(b, c))
```

<a id="sym-2100096"></a>

## simde_vmls_u32

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmls_u32(simde_uint32x2_t a,simde_uint32x2_t b,simde_uint32x2_t c)
```

AST · строки 137–143

```
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
139   Возвращает vmls_u32(a, b, c)
140   Ветка препроцессора — #else
141     Возвращает simde_vsub_u32(a, simde_vmul_u32(b, c))
```

<a id="sym-2100097"></a>

## simde_vmlsq_f32

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmlsq_f32(simde_float32x4_t a,simde_float32x4_t b,simde_float32x4_t c)
```

AST · строки 151–165

```
152 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
153   Возвращает vmlsq_f32(a, b, c)
154   Ветка препроцессора — #elif defined(SIMDE_X86_FMA_NATIVE)
155     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b), c_ = simde_float32x4_to_private(c);
160     Записывает в r_.m128 значение _mm_fnmadd_ps(b_.m128, c_.m128, a_.m128)
161     Возвращает simde_float32x4_from_private(r_)
162     Ветка препроцессора — #else
163       Возвращает simde_vsubq_f32(a, simde_vmulq_f32(b, c))
```

<a id="sym-2100098"></a>

## simde_vmlsq_f64

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmlsq_f64(simde_float64x2_t a,simde_float64x2_t b,simde_float64x2_t c)
```

AST · строки 173–187

```
174 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
175   Возвращает vmlsq_f64(a, b, c)
176   Ветка препроцессора — #elif defined(SIMDE_X86_FMA_NATIVE)
177     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b), c_ = simde_float64x2_to_private(c);
182     Записывает в r_.m128d значение _mm_fnmadd_pd(b_.m128d, c_.m128d, a_.m128d)
183     Возвращает simde_float64x2_from_private(r_)
184     Ветка препроцессора — #else
185       Возвращает simde_vsubq_f64(a, simde_vmulq_f64(b, c))
```

<a id="sym-2100099"></a>

## simde_vmlsq_s8

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vmlsq_s8(simde_int8x16_t a,simde_int8x16_t b,simde_int8x16_t c)
```

AST · строки 195–201

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197   Возвращает vmlsq_s8(a, b, c)
198   Ветка препроцессора — #else
199     Возвращает simde_vsubq_s8(a, simde_vmulq_s8(b, c))
```

<a id="sym-2100100"></a>

## simde_vmlsq_s16

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmlsq_s16(simde_int16x8_t a,simde_int16x8_t b,simde_int16x8_t c)
```

AST · строки 209–215

```
210 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
211   Возвращает vmlsq_s16(a, b, c)
212   Ветка препроцессора — #else
213     Возвращает simde_vsubq_s16(a, simde_vmulq_s16(b, c))
```

<a id="sym-2100101"></a>

## simde_vmlsq_s32

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlsq_s32(simde_int32x4_t a,simde_int32x4_t b,simde_int32x4_t c)
```

AST · строки 223–229

```
224 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
225   Возвращает vmlsq_s32(a, b, c)
226   Ветка препроцессора — #else
227     Возвращает simde_vsubq_s32(a, simde_vmulq_s32(b, c))
```

<a id="sym-2100102"></a>

## simde_vmlsq_u8

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vmlsq_u8(simde_uint8x16_t a,simde_uint8x16_t b,simde_uint8x16_t c)
```

AST · строки 237–243

```
238 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
239   Возвращает vmlsq_u8(a, b, c)
240   Ветка препроцессора — #else
241     Возвращает simde_vsubq_u8(a, simde_vmulq_u8(b, c))
```

<a id="sym-2100103"></a>

## simde_vmlsq_u16

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlsq_u16(simde_uint16x8_t a,simde_uint16x8_t b,simde_uint16x8_t c)
```

AST · строки 251–257

```
252 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
253   Возвращает vmlsq_u16(a, b, c)
254   Ветка препроцессора — #else
255     Возвращает simde_vsubq_u16(a, simde_vmulq_u16(b, c))
```

<a id="sym-2100104"></a>

## simde_vmlsq_u32

Source/ThirdParty/simde/include/simde/arm/neon/mls.h, строка 265 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlsq_u32(simde_uint32x4_t a,simde_uint32x4_t b,simde_uint32x4_t c)
```

AST · строки 265–271

```
266 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
267   Возвращает vmlsq_u32(a, b, c)
268   Ветка препроцессора — #else
269     Возвращает simde_vsubq_u32(a, simde_vmulq_u32(b, c))
```

<a id="sym-2100105"></a>

## simde_vmls_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 40 · function

```
simde_vmls_n_f32(simde_float32x2_t a,simde_float32x2_t b,simde_float32 c)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vmls_n_f32(a, b, c)
43   Ветка препроцессора — #else
44     Возвращает simde_vmls_f32(a, b, simde_vdup_n_f32(c))
```

<a id="sym-2100106"></a>

## simde_vmls_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmls_n_s16(simde_int16x4_t a,simde_int16x4_t b,int16_t c)
```

AST · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
56   Возвращает vmls_n_s16(a, b, c)
57   Ветка препроцессора — #else
58     Возвращает simde_vmls_s16(a, b, simde_vdup_n_s16(c))
```

<a id="sym-2100107"></a>

## simde_vmls_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmls_n_s32(simde_int32x2_t a,simde_int32x2_t b,int32_t c)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
70   Возвращает vmls_n_s32(a, b, c)
71   Ветка препроцессора — #else
72     Возвращает simde_vmls_s32(a, b, simde_vdup_n_s32(c))
```

<a id="sym-2100108"></a>

## simde_vmls_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmls_n_u16(simde_uint16x4_t a,simde_uint16x4_t b,uint16_t c)
```

AST · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
84   Возвращает vmls_n_u16(a, b, c)
85   Ветка препроцессора — #else
86     Возвращает simde_vmls_u16(a, b, simde_vdup_n_u16(c))
```

<a id="sym-2100109"></a>

## simde_vmls_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmls_n_u32(simde_uint32x2_t a,simde_uint32x2_t b,uint32_t c)
```

AST · строки 96–102

```
97 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
98   Возвращает vmls_n_u32(a, b, c)
99   Ветка препроцессора — #else
100     Возвращает simde_vmls_u32(a, b, simde_vdup_n_u32(c))
```

<a id="sym-2100110"></a>

## simde_vmlsq_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmlsq_n_f32(simde_float32x4_t a,simde_float32x4_t b,simde_float32 c)
```

AST · строки 110–116

```
111 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
112   Возвращает vmlsq_n_f32(a, b, c)
113   Ветка препроцессора — #else
114     Возвращает simde_vmlsq_f32(a, b, simde_vdupq_n_f32(c))
```

<a id="sym-2100111"></a>

## simde_vmlsq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmlsq_n_s16(simde_int16x8_t a,simde_int16x8_t b,int16_t c)
```

AST · строки 124–130

```
125 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
126   Возвращает vmlsq_n_s16(a, b, c)
127   Ветка препроцессора — #else
128     Возвращает simde_vmlsq_s16(a, b, simde_vdupq_n_s16(c))
```

<a id="sym-2100112"></a>

## simde_vmlsq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlsq_n_s32(simde_int32x4_t a,simde_int32x4_t b,int32_t c)
```

AST · строки 138–144

```
139 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
140   Возвращает vmlsq_n_s32(a, b, c)
141   Ветка препроцессора — #else
142     Возвращает simde_vmlsq_s32(a, b, simde_vdupq_n_s32(c))
```

<a id="sym-2100113"></a>

## simde_vmlsq_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlsq_n_u16(simde_uint16x8_t a,simde_uint16x8_t b,uint16_t c)
```

AST · строки 152–158

```
153 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
154   Возвращает vmlsq_n_u16(a, b, c)
155   Ветка препроцессора — #else
156     Возвращает simde_vmlsq_u16(a, b, simde_vdupq_n_u16(c))
```

<a id="sym-2100114"></a>

## simde_vmlsq_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mls_n.h, строка 166 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlsq_n_u32(simde_uint32x4_t a,simde_uint32x4_t b,uint32_t c)
```

AST · строки 166–172

```
167 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
168   Возвращает vmlsq_n_u32(a, b, c)
169   Ветка препроцессора — #else
170     Возвращает simde_vmlsq_u32(a, b, simde_vdupq_n_u32(c))
```

<a id="sym-2100115"></a>

## simde_vmlsl_s8

Source/ThirdParty/simde/include/simde/arm/neon/mlsl.h, строка 39 · function

```
simde_vmlsl_s8(simde_int16x8_t a,simde_int8x8_t b,simde_int8x8_t c)
```

AST · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vmlsl_s8(a, b, c)
42   Ветка препроцессора — #else
43     Возвращает simde_vsubq_s16(a, simde_vmull_s8(b, c))
```

<a id="sym-2100116"></a>

## simde_vmlsl_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlsl_s16(simde_int32x4_t a,simde_int16x4_t b,simde_int16x4_t c)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
55   Возвращает vmlsl_s16(a, b, c)
56   Ветка препроцессора — #else
57     Возвращает simde_vsubq_s32(a, simde_vmull_s16(b, c))
```

<a id="sym-2100117"></a>

## simde_vmlsl_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlsl_s32(simde_int64x2_t a,simde_int32x2_t b,simde_int32x2_t c)
```

AST · строки 67–73

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
69   Возвращает vmlsl_s32(a, b, c)
70   Ветка препроцессора — #else
71     Возвращает simde_vsubq_s64(a, simde_vmull_s32(b, c))
```

<a id="sym-2100118"></a>

## simde_vmlsl_u8

Source/ThirdParty/simde/include/simde/arm/neon/mlsl.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlsl_u8(simde_uint16x8_t a,simde_uint8x8_t b,simde_uint8x8_t c)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
83   Возвращает vmlsl_u8(a, b, c)
84   Ветка препроцессора — #else
85     Возвращает simde_vsubq_u16(a, simde_vmull_u8(b, c))
```

<a id="sym-2100119"></a>

## simde_vmlsl_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlsl_u16(simde_uint32x4_t a,simde_uint16x4_t b,simde_uint16x4_t c)
```

AST · строки 95–101

```
96 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
97   Возвращает vmlsl_u16(a, b, c)
98   Ветка препроцессора — #else
99     Возвращает simde_vsubq_u32(a, simde_vmull_u16(b, c))
```

<a id="sym-2100120"></a>

## simde_vmlsl_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlsl_u32(simde_uint64x2_t a,simde_uint32x2_t b,simde_uint32x2_t c)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111   Возвращает vmlsl_u32(a, b, c)
112   Ветка препроцессора — #else
113     Возвращает simde_vsubq_u64(a, simde_vmull_u32(b, c))
```

<a id="sym-2100121"></a>

## simde_vmlsl_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high.h, строка 39 · function

```
simde_vmlsl_high_s8(simde_int16x8_t a,simde_int8x16_t b,simde_int8x16_t c)
```

AST · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vmlsl_high_s8(a, b, c)
42   Ветка препроцессора — #else
43     Возвращает simde_vsubq_s16(a, simde_vmull_high_s8(b, c))
```

<a id="sym-2100122"></a>

## simde_vmlsl_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmlsl_high_s16(simde_int32x4_t a,simde_int16x8_t b,simde_int16x8_t c)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
55   Возвращает vmlsl_high_s16(a, b, c)
56   Ветка препроцессора — #else
57     Возвращает simde_vsubq_s32(a, simde_vmull_high_s16(b, c))
```

<a id="sym-2100123"></a>

## simde_vmlsl_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlsl_high_s32(simde_int64x2_t a,simde_int32x4_t b,simde_int32x4_t c)
```

AST · строки 67–73

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
69   Возвращает vmlsl_high_s32(a, b, c)
70   Ветка препроцессора — #else
71     Возвращает simde_vsubq_s64(a, simde_vmull_high_s32(b, c))
```

<a id="sym-2100124"></a>

## simde_vmlsl_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmlsl_high_u8(simde_uint16x8_t a,simde_uint8x16_t b,simde_uint8x16_t c)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
83   Возвращает vmlsl_high_u8(a, b, c)
84   Ветка препроцессора — #else
85     Возвращает simde_vsubq_u16(a, simde_vmull_high_u8(b, c))
```

<a id="sym-2100125"></a>

## simde_vmlsl_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlsl_high_u16(simde_uint32x4_t a,simde_uint16x8_t b,simde_uint16x8_t c)
```

AST · строки 95–101

```
96 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
97   Возвращает vmlsl_high_u16(a, b, c)
98   Ветка препроцессора — #else
99     Возвращает simde_vsubq_u32(a, simde_vmull_high_u16(b, c))
```

<a id="sym-2100126"></a>

## simde_vmlsl_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlsl_high_u32(simde_uint64x2_t a,simde_uint32x4_t b,simde_uint32x4_t c)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
111   Возвращает vmlsl_high_u32(a, b, c)
112   Ветка препроцессора — #else
113     Возвращает simde_vsubq_u64(a, simde_vmull_high_u32(b, c))
```

<a id="sym-2100127"></a>

## simde_vmlsl_high_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high_n.h, строка 41 · function

```
simde_vmlsl_high_n_s16(simde_int32x4_t a,simde_int16x8_t b,int16_t c)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает vmlsl_high_n_s16(a, b, c)
44   Ветка препроцессора — #else
45     Возвращает simde_vmlsq_s32(a, simde_vmovl_high_s16(b), simde_vdupq_n_s32(c))
```

<a id="sym-2100128"></a>

## simde_vmlsl_high_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high_n.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlsl_high_n_s32(simde_int64x2_t a,simde_int32x4_t b,int32_t c)
```

AST с фрагментами · строки 55–76

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает vmlsl_high_n_s32(a, b, c)
58   Ветка препроцессора — #else
59     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(simde_vmovl_high_s32(b)), c_ = simde_int64x2_to_private(simde_vdupq_n_s64(c));
65     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
66       Записывает в r_.values значение a_.values - (b_.values * c_.values)
67       Ветка препроцессора — #else
68         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
69         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
69         Фрагмент с неоднозначным синтаксисом — i++)
70         Записывает в r_.values[i] значение a_.values[i] - (b_.values[i] * c_.values[i])
74     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100129"></a>

## simde_vmlsl_high_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high_n.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlsl_high_n_u16(simde_uint32x4_t a,simde_uint16x8_t b,uint16_t c)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
86   Возвращает vmlsl_high_n_u16(a, b, c)
87   Ветка препроцессора — #else
88     Возвращает simde_vmlsq_u32(a, simde_vmovl_high_u16(b), simde_vdupq_n_u32(c))
```

<a id="sym-2100130"></a>

## simde_vmlsl_high_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_high_n.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlsl_high_n_u32(simde_uint64x2_t a,simde_uint32x4_t b,uint32_t c)
```

AST с фрагментами · строки 98–119

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Возвращает vmlsl_high_n_u32(a, b, c)
101   Ветка препроцессора — #else
102     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(simde_vmovl_high_u32(b)), c_ = simde_uint64x2_to_private(simde_vdupq_n_u64(c));
108     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
109       Записывает в r_.values значение a_.values - (b_.values * c_.values)
110       Ветка препроцессора — #else
111         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
112         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
112         Фрагмент с неоднозначным синтаксисом — i++)
113         Записывает в r_.values[i] значение a_.values[i] - (b_.values[i] * c_.values[i])
117     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100131"></a>

## simde_vmlsl_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_n.h, строка 39 · function

```
simde_vmlsl_n_s16(simde_int32x4_t a,simde_int16x4_t b,int16_t c)
```

AST · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vmlsl_n_s16(a, b, c)
42   Ветка препроцессора — #else
43     Возвращает simde_vsubq_s32(a, simde_vmull_n_s16(b, c))
```

<a id="sym-2100132"></a>

## simde_vmlsl_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_n.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmlsl_n_s32(simde_int64x2_t a,simde_int32x2_t b,int32_t c)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
55   Возвращает vmlsl_n_s32(a, b, c)
56   Ветка препроцессора — #else
57     Возвращает simde_vsubq_s64(a, simde_vmull_n_s32(b, c))
```

<a id="sym-2100133"></a>

## simde_vmlsl_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_n.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmlsl_n_u16(simde_uint32x4_t a,simde_uint16x4_t b,uint16_t c)
```

AST · строки 67–73

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
69   Возвращает vmlsl_n_u16(a, b, c)
70   Ветка препроцессора — #else
71     Возвращает simde_vsubq_u32(a, simde_vmull_n_u16(b, c))
```

<a id="sym-2100134"></a>

## simde_vmlsl_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mlsl_n.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmlsl_n_u32(simde_uint64x2_t a,simde_uint32x2_t b,uint32_t c)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
83   Возвращает vmlsl_n_u32(a, b, c)
84   Ветка препроцессора — #else
85     Возвращает simde_vsubq_u64(a, simde_vmull_n_u32(b, c))
```

<a id="sym-2100135"></a>

## simde_vmovl_s8

Source/ThirdParty/simde/include/simde/arm/neon/movl.h, строка 39 · function

```
simde_vmovl_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 39–64

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vmovl_s8(a)
42   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
43     Объявляет — simde_int16x8_private r_;
44     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(simde_vcombine_s8(a, a));
46     Записывает в r_.v128 значение wasm_i16x8_extend_low_i8x16(a_.v128)
48     Возвращает simde_int16x8_from_private(r_)
49     Ветка препроцессора — #else
50       Объявляет — simde_int16x8_private r_;
51       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
53       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && !defined(SIMDE_BUG_GCC_100761)
54         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
55         Ветка препроцессора — #else
56           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
57           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
57           Фрагмент с неоднозначным синтаксисом — i++)
58           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, a_.values[i])
62       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100136"></a>

## simde_vmovl_s16

Source/ThirdParty/simde/include/simde/arm/neon/movl.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmovl_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 72–97

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
74   Возвращает vmovl_s16(a)
75   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
76     Объявляет — simde_int32x4_private r_;
77     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(simde_vcombine_s16(a, a));
79     Записывает в r_.v128 значение wasm_i32x4_extend_low_i16x8(a_.v128)
81     Возвращает simde_int32x4_from_private(r_)
82     Ветка препроцессора — #else
83       Объявляет — simde_int32x4_private r_;
84       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
86       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && !defined(SIMDE_BUG_GCC_100761)
87         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
88         Ветка препроцессора — #else
89           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
90           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
90           Фрагмент с неоднозначным синтаксисом — i++)
91           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, a_.values[i])
95       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100137"></a>

## simde_vmovl_s32

Source/ThirdParty/simde/include/simde/arm/neon/movl.h, строка 105 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmovl_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 105–130

```
106 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
107   Возвращает vmovl_s32(a)
108   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
109     Объявляет — simde_int64x2_private r_;
110     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(simde_vcombine_s32(a, a));
112     Записывает в r_.v128 значение wasm_i64x2_extend_low_i32x4(a_.v128)
114     Возвращает simde_int64x2_from_private(r_)
115     Ветка препроцессора — #else
116       Объявляет — simde_int64x2_private r_;
117       Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
119       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
120         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
121         Ветка препроцессора — #else
122           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
123           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
123           Фрагмент с неоднозначным синтаксисом — i++)
124           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int64_t, a_.values[i])
128       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100138"></a>

## simde_vmovl_u8

Source/ThirdParty/simde/include/simde/arm/neon/movl.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmovl_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 138–163

```
139 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
140   Возвращает vmovl_u8(a)
141   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
142     Объявляет — simde_uint16x8_private r_;
143     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(simde_vcombine_u8(a, a));
145     Записывает в r_.v128 значение wasm_u16x8_extend_low_u8x16(a_.v128)
147     Возвращает simde_uint16x8_from_private(r_)
148     Ветка препроцессора — #else
149       Объявляет — simde_uint16x8_private r_;
150       Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
152       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && !defined(SIMDE_BUG_GCC_100761)
153         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
154         Ветка препроцессора — #else
155           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
156           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
156           Фрагмент с неоднозначным синтаксисом — i++)
157           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.values[i])
161       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100139"></a>

## simde_vmovl_u16

Source/ThirdParty/simde/include/simde/arm/neon/movl.h, строка 171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmovl_u16(simde_uint16x4_t a)
```

AST с фрагментами · строки 171–196

```
172 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
173   Возвращает vmovl_u16(a)
174   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
175     Объявляет — simde_uint32x4_private r_;
176     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(simde_vcombine_u16(a, a));
178     Записывает в r_.v128 значение wasm_u32x4_extend_low_u16x8(a_.v128)
180     Возвращает simde_uint32x4_from_private(r_)
181     Ветка препроцессора — #else
182       Объявляет — simde_uint32x4_private r_;
183       Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
185       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && !defined(SIMDE_BUG_GCC_100761)
186         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
187         Ветка препроцессора — #else
188           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
189           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
189           Фрагмент с неоднозначным синтаксисом — i++)
190           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i])
194       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100140"></a>

## simde_vmovl_u32

Source/ThirdParty/simde/include/simde/arm/neon/movl.h, строка 204 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmovl_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 204–229

```
205 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
206   Возвращает vmovl_u32(a)
207   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
208     Объявляет — simde_uint64x2_private r_;
209     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(simde_vcombine_u32(a, a));
211     Записывает в r_.v128 значение wasm_u64x2_extend_low_u32x4(a_.v128)
213     Возвращает simde_uint64x2_from_private(r_)
214     Ветка препроцессора — #else
215       Объявляет — simde_uint64x2_private r_;
216       Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
218       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
219         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
220         Ветка препроцессора — #else
221           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
222           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
222           Фрагмент с неоднозначным синтаксисом — i++)
223           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i])
227       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100141"></a>

## simde_vmovl_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/movl_high.h, строка 41 · function

```
simde_vmovl_high_s8(simde_int8x16_t a)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает vmovl_high_s8(a)
44   Ветка препроцессора — #else
45     Возвращает simde_vmovl_s8(simde_vget_high_s8(a))
```

<a id="sym-2100142"></a>

## simde_vmovl_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/movl_high.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmovl_high_s16(simde_int16x8_t a)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает vmovl_high_s16(a)
58   Ветка препроцессора — #else
59     Возвращает simde_vmovl_s16(simde_vget_high_s16(a))
```

<a id="sym-2100143"></a>

## simde_vmovl_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/movl_high.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmovl_high_s32(simde_int32x4_t a)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает vmovl_high_s32(a)
72   Ветка препроцессора — #else
73     Возвращает simde_vmovl_s32(simde_vget_high_s32(a))
```

<a id="sym-2100144"></a>

## simde_vmovl_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/movl_high.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmovl_high_u8(simde_uint8x16_t a)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
85   Возвращает vmovl_high_u8(a)
86   Ветка препроцессора — #else
87     Возвращает simde_vmovl_u8(simde_vget_high_u8(a))
```

<a id="sym-2100145"></a>

## simde_vmovl_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/movl_high.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmovl_high_u16(simde_uint16x8_t a)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
99   Возвращает vmovl_high_u16(a)
100   Ветка препроцессора — #else
101     Возвращает simde_vmovl_u16(simde_vget_high_u16(a))
```

<a id="sym-2100146"></a>

## simde_vmovl_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/movl_high.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmovl_high_u32(simde_uint32x4_t a)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
113   Возвращает vmovl_high_u32(a)
114   Ветка препроцессора — #else
115     Возвращает simde_vmovl_u32(simde_vget_high_u32(a))
```

<a id="sym-2100147"></a>

## simde_vmovn_s16

Source/ThirdParty/simde/include/simde/arm/neon/movn.h, строка 38 · function

```
simde_vmovn_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 38–56

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
40   Возвращает vmovn_s16(a)
41   Ветка препроцессора — #else
42     Объявляет — simde_int8x8_private r_;
43     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
45     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
46       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
47       Ветка препроцессора — #else
48         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
49         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
49         Фрагмент с неоднозначным синтаксисом — i++)
50         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, a_.values[i])
54     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100148"></a>

## simde_vmovn_s32

Source/ThirdParty/simde/include/simde/arm/neon/movn.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmovn_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 64–82

```
65 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
66   Возвращает vmovn_s32(a)
67   Ветка препроцессора — #else
68     Объявляет — simde_int16x4_private r_;
69     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
71     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
72       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
73       Ветка препроцессора — #else
74         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
75         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
75         Фрагмент с неоднозначным синтаксисом — i++)
76         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, a_.values[i])
80     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100149"></a>

## simde_vmovn_s64

Source/ThirdParty/simde/include/simde/arm/neon/movn.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmovn_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 90–108

```
91 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
92   Возвращает vmovn_s64(a)
93   Ветка препроцессора — #else
94     Объявляет — simde_int32x2_private r_;
95     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
97     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
98       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
99       Ветка препроцессора — #else
100         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
101         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
101         Фрагмент с неоднозначным синтаксисом — i++)
102         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, a_.values[i])
106     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100150"></a>

## simde_vmovn_u16

Source/ThirdParty/simde/include/simde/arm/neon/movn.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vmovn_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 116–134

```
117 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
118   Возвращает vmovn_u16(a)
119   Ветка препроцессора — #else
120     Объявляет — simde_uint8x8_private r_;
121     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
123     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
124       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
125       Ветка препроцессора — #else
126         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
127         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
127         Фрагмент с неоднозначным синтаксисом — i++)
128         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.values[i])
132     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100151"></a>

## simde_vmovn_u32

Source/ThirdParty/simde/include/simde/arm/neon/movn.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmovn_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 142–160

```
143 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
144   Возвращает vmovn_u32(a)
145   Ветка препроцессора — #else
146     Объявляет — simde_uint16x4_private r_;
147     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
149     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
150       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
151       Ветка препроцессора — #else
152         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
153         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
153         Фрагмент с неоднозначным синтаксисом — i++)
154         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.values[i])
158     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100152"></a>

## simde_vmovn_u64

Source/ThirdParty/simde/include/simde/arm/neon/movn.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmovn_u64(simde_uint64x2_t a)
```

AST с фрагментами · строки 168–186

```
169 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
170   Возвращает vmovn_u64(a)
171   Ветка препроцессора — #else
172     Объявляет — simde_uint32x2_private r_;
173     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
175     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
176       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
177       Ветка препроцессора — #else
178         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
179         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
179         Фрагмент с неоднозначным синтаксисом — i++)
180         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i])
184     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100153"></a>

## simde_vmovn_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/movn_high.h, строка 40 · function

```
simde_vmovn_high_s16(simde_int8x8_t r,simde_int16x8_t a)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vmovn_high_s16(r, a)
43   Ветка препроцессора — #else
44     Возвращает simde_vcombine_s8(r, simde_vmovn_s16(a))
```

<a id="sym-2100154"></a>

## simde_vmovn_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/movn_high.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmovn_high_s32(simde_int16x4_t r,simde_int32x4_t a)
```

AST · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
56   Возвращает vmovn_high_s32(r, a)
57   Ветка препроцессора — #else
58     Возвращает simde_vcombine_s16(r, simde_vmovn_s32(a))
```

<a id="sym-2100155"></a>

## simde_vmovn_high_s64

Source/ThirdParty/simde/include/simde/arm/neon/movn_high.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmovn_high_s64(simde_int32x2_t r,simde_int64x2_t a)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
70   Возвращает vmovn_high_s64(r, a)
71   Ветка препроцессора — #else
72     Возвращает simde_vcombine_s32(r, simde_vmovn_s64(a))
```

<a id="sym-2100156"></a>

## simde_vmovn_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/movn_high.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vmovn_high_u16(simde_uint8x8_t r,simde_uint16x8_t a)
```

AST · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
84   Возвращает vmovn_high_u16(r, a)
85   Ветка препроцессора — #else
86     Возвращает simde_vcombine_u8(r, simde_vmovn_u16(a))
```

<a id="sym-2100157"></a>

## simde_vmovn_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/movn_high.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmovn_high_u32(simde_uint16x4_t r,simde_uint32x4_t a)
```

AST · строки 96–102

```
97 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
98   Возвращает vmovn_high_u32(r, a)
99   Ветка препроцессора — #else
100     Возвращает simde_vcombine_u16(r, simde_vmovn_u32(a))
```

<a id="sym-2100158"></a>

## simde_vmovn_high_u64

Source/ThirdParty/simde/include/simde/arm/neon/movn_high.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmovn_high_u64(simde_uint32x2_t r,simde_uint64x2_t a)
```

AST · строки 110–116

```
111 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
112   Возвращает vmovn_high_u64(r, a)
113   Ветка препроцессора — #else
114     Возвращает simde_vcombine_u32(r, simde_vmovn_u64(a))
```

<a id="sym-2100159"></a>

## simde_vmul_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 41 · function

```
simde_vmul_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 41–61

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmul_f32(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
50     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
51       Записывает в r_.values значение a_.values * b_.values
52       Ветка препроцессора — #else
53         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54         Фрагмент с неоднозначным синтаксисом — i++)
55         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
59     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100160"></a>

## simde_vmul_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmul_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 69–89

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает vmul_f64(a, b)
72   Ветка препроцессора — #else
73     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
78     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
79       Записывает в r_.values значение a_.values * b_.values
80       Ветка препроцессора — #else
81         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
82         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
82         Фрагмент с неоднозначным синтаксисом — i++)
83         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
87     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100161"></a>

## simde_vmul_s8

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vmul_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 97–117

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
99   Возвращает vmul_s8(a, b)
100   Ветка препроцессора — #else
101     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
106     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
107       Записывает в r_.values значение a_.values * b_.values
108       Ветка препроцессора — #else
109         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
110         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
110         Фрагмент с неоднозначным синтаксисом — i++)
111         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
115     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100162"></a>

## simde_vmul_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmul_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 125–147

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127   Возвращает vmul_s16(a, b)
128   Ветка препроцессора — #else
129     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
134     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
135       Записывает в r_.m64 значение _m_pmullw(a_.m64, b_.m64)
136       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
137         Записывает в r_.values значение a_.values * b_.values
138         Ветка препроцессора — #else
139           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
140           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
140           Фрагмент с неоднозначным синтаксисом — i++)
141           Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
145     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100163"></a>

## simde_vmul_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmul_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 155–175

```
156 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
157   Возвращает vmul_s32(a, b)
158   Ветка препроцессора — #else
159     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
164     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
165       Записывает в r_.values значение a_.values * b_.values
166       Ветка препроцессора — #else
167         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
168         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
168         Фрагмент с неоднозначным синтаксисом — i++)
169         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
173     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100164"></a>

## simde_x_vmul_s64

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_x_vmul_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 183–199

```
184 Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
189 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
190   Записывает в r_.values значение a_.values * b_.values
191   Ветка препроцессора — #else
192     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
193     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
193     Фрагмент с неоднозначным синтаксисом — i++)
194     Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
198 Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100165"></a>

## simde_vmul_u8

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vmul_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 203–223

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
205   Возвращает vmul_u8(a, b)
206   Ветка препроцессора — #else
207     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
212     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
213       Записывает в r_.values значение a_.values * b_.values
214       Ветка препроцессора — #else
215         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
216         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
216         Фрагмент с неоднозначным синтаксисом — i++)
217         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
221     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100166"></a>

## simde_vmul_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmul_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 231–251

```
232 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
233   Возвращает vmul_u16(a, b)
234   Ветка препроцессора — #else
235     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
240     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
241       Записывает в r_.values значение a_.values * b_.values
242       Ветка препроцессора — #else
243         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
244         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
244         Фрагмент с неоднозначным синтаксисом — i++)
245         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
249     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100167"></a>

## simde_vmul_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmul_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 259–279

```
260 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
261   Возвращает vmul_u32(a, b)
262   Ветка препроцессора — #else
263     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
268     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
269       Записывает в r_.values значение a_.values * b_.values
270       Ветка препроцессора — #else
271         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
272         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
272         Фрагмент с неоднозначным синтаксисом — i++)
273         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
277     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100168"></a>

## simde_x_vmul_u64

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 287 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_x_vmul_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 287–303

```
288 Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
293 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
294   Записывает в r_.values значение a_.values * b_.values
295   Ветка препроцессора — #else
296     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
297     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
297     Фрагмент с неоднозначным синтаксисом — i++)
298     Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
302 Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100169"></a>

## simde_vmulq_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmulq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 307–331

```
308 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
309   Возвращает vmulq_f32(a, b)
310   Ветка препроцессора — #else
311     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
316     Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
317       Записывает в r_.m128 значение _mm_mul_ps(a_.m128, b_.m128)
318       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
319         Записывает в r_.v128 значение wasm_f32x4_mul(a_.v128, b_.v128)
320         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
321           Записывает в r_.values значение a_.values * b_.values
322           Ветка препроцессора — #else
323             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
324             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
324             Фрагмент с неоднозначным синтаксисом — i++)
325             Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
329     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100170"></a>

## simde_vmulq_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 339 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmulq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 339–363

```
340 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
341   Возвращает vmulq_f64(a, b)
342   Ветка препроцессора — #else
343     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
348     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
349       Записывает в r_.m128d значение _mm_mul_pd(a_.m128d, b_.m128d)
350       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
351         Записывает в r_.v128 значение wasm_f64x2_mul(a_.v128, b_.v128)
352         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
353           Записывает в r_.values значение a_.values * b_.values
354           Ветка препроцессора — #else
355             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
356             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
356             Фрагмент с неоднозначным синтаксисом — i++)
357             Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
361     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100171"></a>

## simde_vmulq_s8

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 371 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vmulq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 371–414

```
372 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
373   Возвращает vmulq_s8(a, b)
374   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
375     Возвращает vec_mul(a, b)
376     Ветка препроцессора — #else
377       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
382       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
384         Объявляет — const __m128i dst_even = _mm_mullo_epi16(a_.m128i, b_.m128i);
385         Записывает в r_.m128i значение _mm_or_si128( _mm_slli_epi16( _mm_mullo_epi16( _mm_srli_epi16(a_.m128i, 8), _mm_srli_epi16(b_.m128i, 8) ), 8 ), #if defined(SIMDE_X86_AVX2_NATIVE)
395         Вызывает _mm_and_si128(dst_even, _mm_set1_epi16(0xFF))
396         Ветка препроцессора — #else
397           Вызывает _mm_srli_epi16( _mm_slli_epi16(dst_even, 8), 8 )
403           Операция — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
404           Записывает в r_.values значение a_.values * b_.values
405           Операция — #else
406           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
407           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
407           Фрагмент с неоднозначным синтаксисом — i++)
408           Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
412       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100172"></a>

## simde_vmulq_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 422 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmulq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 422–444

```
423 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
424   Возвращает vmulq_s16(a, b)
425   Ветка препроцессора — #else
426     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
431     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
432       Записывает в r_.m128i значение _mm_mullo_epi16(a_.m128i, b_.m128i)
433       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
434         Записывает в r_.values значение a_.values * b_.values
435         Ветка препроцессора — #else
436           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
437           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
437           Фрагмент с неоднозначным синтаксисом — i++)
438           Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
442     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100173"></a>

## simde_vmulq_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 452 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmulq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 452–474

```
453 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
454   Возвращает vmulq_s32(a, b)
455   Ветка препроцессора — #else
456     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
461     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
462       Записывает в r_.v128 значение wasm_i32x4_mul(a_.v128, b_.v128)
463       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
464         Записывает в r_.values значение a_.values * b_.values
465         Ветка препроцессора — #else
466           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
467           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
467           Фрагмент с неоднозначным синтаксисом — i++)
468           Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
472     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100174"></a>

## simde_x_vmulq_s64

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 482 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_x_vmulq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 482–502

```
483 Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
488 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
489   Записывает в r_.v128 значение wasm_i64x2_mul(a_.v128, b_.v128)
490   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
491     Записывает в r_.m128i значение _mm_mullo_epi64(a_.m128i, b_.m128i)
492     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
493       Записывает в r_.values значение a_.values * b_.values
494       Ветка препроцессора — #else
495         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
496         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
496         Фрагмент с неоднозначным синтаксисом — i++)
497         Записывает в r_.values[i] значение a_.values[i] * b_.values[i]
501 Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100175"></a>

## simde_vmulq_u8

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 506 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vmulq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 506–518

```
507 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
508   Возвращает vmulq_u8(a, b)
509   Ветка препроцессора — #else
510     Возвращает simde_vreinterpretq_u8_s8( simde_vmulq_s8( simde_vreinterpretq_s8_u8(a), simde_vreinterpretq_s8_u8(b) ) )
```

<a id="sym-2100176"></a>

## simde_vmulq_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 526 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmulq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 526–538

```
527 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
528   Возвращает vmulq_u16(a, b)
529   Ветка препроцессора — #else
530     Возвращает simde_vreinterpretq_u16_s16( simde_vmulq_s16( simde_vreinterpretq_s16_u16(a), simde_vreinterpretq_s16_u16(b) ) )
```

<a id="sym-2100177"></a>

## simde_vmulq_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 546 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmulq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 546–558

```
547 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
548   Возвращает vmulq_u32(a, b)
549   Ветка препроцессора — #else
550     Возвращает simde_vreinterpretq_u32_s32( simde_vmulq_s32( simde_vreinterpretq_s32_u32(a), simde_vreinterpretq_s32_u32(b) ) )
```

<a id="sym-2100178"></a>

## simde_x_vmulq_u64

Source/ThirdParty/simde/include/simde/arm/neon/mul.h, строка 566 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_x_vmulq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST · строки 566–574

```
567 Возвращает simde_vreinterpretq_u64_s64( simde_x_vmulq_s64( simde_vreinterpretq_s64_u64(a), simde_vreinterpretq_s64_u64(b) ) )
```

<a id="sym-2100179"></a>

## simde_vmuld_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 38 · function

```
simde_vmuld_lane_f64(simde_float64_t a,simde_float64x1_t b,const int lane)
```

Границы Ctags · строки 38–41

```
40 Возвращает a * simde_float64x1_to_private(b).values[lane]
```

<a id="sym-2100180"></a>

## simde_vmuld_laneq_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vmuld_laneq_f64(simde_float64_t a,simde_float64x2_t b,const int lane)
```

Границы Ctags · строки 57–60

```
59 Возвращает a * simde_float64x2_to_private(b).values[lane]
```

<a id="sym-2100181"></a>

## simde_vmuls_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 76 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vmuls_lane_f32(simde_float32_t a,simde_float32x2_t b,const int lane)
```

Границы Ctags · строки 76–79

```
78 Возвращает a * simde_float32x2_to_private(b).values[lane]
```

<a id="sym-2100182"></a>

## simde_vmuls_laneq_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vmuls_laneq_f32(simde_float32_t a,simde_float32x4_t b,const int lane)
```

Границы Ctags · строки 95–98

```
97 Возвращает a * simde_float32x4_to_private(b).values[lane]
```

<a id="sym-2100183"></a>

## simde_vmul_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vmul_lane_f32(simde_float32x2_t a,simde_float32x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 114–127

```
116 Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
121 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
122 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
122 Фрагмент с неоднозначным синтаксисом — i++)
123 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
126 Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100184"></a>

## simde_vmul_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmul_lane_f64(simde_float64x1_t a,simde_float64x1_t b,const int lane)
```

Границы Ctags с фрагментами · строки 138–151

```
140 Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
145 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
146 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
146 Фрагмент с неоднозначным синтаксисом — i++)
147 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
150 Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100185"></a>

## simde_vmul_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmul_lane_s16(simde_int16x4_t a,simde_int16x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 162–175

```
164 Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
169 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
170 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
170 Фрагмент с неоднозначным синтаксисом — i++)
171 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
174 Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100186"></a>

## simde_vmul_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 186 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmul_lane_s32(simde_int32x2_t a,simde_int32x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 186–199

```
188 Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
193 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
194 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
194 Фрагмент с неоднозначным синтаксисом — i++)
195 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
198 Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100187"></a>

## simde_vmul_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmul_lane_u16(simde_uint16x4_t a,simde_uint16x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 210–223

```
212 Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
217 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
218 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
218 Фрагмент с неоднозначным синтаксисом — i++)
219 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
222 Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100188"></a>

## simde_vmul_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmul_lane_u32(simde_uint32x2_t a,simde_uint32x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 234–247

```
236 Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
241 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
242 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
242 Фрагмент с неоднозначным синтаксисом — i++)
243 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
246 Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100189"></a>

## simde_vmul_laneq_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 258 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmul_laneq_s16(simde_int16x4_t a,simde_int16x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 258–272

```
260 Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
263 Объявляет — simde_int16x8_private b_ = simde_int16x8_to_private(b);
266 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
267 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
267 Фрагмент с неоднозначным синтаксисом — i++)
268 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
271 Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100190"></a>

## simde_vmul_laneq_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmul_laneq_s32(simde_int32x2_t a,simde_int32x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 283–297

```
285 Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
288 Объявляет — simde_int32x4_private b_ = simde_int32x4_to_private(b);
291 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
292 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
292 Фрагмент с неоднозначным синтаксисом — i++)
293 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
296 Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100191"></a>

## simde_vmul_laneq_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 308 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmul_laneq_u16(simde_uint16x4_t a,simde_uint16x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 308–322

```
310 Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
313 Объявляет — simde_uint16x8_private b_ = simde_uint16x8_to_private(b);
316 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
317 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
317 Фрагмент с неоднозначным синтаксисом — i++)
318 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
321 Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100192"></a>

## simde_vmul_laneq_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 333 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmul_laneq_u32(simde_uint32x2_t a,simde_uint32x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 333–347

```
335 Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
338 Объявляет — simde_uint32x4_private b_ = simde_uint32x4_to_private(b);
341 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
342 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
342 Фрагмент с неоднозначным синтаксисом — i++)
343 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
346 Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100193"></a>

## simde_vmulq_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 358 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmulq_lane_f32(simde_float32x4_t a,simde_float32x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 358–371

```
360 Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
363 Объявляет — simde_float32x2_private b_ = simde_float32x2_to_private(b);
365 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
366 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
366 Фрагмент с неоднозначным синтаксисом — i++)
367 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
370 Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100194"></a>

## simde_vmulq_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 382 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmulq_lane_f64(simde_float64x2_t a,simde_float64x1_t b,const int lane)
```

Границы Ctags с фрагментами · строки 382–395

```
384 Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
387 Объявляет — simde_float64x1_private b_ = simde_float64x1_to_private(b);
389 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
390 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
390 Фрагмент с неоднозначным синтаксисом — i++)
391 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
394 Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100195"></a>

## simde_vmulq_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 406 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmulq_lane_s16(simde_int16x8_t a,simde_int16x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 406–419

```
408 Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
411 Объявляет — simde_int16x4_private b_ = simde_int16x4_to_private(b);
413 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
414 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
414 Фрагмент с неоднозначным синтаксисом — i++)
415 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
418 Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100196"></a>

## simde_vmulq_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 430 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmulq_lane_s32(simde_int32x4_t a,simde_int32x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 430–443

```
432 Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
435 Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
437 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
438 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
438 Фрагмент с неоднозначным синтаксисом — i++)
439 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
442 Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100197"></a>

## simde_vmulq_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmulq_lane_u16(simde_uint16x8_t a,simde_uint16x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 454–467

```
456 Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
459 Объявляет — simde_uint16x4_private b_ = simde_uint16x4_to_private(b);
461 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
462 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
462 Фрагмент с неоднозначным синтаксисом — i++)
463 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
466 Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100198"></a>

## simde_vmulq_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 478 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmulq_lane_u32(simde_uint32x4_t a,simde_uint32x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 478–491

```
480 Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
483 Объявляет — simde_uint32x2_private b_ = simde_uint32x2_to_private(b);
485 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
486 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
486 Фрагмент с неоднозначным синтаксисом — i++)
487 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
490 Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100199"></a>

## simde_vmulq_laneq_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 502 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmulq_laneq_f32(simde_float32x4_t a,simde_float32x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 502–515

```
504 Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
509 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
510 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
510 Фрагмент с неоднозначным синтаксисом — i++)
511 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
514 Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100200"></a>

## simde_vmulq_laneq_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 526 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmulq_laneq_f64(simde_float64x2_t a,simde_float64x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 526–539

```
528 Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
533 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
534 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
534 Фрагмент с неоднозначным синтаксисом — i++)
535 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
538 Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100201"></a>

## simde_vmulq_laneq_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 550 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmulq_laneq_s16(simde_int16x8_t a,simde_int16x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 550–563

```
552 Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
557 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
558 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
558 Фрагмент с неоднозначным синтаксисом — i++)
559 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
562 Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100202"></a>

## simde_vmulq_laneq_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 574 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmulq_laneq_s32(simde_int32x4_t a,simde_int32x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 574–587

```
576 Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
581 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
582 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
582 Фрагмент с неоднозначным синтаксисом — i++)
583 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
586 Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100203"></a>

## simde_vmulq_laneq_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 598 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmulq_laneq_u16(simde_uint16x8_t a,simde_uint16x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 598–611

```
600 Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
605 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
606 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
606 Фрагмент с неоднозначным синтаксисом — i++)
607 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
610 Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100204"></a>

## simde_vmulq_laneq_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 622 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmulq_laneq_u32(simde_uint32x4_t a,simde_uint32x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 622–635

```
624 Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
629 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
630 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
630 Фрагмент с неоднозначным синтаксисом — i++)
631 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
634 Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100205"></a>

## simde_vmul_laneq_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 646 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vmul_laneq_f32(simde_float32x2_t a,simde_float32x4_t b,const int lane)
```

Границы Ctags с фрагментами · строки 646–659

```
648 Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
651 Объявляет — simde_float32x4_private b_ = simde_float32x4_to_private(b);
653 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
654 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
654 Фрагмент с неоднозначным синтаксисом — i++)
655 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
658 Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100206"></a>

## simde_vmul_laneq_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_lane.h, строка 670 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmul_laneq_f64(simde_float64x1_t a,simde_float64x2_t b,const int lane)
```

Границы Ctags с фрагментами · строки 670–683

```
672 Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
675 Объявляет — simde_float64x2_private b_ = simde_float64x2_to_private(b);
677 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
678 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
678 Фрагмент с неоднозначным синтаксисом — i++)
679 Записывает в r_.values[i] значение a_.values[i] * b_.values[lane]
682 Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100207"></a>

## simde_vmul_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 41 · function

```
simde_vmul_n_f32(simde_float32x2_t a,simde_float32 b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmul_n_f32(a, b)
44   Ветка препроцессора — #else
45     Возвращает simde_vmul_f32(a, simde_vdup_n_f32(b))
```

<a id="sym-2100208"></a>

## simde_vmul_n_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmul_n_f64(simde_float64x1_t a,simde_float64 b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает vmul_n_f64(a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_vmul_f64(a, simde_vdup_n_f64(b))
```

<a id="sym-2100209"></a>

## simde_vmul_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmul_n_s16(simde_int16x4_t a,int16_t b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vmul_n_s16(a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_vmul_s16(a, simde_vdup_n_s16(b))
```

<a id="sym-2100210"></a>

## simde_vmul_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmul_n_s32(simde_int32x2_t a,int32_t b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
85   Возвращает vmul_n_s32(a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_vmul_s32(a, simde_vdup_n_s32(b))
```

<a id="sym-2100211"></a>

## simde_vmul_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmul_n_u16(simde_uint16x4_t a,uint16_t b)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
99   Возвращает vmul_n_u16(a, b)
100   Ветка препроцессора — #else
101     Возвращает simde_vmul_u16(a, simde_vdup_n_u16(b))
```

<a id="sym-2100212"></a>

## simde_vmul_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmul_n_u32(simde_uint32x2_t a,uint32_t b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
113   Возвращает vmul_n_u32(a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_vmul_u32(a, simde_vdup_n_u32(b))
```

<a id="sym-2100213"></a>

## simde_vmulq_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmulq_n_f32(simde_float32x4_t a,simde_float32 b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127   Возвращает vmulq_n_f32(a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_vmulq_f32(a, simde_vdupq_n_f32(b))
```

<a id="sym-2100214"></a>

## simde_vmulq_n_f64

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmulq_n_f64(simde_float64x2_t a,simde_float64 b)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
141   Возвращает vmulq_n_f64(a, b)
142   Ветка препроцессора — #else
143     Возвращает simde_vmulq_f64(a, simde_vdupq_n_f64(b))
```

<a id="sym-2100215"></a>

## simde_vmulq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmulq_n_s16(simde_int16x8_t a,int16_t b)
```

AST · строки 153–159

```
154 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
155   Возвращает vmulq_n_s16(a, b)
156   Ветка препроцессора — #else
157     Возвращает simde_vmulq_s16(a, simde_vdupq_n_s16(b))
```

<a id="sym-2100216"></a>

## simde_vmulq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmulq_n_s32(simde_int32x4_t a,int32_t b)
```

AST · строки 167–173

```
168 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
169   Возвращает vmulq_n_s32(a, b)
170   Ветка препроцессора — #else
171     Возвращает simde_vmulq_s32(a, simde_vdupq_n_s32(b))
```

<a id="sym-2100217"></a>

## simde_vmulq_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmulq_n_u16(simde_uint16x8_t a,uint16_t b)
```

AST · строки 181–187

```
182 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
183   Возвращает vmulq_n_u16(a, b)
184   Ветка препроцессора — #else
185     Возвращает simde_vmulq_u16(a, simde_vdupq_n_u16(b))
```

<a id="sym-2100218"></a>

## simde_vmulq_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mul_n.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmulq_n_u32(simde_uint32x4_t a,uint32_t b)
```

AST · строки 195–201

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197   Возвращает vmulq_n_u32(a, b)
198   Ветка препроцессора — #else
199     Возвращает simde_vmulq_u32(a, simde_vdupq_n_u32(b))
```

<a id="sym-2100219"></a>

## simde_vmull_s8

Source/ThirdParty/simde/include/simde/arm/neon/mull.h, строка 41 · function

```
simde_vmull_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 41–66

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmull_s8(a, b)
44   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
45     Возвращает simde_vmulq_s16(simde_vmovl_s8(a), simde_vmovl_s8(b))
46     Ветка препроцессора — #else
47       Объявляет — simde_int16x8_private r_;
48       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
52       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100761)
53         Операция — __typeof__(r_.values) av, bv
54         Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
55         Вызывает SIMDE_CONVERT_VECTOR_(bv, b_.values)
56         Записывает в r_.values значение av * bv
57         Ветка препроцессора — #else
58           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
59           Фрагмент с неоднозначным синтаксисом — i++)
60           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, a_.values[i]) * HEDLEY_STATIC_CAST(int16_t, b_.values[i])
64       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100220"></a>

## simde_vmull_s16

Source/ThirdParty/simde/include/simde/arm/neon/mull.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmull_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 74–99

```
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
76   Возвращает vmull_s16(a, b)
77   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
78     Возвращает simde_vmulq_s32(simde_vmovl_s16(a), simde_vmovl_s16(b))
79     Ветка препроцессора — #else
80       Объявляет — simde_int32x4_private r_;
81       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
85       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100761)
86         Операция — __typeof__(r_.values) av, bv
87         Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
88         Вызывает SIMDE_CONVERT_VECTOR_(bv, b_.values)
89         Записывает в r_.values значение av * bv
90         Ветка препроцессора — #else
91           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
92           Фрагмент с неоднозначным синтаксисом — i++)
93           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, a_.values[i]) * HEDLEY_STATIC_CAST(int32_t, b_.values[i])
97       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100221"></a>

## simde_vmull_s32

Source/ThirdParty/simde/include/simde/arm/neon/mull.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmull_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 107–130

```
108 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
109   Возвращает vmull_s32(a, b)
110   Ветка препроцессора — #else
111     Объявляет — simde_int64x2_private r_;
112     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
116     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
117       Операция — __typeof__(r_.values) av, bv
118       Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
119       Вызывает SIMDE_CONVERT_VECTOR_(bv, b_.values)
120       Записывает в r_.values значение av * bv
121       Ветка препроцессора — #else
122         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
123         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
123         Фрагмент с неоднозначным синтаксисом — i++)
124         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int64_t, a_.values[i]) * HEDLEY_STATIC_CAST(int64_t, b_.values[i])
128     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100222"></a>

## simde_vmull_u8

Source/ThirdParty/simde/include/simde/arm/neon/mull.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmull_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 138–163

```
139 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
140   Возвращает vmull_u8(a, b)
141   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
142     Возвращает simde_vmulq_u16(simde_vmovl_u8(a), simde_vmovl_u8(b))
143     Ветка препроцессора — #else
144       Объявляет — simde_uint16x8_private r_;
145       Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
149       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100761)
150         Операция — __typeof__(r_.values) av, bv
151         Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
152         Вызывает SIMDE_CONVERT_VECTOR_(bv, b_.values)
153         Записывает в r_.values значение av * bv
154         Ветка препроцессора — #else
155           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
156           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
156           Фрагмент с неоднозначным синтаксисом — i++)
157           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.values[i]) * HEDLEY_STATIC_CAST(uint16_t, b_.values[i])
161       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100223"></a>

## simde_vmull_u16

Source/ThirdParty/simde/include/simde/arm/neon/mull.h, строка 171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmull_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 171–196

```
172 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
173   Возвращает vmull_u16(a, b)
174   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
175     Возвращает simde_vmulq_u32(simde_vmovl_u16(a), simde_vmovl_u16(b))
176     Ветка препроцессора — #else
177       Объявляет — simde_uint32x4_private r_;
178       Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
182       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100761)
183         Операция — __typeof__(r_.values) av, bv
184         Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
185         Вызывает SIMDE_CONVERT_VECTOR_(bv, b_.values)
186         Записывает в r_.values значение av * bv
187         Ветка препроцессора — #else
188           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
189           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
189           Фрагмент с неоднозначным синтаксисом — i++)
190           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i]) * HEDLEY_STATIC_CAST(uint32_t, b_.values[i])
194       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100224"></a>

## simde_vmull_u32

Source/ThirdParty/simde/include/simde/arm/neon/mull.h, строка 204 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmull_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 204–227

```
205 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
206   Возвращает vmull_u32(a, b)
207   Ветка препроцессора — #else
208     Объявляет — simde_uint64x2_private r_;
209     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
213     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
214       Операция — __typeof__(r_.values) av, bv
215       Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
216       Вызывает SIMDE_CONVERT_VECTOR_(bv, b_.values)
217       Записывает в r_.values значение av * bv
218       Ветка препроцессора — #else
219         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
220         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
220         Фрагмент с неоднозначным синтаксисом — i++)
221         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i]) * HEDLEY_STATIC_CAST(uint64_t, b_.values[i])
225     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100225"></a>

## simde_vmull_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/mull_high.h, строка 40 · function

```
simde_vmull_high_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vmull_high_s8(a, b)
43   Ветка препроцессора — #else
44     Возвращает simde_vmulq_s16(simde_vmovl_high_s8(a), simde_vmovl_high_s8(b))
```

<a id="sym-2100226"></a>

## simde_vmull_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/mull_high.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmull_high_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
56   Возвращает vmull_high_s16(a, b)
57   Ветка препроцессора — #else
58     Возвращает simde_vmulq_s32(simde_vmovl_high_s16(a), simde_vmovl_high_s16(b))
```

<a id="sym-2100227"></a>

## simde_vmull_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/mull_high.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmull_high_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
70   Возвращает vmull_high_s32(a, b)
71   Ветка препроцессора — #else
72     Возвращает simde_x_vmulq_s64(simde_vmovl_high_s32(a), simde_vmovl_high_s32(b))
```

<a id="sym-2100228"></a>

## simde_vmull_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/mull_high.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmull_high_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
84   Возвращает vmull_high_u8(a, b)
85   Ветка препроцессора — #else
86     Возвращает simde_vmulq_u16(simde_vmovl_high_u8(a), simde_vmovl_high_u8(b))
```

<a id="sym-2100229"></a>

## simde_vmull_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/mull_high.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmull_high_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 96–102

```
97 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
98   Возвращает vmull_high_u16(a, b)
99   Ветка препроцессора — #else
100     Возвращает simde_vmulq_u32(simde_vmovl_high_u16(a), simde_vmovl_high_u16(b))
```

<a id="sym-2100230"></a>

## simde_vmull_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/mull_high.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmull_high_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 110–116

```
111 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
112   Возвращает vmull_high_u32(a, b)
113   Ветка препроцессора — #else
114     Возвращает simde_x_vmulq_u64(simde_vmovl_high_u32(a), simde_vmovl_high_u32(b))
```

<a id="sym-2100231"></a>

## simde_vmull_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/mull_n.h, строка 41 · function

```
simde_vmull_n_s16(simde_int16x4_t a,int16_t b)
```

AST с фрагментами · строки 41–63

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmull_n_s16(a, b)
44   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
45     Возвращает simde_vmulq_n_s32(simde_vmovl_s16(a), b)
46     Ветка препроцессора — #else
47       Объявляет — simde_int32x4_private r_;
48       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
50       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100761)
51         Вызывает __typeof__(r_.values)
52         Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
53         Записывает в r_.values значение av * b
54         Ветка препроцессора — #else
55           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
56           Фрагмент с неоднозначным синтаксисом — i++)
57           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, a_.values[i]) * HEDLEY_STATIC_CAST(int32_t, b)
61       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100232"></a>

## simde_vmull_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/mull_n.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vmull_n_s32(simde_int32x2_t a,int32_t b)
```

AST с фрагментами · строки 71–91

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
73   Возвращает vmull_n_s32(a, b)
74   Ветка препроцессора — #else
75     Объявляет — simde_int64x2_private r_;
76     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
78     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100761)
79       Вызывает __typeof__(r_.values)
80       Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
81       Записывает в r_.values значение av * b
82       Ветка препроцессора — #else
83         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
84         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
84         Фрагмент с неоднозначным синтаксисом — i++)
85         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int64_t, a_.values[i]) * HEDLEY_STATIC_CAST(int64_t, b)
89     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100233"></a>

## simde_vmull_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/mull_n.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmull_n_u16(simde_uint16x4_t a,uint16_t b)
```

AST с фрагментами · строки 99–121

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
101   Возвращает vmull_n_u16(a, b)
102   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
103     Возвращает simde_vmulq_n_u32(simde_vmovl_u16(a), b)
104     Ветка препроцессора — #else
105       Объявляет — simde_uint32x4_private r_;
106       Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
108       Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100761)
109         Вызывает __typeof__(r_.values)
110         Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
111         Записывает в r_.values значение av * b
112         Ветка препроцессора — #else
113           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114           Фрагмент с неоднозначным синтаксисом — i++)
115           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i]) * HEDLEY_STATIC_CAST(uint32_t, b)
119       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100234"></a>

## simde_vmull_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/mull_n.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vmull_n_u32(simde_uint32x2_t a,uint32_t b)
```

AST с фрагментами · строки 129–149

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vmull_n_u32(a, b)
132   Ветка препроцессора — #else
133     Объявляет — simde_uint64x2_private r_;
134     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
136     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
137       Вызывает __typeof__(r_.values)
138       Вызывает SIMDE_CONVERT_VECTOR_(av, a_.values)
139       Записывает в r_.values значение av * b
140       Ветка препроцессора — #else
141         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
142         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
142         Фрагмент с неоднозначным синтаксисом — i++)
143         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i]) * HEDLEY_STATIC_CAST(uint64_t, b)
147     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100235"></a>

## simde_vmvnq_s8

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 41 · function

```
simde_vmvnq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 41–68

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmvnq_s8(a)
44   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
45     Возвращает vec_nor(a, a)
46     Ветка препроцессора — #else
47       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
51       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
52         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, a_.m128i, a_.m128i, 0x55)
53         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
54           Записывает в r_.m128i значение _mm_andnot_si128(a_.m128i, _mm_cmpeq_epi8(a_.m128i, a_.m128i))
55           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
56             Записывает в r_.v128 значение wasm_v128_not(a_.v128)
57             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
58               Записывает в r_.values значение ~a_.values
59               Ветка препроцессора — #else
60                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
61                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
61                 Фрагмент с неоднозначным синтаксисом — i++)
62                 Записывает в r_.values[i] значение ~(a_.values[i])
66       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100236"></a>

## simde_vmvnq_s16

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 76 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmvnq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 76–103

```
77 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
78   Возвращает vmvnq_s16(a)
79   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
80     Возвращает vec_nor(a, a)
81     Ветка препроцессора — #else
82       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
86       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
87         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, a_.m128i, a_.m128i, 0x55)
88         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
89           Записывает в r_.m128i значение _mm_andnot_si128(a_.m128i, _mm_cmpeq_epi16(a_.m128i, a_.m128i))
90           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
91             Записывает в r_.v128 значение wasm_v128_not(a_.v128)
92             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
93               Записывает в r_.values значение ~a_.values
94               Ветка препроцессора — #else
95                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
96                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
96                 Фрагмент с неоднозначным синтаксисом — i++)
97                 Записывает в r_.values[i] значение ~(a_.values[i])
101       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100237"></a>

## simde_vmvnq_s32

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmvnq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 111–138

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
113   Возвращает vmvnq_s32(a)
114   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
115     Возвращает vec_nor(a, a)
116     Ветка препроцессора — #else
117       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
121       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
122         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, a_.m128i, a_.m128i, 0x55)
123         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
124           Записывает в r_.m128i значение _mm_andnot_si128(a_.m128i, _mm_cmpeq_epi32(a_.m128i, a_.m128i))
125           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
126             Записывает в r_.v128 значение wasm_v128_not(a_.v128)
127             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
128               Записывает в r_.values значение ~a_.values
129               Ветка препроцессора — #else
130                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
131                 Фрагмент с неоднозначным синтаксисом — i++)
132                 Записывает в r_.values[i] значение ~(a_.values[i])
136       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100238"></a>

## simde_vmvnq_u8

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 146 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vmvnq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 146–173

```
147 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
148   Возвращает vmvnq_u8(a)
149   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
150     Возвращает vec_nor(a, a)
151     Ветка препроцессора — #else
152       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
156       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
157         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, a_.m128i, a_.m128i, 0x55)
158         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
159           Записывает в r_.m128i значение _mm_andnot_si128(a_.m128i, _mm_cmpeq_epi8(a_.m128i, a_.m128i))
160           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
161             Записывает в r_.v128 значение wasm_v128_not(a_.v128)
162             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
163               Записывает в r_.values значение ~a_.values
164               Ветка препроцессора — #else
165                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
166                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
166                 Фрагмент с неоднозначным синтаксисом — i++)
167                 Записывает в r_.values[i] значение ~(a_.values[i])
171       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100239"></a>

## simde_vmvnq_u16

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmvnq_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 181–208

```
182 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
183   Возвращает vmvnq_u16(a)
184   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
185     Возвращает vec_nor(a, a)
186     Ветка препроцессора — #else
187       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
191       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
192         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, a_.m128i, a_.m128i, 0x55)
193         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
194           Записывает в r_.m128i значение _mm_andnot_si128(a_.m128i, _mm_cmpeq_epi16(a_.m128i, a_.m128i))
195           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
196             Записывает в r_.v128 значение wasm_v128_not(a_.v128)
197             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
198               Записывает в r_.values значение ~a_.values
199               Ветка препроцессора — #else
200                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
201                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
201                 Фрагмент с неоднозначным синтаксисом — i++)
202                 Записывает в r_.values[i] значение ~(a_.values[i])
206       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100240"></a>

## simde_vmvnq_u32

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmvnq_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 216–243

```
217 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
218   Возвращает vmvnq_u32(a)
219   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
220     Возвращает vec_nor(a, a)
221     Ветка препроцессора — #else
222       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
226       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
227         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, a_.m128i, a_.m128i, 0x55)
228         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
229           Записывает в r_.m128i значение _mm_andnot_si128(a_.m128i, _mm_cmpeq_epi32(a_.m128i, a_.m128i))
230           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
231             Записывает в r_.v128 значение wasm_v128_not(a_.v128)
232             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
233               Записывает в r_.values значение ~a_.values
234               Ветка препроцессора — #else
235                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
236                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
236                 Фрагмент с неоднозначным синтаксисом — i++)
237                 Записывает в r_.values[i] значение ~(a_.values[i])
241       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100241"></a>

## simde_vmvn_s8

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vmvn_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 251–272

```
252 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
253   Возвращает vmvn_s8(a)
254   Ветка препроцессора — #else
255     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
259     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
260       Записывает в r_.m64 значение _mm_andnot_si64(a_.m64, _mm_cmpeq_pi8(a_.m64, a_.m64))
261       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
262         Записывает в r_.values значение ~a_.values
263         Ветка препроцессора — #else
264           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
265           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
265           Фрагмент с неоднозначным синтаксисом — i++)
266           Записывает в r_.values[i] значение ~(a_.values[i])
270     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100242"></a>

## simde_vmvn_s16

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmvn_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 280–301

```
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
282   Возвращает vmvn_s16(a)
283   Ветка препроцессора — #else
284     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
288     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
289       Записывает в r_.m64 значение _mm_andnot_si64(a_.m64, _mm_cmpeq_pi16(a_.m64, a_.m64))
290       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
291         Записывает в r_.values значение ~a_.values
292         Ветка препроцессора — #else
293           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
294           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
294           Фрагмент с неоднозначным синтаксисом — i++)
295           Записывает в r_.values[i] значение ~(a_.values[i])
299     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100243"></a>

## simde_vmvn_s32

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmvn_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 309–330

```
310 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
311   Возвращает vmvn_s32(a)
312   Ветка препроцессора — #else
313     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
317     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
318       Записывает в r_.m64 значение _mm_andnot_si64(a_.m64, _mm_cmpeq_pi32(a_.m64, a_.m64))
319       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
320         Записывает в r_.values значение ~a_.values
321         Ветка препроцессора — #else
322           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
323           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
323           Фрагмент с неоднозначным синтаксисом — i++)
324           Записывает в r_.values[i] значение ~(a_.values[i])
328     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100244"></a>

## simde_vmvn_u8

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 338 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vmvn_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 338–359

```
339 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
340   Возвращает vmvn_u8(a)
341   Ветка препроцессора — #else
342     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
346     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
347       Записывает в r_.m64 значение _mm_andnot_si64(a_.m64, _mm_cmpeq_pi8(a_.m64, a_.m64))
348       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
349         Записывает в r_.values значение ~a_.values
350         Ветка препроцессора — #else
351           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
352           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
352           Фрагмент с неоднозначным синтаксисом — i++)
353           Записывает в r_.values[i] значение ~(a_.values[i])
357     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100245"></a>

## simde_vmvn_u16

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 367 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmvn_u16(simde_uint16x4_t a)
```

AST с фрагментами · строки 367–388

```
368 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
369   Возвращает vmvn_u16(a)
370   Ветка препроцессора — #else
371     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
375     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
376       Записывает в r_.m64 значение _mm_andnot_si64(a_.m64, _mm_cmpeq_pi16(a_.m64, a_.m64))
377       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
378         Записывает в r_.values значение ~a_.values
379         Ветка препроцессора — #else
380           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
381           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
381           Фрагмент с неоднозначным синтаксисом — i++)
382           Записывает в r_.values[i] значение ~(a_.values[i])
386     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100246"></a>

## simde_vmvn_u32

Source/ThirdParty/simde/include/simde/arm/neon/mvn.h, строка 396 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmvn_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 396–417

```
397 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
398   Возвращает vmvn_u32(a)
399   Ветка препроцессора — #else
400     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
404     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
405       Записывает в r_.m64 значение _mm_andnot_si64(a_.m64, _mm_cmpeq_pi32(a_.m64, a_.m64))
406       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
407         Записывает в r_.values значение ~a_.values
408         Ветка препроцессора — #else
409           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
410           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
410           Фрагмент с неоднозначным синтаксисом — i++)
411           Записывает в r_.values[i] значение ~(a_.values[i])
415     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100247"></a>

## simde_vnegd_s64

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 38 · function

```
simde_vnegd_s64(int64_t a)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(9,0,0))
40   Возвращает vnegd_s64(a)
41   Ветка препроцессора — #else
42     Возвращает -a
```

<a id="sym-2100248"></a>

## simde_vneg_f32

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vneg_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 52–71

```
53 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
54   Возвращает vneg_f32(a)
55   Ветка препроцессора — #else
56     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
60     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
61       Записывает в r_.values значение -a_.values
62       Ветка препроцессора — #else
63         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
64         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
64         Фрагмент с неоднозначным синтаксисом — i++)
65         Записывает в r_.values[i] значение -(a_.values[i])
69     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100249"></a>

## simde_vneg_f64

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vneg_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 79–98

```
80 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
81   Возвращает vneg_f64(a)
82   Ветка препроцессора — #else
83     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
87     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
88       Записывает в r_.values значение -a_.values
89       Ветка препроцессора — #else
90         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
91         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
91         Фрагмент с неоднозначным синтаксисом — i++)
92         Записывает в r_.values[i] значение -(a_.values[i])
96     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100250"></a>

## simde_vneg_s8

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vneg_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 106–125

```
107 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
108   Возвращает vneg_s8(a)
109   Ветка препроцессора — #else
110     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
114     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
115       Записывает в r_.values значение -a_.values
116       Ветка препроцессора — #else
117         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
118         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
118         Фрагмент с неоднозначным синтаксисом — i++)
119         Записывает в r_.values[i] значение -(a_.values[i])
123     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100251"></a>

## simde_vneg_s16

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vneg_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 133–152

```
134 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
135   Возвращает vneg_s16(a)
136   Ветка препроцессора — #else
137     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
141     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
142       Записывает в r_.values значение -a_.values
143       Ветка препроцессора — #else
144         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
145         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
145         Фрагмент с неоднозначным синтаксисом — i++)
146         Записывает в r_.values[i] значение -(a_.values[i])
150     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100252"></a>

## simde_vneg_s32

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vneg_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 160–179

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162   Возвращает vneg_s32(a)
163   Ветка препроцессора — #else
164     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
168     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
169       Записывает в r_.values значение -a_.values
170       Ветка препроцессора — #else
171         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
172         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
172         Фрагмент с неоднозначным синтаксисом — i++)
173         Записывает в r_.values[i] значение -(a_.values[i])
177     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100253"></a>

## simde_vneg_s64

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vneg_s64(simde_int64x1_t a)
```

AST с фрагментами · строки 187–206

```
188 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
189   Возвращает vneg_s64(a)
190   Ветка препроцессора — #else
191     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a);
195     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
196       Записывает в r_.values значение -a_.values
197       Ветка препроцессора — #else
198         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
199         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
199         Фрагмент с неоднозначным синтаксисом — i++)
200         Записывает в r_.values[i] значение simde_vnegd_s64(a_.values[i])
204     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100254"></a>

## simde_vnegq_f32

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vnegq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 214–239

```
215 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
216   Возвращает vnegq_f32(a)
217   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
218     Возвращает vec_neg(a)
219     Ветка препроцессора — #else
220       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
224       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
225         Записывает в r_.v128 значение wasm_f32x4_neg(a_.v128)
226         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
227           Записывает в r_.m128 значение _mm_castsi128_ps(_mm_xor_si128(_mm_set1_epi32(HEDLEY_STATIC_CAST(int32_t, UINT32_C(1) << 31)), _mm_castps_si128(a_.m128)))
228           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
229             Записывает в r_.values значение -a_.values
230             Ветка препроцессора — #else
231               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
232               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
232               Фрагмент с неоднозначным синтаксисом — i++)
233               Записывает в r_.values[i] значение -(a_.values[i])
237       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100255"></a>

## simde_vnegq_f64

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vnegq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 247–272

```
248 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
249   Возвращает vnegq_f64(a)
250   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
251     Возвращает vec_neg(a)
252     Ветка препроцессора — #else
253       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
257       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
258         Записывает в r_.v128 значение wasm_f64x2_neg(a_.v128)
259         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
260           Записывает в r_.m128d значение _mm_castsi128_pd(_mm_xor_si128(_mm_set1_epi64x(HEDLEY_STATIC_CAST(int64_t, UINT64_C(1) << 63)), _mm_castpd_si128(a_.m128d)))
261           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
262             Записывает в r_.values значение -a_.values
263             Ветка препроцессора — #else
264               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
265               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
265               Фрагмент с неоднозначным синтаксисом — i++)
266               Записывает в r_.values[i] значение -(a_.values[i])
270       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100256"></a>

## simde_vnegq_s8

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vnegq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 280–305

```
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
282   Возвращает vnegq_s8(a)
283   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
284     Возвращает vec_neg(a)
285     Ветка препроцессора — #else
286       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
290       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
291         Записывает в r_.v128 значение wasm_i8x16_neg(a_.v128)
292         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
293           Записывает в r_.m128i значение _mm_sub_epi8(_mm_setzero_si128(), a_.m128i)
294           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
295             Записывает в r_.values значение -a_.values
296             Ветка препроцессора — #else
297               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
298               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
298               Фрагмент с неоднозначным синтаксисом — i++)
299               Записывает в r_.values[i] значение -(a_.values[i])
303       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100257"></a>

## simde_vnegq_s16

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vnegq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 313–338

```
314 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
315   Возвращает vnegq_s16(a)
316   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
317     Возвращает vec_neg(a)
318     Ветка препроцессора — #else
319       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
323       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
324         Записывает в r_.v128 значение wasm_i16x8_neg(a_.v128)
325         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
326           Записывает в r_.m128i значение _mm_sub_epi16(_mm_setzero_si128(), a_.m128i)
327           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
328             Записывает в r_.values значение -a_.values
329             Ветка препроцессора — #else
330               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
331               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
331               Фрагмент с неоднозначным синтаксисом — i++)
332               Записывает в r_.values[i] значение -(a_.values[i])
336       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100258"></a>

## simde_vnegq_s32

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 346 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vnegq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 346–371

```
347 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
348   Возвращает vnegq_s32(a)
349   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
350     Возвращает vec_neg(a)
351     Ветка препроцессора — #else
352       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
356       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
357         Записывает в r_.v128 значение wasm_i32x4_neg(a_.v128)
358         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
359           Записывает в r_.m128i значение _mm_sub_epi32(_mm_setzero_si128(), a_.m128i)
360           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
361             Записывает в r_.values значение -a_.values
362             Ветка препроцессора — #else
363               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
364               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
364               Фрагмент с неоднозначным синтаксисом — i++)
365               Записывает в r_.values[i] значение -(a_.values[i])
369       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100259"></a>

## simde_vnegq_s64

Source/ThirdParty/simde/include/simde/arm/neon/neg.h, строка 379 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vnegq_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 379–404

```
380 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
381   Возвращает vnegq_s64(a)
382   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
383     Возвращает vec_neg(a)
384     Ветка препроцессора — #else
385       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a);
389       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
390         Записывает в r_.v128 значение wasm_i64x2_neg(a_.v128)
391         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
392           Записывает в r_.m128i значение _mm_sub_epi64(_mm_setzero_si128(), a_.m128i)
393           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
394             Записывает в r_.values значение -a_.values
395             Ветка препроцессора — #else
396               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
397               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
397               Фрагмент с неоднозначным синтаксисом — i++)
398               Записывает в r_.values[i] значение simde_vnegd_s64(a_.values[i])
402       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100260"></a>

## simde_vorn_s8

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 40 · function

```
simde_vorn_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 40–59

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vorn_s8(a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b), r_;
49     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
50       Записывает в r_.values значение a_.values | ~(b_.values)
51       Ветка препроцессора — #else
52         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
53           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
57     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100261"></a>

## simde_vorn_s16

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vorn_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 67–86

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
69   Возвращает vorn_s16(a, b)
70   Ветка препроцессора — #else
71     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b), r_;
76     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
77       Записывает в r_.values значение a_.values | ~(b_.values)
78       Ветка препроцессора — #else
79         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
80           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
84     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100262"></a>

## simde_vorn_s32

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 94 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vorn_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 94–113

```
95 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
96   Возвращает vorn_s32(a, b)
97   Ветка препроцессора — #else
98     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b), r_;
103     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
104       Записывает в r_.values значение a_.values | ~(b_.values)
105       Ветка препроцессора — #else
106         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
107           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
111     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100263"></a>

## simde_vorn_s64

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vorn_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST · строки 121–140

```
122 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
123   Возвращает vorn_s64(a, b)
124   Ветка препроцессора — #else
125     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b), r_;
130     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
131       Записывает в r_.values значение a_.values | ~(b_.values)
132       Ветка препроцессора — #else
133         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
134           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
138     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100264"></a>

## simde_vorn_u8

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 148 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vorn_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 148–167

```
149 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
150   Возвращает vorn_u8(a, b)
151   Ветка препроцессора — #else
152     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b), r_;
157     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
158       Записывает в r_.values значение a_.values | ~(b_.values)
159       Ветка препроцессора — #else
160         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
161           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
165     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100265"></a>

## simde_vorn_u16

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vorn_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 175–194

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
177   Возвращает vorn_u16(a, b)
178   Ветка препроцессора — #else
179     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b), r_;
184     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
185       Записывает в r_.values значение a_.values | ~(b_.values)
186       Ветка препроцессора — #else
187         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
188           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
192     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100266"></a>

## simde_vorn_u32

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vorn_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 202–221

```
203 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
204   Возвращает vorn_u32(a, b)
205   Ветка препроцессора — #else
206     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b), r_;
211     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
212       Записывает в r_.values значение a_.values | ~(b_.values)
213       Ветка препроцессора — #else
214         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
215           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
219     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100267"></a>

## simde_vorn_u64

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vorn_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST · строки 229–248

```
230 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
231   Возвращает vorn_u64(a, b)
232   Ветка препроцессора — #else
233     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b), r_;
238     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
239       Записывает в r_.values значение a_.values | ~(b_.values)
240       Ветка препроцессора — #else
241         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
242           Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
246     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100268"></a>

## simde_vornq_s8

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 256 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vornq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 256–279

```
257 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
258   Возвращает vornq_s8(a, b)
259   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
260     Возвращает vec_orc(a, b)
261     Ветка препроцессора — #else
262       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b), r_;
267       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
268         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, a_.m128i, 0xf3)
269         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
270           Записывает в r_.values значение a_.values | ~(b_.values)
271           Ветка препроцессора — #else
272             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
273               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
277       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100269"></a>

## simde_vornq_s16

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 287 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vornq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 287–310

```
288 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
289   Возвращает vornq_s16(a, b)
290   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
291     Возвращает vec_orc(a, b)
292     Ветка препроцессора — #else
293       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b), r_;
298       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
299         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, a_.m128i, 0xf3)
300         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
301           Записывает в r_.values значение a_.values | ~(b_.values)
302           Ветка препроцессора — #else
303             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
304               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
308       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100270"></a>

## simde_vornq_s32

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 318 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vornq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 318–341

```
319 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
320   Возвращает vornq_s32(a, b)
321   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
322     Возвращает vec_orc(a, b)
323     Ветка препроцессора — #else
324       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b), r_;
329       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
330         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, a_.m128i, 0xf3)
331         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
332           Записывает в r_.values значение a_.values | ~(b_.values)
333           Ветка препроцессора — #else
334             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
335               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
339       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100271"></a>

## simde_vornq_s64

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 349 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vornq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST · строки 349–372

```
350 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
351   Возвращает vornq_s64(a, b)
352   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
353     Возвращает vec_orc(a, b)
354     Ветка препроцессора — #else
355       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b), r_;
360       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
361         Записывает в r_.m128i значение _mm_ternarylogic_epi64(a_.m128i, b_.m128i, a_.m128i, 0xf3)
362         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
363           Записывает в r_.values значение a_.values | ~(b_.values)
364           Ветка препроцессора — #else
365             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
366               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
370       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100272"></a>

## simde_vornq_u8

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 380 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vornq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 380–403

```
381 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
382   Возвращает vornq_u8(a, b)
383   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
384     Возвращает vec_orc(a, b)
385     Ветка препроцессора — #else
386       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b), r_;
391       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
392         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, a_.m128i, 0xf3)
393         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
394           Записывает в r_.values значение a_.values | ~(b_.values)
395           Ветка препроцессора — #else
396             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
397               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
401       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100273"></a>

## simde_vornq_u16

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 411 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vornq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 411–434

```
412 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
413   Возвращает vornq_u16(a, b)
414   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
415     Возвращает vec_orc(a, b)
416     Ветка препроцессора — #else
417       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b), r_;
422       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
423         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, a_.m128i, 0xf3)
424         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
425           Записывает в r_.values значение a_.values | ~(b_.values)
426           Ветка препроцессора — #else
427             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
428               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
432       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100274"></a>

## simde_vornq_u32

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 442 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vornq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 442–465

```
443 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
444   Возвращает vornq_u32(a, b)
445   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
446     Возвращает vec_orc(a, b)
447     Ветка препроцессора — #else
448       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b), r_;
453       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
454         Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, a_.m128i, 0xf3)
455         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
456           Записывает в r_.values значение a_.values | ~(b_.values)
457           Ветка препроцессора — #else
458             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
459               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
463       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100275"></a>

## simde_vornq_u64

Source/ThirdParty/simde/include/simde/arm/neon/orn.h, строка 473 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vornq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST · строки 473–496

```
474 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
475   Возвращает vornq_u64(a, b)
476   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
477     Возвращает vec_orc(a, b)
478     Ветка препроцессора — #else
479       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b), r_;
484       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
485         Записывает в r_.m128i значение _mm_ternarylogic_epi64(a_.m128i, b_.m128i, a_.m128i, 0xf3)
486         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
487           Записывает в r_.values значение a_.values | ~(b_.values)
488           Ветка препроцессора — #else
489             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
490               Записывает в r_.values[i] значение a_.values[i] | ~b_.values[i]
494       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100276"></a>

## simde_vorr_s8

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 39 · function

```
simde_vorr_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 39–61

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vorr_s8(a, b)
42   Ветка препроцессора — #else
43     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
48     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
49       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
50       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
51         Записывает в r_.values значение a_.values | b_.values
52         Ветка препроцессора — #else
53           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54           Фрагмент с неоднозначным синтаксисом — i++)
55           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
59     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100277"></a>

## simde_vorr_s16

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vorr_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 69–91

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vorr_s16(a, b)
72   Ветка препроцессора — #else
73     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
78     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
79       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
80       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
81         Записывает в r_.values значение a_.values | b_.values
82         Ветка препроцессора — #else
83           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
84           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
84           Фрагмент с неоднозначным синтаксисом — i++)
85           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
89     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100278"></a>

## simde_vorr_s32

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vorr_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 99–121

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
101   Возвращает vorr_s32(a, b)
102   Ветка препроцессора — #else
103     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
108     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
109       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
110       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
111         Записывает в r_.values значение a_.values | b_.values
112         Ветка препроцессора — #else
113           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114           Фрагмент с неоднозначным синтаксисом — i++)
115           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
119     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100279"></a>

## simde_vorr_s64

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vorr_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 129–151

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vorr_s64(a, b)
132   Ветка препроцессора — #else
133     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
138     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
139       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
140       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
141         Записывает в r_.values значение a_.values | b_.values
142         Ветка препроцессора — #else
143           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
144           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
144           Фрагмент с неоднозначным синтаксисом — i++)
145           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
149     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100280"></a>

## simde_vorr_u8

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vorr_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 159–181

```
160 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
161   Возвращает vorr_u8(a, b)
162   Ветка препроцессора — #else
163     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
168     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
169       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
170       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
171         Записывает в r_.values значение a_.values | b_.values
172         Ветка препроцессора — #else
173           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
174           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
174           Фрагмент с неоднозначным синтаксисом — i++)
175           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
179     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100281"></a>

## simde_vorr_u16

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vorr_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 189–211

```
190 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
191   Возвращает vorr_u16(a, b)
192   Ветка препроцессора — #else
193     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
198     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
199       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
200       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
201         Записывает в r_.values значение a_.values | b_.values
202         Ветка препроцессора — #else
203           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
204           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
204           Фрагмент с неоднозначным синтаксисом — i++)
205           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
209     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100282"></a>

## simde_vorr_u32

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 219 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vorr_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 219–241

```
220 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
221   Возвращает vorr_u32(a, b)
222   Ветка препроцессора — #else
223     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
228     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
229       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
230       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
231         Записывает в r_.values значение a_.values | b_.values
232         Ветка препроцессора — #else
233           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
234           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
234           Фрагмент с неоднозначным синтаксисом — i++)
235           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
239     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100283"></a>

## simde_vorr_u64

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 249 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vorr_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 249–271

```
250 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
251   Возвращает vorr_u64(a, b)
252   Ветка препроцессора — #else
253     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
258     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
259       Записывает в r_.m64 значение _mm_or_si64(a_.m64, b_.m64)
260       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
261         Записывает в r_.values значение a_.values | b_.values
262         Ветка препроцессора — #else
263           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
264           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
264           Фрагмент с неоднозначным синтаксисом — i++)
265           Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
269     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100284"></a>

## simde_vorrq_s8

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vorrq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 279–305

```
280 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
281   Возвращает vorrq_s8(a, b)
282   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
283     Возвращает vec_or(a, b)
284     Ветка препроцессора — #else
285       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
290       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
291         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
292         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
293           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
294           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
295             Записывает в r_.values значение a_.values | b_.values
296             Ветка препроцессора — #else
297               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
298               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
298               Фрагмент с неоднозначным синтаксисом — i++)
299               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
303       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100285"></a>

## simde_vorrq_s16

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vorrq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 313–339

```
314 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
315   Возвращает vorrq_s16(a, b)
316   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
317     Возвращает vec_or(a, b)
318     Ветка препроцессора — #else
319       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
324       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
325         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
326         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
327           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
328           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
329             Записывает в r_.values значение a_.values | b_.values
330             Ветка препроцессора — #else
331               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
332               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
332               Фрагмент с неоднозначным синтаксисом — i++)
333               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
337       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100286"></a>

## simde_vorrq_s32

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vorrq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 347–373

```
348 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
349   Возвращает vorrq_s32(a, b)
350   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
351     Возвращает vec_or(a, b)
352     Ветка препроцессора — #else
353       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
358       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
359         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
360         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
361           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
362           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
363             Записывает в r_.values значение a_.values | b_.values
364             Ветка препроцессора — #else
365               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
366               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
366               Фрагмент с неоднозначным синтаксисом — i++)
367               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
371       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100287"></a>

## simde_vorrq_s64

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 381 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vorrq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 381–407

```
382 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
383   Возвращает vorrq_s64(a, b)
384   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
385     Возвращает vec_or(a, b)
386     Ветка препроцессора — #else
387       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
392       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
393         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
394         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
395           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
396           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
397             Записывает в r_.values значение a_.values | b_.values
398             Ветка препроцессора — #else
399               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
400               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
400               Фрагмент с неоднозначным синтаксисом — i++)
401               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
405       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100288"></a>

## simde_vorrq_u8

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 415 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vorrq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 415–441

```
416 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
417   Возвращает vorrq_u8(a, b)
418   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
419     Возвращает vec_or(a, b)
420     Ветка препроцессора — #else
421       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
426       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
427         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
428         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
429           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
430           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
431             Записывает в r_.values значение a_.values | b_.values
432             Ветка препроцессора — #else
433               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
434               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
434               Фрагмент с неоднозначным синтаксисом — i++)
435               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
439       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100289"></a>

## simde_vorrq_u16

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vorrq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 449–475

```
450 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
451   Возвращает vorrq_u16(a, b)
452   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
453     Возвращает vec_or(a, b)
454     Ветка препроцессора — #else
455       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
460       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
461         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
462         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
463           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
464           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
465             Записывает в r_.values значение a_.values | b_.values
466             Ветка препроцессора — #else
467               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
468               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
468               Фрагмент с неоднозначным синтаксисом — i++)
469               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
473       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100290"></a>

## simde_vorrq_u32

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 483 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vorrq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 483–509

```
484 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
485   Возвращает vorrq_u32(a, b)
486   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
487     Возвращает vec_or(a, b)
488     Ветка препроцессора — #else
489       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
494       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
495         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
496         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
497           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
498           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
499             Записывает в r_.values значение a_.values | b_.values
500             Ветка препроцессора — #else
501               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
502               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
502               Фрагмент с неоднозначным синтаксисом — i++)
503               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
507       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100291"></a>

## simde_vorrq_u64

Source/ThirdParty/simde/include/simde/arm/neon/orr.h, строка 517 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vorrq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 517–543

```
518 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
519   Возвращает vorrq_u64(a, b)
520   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
521     Возвращает vec_or(a, b)
522     Ветка препроцессора — #else
523       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
528       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
529         Записывает в r_.m128i значение _mm_or_si128(a_.m128i, b_.m128i)
530         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
531           Записывает в r_.v128 значение wasm_v128_or(a_.v128, b_.v128)
532           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
533             Записывает в r_.values значение a_.values | b_.values
534             Ветка препроцессора — #else
535               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
536               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
536               Фрагмент с неоднозначным синтаксисом — i++)
537               Записывает в r_.values[i] значение a_.values[i] | b_.values[i]
541       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100292"></a>

## simde_vpadal_s8

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 42 · function

```
simde_vpadal_s8(simde_int16x4_t a,simde_int8x8_t b)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Возвращает vpadal_s8(a, b)
45   Ветка препроцессора — #else
46     Возвращает simde_vadd_s16(a, simde_vpaddl_s8(b))
```

<a id="sym-2100293"></a>

## simde_vpadal_s16

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vpadal_s16(simde_int32x2_t a,simde_int16x4_t b)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58   Возвращает vpadal_s16(a, b)
59   Ветка препроцессора — #else
60     Возвращает simde_vadd_s32(a, simde_vpaddl_s16(b))
```

<a id="sym-2100294"></a>

## simde_vpadal_s32

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vpadal_s32(simde_int64x1_t a,simde_int32x2_t b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vpadal_s32(a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_vadd_s64(a, simde_vpaddl_s32(b))
```

<a id="sym-2100295"></a>

## simde_vpadal_u8

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vpadal_u8(simde_uint16x4_t a,simde_uint8x8_t b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
86   Возвращает vpadal_u8(a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_vadd_u16(a, simde_vpaddl_u8(b))
```

<a id="sym-2100296"></a>

## simde_vpadal_u16

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vpadal_u16(simde_uint32x2_t a,simde_uint16x4_t b)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vpadal_u16(a, b)
101   Ветка препроцессора — #else
102     Возвращает simde_vadd_u32(a, simde_vpaddl_u16(b))
```

<a id="sym-2100297"></a>

## simde_vpadal_u32

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vpadal_u32(simde_uint64x1_t a,simde_uint32x2_t b)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vpadal_u32(a, b)
115   Ветка препроцессора — #else
116     Возвращает simde_vadd_u64(a, simde_vpaddl_u32(b))
```

<a id="sym-2100298"></a>

## simde_vpadalq_s8

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vpadalq_s8(simde_int16x8_t a,simde_int8x16_t b)
```

AST · строки 126–132

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vpadalq_s8(a, b)
129   Ветка препроцессора — #else
130     Возвращает simde_vaddq_s16(a, simde_vpaddlq_s8(b))
```

<a id="sym-2100299"></a>

## simde_vpadalq_s16

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vpadalq_s16(simde_int32x4_t a,simde_int16x8_t b)
```

AST · строки 140–146

```
141 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
142   Возвращает vpadalq_s16(a, b)
143   Ветка препроцессора — #else
144     Возвращает simde_vaddq_s32(a, simde_vpaddlq_s16(b))
```

<a id="sym-2100300"></a>

## simde_vpadalq_s32

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vpadalq_s32(simde_int64x2_t a,simde_int32x4_t b)
```

AST · строки 154–160

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
156   Возвращает vpadalq_s32(a, b)
157   Ветка препроцессора — #else
158     Возвращает simde_vaddq_s64(a, simde_vpaddlq_s32(b))
```

<a id="sym-2100301"></a>

## simde_vpadalq_u8

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vpadalq_u8(simde_uint16x8_t a,simde_uint8x16_t b)
```

AST · строки 168–174

```
169 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
170   Возвращает vpadalq_u8(a, b)
171   Ветка препроцессора — #else
172     Возвращает simde_vaddq_u16(a, simde_vpaddlq_u8(b))
```

<a id="sym-2100302"></a>

## simde_vpadalq_u16

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vpadalq_u16(simde_uint32x4_t a,simde_uint16x8_t b)
```

AST · строки 182–188

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
184   Возвращает vpadalq_u16(a, b)
185   Ветка препроцессора — #else
186     Возвращает simde_vaddq_u32(a, simde_vpaddlq_u16(b))
```

<a id="sym-2100303"></a>

## simde_vpadalq_u32

Source/ThirdParty/simde/include/simde/arm/neon/padal.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vpadalq_u32(simde_uint64x2_t a,simde_uint32x4_t b)
```

AST · строки 196–202

```
197 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
198   Возвращает vpadalq_u32(a, b)
199   Ветка препроцессора — #else
200     Возвращает simde_vaddq_u64(a, simde_vpaddlq_u32(b))
```

<a id="sym-2100304"></a>

## simde_vpaddd_s64

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 43 · function

```
simde_vpaddd_s64(simde_int64x2_t a)
```

AST · строки 43–49

```
44 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
45   Возвращает vpaddd_s64(a)
46   Ветка препроцессора — #else
47     Возвращает simde_vaddd_s64(simde_vgetq_lane_s64(a, 0), simde_vgetq_lane_s64(a, 1))
```

<a id="sym-2100305"></a>

## simde_vpaddd_u64

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vpaddd_u64(simde_uint64x2_t a)
```

AST · строки 57–63

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
59   Возвращает vpaddd_u64(a)
60   Ветка препроцессора — #else
61     Возвращает simde_vaddd_u64(simde_vgetq_lane_u64(a, 0), simde_vgetq_lane_u64(a, 1))
```

<a id="sym-2100306"></a>

## simde_vpaddd_f64

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vpaddd_f64(simde_float64x2_t a)
```

AST · строки 71–78

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Возвращает vpaddd_f64(a)
74   Ветка препроцессора — #else
75     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
76     Возвращает a_.values[0] + a_.values[1]
```

<a id="sym-2100307"></a>

## simde_vpadds_f32

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vpadds_f32(simde_float32x2_t a)
```

AST · строки 86–93

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
88   Возвращает vpadds_f32(a)
89   Ветка препроцессора — #else
90     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
91     Возвращает a_.values[0] + a_.values[1]
```

<a id="sym-2100308"></a>

## simde_vpadd_f32

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vpadd_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 101–107

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && !SIMDE_DETECT_CLANG_VERSION_NOT(9,0,0)
103   Возвращает vpadd_f32(a, b)
104   Ветка препроцессора — #else
105     Возвращает simde_vadd_f32(simde_vuzp1_f32(a, b), simde_vuzp2_f32(a, b))
```

<a id="sym-2100309"></a>

## simde_vpadd_s8

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vpadd_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 115–121

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
117   Возвращает vpadd_s8(a, b)
118   Ветка препроцессора — #else
119     Возвращает simde_vadd_s8(simde_vuzp1_s8(a, b), simde_vuzp2_s8(a, b))
```

<a id="sym-2100310"></a>

## simde_vpadd_s16

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vpadd_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 129–137

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vpadd_s16(a, b)
132   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
133     Возвращает simde_int16x4_from_m64(_mm_hadd_pi16(simde_int16x4_to_m64(a), simde_int16x4_to_m64(b)))
134     Ветка препроцессора — #else
135       Возвращает simde_vadd_s16(simde_vuzp1_s16(a, b), simde_vuzp2_s16(a, b))
```

<a id="sym-2100311"></a>

## simde_vpadd_s32

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vpadd_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 145–153

```
146 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
147   Возвращает vpadd_s32(a, b)
148   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
149     Возвращает simde_int32x2_from_m64(_mm_hadd_pi32(simde_int32x2_to_m64(a), simde_int32x2_to_m64(b)))
150     Ветка препроцессора — #else
151       Возвращает simde_vadd_s32(simde_vuzp1_s32(a, b), simde_vuzp2_s32(a, b))
```

<a id="sym-2100312"></a>

## simde_vpadd_u8

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vpadd_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 161–167

```
162 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
163   Возвращает vpadd_u8(a, b)
164   Ветка препроцессора — #else
165     Возвращает simde_vadd_u8(simde_vuzp1_u8(a, b), simde_vuzp2_u8(a, b))
```

<a id="sym-2100313"></a>

## simde_vpadd_u16

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vpadd_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 175–181

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
177   Возвращает vpadd_u16(a, b)
178   Ветка препроцессора — #else
179     Возвращает simde_vadd_u16(simde_vuzp1_u16(a, b), simde_vuzp2_u16(a, b))
```

<a id="sym-2100314"></a>

## simde_vpadd_u32

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vpadd_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 189–195

```
190 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
191   Возвращает vpadd_u32(a, b)
192   Ветка препроцессора — #else
193     Возвращает simde_vadd_u32(simde_vuzp1_u32(a, b), simde_vuzp2_u32(a, b))
```

<a id="sym-2100315"></a>

## simde_vpaddq_f32

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vpaddq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 203–220

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
205   Возвращает vpaddq_f32(a, b)
206   Ветка препроцессора — #elif defined(SIMDE_X86_SSE3_NATIVE)
207     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
212     Ветка препроцессора — #if defined(SIMDE_X86_SSE3_NATIVE)
213       Записывает в r_.m128 значение _mm_hadd_ps(a_.m128, b_.m128)
216     Возвращает simde_float32x4_from_private(r_)
217     Ветка препроцессора — #else
218       Возвращает simde_vaddq_f32(simde_vuzp1q_f32(a, b), simde_vuzp2q_f32(a, b))
```

<a id="sym-2100316"></a>

## simde_vpaddq_f64

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 228 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vpaddq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 228–245

```
229 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
230   Возвращает vpaddq_f64(a, b)
231   Ветка препроцессора — #elif defined(SIMDE_X86_SSE3_NATIVE)
232     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
237     Ветка препроцессора — #if defined(SIMDE_X86_SSE3_NATIVE)
238       Записывает в r_.m128d значение _mm_hadd_pd(a_.m128d, b_.m128d)
241     Возвращает simde_float64x2_from_private(r_)
242     Ветка препроцессора — #else
243       Возвращает simde_vaddq_f64(simde_vuzp1q_f64(a, b), simde_vuzp2q_f64(a, b))
```

<a id="sym-2100317"></a>

## simde_vpaddq_s8

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vpaddq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 253–259

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
255   Возвращает vpaddq_s8(a, b)
256   Ветка препроцессора — #else
257     Возвращает simde_vaddq_s8(simde_vuzp1q_s8(a, b), simde_vuzp2q_s8(a, b))
```

<a id="sym-2100318"></a>

## simde_vpaddq_s16

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 267 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vpaddq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 267–284

```
268 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
269   Возвращает vpaddq_s16(a, b)
270   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
271     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
276     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
277       Записывает в r_.m128i значение _mm_hadd_epi16(a_.m128i, b_.m128i)
280     Возвращает simde_int16x8_from_private(r_)
281     Ветка препроцессора — #else
282       Возвращает simde_vaddq_s16(simde_vuzp1q_s16(a, b), simde_vuzp2q_s16(a, b))
```

<a id="sym-2100319"></a>

## simde_vpaddq_s32

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 292 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vpaddq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 292–309

```
293 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
294   Возвращает vpaddq_s32(a, b)
295   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
296     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
301     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
302       Записывает в r_.m128i значение _mm_hadd_epi32(a_.m128i, b_.m128i)
305     Возвращает simde_int32x4_from_private(r_)
306     Ветка препроцессора — #else
307       Возвращает simde_vaddq_s32(simde_vuzp1q_s32(a, b), simde_vuzp2q_s32(a, b))
```

<a id="sym-2100320"></a>

## simde_vpaddq_s64

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vpaddq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST · строки 317–323

```
318 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
319   Возвращает vpaddq_s64(a, b)
320   Ветка препроцессора — #else
321     Возвращает simde_vaddq_s64(simde_vuzp1q_s64(a, b), simde_vuzp2q_s64(a, b))
```

<a id="sym-2100321"></a>

## simde_vpaddq_u8

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vpaddq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 331–337

```
332 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
333   Возвращает vpaddq_u8(a, b)
334   Ветка препроцессора — #else
335     Возвращает simde_vaddq_u8(simde_vuzp1q_u8(a, b), simde_vuzp2q_u8(a, b))
```

<a id="sym-2100322"></a>

## simde_vpaddq_u16

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vpaddq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 345–351

```
346 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
347   Возвращает vpaddq_u16(a, b)
348   Ветка препроцессора — #else
349     Возвращает simde_vaddq_u16(simde_vuzp1q_u16(a, b), simde_vuzp2q_u16(a, b))
```

<a id="sym-2100323"></a>

## simde_vpaddq_u32

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 359 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vpaddq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 359–365

```
360 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
361   Возвращает vpaddq_u32(a, b)
362   Ветка препроцессора — #else
363     Возвращает simde_vaddq_u32(simde_vuzp1q_u32(a, b), simde_vuzp2q_u32(a, b))
```

<a id="sym-2100324"></a>

## simde_vpaddq_u64

Source/ThirdParty/simde/include/simde/arm/neon/padd.h, строка 373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vpaddq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST · строки 373–379

```
374 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
375   Возвращает vpaddq_u64(a, b)
376   Ветка препроцессора — #else
377     Возвращает simde_vaddq_u64(simde_vuzp1q_u64(a, b), simde_vuzp2q_u64(a, b))
```

<a id="sym-2100325"></a>

## simde_vpaddl_s8

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 48 · function

```
simde_vpaddl_s8(simde_int8x8_t a)
```

AST · строки 48–55

```
49 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
50   Возвращает vpaddl_s8(a)
51   Ветка препроцессора — #else
52     Объявляет — simde_int16x8_t tmp = simde_vmovl_s8(a);
53     Возвращает simde_vpadd_s16(simde_vget_low_s16(tmp), simde_vget_high_s16(tmp))
```

<a id="sym-2100326"></a>

## simde_vpaddl_s16

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 63 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vpaddl_s16(simde_int16x4_t a)
```

AST · строки 63–70

```
64 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
65   Возвращает vpaddl_s16(a)
66   Ветка препроцессора — #else
67     Объявляет — simde_int32x4_t tmp = simde_vmovl_s16(a);
68     Возвращает simde_vpadd_s32(simde_vget_low_s32(tmp), simde_vget_high_s32(tmp))
```

<a id="sym-2100327"></a>

## simde_vpaddl_s32

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vpaddl_s32(simde_int32x2_t a)
```

AST · строки 78–85

```
79 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
80   Возвращает vpaddl_s32(a)
81   Ветка препроцессора — #else
82     Объявляет — simde_int64x2_t tmp = simde_vmovl_s32(a);
83     Возвращает simde_vadd_s64(simde_vget_low_s64(tmp), simde_vget_high_s64(tmp))
```

<a id="sym-2100328"></a>

## simde_vpaddl_u8

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vpaddl_u8(simde_uint8x8_t a)
```

AST · строки 93–100

```
94 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
95   Возвращает vpaddl_u8(a)
96   Ветка препроцессора — #else
97     Объявляет — simde_uint16x8_t tmp = simde_vmovl_u8(a);
98     Возвращает simde_vpadd_u16(simde_vget_low_u16(tmp), simde_vget_high_u16(tmp))
```

<a id="sym-2100329"></a>

## simde_vpaddl_u16

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vpaddl_u16(simde_uint16x4_t a)
```

AST · строки 108–115

```
109 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
110   Возвращает vpaddl_u16(a)
111   Ветка препроцессора — #else
112     Объявляет — simde_uint32x4_t tmp = simde_vmovl_u16(a);
113     Возвращает simde_vpadd_u32(simde_vget_low_u32(tmp), simde_vget_high_u32(tmp))
```

<a id="sym-2100330"></a>

## simde_vpaddl_u32

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vpaddl_u32(simde_uint32x2_t a)
```

AST · строки 123–130

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
125   Возвращает vpaddl_u32(a)
126   Ветка препроцессора — #else
127     Объявляет — simde_uint64x2_t tmp = simde_vmovl_u32(a);
128     Возвращает simde_vadd_u64(simde_vget_low_u64(tmp), simde_vget_high_u64(tmp))
```

<a id="sym-2100331"></a>

## simde_vpaddlq_s8

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vpaddlq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 138–169

```
139 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
140   Возвращает vpaddlq_s8(a)
141   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
142     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed char)
142     Записывает в one значение vec_splat_s8(1)
143     Возвращает vec_add( vec_mule(a, one), vec_mulo(a, one) )
148     Ветка препроцессора — #elif \
149       Операция — defined(SIMDE_X86_XOP_NATIVE) || \ defined(SIMDE_X86_SSSE3_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
152       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
153       Объявляет — simde_int16x8_private r_;
155       Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
156         Записывает в r_.m128i значение _mm_haddw_epi8(a_.m128i)
157         Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
158           Записывает в r_.m128i значение _mm_maddubs_epi16(_mm_set1_epi8(INT8_C(1)), a_.m128i)
159           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
160             Записывает в r_.v128 значение wasm_i16x8_extadd_pairwise_i8x16(a_.v128)
163       Возвращает simde_int16x8_from_private(r_)
164       Ветка препроцессора — #else
165         Объявляет — simde_int16x8_t lo = simde_vshrq_n_s16(simde_vshlq_n_s16(simde_vreinterpretq_s16_s8(a), 8), 8);
166         Объявляет — simde_int16x8_t hi = simde_vshrq_n_s16(simde_vreinterpretq_s16_s8(a), 8);
167         Возвращает simde_vaddq_s16(lo, hi)
```

<a id="sym-2100332"></a>

## simde_vpaddlq_s16

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 177 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vpaddlq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 177–205

```
178 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
179   Возвращает vpaddlq_s16(a)
180   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
181     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed short)
181     Записывает в one значение vec_splat_s16(1)
182     Возвращает vec_add( vec_mule(a, one), vec_mulo(a, one) )
187     Ветка препроцессора — #elif \
188       Операция — defined(SIMDE_X86_XOP_NATIVE) || \ defined(SIMDE_X86_SSE2_NATIVE)
190       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
191       Объявляет — simde_int32x4_private r_;
193       Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
194         Записывает в r_.m128i значение _mm_haddd_epi16(a_.m128i)
195         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
196           Записывает в r_.m128i значение _mm_madd_epi16(a_.m128i, _mm_set1_epi16(INT8_C(1)))
199       Возвращает simde_int32x4_from_private(r_)
200       Ветка препроцессора — #else
201         Объявляет — simde_int32x4_t lo = simde_vshrq_n_s32(simde_vshlq_n_s32(simde_vreinterpretq_s32_s16(a), 16), 16);
202         Объявляет — simde_int32x4_t hi = simde_vshrq_n_s32(simde_vreinterpretq_s32_s16(a), 16);
203         Возвращает simde_vaddq_s32(lo, hi)
```

<a id="sym-2100333"></a>

## simde_vpaddlq_s32

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vpaddlq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 213–228

```
214 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
215   Возвращает vpaddlq_s32(a)
216   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
217     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(int)
217     Записывает в one значение vec_splat_s32(1)
218     Возвращает vec_add( vec_mule(a, one), vec_mulo(a, one) )
223     Ветка препроцессора — #else
224       Объявляет — simde_int64x2_t lo = simde_vshrq_n_s64(simde_vshlq_n_s64(simde_vreinterpretq_s64_s32(a), 32), 32);
225       Объявляет — simde_int64x2_t hi = simde_vshrq_n_s64(simde_vreinterpretq_s64_s32(a), 32);
226       Возвращает simde_vaddq_s64(lo, hi)
```

<a id="sym-2100334"></a>

## simde_vpaddlq_u8

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vpaddlq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 236–264

```
237 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
238   Возвращает vpaddlq_u8(a)
239   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
240     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
240     Записывает в one значение vec_splat_u8(1)
241     Возвращает vec_add( vec_mule(a, one), vec_mulo(a, one) )
246     Ветка препроцессора — #elif \
247       Операция — defined(SIMDE_X86_XOP_NATIVE) || \ defined(SIMDE_X86_SSSE3_NATIVE)
249       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
250       Объявляет — simde_uint16x8_private r_;
252       Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
253         Записывает в r_.m128i значение _mm_haddw_epu8(a_.m128i)
254         Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
255           Записывает в r_.m128i значение _mm_maddubs_epi16(a_.m128i, _mm_set1_epi8(INT8_C(1)))
258       Возвращает simde_uint16x8_from_private(r_)
259       Ветка препроцессора — #else
260         Объявляет — simde_uint16x8_t lo = simde_vshrq_n_u16(simde_vshlq_n_u16(simde_vreinterpretq_u16_u8(a), 8), 8);
261         Объявляет — simde_uint16x8_t hi = simde_vshrq_n_u16(simde_vreinterpretq_u16_u8(a), 8);
262         Возвращает simde_vaddq_u16(lo, hi)
```

<a id="sym-2100335"></a>

## simde_vpaddlq_u16

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 272 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vpaddlq_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 272–304

```
273 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
274   Возвращает vpaddlq_u16(a)
275   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
276     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
276     Записывает в one значение vec_splat_u16(1)
277     Возвращает vec_add( vec_mule(a, one), vec_mulo(a, one) )
282     Ветка препроцессора — #elif \
283       Операция — defined(SIMDE_X86_XOP_NATIVE) || \ defined(SIMDE_X86_SSSE3_NATIVE)
285       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
286       Объявляет — simde_uint32x4_private r_;
288       Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
289         Записывает в r_.sse_m128i значение _mm_haddd_epu16(a_.sse_m128i)
290         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
291           Записывает в r_.m128i значение _mm_add_epi32( _mm_srli_epi32(a_.m128i, 16), _mm_and_si128(a_.m128i, _mm_set1_epi32(INT32_C(0x0000ffff))) )
298       Возвращает simde_uint32x4_from_private(r_)
299       Ветка препроцессора — #else
300         Объявляет — simde_uint32x4_t lo = simde_vshrq_n_u32(simde_vshlq_n_u32(simde_vreinterpretq_u32_u16(a), 16), 16);
301         Объявляет — simde_uint32x4_t hi = simde_vshrq_n_u32(simde_vreinterpretq_u32_u16(a), 16);
302         Возвращает simde_vaddq_u32(lo, hi)
```

<a id="sym-2100336"></a>

## simde_vpaddlq_u32

Source/ThirdParty/simde/include/simde/arm/neon/paddl.h, строка 312 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vpaddlq_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 312–338

```
313 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
314   Возвращает vpaddlq_u32(a)
315   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
316     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
316     Записывает в one значение vec_splat_u32(1)
317     Возвращает vec_add( vec_mule(a, one), vec_mulo(a, one) )
322     Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
323       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
324       Объявляет — simde_uint64x2_private r_;
326       Записывает в r_.m128i значение _mm_add_epi64( _mm_srli_epi64(a_.m128i, 32), _mm_and_si128(a_.m128i, _mm_set1_epi64x(INT64_C(0x00000000ffffffff))) )
332       Возвращает simde_uint64x2_from_private(r_)
333       Ветка препроцессора — #else
334         Объявляет — simde_uint64x2_t lo = simde_vshrq_n_u64(simde_vshlq_n_u64(simde_vreinterpretq_u64_u32(a), 32), 32);
335         Объявляет — simde_uint64x2_t hi = simde_vshrq_n_u64(simde_vreinterpretq_u64_u32(a), 32);
336         Возвращает simde_vaddq_u64(lo, hi)
```

<a id="sym-2100337"></a>

## simde_vpmaxs_f32

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 42 · function

```
simde_vpmaxs_f32(simde_float32x2_t a)
```

AST · строки 42–49

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
44   Возвращает vpmaxs_f32(a)
45   Ветка препроцессора — #else
46     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
47     Возвращает (a_.values[0] > a_.values[1]) ? a_.values[0] : a_.values[1]
```

<a id="sym-2100338"></a>

## simde_vpmaxqd_f64

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vpmaxqd_f64(simde_float64x2_t a)
```

AST · строки 57–64

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
59   Возвращает vpmaxqd_f64(a)
60   Ветка препроцессора — #else
61     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
62     Возвращает (a_.values[0] > a_.values[1]) ? a_.values[0] : a_.values[1]
```

<a id="sym-2100339"></a>

## simde_vpmax_f32

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vpmax_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
74   Возвращает vpmax_f32(a, b)
75   Ветка препроцессора — #else
76     Возвращает simde_vmax_f32(simde_vuzp1_f32(a, b), simde_vuzp2_f32(a, b))
```

<a id="sym-2100340"></a>

## simde_vpmax_s8

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vpmax_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 86–92

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
88   Возвращает vpmax_s8(a, b)
89   Ветка препроцессора — #else
90     Возвращает simde_vmax_s8(simde_vuzp1_s8(a, b), simde_vuzp2_s8(a, b))
```

<a id="sym-2100341"></a>

## simde_vpmax_s16

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vpmax_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 100–106

```
101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
102   Возвращает vpmax_s16(a, b)
103   Ветка препроцессора — #else
104     Возвращает simde_vmax_s16(simde_vuzp1_s16(a, b), simde_vuzp2_s16(a, b))
```

<a id="sym-2100342"></a>

## simde_vpmax_s32

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vpmax_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 114–120

```
115 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
116   Возвращает vpmax_s32(a, b)
117   Ветка препроцессора — #else
118     Возвращает simde_vmax_s32(simde_vuzp1_s32(a, b), simde_vuzp2_s32(a, b))
```

<a id="sym-2100343"></a>

## simde_vpmax_u8

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vpmax_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 128–134

```
129 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
130   Возвращает vpmax_u8(a, b)
131   Ветка препроцессора — #else
132     Возвращает simde_vmax_u8(simde_vuzp1_u8(a, b), simde_vuzp2_u8(a, b))
```

<a id="sym-2100344"></a>

## simde_vpmax_u16

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vpmax_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 142–148

```
143 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
144   Возвращает vpmax_u16(a, b)
145   Ветка препроцессора — #else
146     Возвращает simde_vmax_u16(simde_vuzp1_u16(a, b), simde_vuzp2_u16(a, b))
```

<a id="sym-2100345"></a>

## simde_vpmax_u32

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 156 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vpmax_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 156–162

```
157 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
158   Возвращает vpmax_u32(a, b)
159   Ветка препроцессора — #else
160     Возвращает simde_vmax_u32(simde_vuzp1_u32(a, b), simde_vuzp2_u32(a, b))
```

<a id="sym-2100346"></a>

## simde_vpmaxq_f32

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 170 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vpmaxq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 170–176

```
171 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
172   Возвращает vpmaxq_f32(a, b)
173   Ветка препроцессора — #else
174     Возвращает simde_vmaxq_f32(simde_vuzp1q_f32(a, b), simde_vuzp2q_f32(a, b))
```

<a id="sym-2100347"></a>

## simde_vpmaxq_f64

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vpmaxq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 184–190

```
185 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
186   Возвращает vpmaxq_f64(a, b)
187   Ветка препроцессора — #else
188     Возвращает simde_vmaxq_f64(simde_vuzp1q_f64(a, b), simde_vuzp2q_f64(a, b))
```

<a id="sym-2100348"></a>

## simde_vpmaxq_s8

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vpmaxq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 198–204

```
199 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
200   Возвращает vpmaxq_s8(a, b)
201   Ветка препроцессора — #else
202     Возвращает simde_vmaxq_s8(simde_vuzp1q_s8(a, b), simde_vuzp2q_s8(a, b))
```

<a id="sym-2100349"></a>

## simde_vpmaxq_s16

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vpmaxq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 212–218

```
213 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
214   Возвращает vpmaxq_s16(a, b)
215   Ветка препроцессора — #else
216     Возвращает simde_vmaxq_s16(simde_vuzp1q_s16(a, b), simde_vuzp2q_s16(a, b))
```

<a id="sym-2100350"></a>

## simde_vpmaxq_s32

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 226 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vpmaxq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 226–232

```
227 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
228   Возвращает vpmaxq_s32(a, b)
229   Ветка препроцессора — #else
230     Возвращает simde_vmaxq_s32(simde_vuzp1q_s32(a, b), simde_vuzp2q_s32(a, b))
```

<a id="sym-2100351"></a>

## simde_vpmaxq_u8

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 240 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vpmaxq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 240–246

```
241 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
242   Возвращает vpmaxq_u8(a, b)
243   Ветка препроцессора — #else
244     Возвращает simde_vmaxq_u8(simde_vuzp1q_u8(a, b), simde_vuzp2q_u8(a, b))
```

<a id="sym-2100352"></a>

## simde_vpmaxq_u16

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 254 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vpmaxq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 254–260

```
255 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
256   Возвращает vpmaxq_u16(a, b)
257   Ветка препроцессора — #else
258     Возвращает simde_vmaxq_u16(simde_vuzp1q_u16(a, b), simde_vuzp2q_u16(a, b))
```

<a id="sym-2100353"></a>

## simde_vpmaxq_u32

Source/ThirdParty/simde/include/simde/arm/neon/pmax.h, строка 268 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vpmaxq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 268–274

```
269 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
270   Возвращает vpmaxq_u32(a, b)
271   Ветка препроцессора — #else
272     Возвращает simde_vmaxq_u32(simde_vuzp1q_u32(a, b), simde_vuzp2q_u32(a, b))
```

<a id="sym-2100354"></a>

## simde_vpmins_f32

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 41 · function

```
simde_vpmins_f32(simde_float32x2_t a)
```

AST · строки 41–48

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает vpmins_f32(a)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
46     Возвращает (a_.values[0] < a_.values[1]) ? a_.values[0] : a_.values[1]
```

<a id="sym-2100355"></a>

## simde_vpminqd_f64

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vpminqd_f64(simde_float64x2_t a)
```

AST · строки 56–63

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
58   Возвращает vpminqd_f64(a)
59   Ветка препроцессора — #else
60     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
61     Возвращает (a_.values[0] < a_.values[1]) ? a_.values[0] : a_.values[1]
```

<a id="sym-2100356"></a>

## simde_vpmin_f32

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vpmin_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 71–77

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
73   Возвращает vpmin_f32(a, b)
74   Ветка препроцессора — #else
75     Возвращает simde_vmin_f32(simde_vuzp1_f32(a, b), simde_vuzp2_f32(a, b))
```

<a id="sym-2100357"></a>

## simde_vpmin_s8

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vpmin_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 85–91

```
86 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
87   Возвращает vpmin_s8(a, b)
88   Ветка препроцессора — #else
89     Возвращает simde_vmin_s8(simde_vuzp1_s8(a, b), simde_vuzp2_s8(a, b))
```

<a id="sym-2100358"></a>

## simde_vpmin_s16

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vpmin_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 99–105

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
101   Возвращает vpmin_s16(a, b)
102   Ветка препроцессора — #else
103     Возвращает simde_vmin_s16(simde_vuzp1_s16(a, b), simde_vuzp2_s16(a, b))
```

<a id="sym-2100359"></a>

## simde_vpmin_s32

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vpmin_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 113–119

```
114 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
115   Возвращает vpmin_s32(a, b)
116   Ветка препроцессора — #else
117     Возвращает simde_vmin_s32(simde_vuzp1_s32(a, b), simde_vuzp2_s32(a, b))
```

<a id="sym-2100360"></a>

## simde_vpmin_u8

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vpmin_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 127–133

```
128 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
129   Возвращает vpmin_u8(a, b)
130   Ветка препроцессора — #else
131     Возвращает simde_vmin_u8(simde_vuzp1_u8(a, b), simde_vuzp2_u8(a, b))
```

<a id="sym-2100361"></a>

## simde_vpmin_u16

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vpmin_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 141–147

```
142 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
143   Возвращает vpmin_u16(a, b)
144   Ветка препроцессора — #else
145     Возвращает simde_vmin_u16(simde_vuzp1_u16(a, b), simde_vuzp2_u16(a, b))
```

<a id="sym-2100362"></a>

## simde_vpmin_u32

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vpmin_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 155–161

```
156 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
157   Возвращает vpmin_u32(a, b)
158   Ветка препроцессора — #else
159     Возвращает simde_vmin_u32(simde_vuzp1_u32(a, b), simde_vuzp2_u32(a, b))
```

<a id="sym-2100363"></a>

## simde_vpminq_f32

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 169 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vpminq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 169–188

```
170 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
171   Возвращает vpminq_f32(a, b)
172   Ветка препроцессора — #elif defined(SIMDE_X86_SSE3_NATIVE)
173     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
178     Ветка препроцессора — #if defined(SIMDE_X86_SSE3_NATIVE)
179       Объявляет — __m128 e = _mm_shuffle_ps(a_.m128, b_.m128, _MM_SHUFFLE(2, 0, 2, 0));
180       Объявляет — __m128 o = _mm_shuffle_ps(a_.m128, b_.m128, _MM_SHUFFLE(3, 1, 3, 1));
181       Записывает в r_.m128 значение _mm_min_ps(e, o)
184     Возвращает simde_float32x4_from_private(r_)
185     Ветка препроцессора — #else
186       Возвращает simde_vminq_f32(simde_vuzp1q_f32(a, b), simde_vuzp2q_f32(a, b))
```

<a id="sym-2100364"></a>

## simde_vpminq_f64

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vpminq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 196–215

```
197 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
198   Возвращает vpminq_f64(a, b)
199   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
200     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
205     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
206       Объявляет — __m128d e = _mm_unpacklo_pd(a_.m128d, b_.m128d);
207       Объявляет — __m128d o = _mm_unpackhi_pd(a_.m128d, b_.m128d);
208       Записывает в r_.m128d значение _mm_min_pd(e, o)
211     Возвращает simde_float64x2_from_private(r_)
212     Ветка препроцессора — #else
213       Возвращает simde_vminq_f64(simde_vuzp1q_f64(a, b), simde_vuzp2q_f64(a, b))
```

<a id="sym-2100365"></a>

## simde_vpminq_s8

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vpminq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 223–229

```
224 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
225   Возвращает vpminq_s8(a, b)
226   Ветка препроцессора — #else
227     Возвращает simde_vminq_s8(simde_vuzp1q_s8(a, b), simde_vuzp2q_s8(a, b))
```

<a id="sym-2100366"></a>

## simde_vpminq_s16

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vpminq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 237–243

```
238 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
239   Возвращает vpminq_s16(a, b)
240   Ветка препроцессора — #else
241     Возвращает simde_vminq_s16(simde_vuzp1q_s16(a, b), simde_vuzp2q_s16(a, b))
```

<a id="sym-2100367"></a>

## simde_vpminq_s32

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vpminq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 251–257

```
252 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
253   Возвращает vpminq_s32(a, b)
254   Ветка препроцессора — #else
255     Возвращает simde_vminq_s32(simde_vuzp1q_s32(a, b), simde_vuzp2q_s32(a, b))
```

<a id="sym-2100368"></a>

## simde_vpminq_u8

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 265 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vpminq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 265–271

```
266 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
267   Возвращает vpminq_u8(a, b)
268   Ветка препроцессора — #else
269     Возвращает simde_vminq_u8(simde_vuzp1q_u8(a, b), simde_vuzp2q_u8(a, b))
```

<a id="sym-2100369"></a>

## simde_vpminq_u16

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vpminq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 279–285

```
280 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
281   Возвращает vpminq_u16(a, b)
282   Ветка препроцессора — #else
283     Возвращает simde_vminq_u16(simde_vuzp1q_u16(a, b), simde_vuzp2q_u16(a, b))
```

<a id="sym-2100370"></a>

## simde_vpminq_u32

Source/ThirdParty/simde/include/simde/arm/neon/pmin.h, строка 293 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vpminq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 293–299

```
294 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
295   Возвращает vpminq_u32(a, b)
296   Ветка препроцессора — #else
297     Возвращает simde_vminq_u32(simde_vuzp1q_u32(a, b), simde_vuzp2q_u32(a, b))
```

<a id="sym-2100371"></a>

## simde_vqabsb_s8

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 46 · function

```
simde_vqabsb_s8(int8_t a)
```

AST · строки 46–52

```
47 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
48   Возвращает vqabsb_s8(a)
49   Ветка препроцессора — #else
50     Возвращает a == INT8_MIN ? INT8_MAX : (a < 0 ? -a : a)
```

<a id="sym-2100372"></a>

## simde_vqabsh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vqabsh_s16(int16_t a)
```

AST · строки 60–66

```
61 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
62   Возвращает vqabsh_s16(a)
63   Ветка препроцессора — #else
64     Возвращает a == INT16_MIN ? INT16_MAX : (a < 0 ? -a : a)
```

<a id="sym-2100373"></a>

## simde_vqabss_s32

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vqabss_s32(int32_t a)
```

AST · строки 74–80

```
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
76   Возвращает vqabss_s32(a)
77   Ветка препроцессора — #else
78     Возвращает a == INT32_MIN ? INT32_MAX : (a < 0 ? -a : a)
```

<a id="sym-2100374"></a>

## simde_vqabsd_s64

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vqabsd_s64(int64_t a)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
90   Возвращает vqabsd_s64(a)
91   Ветка препроцессора — #else
92     Возвращает a == INT64_MIN ? INT64_MAX : (a < 0 ? -a : a)
```

<a id="sym-2100375"></a>

## simde_vqabs_s8

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqabs_s8(simde_int8x8_t a)
```

AST · строки 102–109

```
103 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
104   Возвращает vqabs_s8(a)
105   Ветка препроцессора — #else
106     Объявляет — simde_int8x8_t tmp = simde_vabs_s8(a);
107     Возвращает simde_vadd_s8(tmp, simde_vshr_n_s8(tmp, 7))
```

<a id="sym-2100376"></a>

## simde_vqabs_s16

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqabs_s16(simde_int16x4_t a)
```

AST · строки 117–124

```
118 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
119   Возвращает vqabs_s16(a)
120   Ветка препроцессора — #else
121     Объявляет — simde_int16x4_t tmp = simde_vabs_s16(a);
122     Возвращает simde_vadd_s16(tmp, simde_vshr_n_s16(tmp, 15))
```

<a id="sym-2100377"></a>

## simde_vqabs_s32

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 132 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqabs_s32(simde_int32x2_t a)
```

AST · строки 132–139

```
133 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
134   Возвращает vqabs_s32(a)
135   Ветка препроцессора — #else
136     Объявляет — simde_int32x2_t tmp = simde_vabs_s32(a);
137     Возвращает simde_vadd_s32(tmp, simde_vshr_n_s32(tmp, 31))
```

<a id="sym-2100378"></a>

## simde_vqabs_s64

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 147 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vqabs_s64(simde_int64x1_t a)
```

AST · строки 147–154

```
148 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
149   Возвращает vqabs_s64(a)
150   Ветка препроцессора — #else
151     Объявляет — simde_int64x1_t tmp = simde_vabs_s64(a);
152     Возвращает simde_vadd_s64(tmp, simde_vshr_n_s64(tmp, 63))
```

<a id="sym-2100379"></a>

## simde_vqabsq_s8

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqabsq_s8(simde_int8x16_t a)
```

AST · строки 162–190

```
163 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
164   Возвращает vqabsq_s8(a)
165   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
166     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(simde_vabsq_s8(a));
170     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
171       Записывает в r_.m128i значение _mm_min_epu8(a_.m128i, _mm_set1_epi8(INT8_MAX))
172       Ветка препроцессора — #else
173         Записывает в r_.m128i значение _mm_add_epi8( a_.m128i, _mm_cmpgt_epi8(_mm_setzero_si128(), a_.m128i) )
180     Возвращает simde_int8x16_from_private(r_)
181     Ветка препроцессора — #else
182       Объявляет — simde_int8x16_t tmp = simde_vabsq_s8(a);
183       Возвращает simde_vbslq_s8( simde_vreinterpretq_u8_s8(simde_vshrq_n_s8(tmp, 7)), simde_vmvnq_s8(tmp), tmp )
```

<a id="sym-2100380"></a>

## simde_vqabsq_s16

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqabsq_s16(simde_int16x8_t a)
```

AST · строки 198–226

```
199 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
200   Возвращает vqabsq_s16(a)
201   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
202     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(simde_vabsq_s16(a));
206     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
207       Записывает в r_.m128i значение _mm_min_epu16(a_.m128i, _mm_set1_epi16(INT16_MAX))
208       Ветка препроцессора — #else
209         Записывает в r_.m128i значение _mm_add_epi16( a_.m128i, _mm_srai_epi16(a_.m128i, 15) )
216     Возвращает simde_int16x8_from_private(r_)
217     Ветка препроцессора — #else
218       Объявляет — simde_int16x8_t tmp = simde_vabsq_s16(a);
219       Возвращает simde_vbslq_s16( simde_vreinterpretq_u16_s16(simde_vshrq_n_s16(tmp, 15)), simde_vmvnq_s16(tmp), tmp )
```

<a id="sym-2100381"></a>

## simde_vqabsq_s32

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqabsq_s32(simde_int32x4_t a)
```

AST · строки 234–262

```
235 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
236   Возвращает vqabsq_s32(a)
237   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
238     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(simde_vabsq_s32(a));
242     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
243       Записывает в r_.m128i значение _mm_min_epu32(a_.m128i, _mm_set1_epi32(INT32_MAX))
244       Ветка препроцессора — #else
245         Записывает в r_.m128i значение _mm_add_epi32( a_.m128i, _mm_srai_epi32(a_.m128i, 31) )
252     Возвращает simde_int32x4_from_private(r_)
253     Ветка препроцессора — #else
254       Объявляет — simde_int32x4_t tmp = simde_vabsq_s32(a);
255       Возвращает simde_vbslq_s32( simde_vreinterpretq_u32_s32(simde_vshrq_n_s32(tmp, 31)), simde_vmvnq_s32(tmp), tmp )
```

<a id="sym-2100382"></a>

## simde_vqabsq_s64

Source/ThirdParty/simde/include/simde/arm/neon/qabs.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vqabsq_s64(simde_int64x2_t a)
```

AST · строки 270–305

```
271 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
272   Возвращает vqabsq_s64(a)
273   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
274     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(simde_vabsq_s64(a));
278     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
279       Записывает в r_.m128i значение _mm_add_epi64( a_.m128i, _mm_cmpgt_epi64(_mm_setzero_si128(), a_.m128i) )
284       Ветка препроцессора — #else
285         Записывает в r_.m128i значение _mm_add_epi64( a_.m128i, _mm_shuffle_epi32( _mm_srai_epi32(a_.m128i, 31), _MM_SHUFFLE(3, 3, 1, 1) ) )
295     Возвращает simde_int64x2_from_private(r_)
296     Ветка препроцессора — #else
297       Объявляет — simde_int64x2_t tmp = simde_vabsq_s64(a);
298       Возвращает simde_vbslq_s64( simde_vreinterpretq_u64_s64(simde_vshrq_n_s64(tmp, 63)), simde_vreinterpretq_s64_s32(simde_vmvnq_s32(simde_vreinterpretq_s32_s64(tmp))), tmp )
```

<a id="sym-2100383"></a>

## simde_vqaddb_s8

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 47 · function

```
simde_vqaddb_s8(int8_t a,int8_t b)
```

Возвращает результат simde_math_adds_i8 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает simde_math_adds_i8(a, b)
```

<a id="sym-2100384"></a>

## simde_vqaddh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vqaddh_s16(int16_t a,int16_t b)
```

Возвращает результат simde_math_adds_i16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает simde_math_adds_i16(a, b)
```

<a id="sym-2100385"></a>

## simde_vqadds_s32

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vqadds_s32(int32_t a,int32_t b)
```

Возвращает результат simde_math_adds_i32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает simde_math_adds_i32(a, b)
```

<a id="sym-2100386"></a>

## simde_vqaddd_s64

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vqaddd_s64(int64_t a,int64_t b)
```

Возвращает результат simde_math_adds_i64 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает simde_math_adds_i64(a, b)
```

<a id="sym-2100387"></a>

## simde_vqaddb_u8

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vqaddb_u8(uint8_t a,uint8_t b)
```

Возвращает результат simde_math_adds_u8 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает simde_math_adds_u8(a, b)
```

<a id="sym-2100388"></a>

## simde_vqaddh_u16

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vqaddh_u16(uint16_t a,uint16_t b)
```

Возвращает результат simde_math_adds_u16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает simde_math_adds_u16(a, b)
```

<a id="sym-2100389"></a>

## simde_vqadds_u32

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vqadds_u32(uint32_t a,uint32_t b)
```

Возвращает результат simde_math_adds_u32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает simde_math_adds_u32(a, b)
```

<a id="sym-2100390"></a>

## simde_vqaddd_u64

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vqaddd_u64(uint64_t a,uint64_t b)
```

Возвращает результат simde_math_adds_u64 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает simde_math_adds_u64(a, b)
```

<a id="sym-2100391"></a>

## simde_vqadd_s8

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqadd_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 127–156

```
128 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
129   Возвращает vqadd_s8(a, b)
130   Ветка препроцессора — #else
131     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
136     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
137       Записывает в r_.m64 значение _mm_adds_pi8(a_.m64, b_.m64)
138       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
139         Объявляет — uint8_t au SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
140         Объявляет — uint8_t bu SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
141         Объявляет — uint8_t ru SIMDE_VECTOR(8) = au + bu;
143         Записывает в au значение (au >> 7) + INT8_MAX
145         Объявляет — uint8_t m SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
146         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
147         Ветка препроцессора — #else
148           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
149           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
149           Фрагмент с неоднозначным синтаксисом — i++)
150           Записывает в r_.values[i] значение simde_vqaddb_s8(a_.values[i], b_.values[i])
154     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100392"></a>

## simde_vqadd_s16

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqadd_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 164–193

```
165 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
166   Возвращает vqadd_s16(a, b)
167   Ветка препроцессора — #else
168     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
173     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
174       Записывает в r_.m64 значение _mm_adds_pi16(a_.m64, b_.m64)
175       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
176         Объявляет — uint16_t au SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
177         Объявляет — uint16_t bu SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
178         Объявляет — uint16_t ru SIMDE_VECTOR(8) = au + bu;
180         Записывает в au значение (au >> 15) + INT16_MAX
182         Объявляет — uint16_t m SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
183         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
184         Ветка препроцессора — #else
185           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
186           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
186           Фрагмент с неоднозначным синтаксисом — i++)
187           Записывает в r_.values[i] значение simde_vqaddh_s16(a_.values[i], b_.values[i])
191     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100393"></a>

## simde_vqadd_s32

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqadd_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 201–228

```
202 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
203   Возвращает vqadd_s32(a, b)
204   Ветка препроцессора — #else
205     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
210     Ветка препроцессора — #if defined(SIMDE_VECTOR_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
211       Объявляет — uint32_t au SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
212       Объявляет — uint32_t bu SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
213       Объявляет — uint32_t ru SIMDE_VECTOR(8) = au + bu;
215       Записывает в au значение (au >> 31) + INT32_MAX
217       Объявляет — uint32_t m SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
218       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
219       Ветка препроцессора — #else
220         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
221         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
221         Фрагмент с неоднозначным синтаксисом — i++)
222         Записывает в r_.values[i] значение simde_vqadds_s32(a_.values[i], b_.values[i])
226     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100394"></a>

## simde_vqadd_s64

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vqadd_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 236–263

```
237 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
238   Возвращает vqadd_s64(a, b)
239   Ветка препроцессора — #else
240     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
245     Ветка препроцессора — #if defined(SIMDE_VECTOR_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
246       Объявляет — uint64_t au SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
247       Объявляет — uint64_t bu SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
248       Объявляет — uint64_t ru SIMDE_VECTOR(8) = au + bu;
250       Записывает в au значение (au >> 63) + INT64_MAX
252       Объявляет — uint64_t m SIMDE_VECTOR(8) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
253       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
254       Ветка препроцессора — #else
255         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
256         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
256         Фрагмент с неоднозначным синтаксисом — i++)
257         Записывает в r_.values[i] значение simde_vqaddd_s64(a_.values[i], b_.values[i])
261     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100395"></a>

## simde_vqadd_u8

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqadd_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 271–294

```
272 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
273   Возвращает vqadd_u8(a, b)
274   Ветка препроцессора — #else
275     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
280     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
281       Записывает в r_.m64 значение _mm_adds_pu8(a_.m64, b_.m64)
282       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT) && !defined(SIMDE_BUG_GCC_100762)
283         Записывает в r_.values значение a_.values + b_.values
284         Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
285         Ветка препроцессора — #else
286           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
287           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
287           Фрагмент с неоднозначным синтаксисом — i++)
288           Записывает в r_.values[i] значение simde_vqaddb_u8(a_.values[i], b_.values[i])
292     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100396"></a>

## simde_vqadd_u16

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vqadd_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 302–325

```
303 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
304   Возвращает vqadd_u16(a, b)
305   Ветка препроцессора — #else
306     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
311     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
312       Записывает в r_.m64 значение _mm_adds_pu16(a_.m64, b_.m64)
313       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT) && !defined(SIMDE_BUG_GCC_100762)
314         Записывает в r_.values значение a_.values + b_.values
315         Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
316         Ветка препроцессора — #else
317           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
318           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
318           Фрагмент с неоднозначным синтаксисом — i++)
319           Записывает в r_.values[i] значение simde_vqaddh_u16(a_.values[i], b_.values[i])
323     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100397"></a>

## simde_vqadd_u32

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 333 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vqadd_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 333–354

```
334 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
335   Возвращает vqadd_u32(a, b)
336   Ветка препроцессора — #else
337     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
342     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && !defined(SIMDE_BUG_GCC_100762)
343       Записывает в r_.values значение a_.values + b_.values
344       Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
345       Ветка препроцессора — #else
346         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
347         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
347         Фрагмент с неоднозначным синтаксисом — i++)
348         Записывает в r_.values[i] значение simde_vqadds_u32(a_.values[i], b_.values[i])
352     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100398"></a>

## simde_vqadd_u64

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 362 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vqadd_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 362–383

```
363 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
364   Возвращает vqadd_u64(a, b)
365   Ветка препроцессора — #else
366     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
371     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT)
372       Записывает в r_.values значение a_.values + b_.values
373       Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
374       Ветка препроцессора — #else
375         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
376         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
376         Фрагмент с неоднозначным синтаксисом — i++)
377         Записывает в r_.values[i] значение simde_vqaddd_u64(a_.values[i], b_.values[i])
381     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100399"></a>

## simde_vqaddq_s8

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqaddq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 391–424

```
392 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
393   Возвращает vqaddq_s8(a, b)
394   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6)
395     Возвращает vec_adds(a, b)
396     Ветка препроцессора — #else
397       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
402       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
403         Записывает в r_.v128 значение wasm_i8x16_add_sat(a_.v128, b_.v128)
404         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
405           Записывает в r_.m128i значение _mm_adds_epi8(a_.m128i, b_.m128i)
406           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR)
407             Объявляет — uint8_t au SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
408             Объявляет — uint8_t bu SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
409             Объявляет — uint8_t ru SIMDE_VECTOR(16) = au + bu;
411             Записывает в au значение (au >> 7) + INT8_MAX
413             Объявляет — uint8_t m SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
414             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
415             Ветка препроцессора — #else
416               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
417               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
417               Фрагмент с неоднозначным синтаксисом — i++)
418               Записывает в r_.values[i] значение simde_vqaddb_s8(a_.values[i], b_.values[i])
422       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100400"></a>

## simde_vqaddq_s16

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 432 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqaddq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 432–465

```
433 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
434   Возвращает vqaddq_s16(a, b)
435   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6)
436     Возвращает vec_adds(a, b)
437     Ветка препроцессора — #else
438       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
443       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
444         Записывает в r_.v128 значение wasm_i16x8_add_sat(a_.v128, b_.v128)
445         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
446           Записывает в r_.m128i значение _mm_adds_epi16(a_.m128i, b_.m128i)
447           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR)
448             Объявляет — uint16_t au SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
449             Объявляет — uint16_t bu SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
450             Объявляет — uint16_t ru SIMDE_VECTOR(16) = au + bu;
452             Записывает в au значение (au >> 15) + INT16_MAX
454             Объявляет — uint16_t m SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
455             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
456             Ветка препроцессора — #else
457               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
458               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
458               Фрагмент с неоднозначным синтаксисом — i++)
459               Записывает в r_.values[i] значение simde_vqaddh_s16(a_.values[i], b_.values[i])
463       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100401"></a>

## simde_vqaddq_s32

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 473 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqaddq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 473–542

```
474 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
475   Возвращает vqaddq_s32(a, b)
476   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6)
477     Возвращает vec_adds(a, b)
478     Ветка препроцессора — #else
479       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
484       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
486         Объявляет — const __m128i int_max = _mm_set1_epi32(INT32_MAX);
489         Объявляет — const __m128i sum = _mm_add_epi32(a_.m128i, b_.m128i);
492         Объявляет — const __m128i sign_bit = _mm_srli_epi32(a_.m128i, 31);
494         Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
495           Объявляет — const __m128i overflow = _mm_ternarylogic_epi32(a_.m128i, b_.m128i, sum, 0x42);
496           Ветка препроцессора — #else
497             Объявляет — const __m128i sign_xor = _mm_xor_si128(a_.m128i, b_.m128i);
498             Объявляет — const __m128i overflow = _mm_andnot_si128(sign_xor, _mm_xor_si128(a_.m128i, sum));
501         Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
502           Записывает в r_.m128i значение _mm_mask_add_epi32(sum, _mm_movepi32_mask(overflow), int_max, sign_bit)
503           Ветка препроцессора — #else
504             Объявляет — const __m128i saturated = _mm_add_epi32(int_max, sign_bit);
506             Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
507               Записывает в r_.m128i значение _mm_castps_si128( _mm_blendv_ps( _mm_castsi128_ps(sum), _mm_castsi128_ps(saturated), _mm_castsi128_ps(overflow) ) )
515               Ветка препроцессора — #else
516                 Объявляет — const __m128i overflow_mask = _mm_srai_epi32(overflow, 31);
517                 Записывает в r_.m128i значение _mm_or_si128( _mm_and_si128(overflow_mask, saturated), _mm_andnot_si128(overflow_mask, sum) )
524         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR)
525           Объявляет — uint32_t au SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
526           Объявляет — uint32_t bu SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
527           Объявляет — uint32_t ru SIMDE_VECTOR(16) = au + bu;
529           Записывает в au значение (au >> 31) + INT32_MAX
531           Объявляет — uint32_t m SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
532           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
533           Ветка препроцессора — #else
534             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
535             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
535             Фрагмент с неоднозначным синтаксисом — i++)
536             Записывает в r_.values[i] значение simde_vqadds_s32(a_.values[i], b_.values[i])
540       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100402"></a>

## simde_vqaddq_s64

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 550 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vqaddq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 550–608

```
551 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
552   Возвращает vqaddq_s64(a, b)
553   Ветка препроцессора — #else
554     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
559     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
561       Объявляет — const __m128i int_max = _mm_set1_epi64x(INT64_MAX);
564       Объявляет — const __m128i sum = _mm_add_epi64(a_.m128i, b_.m128i);
567       Объявляет — const __m128i sign_bit = _mm_srli_epi64(a_.m128i, 63);
569       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
570         Объявляет — const __m128i overflow = _mm_ternarylogic_epi64(a_.m128i, b_.m128i, sum, 0x42);
571         Ветка препроцессора — #else
572           Объявляет — const __m128i sign_xor = _mm_xor_si128(a_.m128i, b_.m128i);
573           Объявляет — const __m128i overflow = _mm_andnot_si128(sign_xor, _mm_xor_si128(a_.m128i, sum));
576       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
577         Записывает в r_.m128i значение _mm_mask_add_epi64(sum, _mm_movepi64_mask(overflow), int_max, sign_bit)
578         Ветка препроцессора — #else
579           Объявляет — const __m128i saturated = _mm_add_epi64(int_max, sign_bit);
581           Записывает в r_.m128i значение _mm_castpd_si128( _mm_blendv_pd( _mm_castsi128_pd(sum), _mm_castsi128_pd(saturated), _mm_castsi128_pd(overflow) ) )
590       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR)
591         Объявляет — uint64_t au SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.values);
592         Объявляет — uint64_t bu SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.values);
593         Объявляет — uint64_t ru SIMDE_VECTOR(16) = au + bu;
595         Записывает в au значение (au >> 63) + INT64_MAX
597         Объявляет — uint64_t m SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au ^ bu) | ~(bu ^ ru)) < 0);
598         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (au & ~m) | (ru & m))
599         Ветка препроцессора — #else
600           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
601           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
601           Фрагмент с неоднозначным синтаксисом — i++)
602           Записывает в r_.values[i] значение simde_vqaddd_s64(a_.values[i], b_.values[i])
606     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100403"></a>

## simde_vqaddq_u8

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 616 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqaddq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 616–643

```
617 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
618   Возвращает vqaddq_u8(a, b)
619   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6)
620     Возвращает vec_adds(a, b)
621     Ветка препроцессора — #else
622       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
627       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
628         Записывает в r_.v128 значение wasm_u8x16_add_sat(a_.v128, b_.v128)
629         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
630           Записывает в r_.m128i значение _mm_adds_epu8(a_.m128i, b_.m128i)
631           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT)
632             Записывает в r_.values значение a_.values + b_.values
633             Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
634             Ветка препроцессора — #else
635               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
636               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
636               Фрагмент с неоднозначным синтаксисом — i++)
637               Записывает в r_.values[i] значение simde_vqaddb_u8(a_.values[i], b_.values[i])
641       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100404"></a>

## simde_vqaddq_u16

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 651 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vqaddq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 651–678

```
652 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
653   Возвращает vqaddq_u16(a, b)
654   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6)
655     Возвращает vec_adds(a, b)
656     Ветка препроцессора — #else
657       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
662       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
663         Записывает в r_.v128 значение wasm_u16x8_add_sat(a_.v128, b_.v128)
664         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
665           Записывает в r_.m128i значение _mm_adds_epu16(a_.m128i, b_.m128i)
666           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT)
667             Записывает в r_.values значение a_.values + b_.values
668             Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
669             Ветка препроцессора — #else
670               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
671               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
671               Фрагмент с неоднозначным синтаксисом — i++)
672               Записывает в r_.values[i] значение simde_vqaddh_u16(a_.values[i], b_.values[i])
676       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100405"></a>

## simde_vqaddq_u32

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 686 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vqaddq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 686–728

```
687 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
688   Возвращает vqaddq_u32(a, b)
689   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6)
690     Возвращает vec_adds(a, b)
691     Ветка препроцессора — #else
692       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
697       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
698         Ветка препроцессора — #if defined(__AVX512VL__)
699           Объявляет — __m128i notb = _mm_ternarylogic_epi32(b_.m128i, b_.m128i, b_.m128i, 0x0f);
700           Ветка препроцессора — #else
701             Объявляет — __m128i notb = _mm_xor_si128(b_.m128i, _mm_set1_epi32(~INT32_C(0)));
703         Записывает в r_.m128i значение _mm_add_epi32( b_.m128i, _mm_min_epu32( a_.m128i, notb ) )
711         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
712           Объявляет — const __m128i sum = _mm_add_epi32(a_.m128i, b_.m128i);
713           Объявляет — const __m128i i32min = _mm_set1_epi32(INT32_MIN);
714           Записывает в a_.m128i значение _mm_xor_si128(a_.m128i, i32min)
715           Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi32(a_.m128i, _mm_xor_si128(i32min, sum)), sum)
716           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT)
717             Записывает в r_.values значение a_.values + b_.values
718             Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
719             Ветка препроцессора — #else
720               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
721               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
721               Фрагмент с неоднозначным синтаксисом — i++)
722               Записывает в r_.values[i] значение simde_vqadds_u32(a_.values[i], b_.values[i])
726       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100406"></a>

## simde_vqaddq_u64

Source/ThirdParty/simde/include/simde/arm/neon/qadd.h, строка 736 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vqaddq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 736–757

```
737 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
738   Возвращает vqaddq_u64(a, b)
739   Ветка препроцессора — #else
740     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
745     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT)
746       Записывает в r_.values значение a_.values + b_.values
747       Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values < a_.values)
748       Ветка препроцессора — #else
749         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
750         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
750         Фрагмент с неоднозначным синтаксисом — i++)
751         Записывает в r_.values[i] значение simde_vqaddd_u64(a_.values[i], b_.values[i])
755     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100407"></a>

## simde_vqdmulhs_s32

Source/ThirdParty/simde/include/simde/arm/neon/qdmulh.h, строка 45 · function

```
simde_vqdmulhs_s32(int32_t a,int32_t b)
```

AST с фрагментами · строки 45–52

```
46 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
47   Возвращает vqdmulhs_s32(a, b)
48   Ветка препроцессора — #else
49     Объявляет — int64_t tmp = simde_vqdmulls_s32(a, b);
50     Возвращает HEDLEY_STATIC_CAST(int32_t, tmp >> 32)
```

<a id="sym-2100408"></a>

## simde_vqdmulh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qdmulh.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqdmulh_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 60–86

```
61 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
62   Возвращает vqdmulh_s16(a, b)
63   Ветка препроцессора — #else
64     Объявляет — simde_int16x4_private r_;
66     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && !(HEDLEY_GCC_VERSION_CHECK(12,1,0) && defined(SIMDE_ARCH_ZARCH))
67       Объявляет — simde_int16x8_private tmp_ = simde_int16x8_to_private( simde_vreinterpretq_s16_s32( simde_vqdmull_s16(a, b) ) );
74       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7)
75       Ветка препроцессора — #else
76         Объявляет — simde_int32x4_private tmp = simde_int32x4_to_private(simde_vqdmull_s16(a, b));
78         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
79         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
79         Фрагмент с неоднозначным синтаксисом — i++)
80         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, tmp.values[i] >> 16)
84     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100409"></a>

## simde_vqdmulh_s32

Source/ThirdParty/simde/include/simde/arm/neon/qdmulh.h, строка 94 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqdmulh_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 94–121

```
95 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
96   Возвращает vqdmulh_s32(a, b)
97   Ветка препроцессора — #else
98     Объявляет — simde_int32x2_private r_;
100     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && !(HEDLEY_GCC_VERSION_CHECK(12,1,0) && defined(SIMDE_ARCH_ZARCH))
101       Объявляет — simde_int32x4_private tmp_ = simde_int32x4_to_private( simde_vreinterpretq_s32_s64( simde_vqdmull_s32(a, b) ) );
108       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3)
109       Ветка препроцессора — #else
110         Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
111         Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
113         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114         Фрагмент с неоднозначным синтаксисом — i++)
115         Записывает в r_.values[i] значение simde_vqdmulhs_s32(a_.values[i], b_.values[i])
119     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100410"></a>

## simde_vqdmulhq_s16

Source/ThirdParty/simde/include/simde/arm/neon/qdmulh.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqdmulhq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 129–136

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vqdmulhq_s16(a, b)
132   Ветка препроцессора — #else
133     Возвращает simde_vcombine_s16(simde_vqdmulh_s16(simde_vget_low_s16(a), simde_vget_low_s16(b)), simde_vqdmulh_s16(simde_vget_high_s16(a), simde_vget_high_s16(b)))
```

<a id="sym-2100411"></a>

## simde_vqdmulhq_s32

Source/ThirdParty/simde/include/simde/arm/neon/qdmulh.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqdmulhq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 144–151

```
145 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
146   Возвращает vqdmulhq_s32(a, b)
147   Ветка препроцессора — #else
148     Возвращает simde_vcombine_s32(simde_vqdmulh_s32(simde_vget_low_s32(a), simde_vget_low_s32(b)), simde_vqdmulh_s32(simde_vget_high_s32(a), simde_vget_high_s32(b)))
```

<a id="sym-2100412"></a>

## simde_vqdmullh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qdmull.h, строка 46 · function

```
simde_vqdmullh_s16(int16_t a,int16_t b)
```

AST с фрагментами · строки 46–53

```
47 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
48   Возвращает vqdmullh_s16(a, b)
49   Ветка препроцессора — #else
50     Объявляет — int32_t mul = (HEDLEY_STATIC_CAST(int32_t, a) * HEDLEY_STATIC_CAST(int32_t, b));
51     Возвращает (simde_math_labs(mul) & (1 << 30)) ? ((mul < 0) ? INT32_MIN : INT32_MAX) : mul << 1
```

<a id="sym-2100413"></a>

## simde_vqdmulls_s32

Source/ThirdParty/simde/include/simde/arm/neon/qdmull.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vqdmulls_s32(int32_t a,int32_t b)
```

AST с фрагментами · строки 61–68

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
63   Возвращает vqdmulls_s32(a, b)
64   Ветка препроцессора — #else
65     Объявляет — int64_t mul = (HEDLEY_STATIC_CAST(int64_t, a) * HEDLEY_STATIC_CAST(int64_t, b));
66     Возвращает ((a > 0 ? a : -a) & (HEDLEY_STATIC_CAST(int64_t, 1) << 62)) ? ((mul < 0) ? INT64_MIN : INT64_MAX) : mul << 1
```

<a id="sym-2100414"></a>

## simde_vqdmull_s16

Source/ThirdParty/simde/include/simde/arm/neon/qdmull.h, строка 76 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqdmull_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 76–107

```
77 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
78   Возвращает vqdmull_s16(a, b)
79   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
80     Объявляет — simde_int32x4_private r_;
81     Объявляет — simde_int16x8_private v_ = simde_int16x8_to_private(simde_vcombine_s16(a, b));
83     Объявляет — const v128_t lo = wasm_i32x4_extend_low_i16x8(v_.v128);
84     Объявляет — const v128_t hi = wasm_i32x4_extend_high_i16x8(v_.v128);
86     Объявляет — const v128_t product = wasm_i32x4_mul(lo, hi);
87     Объявляет — const v128_t uflow = wasm_i32x4_lt(product, wasm_i32x4_splat(-INT32_C(0x40000000)));
88     Объявляет — const v128_t oflow = wasm_i32x4_gt(product, wasm_i32x4_splat( INT32_C(0x3FFFFFFF)));
89     Записывает в r_.v128 значение wasm_i32x4_shl(product, 1)
90     Записывает в r_.v128 значение wasm_v128_bitselect(wasm_i32x4_splat(INT32_MIN), r_.v128, uflow)
91     Записывает в r_.v128 значение wasm_v128_bitselect(wasm_i32x4_splat(INT32_MAX), r_.v128, oflow)
93     Возвращает simde_int32x4_from_private(r_)
94     Ветка препроцессора — #else
95       Объявляет — simde_int32x4_private r_;
96       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
100       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
101       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
101       Фрагмент с неоднозначным синтаксисом — i++)
102       Записывает в r_.values[i] значение simde_vqdmullh_s16(a_.values[i], b_.values[i])
105       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100415"></a>

## simde_vqdmull_s32

Source/ThirdParty/simde/include/simde/arm/neon/qdmull.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vqdmull_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 115–146

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
117   Возвращает vqdmull_s32(a, b)
118   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
119     Объявляет — simde_int64x2_private r_;
120     Объявляет — simde_int32x4_private v_ = simde_int32x4_to_private(simde_vcombine_s32(a, b));
122     Объявляет — const v128_t lo = wasm_i64x2_extend_low_i32x4(v_.v128);
123     Объявляет — const v128_t hi = wasm_i64x2_extend_high_i32x4(v_.v128);
125     Объявляет — const v128_t product = wasm_i64x2_mul(lo, hi);
126     Объявляет — const v128_t uflow = wasm_i64x2_lt(product, wasm_i64x2_splat(-INT64_C(0x4000000000000000)));
127     Объявляет — const v128_t oflow = wasm_i64x2_gt(product, wasm_i64x2_splat( INT64_C(0x3FFFFFFFFFFFFFFF)));
128     Записывает в r_.v128 значение wasm_i64x2_shl(product, 1)
129     Записывает в r_.v128 значение wasm_v128_bitselect(wasm_i64x2_splat(INT64_MIN), r_.v128, uflow)
130     Записывает в r_.v128 значение wasm_v128_bitselect(wasm_i64x2_splat(INT64_MAX), r_.v128, oflow)
132     Возвращает simde_int64x2_from_private(r_)
133     Ветка препроцессора — #else
134       Объявляет — simde_int64x2_private r_;
135       Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
139       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
140       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
140       Фрагмент с неоднозначным синтаксисом — i++)
141       Записывает в r_.values[i] значение simde_vqdmulls_s32(a_.values[i], b_.values[i])
144       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100416"></a>

## simde_vqmovnh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 43 · function

```
simde_vqmovnh_s16(int16_t a)
```

AST с фрагментами · строки 43–49

```
44 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
45   Возвращает vqmovnh_s16(a)
46   Ветка препроцессора — #else
47     Возвращает (a > INT8_MAX) ? INT8_MAX : ((a < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, a))
```

<a id="sym-2100417"></a>

## simde_vqmovns_s32

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vqmovns_s32(int32_t a)
```

AST с фрагментами · строки 57–63

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
59   Возвращает vqmovns_s32(a)
60   Ветка препроцессора — #else
61     Возвращает (a > INT16_MAX) ? INT16_MAX : ((a < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, a))
```

<a id="sym-2100418"></a>

## simde_vqmovnd_s64

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vqmovnd_s64(int64_t a)
```

AST с фрагментами · строки 71–77

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Возвращает vqmovnd_s64(a)
74   Ветка препроцессора — #else
75     Возвращает (a > INT32_MAX) ? INT32_MAX : ((a < INT32_MIN) ? INT32_MIN : HEDLEY_STATIC_CAST(int32_t, a))
```

<a id="sym-2100419"></a>

## simde_vqmovnh_u16

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vqmovnh_u16(uint16_t a)
```

AST с фрагментами · строки 85–91

```
86 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
87   Возвращает vqmovnh_u16(a)
88   Ветка препроцессора — #else
89     Возвращает (a > UINT8_MAX) ? UINT8_MAX : HEDLEY_STATIC_CAST(uint8_t, a)
```

<a id="sym-2100420"></a>

## simde_vqmovns_u32

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vqmovns_u32(uint32_t a)
```

AST с фрагментами · строки 99–105

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
101   Возвращает vqmovns_u32(a)
102   Ветка препроцессора — #else
103     Возвращает (a > UINT16_MAX) ? UINT16_MAX : HEDLEY_STATIC_CAST(uint16_t, a)
```

<a id="sym-2100421"></a>

## simde_vqmovnd_u64

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vqmovnd_u64(uint64_t a)
```

AST с фрагментами · строки 114–120

```
115 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
116   Возвращает vqmovnd_u64(a)
117   Ветка препроцессора — #else
118     Возвращает (a > UINT32_MAX) ? UINT32_MAX : HEDLEY_STATIC_CAST(uint32_t, a)
```

<a id="sym-2100422"></a>

## simde_vqmovn_s16

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqmovn_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 128–144

```
129 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
130   Возвращает vqmovn_s16(a)
131   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
132     Возвращает simde_vmovn_s16(simde_vmaxq_s16(simde_vdupq_n_s16(INT8_MIN), simde_vminq_s16(simde_vdupq_n_s16(INT8_MAX), a)))
133     Ветка препроцессора — #else
134       Объявляет — simde_int8x8_private r_;
135       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
137       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
138       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
138       Фрагмент с неоднозначным синтаксисом — i++)
139       Записывает в r_.values[i] значение simde_vqmovnh_s16(a_.values[i])
142       Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100423"></a>

## simde_vqmovn_s32

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqmovn_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 152–168

```
153 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
154   Возвращает vqmovn_s32(a)
155   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
156     Возвращает simde_vmovn_s32(simde_vmaxq_s32(simde_vdupq_n_s32(INT16_MIN), simde_vminq_s32(simde_vdupq_n_s32(INT16_MAX), a)))
157     Ветка препроцессора — #else
158       Объявляет — simde_int16x4_private r_;
159       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
161       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
162       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
162       Фрагмент с неоднозначным синтаксисом — i++)
163       Записывает в r_.values[i] значение simde_vqmovns_s32(a_.values[i])
166       Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100424"></a>

## simde_vqmovn_s64

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 176 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqmovn_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 176–192

```
177 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
178   Возвращает vqmovn_s64(a)
179   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
180     Возвращает simde_vmovn_s64(simde_x_vmaxq_s64(simde_vdupq_n_s64(INT32_MIN), simde_x_vminq_s64(simde_vdupq_n_s64(INT32_MAX), a)))
181     Ветка препроцессора — #else
182       Объявляет — simde_int32x2_private r_;
183       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
185       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
186       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
186       Фрагмент с неоднозначным синтаксисом — i++)
187       Записывает в r_.values[i] значение simde_vqmovnd_s64(a_.values[i])
190       Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100425"></a>

## simde_vqmovn_u16

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 200 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqmovn_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 200–216

```
201 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
202   Возвращает vqmovn_u16(a)
203   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
204     Возвращает simde_vmovn_u16(simde_vminq_u16(a, simde_vdupq_n_u16(UINT8_MAX)))
205     Ветка препроцессора — #else
206       Объявляет — simde_uint8x8_private r_;
207       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
209       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
210       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
210       Фрагмент с неоднозначным синтаксисом — i++)
211       Записывает в r_.values[i] значение simde_vqmovnh_u16(a_.values[i])
214       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100426"></a>

## simde_vqmovn_u32

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vqmovn_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 224–240

```
225 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
226   Возвращает vqmovn_u32(a)
227   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
228     Возвращает simde_vmovn_u32(simde_vminq_u32(a, simde_vdupq_n_u32(UINT16_MAX)))
229     Ветка препроцессора — #else
230       Объявляет — simde_uint16x4_private r_;
231       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
233       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
234       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
234       Фрагмент с неоднозначным синтаксисом — i++)
235       Записывает в r_.values[i] значение simde_vqmovns_u32(a_.values[i])
238       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100427"></a>

## simde_vqmovn_u64

Source/ThirdParty/simde/include/simde/arm/neon/qmovn.h, строка 248 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vqmovn_u64(simde_uint64x2_t a)
```

AST с фрагментами · строки 248–264

```
249 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
250   Возвращает vqmovn_u64(a)
251   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
252     Возвращает simde_vmovn_u64(simde_x_vminq_u64(a, simde_vdupq_n_u64(UINT32_MAX)))
253     Ветка препроцессора — #else
254       Объявляет — simde_uint32x2_private r_;
255       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
257       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
258       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
258       Фрагмент с неоднозначным синтаксисом — i++)
259       Записывает в r_.values[i] значение simde_vqmovnd_u64(a_.values[i])
262       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100428"></a>

## simde_vqmovn_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/qmovn_high.h, строка 42 · function

```
simde_vqmovn_high_s16(simde_int8x8_t r,simde_int16x8_t a)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
44   Возвращает vqmovn_high_s16(r, a)
45   Ветка препроцессора — #else
46     Возвращает simde_vcombine_s8(r, simde_vqmovn_s16(a))
```

<a id="sym-2100429"></a>

## simde_vqmovn_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/qmovn_high.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqmovn_high_s32(simde_int16x4_t r,simde_int32x4_t a)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
58   Возвращает vqmovn_high_s32(r, a)
59   Ветка препроцессора — #else
60     Возвращает simde_vcombine_s16(r, simde_vqmovn_s32(a))
```

<a id="sym-2100430"></a>

## simde_vqmovn_high_s64

Source/ThirdParty/simde/include/simde/arm/neon/qmovn_high.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqmovn_high_s64(simde_int32x2_t r,simde_int64x2_t a)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
72   Возвращает vqmovn_high_s64(r, a)
73   Ветка препроцессора — #else
74     Возвращает simde_vcombine_s32(r, simde_vqmovn_s64(a))
```

<a id="sym-2100431"></a>

## simde_vqmovn_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/qmovn_high.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqmovn_high_u16(simde_uint8x8_t r,simde_uint16x8_t a)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
86   Возвращает vqmovn_high_u16(r, a)
87   Ветка препроцессора — #else
88     Возвращает simde_vcombine_u8(r, simde_vqmovn_u16(a))
```

<a id="sym-2100432"></a>

## simde_vqmovn_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/qmovn_high.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vqmovn_high_u32(simde_uint16x4_t r,simde_uint32x4_t a)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Возвращает vqmovn_high_u32(r, a)
101   Ветка препроцессора — #else
102     Возвращает simde_vcombine_u16(r, simde_vqmovn_u32(a))
```

<a id="sym-2100433"></a>

## simde_vqmovn_high_u64

Source/ThirdParty/simde/include/simde/arm/neon/qmovn_high.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vqmovn_high_u64(simde_uint32x2_t r,simde_uint64x2_t a)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
114   Возвращает vqmovn_high_u64(r, a)
115   Ветка препроцессора — #else
116     Возвращает simde_vcombine_u32(r, simde_vqmovn_u64(a))
```

<a id="sym-2100434"></a>

## simde_vqmovunh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qmovun.h, строка 43 · function

```
simde_vqmovunh_s16(int16_t a)
```

AST с фрагментами · строки 43–49

```
44 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
45   Возвращает HEDLEY_STATIC_CAST(uint8_t, vqmovunh_s16(a))
46   Ветка препроцессора — #else
47     Возвращает (a > UINT8_MAX) ? UINT8_MAX : ((a < 0) ? 0 : HEDLEY_STATIC_CAST(uint8_t, a))
```

<a id="sym-2100435"></a>

## simde_vqmovuns_s32

Source/ThirdParty/simde/include/simde/arm/neon/qmovun.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vqmovuns_s32(int32_t a)
```

AST с фрагментами · строки 57–63

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
59   Возвращает HEDLEY_STATIC_CAST(uint16_t, vqmovuns_s32(a))
60   Ветка препроцессора — #else
61     Возвращает (a > UINT16_MAX) ? UINT16_MAX : ((a < 0) ? 0 : HEDLEY_STATIC_CAST(uint16_t, a))
```

<a id="sym-2100436"></a>

## simde_vqmovund_s64

Source/ThirdParty/simde/include/simde/arm/neon/qmovun.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vqmovund_s64(int64_t a)
```

AST с фрагментами · строки 71–77

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Возвращает HEDLEY_STATIC_CAST(uint32_t, vqmovund_s64(a))
74   Ветка препроцессора — #else
75     Возвращает (a > UINT32_MAX) ? UINT32_MAX : ((a < 0) ? 0 : HEDLEY_STATIC_CAST(uint32_t, a))
```

<a id="sym-2100437"></a>

## simde_vqmovun_s16

Source/ThirdParty/simde/include/simde/arm/neon/qmovun.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqmovun_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 85–101

```
86 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
87   Возвращает vqmovun_s16(a)
88   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
89     Возвращает simde_vmovn_u16(simde_vreinterpretq_u16_s16(simde_vmaxq_s16(simde_vdupq_n_s16(0), simde_vminq_s16(simde_vdupq_n_s16(UINT8_MAX), a))))
90     Ветка препроцессора — #else
91       Объявляет — simde_uint8x8_private r_;
92       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
94       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
95       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
95       Фрагмент с неоднозначным синтаксисом — i++)
96       Записывает в r_.values[i] значение simde_vqmovunh_s16(a_.values[i])
99       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100438"></a>

## simde_vqmovun_s32

Source/ThirdParty/simde/include/simde/arm/neon/qmovun.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vqmovun_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 109–125

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111   Возвращает vqmovun_s32(a)
112   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
113     Возвращает simde_vmovn_u32(simde_vreinterpretq_u32_s32(simde_vmaxq_s32(simde_vdupq_n_s32(0), simde_vminq_s32(simde_vdupq_n_s32(UINT16_MAX), a))))
114     Ветка препроцессора — #else
115       Объявляет — simde_uint16x4_private r_;
116       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
118       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
119       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
119       Фрагмент с неоднозначным синтаксисом — i++)
120       Записывает в r_.values[i] значение simde_vqmovuns_s32(a_.values[i])
123       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100439"></a>

## simde_vqmovun_s64

Source/ThirdParty/simde/include/simde/arm/neon/qmovun.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vqmovun_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 133–149

```
134 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
135   Возвращает vqmovun_s64(a)
136   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
137     Возвращает simde_vmovn_u64(simde_vreinterpretq_u64_s64(simde_x_vmaxq_s64(simde_vdupq_n_s64(0), simde_x_vminq_s64(simde_vdupq_n_s64(UINT32_MAX), a))))
138     Ветка препроцессора — #else
139       Объявляет — simde_uint32x2_private r_;
140       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
142       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
143       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
143       Фрагмент с неоднозначным синтаксисом — i++)
144       Записывает в r_.values[i] значение simde_vqmovund_s64(a_.values[i])
147       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100440"></a>

## simde_vqnegb_s8

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 44 · function

```
simde_vqnegb_s8(int8_t a)
```

AST · строки 44–50

```
45 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
46   Возвращает vqnegb_s8(a)
47   Ветка препроцессора — #else
48     Возвращает a == INT8_MIN ? INT8_MAX : -a
```

<a id="sym-2100441"></a>

## simde_vqnegh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 58 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vqnegh_s16(int16_t a)
```

AST · строки 58–64

```
59 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
60   Возвращает vqnegh_s16(a)
61   Ветка препроцессора — #else
62     Возвращает a == INT16_MIN ? INT16_MAX : -a
```

<a id="sym-2100442"></a>

## simde_vqnegs_s32

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vqnegs_s32(int32_t a)
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
74   Возвращает vqnegs_s32(a)
75   Ветка препроцессора — #else
76     Возвращает a == INT32_MIN ? INT32_MAX : -a
```

<a id="sym-2100443"></a>

## simde_vqnegd_s64

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vqnegd_s64(int64_t a)
```

AST · строки 86–92

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
88   Возвращает vqnegd_s64(a)
89   Ветка препроцессора — #else
90     Возвращает a == INT64_MIN ? INT64_MAX : -a
```

<a id="sym-2100444"></a>

## simde_vqneg_s8

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqneg_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 100–117

```
101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
102   Возвращает vqneg_s8(a)
103   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(64)
104     Возвращает simde_vneg_s8(simde_vmax_s8(a, simde_vdup_n_s8(INT8_MIN + 1)))
105     Ветка препроцессора — #else
106       Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
110       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
111       Фрагмент с неоднозначным синтаксисом — i++)
112       Записывает в r_.values[i] значение (a_.values[i] == INT8_MIN) ? INT8_MAX : -(a_.values[i])
115       Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100445"></a>

## simde_vqneg_s16

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqneg_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 125–142

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127   Возвращает vqneg_s16(a)
128   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(64)
129     Возвращает simde_vneg_s16(simde_vmax_s16(a, simde_vdup_n_s16(INT16_MIN + 1)))
130     Ветка препроцессора — #else
131       Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
135       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
136       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
136       Фрагмент с неоднозначным синтаксисом — i++)
137       Записывает в r_.values[i] значение (a_.values[i] == INT16_MIN) ? INT16_MAX : -(a_.values[i])
140       Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100446"></a>

## simde_vqneg_s32

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 150 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqneg_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 150–167

```
151 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
152   Возвращает vqneg_s32(a)
153   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(64)
154     Возвращает simde_vneg_s32(simde_vmax_s32(a, simde_vdup_n_s32(INT32_MIN + 1)))
155     Ветка препроцессора — #else
156       Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
160       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
161       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
161       Фрагмент с неоднозначным синтаксисом — i++)
162       Записывает в r_.values[i] значение (a_.values[i] == INT32_MIN) ? INT32_MAX : -(a_.values[i])
165       Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100447"></a>

## simde_vqneg_s64

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vqneg_s64(simde_int64x1_t a)
```

AST с фрагментами · строки 175–192

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
177   Возвращает vqneg_s64(a)
178   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
179     Возвращает simde_vneg_s64(simde_x_vmax_s64(a, simde_vdup_n_s64(INT64_MIN + 1)))
180     Ветка препроцессора — #else
181       Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a);
185       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
186       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
186       Фрагмент с неоднозначным синтаксисом — i++)
187       Записывает в r_.values[i] значение (a_.values[i] == INT64_MIN) ? INT64_MAX : -(a_.values[i])
190       Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100448"></a>

## simde_vqnegq_s8

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 200 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqnegq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 200–217

```
201 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
202   Возвращает vqnegq_s8(a)
203   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
204     Возвращает simde_vnegq_s8(simde_vmaxq_s8(a, simde_vdupq_n_s8(INT8_MIN + 1)))
205     Ветка препроцессора — #else
206       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
210       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
211       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
211       Фрагмент с неоднозначным синтаксисом — i++)
212       Записывает в r_.values[i] значение (a_.values[i] == INT8_MIN) ? INT8_MAX : -(a_.values[i])
215       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100449"></a>

## simde_vqnegq_s16

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 225 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqnegq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 225–242

```
226 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
227   Возвращает vqnegq_s16(a)
228   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
229     Возвращает simde_vnegq_s16(simde_vmaxq_s16(a, simde_vdupq_n_s16(INT16_MIN + 1)))
230     Ветка препроцессора — #else
231       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
235       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
236       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
236       Фрагмент с неоднозначным синтаксисом — i++)
237       Записывает в r_.values[i] значение (a_.values[i] == INT16_MIN) ? INT16_MAX : -(a_.values[i])
240       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100450"></a>

## simde_vqnegq_s32

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqnegq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 250–267

```
251 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
252   Возвращает vqnegq_s32(a)
253   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
254     Возвращает simde_vnegq_s32(simde_vmaxq_s32(a, simde_vdupq_n_s32(INT32_MIN + 1)))
255     Ветка препроцессора — #else
256       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
260       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
261       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
261       Фрагмент с неоднозначным синтаксисом — i++)
262       Записывает в r_.values[i] значение (a_.values[i] == INT32_MIN) ? INT32_MAX : -(a_.values[i])
265       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100451"></a>

## simde_vqnegq_s64

Source/ThirdParty/simde/include/simde/arm/neon/qneg.h, строка 275 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vqnegq_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 275–292

```
276 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
277   Возвращает vqnegq_s64(a)
278   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
279     Возвращает simde_vnegq_s64(simde_x_vmaxq_s64(a, simde_vdupq_n_s64(INT64_MIN + 1)))
280     Ветка препроцессора — #else
281       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a);
285       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
286       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
286       Фрагмент с неоднозначным синтаксисом — i++)
287       Записывает в r_.values[i] значение (a_.values[i] == INT64_MIN) ? INT64_MAX : -(a_.values[i])
290       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100452"></a>

## simde_vqrdmulhh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh.h, строка 39 · function

```
simde_vqrdmulhh_s16(int16_t a,int16_t b)
```

AST с фрагментами · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vqrdmulhh_s16(a, b)
42   Ветка препроцессора — #else
43     Возвращает HEDLEY_STATIC_CAST(int16_t, (((1 << 15) + ((HEDLEY_STATIC_CAST(int32_t, (HEDLEY_STATIC_CAST(int32_t, a) * HEDLEY_STATIC_CAST(int32_t, b)))) << 1)) >> 16) & 0xffff)
```

<a id="sym-2100453"></a>

## simde_vqrdmulhs_s32

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vqrdmulhs_s32(int32_t a,int32_t b)
```

AST с фрагментами · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
55   Возвращает vqrdmulhs_s32(a, b)
56   Ветка препроцессора — #else
57     Возвращает HEDLEY_STATIC_CAST(int32_t, (((HEDLEY_STATIC_CAST(int64_t, 1) << 31) + ((HEDLEY_STATIC_CAST(int64_t, (HEDLEY_STATIC_CAST(int64_t, a) * HEDLEY_STATIC_CAST(int64_t, b)))) << 1)) >> 32) & 0xffffffff)
```

<a id="sym-2100454"></a>

## simde_vqrdmulh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqrdmulh_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 67–84

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
69   Возвращает vqrdmulh_s16(a, b)
70   Ветка препроцессора — #else
71     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
77     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
78     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
78     Фрагмент с неоднозначным синтаксисом — i++)
79     Записывает в r_.values[i] значение simde_vqrdmulhh_s16(a_.values[i], b_.values[i])
82     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100455"></a>

## simde_vqrdmulh_s32

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqrdmulh_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 92–108

```
93 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
94   Возвращает vqrdmulh_s32(a, b)
95   Ветка препроцессора — #else
96     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
101     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
102     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
102     Фрагмент с неоднозначным синтаксисом — i++)
103     Записывает в r_.values[i] значение simde_vqrdmulhs_s32(a_.values[i], b_.values[i])
106     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100456"></a>

## simde_vqrdmulhq_s16

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqrdmulhq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 116–157

```
117 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
118   Возвращает vqrdmulhq_s16(a, b)
119   Ветка препроцессора — #else
120     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
126     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127       Записывает в r_.neon_i16 значение vqrdmulhq_s16(a_.neon_i16, b_.neon_i16)
128       Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
129         Объявляет — __m128i y = _mm_mulhrs_epi16(a_.m128i, b_.m128i);
130         Объявляет — __m128i tmp = _mm_cmpeq_epi16(y, _mm_set1_epi16(INT16_MAX));
131         Записывает в r_.m128i значение _mm_xor_si128(y, tmp)
132         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
133           Объявляет — const __m128i prod_lo = _mm_mullo_epi16(a_.m128i, b_.m128i);
134           Объявляет — const __m128i prod_hi = _mm_mulhi_epi16(a_.m128i, b_.m128i);
135           Объявляет — const __m128i tmp = _mm_add_epi16( _mm_avg_epu16( _mm_srli_epi16(prod_lo, 14), _mm_setzero_si128() ), _mm_add_epi16(prod_hi, prod_hi) );
143           Записывает в r_.m128i значение _mm_xor_si128( tmp, _mm_cmpeq_epi16(_mm_set1_epi16(INT16_MAX), tmp) )
148           Ветка препроцессора — #else
149             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
150             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
150             Фрагмент с неоднозначным синтаксисом — i++)
151             Записывает в r_.values[i] значение simde_vqrdmulhh_s16(a_.values[i], b_.values[i])
155     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100457"></a>

## simde_vqrdmulhq_s32

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqrdmulhq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 165–181

```
166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
167   Возвращает vqrdmulhq_s32(a, b)
168   Ветка препроцессора — #else
169     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
174     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
175     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
175     Фрагмент с неоднозначным синтаксисом — i++)
176     Записывает в r_.values[i] значение simde_vqrdmulhs_s32(a_.values[i], b_.values[i])
179     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100458"></a>

## simde_vqrdmulh_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh_n.h, строка 42 · function

```
simde_vqrdmulh_n_s16(simde_int16x4_t a,int16_t b)
```

AST с фрагментами · строки 42–58

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Возвращает vqrdmulh_n_s16(a, b)
45   Ветка препроцессора — #else
46     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
51     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
52     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
52     Фрагмент с неоднозначным синтаксисом — i++)
53     Записывает в r_.values[i] значение simde_vqrdmulhh_s16(a_.values[i], b)
56     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100459"></a>

## simde_vqrdmulh_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh_n.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqrdmulh_n_s32(simde_int32x2_t a,int32_t b)
```

AST с фрагментами · строки 66–81

```
67 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
68   Возвращает vqrdmulh_n_s32(a, b)
69   Ветка препроцессора — #else
70     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
74     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
75     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
75     Фрагмент с неоднозначным синтаксисом — i++)
76     Записывает в r_.values[i] значение simde_vqrdmulhs_s32(a_.values[i], b)
79     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100460"></a>

## simde_vqrdmulhq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh_n.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqrdmulhq_n_s16(simde_int16x8_t a,int16_t b)
```

AST с фрагментами · строки 89–104

```
90 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
91   Возвращает vqrdmulhq_n_s16(a, b)
92   Ветка препроцессора — #else
93     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
97     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
98     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
98     Фрагмент с неоднозначным синтаксисом — i++)
99     Записывает в r_.values[i] значение simde_vqrdmulhh_s16(a_.values[i], b)
102     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100461"></a>

## simde_vqrdmulhq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/qrdmulh_n.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqrdmulhq_n_s32(simde_int32x4_t a,int32_t b)
```

AST с фрагментами · строки 112–127

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vqrdmulhq_n_s32(a, b)
115   Ветка препроцессора — #else
116     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
120     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
121     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
121     Фрагмент с неоднозначным синтаксисом — i++)
122     Записывает в r_.values[i] значение simde_vqrdmulhs_s32(a_.values[i], b)
125     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100462"></a>

## simde_vqshlb_s8

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 40 · function

```
simde_vqshlb_s8(int8_t a,int8_t b)
```

AST с фрагментами · строки 40–64

```
41 Объявляет — int8_t r;
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
44   Записывает в r значение vqshlb_s8(a, b)
45   Ветка препроцессора — #else
46     Если (b < -7)
47       Записывает в b значение -7
49     Если (b <= 0)
50       Записывает в r значение a >> -b
51     Иначе
51       Если (b < 7)
52         Записывает в r значение HEDLEY_STATIC_CAST(int8_t, a << b)
53         Если ((r >> b) != a)
54           Записывает в r значение (a < 0) ? INT8_MIN : INT8_MAX
56       Иначе
56         Если (a == 0)
57           Записывает в r значение 0
58         Иначе
59           Записывает в r значение (a < 0) ? INT8_MIN : INT8_MAX
63 Возвращает r
```

<a id="sym-2100463"></a>

## simde_vqshlh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vqshlh_s16(int16_t a,int16_t b)
```

AST с фрагментами · строки 72–98

```
73 Объявляет — int16_t r;
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
76   Записывает в r значение vqshlh_s16(a, b)
77   Ветка препроцессора — #else
78     Объявляет — int8_t b8 = HEDLEY_STATIC_CAST(int8_t, b);
80     Если (b8 < -15)
81       Записывает в b8 значение -15
83     Если (b8 <= 0)
84       Записывает в r значение a >> -b8
85     Иначе
85       Если (b8 < 15)
86         Записывает в r значение HEDLEY_STATIC_CAST(int16_t, a << b8)
87         Если ((r >> b8) != a)
88           Записывает в r значение (a < 0) ? INT16_MIN : INT16_MAX
90       Иначе
90         Если (a == 0)
91           Записывает в r значение 0
92         Иначе
93           Записывает в r значение (a < 0) ? INT16_MIN : INT16_MAX
97 Возвращает r
```

<a id="sym-2100464"></a>

## simde_vqshls_s32

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vqshls_s32(int32_t a,int32_t b)
```

AST с фрагментами · строки 106–132

```
107 Объявляет — int32_t r;
109 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
110   Записывает в r значение vqshls_s32(a, b)
111   Ветка препроцессора — #else
112     Объявляет — int8_t b8 = HEDLEY_STATIC_CAST(int8_t, b);
114     Если (b8 < -31)
115       Записывает в b8 значение -31
117     Если (b8 <= 0)
118       Записывает в r значение a >> -b8
119     Иначе
119       Если (b8 < 31)
120         Записывает в r значение HEDLEY_STATIC_CAST(int32_t, a << b8)
121         Если ((r >> b8) != a)
122           Записывает в r значение (a < 0) ? INT32_MIN : INT32_MAX
124       Иначе
124         Если (a == 0)
125           Записывает в r значение 0
126         Иначе
127           Записывает в r значение (a < 0) ? INT32_MIN : INT32_MAX
131 Возвращает r
```

<a id="sym-2100465"></a>

## simde_vqshld_s64

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vqshld_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 140–166

```
141 Объявляет — int64_t r;
143 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
144   Записывает в r значение vqshld_s64(a, b)
145   Ветка препроцессора — #else
146     Объявляет — int8_t b8 = HEDLEY_STATIC_CAST(int8_t, b);
148     Если (b8 < -63)
149       Записывает в b8 значение -63
151     Если (b8 <= 0)
152       Записывает в r значение a >> -b8
153     Иначе
153       Если (b8 < 63)
154         Записывает в r значение HEDLEY_STATIC_CAST(int64_t, a << b8)
155         Если ((r >> b8) != a)
156           Записывает в r значение (a < 0) ? INT64_MIN : INT64_MAX
158       Иначе
158         Если (a == 0)
159           Записывает в r значение 0
160         Иначе
161           Записывает в r значение (a < 0) ? INT64_MIN : INT64_MAX
165 Возвращает r
```

<a id="sym-2100466"></a>

## simde_vqshlb_u8

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vqshlb_u8(uint8_t a,int8_t b)
```

AST с фрагментами · строки 174–208

```
175 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
176   Ветка препроцессора — #if defined(HEDLEY_GCC_VERSION) && !HEDLEY_GCC_VERSION_CHECK(11,0,0)
177     Возвращает vqshlb_u8(a, HEDLEY_STATIC_CAST(uint8_t, b))
178     Фрагмент с неоднозначным синтаксисом — #elif HEDLEY_HAS_WARNING("-Wsign-conversion")
180     Операция — HEDLEY_DIAGNOSTIC_PUSH
181     Операция — #pragma clang diagnostic ignored "-Wsign-conversion"
182     Возвращает vqshlb_u8(a, b)
183     Операция — HEDLEY_DIAGNOSTIC_POP
184     Ветка препроцессора — #else
185       Возвращает vqshlb_u8(a, b)
187   Ветка препроцессора — #else
188     Объявляет — uint8_t r;
190     Если (b < -7)
191       Записывает в b значение -7
193     Если (b <= 0)
194       Записывает в r значение a >> -b
195     Иначе
195       Если (b < 7)
196         Записывает в r значение HEDLEY_STATIC_CAST(uint8_t, a << b)
197         Если ((r >> b) != a)
198           Записывает в r значение UINT8_MAX
200       Иначе
200         Если (a == 0)
201           Записывает в r значение 0
202         Иначе
203           Записывает в r значение UINT8_MAX
206     Возвращает r
```

<a id="sym-2100467"></a>

## simde_vqshlh_u16

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vqshlh_u16(uint16_t a,int16_t b)
```

AST с фрагментами · строки 216–249

```
217 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
218   Ветка препроцессора — #if defined(HEDLEY_GCC_VERSION) && !HEDLEY_GCC_VERSION_CHECK(11,0,0)
219     Возвращает vqshlh_u16(a, HEDLEY_STATIC_CAST(uint16_t, b))
220     Фрагмент с неоднозначным синтаксисом — #elif HEDLEY_HAS_WARNING("-Wsign-conversion")
221     Операция — HEDLEY_DIAGNOSTIC_PUSH
222     Операция — #pragma clang diagnostic ignored "-Wsign-conversion"
223     Возвращает vqshlh_u16(a, b)
224     Операция — HEDLEY_DIAGNOSTIC_POP
225     Ветка препроцессора — #else
226       Возвращает vqshlh_u16(a, b)
228   Ветка препроцессора — #else
229     Объявляет — uint16_t r;
231     Если (b < -15)
232       Записывает в b значение -15
234     Если (b <= 0)
235       Записывает в r значение a >> -b
236     Иначе
236       Если (b < 15)
237         Записывает в r значение HEDLEY_STATIC_CAST(uint16_t, a << b)
238         Если ((r >> b) != a)
239           Записывает в r значение UINT16_MAX
241       Иначе
241         Если (a == 0)
242           Записывает в r значение 0
243         Иначе
244           Записывает в r значение UINT16_MAX
247     Возвращает r
```

<a id="sym-2100468"></a>

## simde_vqshls_u32

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 257 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vqshls_u32(uint32_t a,int32_t b)
```

AST с фрагментами · строки 257–290

```
258 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
259   Ветка препроцессора — #if defined(HEDLEY_GCC_VERSION) && !HEDLEY_GCC_VERSION_CHECK(11,0,0)
260     Возвращает vqshls_u32(a, HEDLEY_STATIC_CAST(uint16_t, b))
261     Фрагмент с неоднозначным синтаксисом — #elif HEDLEY_HAS_WARNING("-Wsign-conversion")
262     Операция — HEDLEY_DIAGNOSTIC_PUSH
263     Операция — #pragma clang diagnostic ignored "-Wsign-conversion"
264     Возвращает vqshls_u32(a, b)
265     Операция — HEDLEY_DIAGNOSTIC_POP
266     Ветка препроцессора — #else
267       Возвращает vqshls_u32(a, b)
269   Ветка препроцессора — #else
270     Объявляет — uint32_t r;
272     Если (b < -31)
273       Записывает в b значение -31
275     Если (b <= 0)
276       Записывает в r значение HEDLEY_STATIC_CAST(uint32_t, a >> -b)
277     Иначе
277       Если (b < 31)
278         Записывает в r значение a << b
279         Если ((r >> b) != a)
280           Записывает в r значение UINT32_MAX
282       Иначе
282         Если (a == 0)
283           Записывает в r значение 0
284         Иначе
285           Записывает в r значение UINT32_MAX
288     Возвращает r
```

<a id="sym-2100469"></a>

## simde_vqshld_u64

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 298 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vqshld_u64(uint64_t a,int64_t b)
```

AST с фрагментами · строки 298–331

```
299 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
300   Ветка препроцессора — #if defined(HEDLEY_GCC_VERSION) && !HEDLEY_GCC_VERSION_CHECK(11,0,0)
301     Возвращает vqshld_u64(a, HEDLEY_STATIC_CAST(uint16_t, b))
302     Фрагмент с неоднозначным синтаксисом — #elif HEDLEY_HAS_WARNING("-Wsign-conversion")
303     Операция — HEDLEY_DIAGNOSTIC_PUSH
304     Операция — #pragma clang diagnostic ignored "-Wsign-conversion"
305     Возвращает vqshld_u64(a, b)
306     Операция — HEDLEY_DIAGNOSTIC_POP
307     Ветка препроцессора — #else
308       Возвращает vqshld_u64(a, b)
310   Ветка препроцессора — #else
311     Объявляет — uint64_t r;
313     Если (b < -63)
314       Записывает в b значение -63
316     Если (b <= 0)
317       Записывает в r значение a >> -b
318     Иначе
318       Если (b < 63)
319         Записывает в r значение HEDLEY_STATIC_CAST(uint64_t, a << b)
320         Если ((r >> b) != a)
321           Записывает в r значение UINT64_MAX
323       Иначе
323         Если (a == 0)
324           Записывает в r значение 0
325         Иначе
326           Записывает в r значение UINT64_MAX
329     Возвращает r
```

<a id="sym-2100470"></a>

## simde_vqshl_s8

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 339 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqshl_s8(const simde_int8x8_t a,const simde_int8x8_t b)
```

AST с фрагментами · строки 339–355

```
340 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
341   Возвращает vqshl_s8(a, b)
342   Ветка препроцессора — #else
343     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
348     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
349     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
349     Фрагмент с неоднозначным синтаксисом — i++)
350     Записывает в r_.values[i] значение simde_vqshlb_s8(a_.values[i], b_.values[i])
353     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100471"></a>

## simde_vqshl_s16

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqshl_s16(const simde_int16x4_t a,const simde_int16x4_t b)
```

AST с фрагментами · строки 363–379

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
365   Возвращает vqshl_s16(a, b)
366   Ветка препроцессора — #else
367     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
372     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
373     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
373     Фрагмент с неоднозначным синтаксисом — i++)
374     Записывает в r_.values[i] значение simde_vqshlh_s16(a_.values[i], b_.values[i])
377     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100472"></a>

## simde_vqshl_s32

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 387 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqshl_s32(const simde_int32x2_t a,const simde_int32x2_t b)
```

AST с фрагментами · строки 387–403

```
388 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
389   Возвращает vqshl_s32(a, b)
390   Ветка препроцессора — #else
391     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
396     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
397     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
397     Фрагмент с неоднозначным синтаксисом — i++)
398     Записывает в r_.values[i] значение simde_vqshls_s32(a_.values[i], b_.values[i])
401     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100473"></a>

## simde_vqshl_s64

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 411 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vqshl_s64(const simde_int64x1_t a,const simde_int64x1_t b)
```

AST с фрагментами · строки 411–427

```
412 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
413   Возвращает vqshl_s64(a, b)
414   Ветка препроцессора — #else
415     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
420     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
421     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
421     Фрагмент с неоднозначным синтаксисом — i++)
422     Записывает в r_.values[i] значение simde_vqshld_s64(a_.values[i], b_.values[i])
425     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100474"></a>

## simde_vqshl_u8

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 435 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqshl_u8(const simde_uint8x8_t a,const simde_int8x8_t b)
```

AST с фрагментами · строки 435–452

```
436 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
437   Возвращает vqshl_u8(a, b)
438   Ветка препроцессора — #else
439     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
442     Объявляет — simde_int8x8_private b_ = simde_int8x8_to_private(b);
445     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
446     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
446     Фрагмент с неоднозначным синтаксисом — i++)
447     Записывает в r_.values[i] значение simde_vqshlb_u8(a_.values[i], b_.values[i])
450     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100475"></a>

## simde_vqshl_u16

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 460 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vqshl_u16(const simde_uint16x4_t a,const simde_int16x4_t b)
```

AST с фрагментами · строки 460–477

```
461 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
462   Возвращает vqshl_u16(a, b)
463   Ветка препроцессора — #else
464     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
467     Объявляет — simde_int16x4_private b_ = simde_int16x4_to_private(b);
470     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
471     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
471     Фрагмент с неоднозначным синтаксисом — i++)
472     Записывает в r_.values[i] значение simde_vqshlh_u16(a_.values[i], b_.values[i])
475     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100476"></a>

## simde_vqshl_u32

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 485 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vqshl_u32(const simde_uint32x2_t a,const simde_int32x2_t b)
```

AST с фрагментами · строки 485–502

```
486 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
487   Возвращает vqshl_u32(a, b)
488   Ветка препроцессора — #else
489     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
492     Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
495     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
496     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
496     Фрагмент с неоднозначным синтаксисом — i++)
497     Записывает в r_.values[i] значение simde_vqshls_u32(a_.values[i], b_.values[i])
500     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100477"></a>

## simde_vqshl_u64

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 510 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vqshl_u64(const simde_uint64x1_t a,const simde_int64x1_t b)
```

AST с фрагментами · строки 510–527

```
511 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
512   Возвращает vqshl_u64(a, b)
513   Ветка препроцессора — #else
514     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a);
517     Объявляет — simde_int64x1_private b_ = simde_int64x1_to_private(b);
520     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
521     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
521     Фрагмент с неоднозначным синтаксисом — i++)
522     Записывает в r_.values[i] значение simde_vqshld_u64(a_.values[i], b_.values[i])
525     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100478"></a>

## simde_vqshlq_s8

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 535 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqshlq_s8(const simde_int8x16_t a,const simde_int8x16_t b)
```

AST с фрагментами · строки 535–551

```
536 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
537   Возвращает vqshlq_s8(a, b)
538   Ветка препроцессора — #else
539     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
544     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
545     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
545     Фрагмент с неоднозначным синтаксисом — i++)
546     Записывает в r_.values[i] значение simde_vqshlb_s8(a_.values[i], b_.values[i])
549     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100479"></a>

## simde_vqshlq_s16

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 559 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqshlq_s16(const simde_int16x8_t a,const simde_int16x8_t b)
```

AST с фрагментами · строки 559–575

```
560 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
561   Возвращает vqshlq_s16(a, b)
562   Ветка препроцессора — #else
563     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
568     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
569     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
569     Фрагмент с неоднозначным синтаксисом — i++)
570     Записывает в r_.values[i] значение simde_vqshlh_s16(a_.values[i], b_.values[i])
573     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100480"></a>

## simde_vqshlq_s32

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 583 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqshlq_s32(const simde_int32x4_t a,const simde_int32x4_t b)
```

AST с фрагментами · строки 583–599

```
584 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
585   Возвращает vqshlq_s32(a, b)
586   Ветка препроцессора — #else
587     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
592     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
593     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
593     Фрагмент с неоднозначным синтаксисом — i++)
594     Записывает в r_.values[i] значение simde_vqshls_s32(a_.values[i], b_.values[i])
597     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100481"></a>

## simde_vqshlq_s64

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 607 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vqshlq_s64(const simde_int64x2_t a,const simde_int64x2_t b)
```

AST с фрагментами · строки 607–623

```
608 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
609   Возвращает vqshlq_s64(a, b)
610   Ветка препроцессора — #else
611     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
616     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
617     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
617     Фрагмент с неоднозначным синтаксисом — i++)
618     Записывает в r_.values[i] значение simde_vqshld_s64(a_.values[i], b_.values[i])
621     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100482"></a>

## simde_vqshlq_u8

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 631 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqshlq_u8(const simde_uint8x16_t a,const simde_int8x16_t b)
```

AST с фрагментами · строки 631–648

```
632 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
633   Возвращает vqshlq_u8(a, b)
634   Ветка препроцессора — #else
635     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
638     Объявляет — simde_int8x16_private b_ = simde_int8x16_to_private(b);
641     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
642     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
642     Фрагмент с неоднозначным синтаксисом — i++)
643     Записывает в r_.values[i] значение simde_vqshlb_u8(a_.values[i], b_.values[i])
646     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100483"></a>

## simde_vqshlq_u16

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 656 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vqshlq_u16(const simde_uint16x8_t a,const simde_int16x8_t b)
```

AST с фрагментами · строки 656–673

```
657 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
658   Возвращает vqshlq_u16(a, b)
659   Ветка препроцессора — #else
660     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
663     Объявляет — simde_int16x8_private b_ = simde_int16x8_to_private(b);
666     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
667     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
667     Фрагмент с неоднозначным синтаксисом — i++)
668     Записывает в r_.values[i] значение simde_vqshlh_u16(a_.values[i], b_.values[i])
671     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100484"></a>

## simde_vqshlq_u32

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 681 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vqshlq_u32(const simde_uint32x4_t a,const simde_int32x4_t b)
```

AST с фрагментами · строки 681–698

```
682 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
683   Возвращает vqshlq_u32(a, b)
684   Ветка препроцессора — #else
685     Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
688     Объявляет — simde_int32x4_private b_ = simde_int32x4_to_private(b);
691     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
692     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
692     Фрагмент с неоднозначным синтаксисом — i++)
693     Записывает в r_.values[i] значение simde_vqshls_u32(a_.values[i], b_.values[i])
696     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100485"></a>

## simde_vqshlq_u64

Source/ThirdParty/simde/include/simde/arm/neon/qshl.h, строка 706 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vqshlq_u64(const simde_uint64x2_t a,const simde_int64x2_t b)
```

AST с фрагментами · строки 706–723

```
707 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
708   Возвращает vqshlq_u64(a, b)
709   Ветка препроцессора — #else
710     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a);
713     Объявляет — simde_int64x2_private b_ = simde_int64x2_to_private(b);
716     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
717     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
717     Фрагмент с неоднозначным синтаксисом — i++)
718     Записывает в r_.values[i] значение simde_vqshld_u64(a_.values[i], b_.values[i])
721     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100486"></a>

## simde_vqshlub_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 45 · function

```
simde_vqshlub_n_s8(int8_t a,const int n)
```

Границы Ctags с фрагментами · строки 45–50

```
47 Объявляет — uint8_t r = HEDLEY_STATIC_CAST(uint8_t, a << n);
48 Обновляет r операцией |= с (((r >> n) != HEDLEY_STATIC_CAST(uint8_t, a)) ? UINT8_MAX : 0)
49 Возвращает (a < 0) ? 0 : r
```

<a id="sym-2100487"></a>

## simde_vqshlus_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vqshlus_n_s32(int32_t a,const int n)
```

Границы Ctags с фрагментами · строки 61–66

```
63 Объявляет — uint32_t r = HEDLEY_STATIC_CAST(uint32_t, a << n);
64 Обновляет r операцией |= с (((r >> n) != HEDLEY_STATIC_CAST(uint32_t, a)) ? UINT32_MAX : 0)
65 Возвращает (a < 0) ? 0 : r
```

<a id="sym-2100488"></a>

## simde_vqshlud_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vqshlud_n_s64(int64_t a,const int n)
```

Границы Ctags с фрагментами · строки 77–82

```
79 Объявляет — uint32_t r = HEDLEY_STATIC_CAST(uint32_t, a << n);
80 Обновляет r операцией |= с (((r >> n) != HEDLEY_STATIC_CAST(uint32_t, a)) ? UINT32_MAX : 0)
81 Возвращает (a < 0) ? 0 : r
```

<a id="sym-2100489"></a>

## simde_vqshlu_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqshlu_n_s8(simde_int8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 93–128

```
95 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
96   Объявляет — simde_int16x8_private R_, A_ = simde_int16x8_to_private(simde_vmovl_s8(a));
100   Объявляет — const v128_t shifted = wasm_i16x8_shl(A_.v128, HEDLEY_STATIC_CAST(uint32_t, n));
101   Записывает в R_.v128 значение wasm_i16x8_min(shifted, wasm_i16x8_const_splat(UINT8_MAX))
102   Записывает в R_.v128 значение wasm_i16x8_max(R_.v128, wasm_i16x8_const_splat(0))
104   Возвращает simde_vmovn_u16(simde_vreinterpretq_u16_s16( simde_int16x8_from_private(R_)))
105   Ветка препроцессора — #else
106     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
107     Объявляет — simde_uint8x8_private r_;
109     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
110       Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
112       Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
114       Записывает в r_.values значение (shifted & ~overflow) | overflow
116       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
117       Ветка препроцессора — #else
118         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
119         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
119         Фрагмент с неоднозначным синтаксисом — i++)
120         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.values[i] << n)
121         Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint8_t, a_.values[i])) ? UINT8_MAX : 0)
122         Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
126     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100490"></a>

## simde_vqshlu_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vqshlu_n_s16(simde_int16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 139–174

```
141 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
142   Объявляет — simde_int32x4_private R_, A_ = simde_int32x4_to_private(simde_vmovl_s16(a));
146   Объявляет — const v128_t shifted = wasm_i32x4_shl(A_.v128, HEDLEY_STATIC_CAST(uint32_t, n));
147   Записывает в R_.v128 значение wasm_i32x4_min(shifted, wasm_i32x4_const_splat(UINT16_MAX))
148   Записывает в R_.v128 значение wasm_i32x4_max(R_.v128, wasm_i32x4_const_splat(0))
150   Возвращает simde_vmovn_u32(simde_vreinterpretq_u32_s32( simde_int32x4_from_private(R_)))
151   Ветка препроцессора — #else
152     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
153     Объявляет — simde_uint16x4_private r_;
155     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
156       Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
158       Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
160       Записывает в r_.values значение (shifted & ~overflow) | overflow
162       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
163       Ветка препроцессора — #else
164         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
165         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
165         Фрагмент с неоднозначным синтаксисом — i++)
166         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.values[i] << n)
167         Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint16_t, a_.values[i])) ? UINT16_MAX : 0)
168         Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
172     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100491"></a>

## simde_vqshlu_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vqshlu_n_s32(simde_int32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 185–222

```
187 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
188   Объявляет — simde_int64x2_private R_, A_ = simde_int64x2_to_private(simde_vmovl_s32(a));
192   Объявляет — const v128_t max = wasm_i64x2_const_splat(UINT32_MAX);
194   Объявляет — const v128_t shifted = wasm_i64x2_shl(A_.v128, HEDLEY_STATIC_CAST(uint32_t, n));
195   Записывает в R_.v128 значение wasm_v128_bitselect(shifted, max, wasm_i64x2_gt(max, shifted))
196   Записывает в R_.v128 значение wasm_v128_and(R_.v128, wasm_i64x2_gt(R_.v128, wasm_i64x2_const_splat(0)))
198   Возвращает simde_vmovn_u64(simde_vreinterpretq_u64_s64( simde_int64x2_from_private(R_)))
199   Ветка препроцессора — #else
200     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
201     Объявляет — simde_uint32x2_private r_;
203     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
204       Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
206       Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
208       Записывает в r_.values значение (shifted & ~overflow) | overflow
210       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
211       Ветка препроцессора — #else
212         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
213         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
213         Фрагмент с неоднозначным синтаксисом — i++)
214         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i] << n)
215         Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint32_t, a_.values[i])) ? UINT32_MAX : 0)
216         Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
220     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100492"></a>

## simde_vqshlu_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vqshlu_n_s64(simde_int64x1_t a,const int n)
```

Границы Ctags с фрагментами · строки 233–269

```
235 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
236   Объявляет — simde_uint64x2_private R_, A_ = simde_uint64x2_to_private(simde_vreinterpretq_u64_s64(simde_vcombine_s64(a, a)));
240   Записывает в R_.v128 значение wasm_i64x2_shl(A_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
241   Объявляет — const v128_t overflow = wasm_i64x2_ne(A_.v128, wasm_u64x2_shr(R_.v128, HEDLEY_STATIC_CAST(uint32_t, n)));
242   Записывает в R_.v128 значение wasm_v128_or(R_.v128, overflow)
243   Записывает в R_.v128 значение wasm_v128_andnot(R_.v128, wasm_i64x2_shr(A_.v128, 63))
245   Возвращает simde_vget_low_u64(simde_uint64x2_from_private(R_))
246   Ветка препроцессора — #else
247     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
248     Объявляет — simde_uint64x1_private r_;
250     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
251       Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
253       Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
255       Записывает в r_.values значение (shifted & ~overflow) | overflow
257       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
258       Ветка препроцессора — #else
259         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
260         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
260         Фрагмент с неоднозначным синтаксисом — i++)
261         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i] << n)
262         Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint64_t, a_.values[i])) ? UINT64_MAX : 0)
263         Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
267     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100493"></a>

## simde_vqshluq_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqshluq_n_s8(simde_int8x16_t a,const int n)
```

Границы Ctags с фрагментами · строки 280–308

```
282 Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
283 Объявляет — simde_uint8x16_private r_;
285 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
286   Записывает в r_.v128 значение wasm_i8x16_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
287   Объявляет — const v128_t overflow = wasm_i8x16_ne(a_.v128, wasm_u8x16_shr(r_.v128, HEDLEY_STATIC_CAST(uint32_t, n)));
288   Записывает в r_.v128 значение wasm_v128_or(r_.v128, overflow)
289   Записывает в r_.v128 значение wasm_v128_andnot(r_.v128, wasm_i8x16_shr(a_.v128, 7))
290   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
291     Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
293     Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
295     Записывает в r_.values значение (shifted & ~overflow) | overflow
297     Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
298     Ветка препроцессора — #else
299       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
300       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
300       Фрагмент с неоднозначным синтаксисом — i++)
301       Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.values[i] << n)
302       Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint8_t, a_.values[i])) ? UINT8_MAX : 0)
303       Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
307 Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100494"></a>

## simde_vqshluq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 319 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vqshluq_n_s16(simde_int16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 319–347

```
321 Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
322 Объявляет — simde_uint16x8_private r_;
324 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
325   Записывает в r_.v128 значение wasm_i16x8_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
326   Объявляет — const v128_t overflow = wasm_i16x8_ne(a_.v128, wasm_u16x8_shr(r_.v128, HEDLEY_STATIC_CAST(uint32_t, n)));
327   Записывает в r_.v128 значение wasm_v128_or(r_.v128, overflow)
328   Записывает в r_.v128 значение wasm_v128_andnot(r_.v128, wasm_i16x8_shr(a_.v128, 15))
329   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
330     Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
332     Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
334     Записывает в r_.values значение (shifted & ~overflow) | overflow
336     Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
337     Ветка препроцессора — #else
338       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
339       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
339       Фрагмент с неоднозначным синтаксисом — i++)
340       Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.values[i] << n)
341       Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint16_t, a_.values[i])) ? UINT16_MAX : 0)
342       Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
346 Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100495"></a>

## simde_vqshluq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 358 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vqshluq_n_s32(simde_int32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 358–386

```
360 Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
361 Объявляет — simde_uint32x4_private r_;
363 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
364   Записывает в r_.v128 значение wasm_i32x4_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
365   Объявляет — const v128_t overflow = wasm_i32x4_ne(a_.v128, wasm_u32x4_shr(r_.v128, HEDLEY_STATIC_CAST(uint32_t, n)));
366   Записывает в r_.v128 значение wasm_v128_or(r_.v128, overflow)
367   Записывает в r_.v128 значение wasm_v128_andnot(r_.v128, wasm_i32x4_shr(a_.v128, 31))
368   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
369     Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
371     Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
373     Записывает в r_.values значение (shifted & ~overflow) | overflow
375     Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
376     Ветка препроцессора — #else
377       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
378       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
378       Фрагмент с неоднозначным синтаксисом — i++)
379       Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i] << n)
380       Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint32_t, a_.values[i])) ? UINT32_MAX : 0)
381       Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
385 Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100496"></a>

## simde_vqshluq_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/qshlu_n.h, строка 397 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vqshluq_n_s64(simde_int64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 397–425

```
399 Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
400 Объявляет — simde_uint64x2_private r_;
402 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
403   Записывает в r_.v128 значение wasm_i64x2_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
404   Объявляет — const v128_t overflow = wasm_i64x2_ne(a_.v128, wasm_u64x2_shr(r_.v128, HEDLEY_STATIC_CAST(uint32_t, n)));
405   Записывает в r_.v128 значение wasm_v128_or(r_.v128, overflow)
406   Записывает в r_.v128 значение wasm_v128_andnot(r_.v128, wasm_i64x2_shr(a_.v128, 63))
407   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
408     Обновляет __typeof__(r_.values) операцией shifted = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values) << n
410     Обновляет __typeof__(r_.values) операцией overflow = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (shifted >> n) != HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values))
412     Записывает в r_.values значение (shifted & ~overflow) | overflow
414     Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= 0))
415     Ветка препроцессора — #else
416       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
417       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
417       Фрагмент с неоднозначным синтаксисом — i++)
418       Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i] << n)
419       Обновляет r_.values[i] операцией |= с (((r_.values[i] >> n) != HEDLEY_STATIC_CAST(uint64_t, a_.values[i])) ? UINT64_MAX : 0)
420       Записывает в r_.values[i] значение (a_.values[i] < 0) ? 0 : r_.values[i]
424 Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100497"></a>

## simde_vqsubb_s8

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 46 · function

```
simde_vqsubb_s8(int8_t a,int8_t b)
```

Возвращает результат simde_math_subs_i8 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–48

```
47 Возвращает simde_math_subs_i8(a, b)
```

<a id="sym-2100498"></a>

## simde_vqsubh_s16

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vqsubh_s16(int16_t a,int16_t b)
```

Возвращает результат simde_math_subs_i16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает simde_math_subs_i16(a, b)
```

<a id="sym-2100499"></a>

## simde_vqsubs_s32

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vqsubs_s32(int32_t a,int32_t b)
```

Возвращает результат simde_math_subs_i32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает simde_math_subs_i32(a, b)
```

<a id="sym-2100500"></a>

## simde_vqsubd_s64

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 76 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vqsubd_s64(int64_t a,int64_t b)
```

Возвращает результат simde_math_subs_i64 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает simde_math_subs_i64(a, b)
```

<a id="sym-2100501"></a>

## simde_vqsubb_u8

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vqsubb_u8(uint8_t a,uint8_t b)
```

Возвращает результат simde_math_subs_u8 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает simde_math_subs_u8(a, b)
```

<a id="sym-2100502"></a>

## simde_vqsubh_u16

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vqsubh_u16(uint16_t a,uint16_t b)
```

Возвращает результат simde_math_subs_u16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает simde_math_subs_u16(a, b)
```

<a id="sym-2100503"></a>

## simde_vqsubs_u32

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vqsubs_u32(uint32_t a,uint32_t b)
```

Возвращает результат simde_math_subs_u32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–108

```
107 Возвращает simde_math_subs_u32(a, b)
```

<a id="sym-2100504"></a>

## simde_vqsubd_u64

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vqsubd_u64(uint64_t a,uint64_t b)
```

Возвращает результат simde_math_subs_u64 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает simde_math_subs_u64(a, b)
```

<a id="sym-2100505"></a>

## simde_vqsub_s8

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqsub_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 126–152

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vqsub_s8(a, b)
129   Ветка препроцессора — #else
130     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
135     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
136       Записывает в r_.m64 значение _mm_subs_pi8(a_.m64, b_.m64)
137       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
138         Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT8_MAX);
139         Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
140         Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
141         Объявляет — const __typeof__(r_.values) m = saturate >> 7;
142         Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
143         Ветка препроцессора — #else
144           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
145           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
145           Фрагмент с неоднозначным синтаксисом — i++)
146           Записывает в r_.values[i] значение simde_vqsubb_s8(a_.values[i], b_.values[i])
150     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100506"></a>

## simde_vqsub_s16

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vqsub_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 160–186

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162   Возвращает vqsub_s16(a, b)
163   Ветка препроцессора — #else
164     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
169     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
170       Записывает в r_.m64 значение _mm_subs_pi16(a_.m64, b_.m64)
171       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
172         Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT16_MAX);
173         Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
174         Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
175         Объявляет — const __typeof__(r_.values) m = saturate >> 15;
176         Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
177         Ветка препроцессора — #else
178           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
179           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
179           Фрагмент с неоднозначным синтаксисом — i++)
180           Записывает в r_.values[i] значение simde_vqsubh_s16(a_.values[i], b_.values[i])
184     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100507"></a>

## simde_vqsub_s32

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 194 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vqsub_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 194–218

```
195 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
196   Возвращает vqsub_s32(a, b)
197   Ветка препроцессора — #else
198     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
203     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
204       Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT32_MAX);
205       Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
206       Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
207       Объявляет — const __typeof__(r_.values) m = saturate >> 31;
208       Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
209       Ветка препроцессора — #else
210         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
211         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
211         Фрагмент с неоднозначным синтаксисом — i++)
212         Записывает в r_.values[i] значение simde_vqsubs_s32(a_.values[i], b_.values[i])
216     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100508"></a>

## simde_vqsub_s64

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 226 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vqsub_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 226–250

```
227 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
228   Возвращает vqsub_s64(a, b)
229   Ветка препроцессора — #else
230     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
235     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
236       Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT64_MAX);
237       Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
238       Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
239       Объявляет — const __typeof__(r_.values) m = saturate >> 63;
240       Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
241       Ветка препроцессора — #else
242         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
243         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
243         Фрагмент с неоднозначным синтаксисом — i++)
244         Записывает в r_.values[i] значение simde_vqsubd_s64(a_.values[i], b_.values[i])
248     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100509"></a>

## simde_vqsub_u8

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 258 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqsub_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 258–281

```
259 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
260   Возвращает vqsub_u8(a, b)
261   Ветка препроцессора — #else
262     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
267     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
268       Записывает в r_.m64 значение _mm_subs_pu8(a_.m64, b_.m64)
269       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
270         Записывает в r_.values значение a_.values - b_.values
271         Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (r_.values <= a_.values))
272         Ветка препроцессора — #else
273           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
274           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
274           Фрагмент с неоднозначным синтаксисом — i++)
275           Записывает в r_.values[i] значение simde_vqsubb_u8(a_.values[i], b_.values[i])
279     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100510"></a>

## simde_vqsub_u16

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 289 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vqsub_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 289–312

```
290 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
291   Возвращает vqsub_u16(a, b)
292   Ветка препроцессора — #else
293     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
298     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
299       Записывает в r_.m64 значение _mm_subs_pu16(a_.m64, b_.m64)
300       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
301         Записывает в r_.values значение a_.values - b_.values
302         Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (r_.values <= a_.values))
303         Ветка препроцессора — #else
304           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
305           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
305           Фрагмент с неоднозначным синтаксисом — i++)
306           Записывает в r_.values[i] значение simde_vqsubh_u16(a_.values[i], b_.values[i])
310     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100511"></a>

## simde_vqsub_u32

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 320 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vqsub_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 320–341

```
321 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
322   Возвращает vqsub_u32(a, b)
323   Ветка препроцессора — #else
324     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
329     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
330       Записывает в r_.values значение a_.values - b_.values
331       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (r_.values <= a_.values))
332       Ветка препроцессора — #else
333         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
334         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
334         Фрагмент с неоднозначным синтаксисом — i++)
335         Записывает в r_.values[i] значение simde_vqsubs_u32(a_.values[i], b_.values[i])
339     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100512"></a>

## simde_vqsub_u64

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 349 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vqsub_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 349–370

```
350 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
351   Возвращает vqsub_u64(a, b)
352   Ветка препроцессора — #else
353     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
358     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
359       Записывает в r_.values значение a_.values - b_.values
360       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (r_.values <= a_.values))
361       Ветка препроцессора — #else
362         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
363         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
363         Фрагмент с неоднозначным синтаксисом — i++)
364         Записывает в r_.values[i] значение simde_vqsubd_u64(a_.values[i], b_.values[i])
368     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100513"></a>

## simde_vqsubq_s8

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 378 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqsubq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 378–408

```
379 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
380   Возвращает vqsubq_s8(a, b)
381   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
382     Возвращает vec_subs(a, b)
383     Ветка препроцессора — #else
384       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
389       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
390         Записывает в r_.v128 значение wasm_i8x16_sub_sat(a_.v128, b_.v128)
391         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
392           Записывает в r_.m128i значение _mm_subs_epi8(a_.m128i, b_.m128i)
393           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
394             Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT8_MAX);
395             Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
396             Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
397             Объявляет — const __typeof__(r_.values) m = saturate >> 7;
398             Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
399             Ветка препроцессора — #else
400               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
401               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
401               Фрагмент с неоднозначным синтаксисом — i++)
402               Записывает в r_.values[i] значение simde_vqsubb_s8(a_.values[i], b_.values[i])
406       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100514"></a>

## simde_vqsubq_s16

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 416 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vqsubq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 416–446

```
417 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
418   Возвращает vqsubq_s16(a, b)
419   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
420     Возвращает vec_subs(a, b)
421     Ветка препроцессора — #else
422       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
427       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
428         Записывает в r_.v128 значение wasm_i16x8_sub_sat(a_.v128, b_.v128)
429         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
430           Записывает в r_.m128i значение _mm_subs_epi16(a_.m128i, b_.m128i)
431           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
432             Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT16_MAX);
433             Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
434             Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
435             Объявляет — const __typeof__(r_.values) m = saturate >> 15;
436             Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
437             Ветка препроцессора — #else
438               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
439               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
439               Фрагмент с неоднозначным синтаксисом — i++)
440               Записывает в r_.values[i] значение simde_vqsubh_s16(a_.values[i], b_.values[i])
444       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100515"></a>

## simde_vqsubq_s32

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vqsubq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 454–497

```
455 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
456   Возвращает vqsubq_s32(a, b)
457   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
458     Возвращает vec_subs(a, b)
459     Ветка препроцессора — #else
460       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
465       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
466         Объявляет — const __m128i diff_sat = _mm_xor_si128(_mm_set1_epi32(INT32_MAX), _mm_cmpgt_epi32(b_.m128i, a_.m128i));
467         Объявляет — const __m128i diff = _mm_sub_epi32(a_.m128i, b_.m128i);
469         Объявляет — const __m128i t = _mm_xor_si128(diff_sat, diff);
470         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
471           Записывает в r_.m128i значение _mm_castps_si128( _mm_blendv_ps( _mm_castsi128_ps(diff), _mm_castsi128_ps(diff_sat), _mm_castsi128_ps(t) ) )
479           Ветка препроцессора — #else
480             Записывает в r_.m128i значение _mm_xor_si128(diff, _mm_and_si128(t, _mm_srai_epi32(t, 31)))
482         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
483           Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT32_MAX);
484           Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
485           Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
486           Объявляет — const __typeof__(r_.values) m = saturate >> 31;
487           Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
488           Ветка препроцессора — #else
489             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
490             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
490             Фрагмент с неоднозначным синтаксисом — i++)
491             Записывает в r_.values[i] значение simde_vqsubs_s32(a_.values[i], b_.values[i])
495       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100516"></a>

## simde_vqsubq_s64

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 505 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vqsubq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 505–529

```
506 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
507   Возвращает vqsubq_s64(a, b)
508   Ветка препроцессора — #else
509     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
514     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
515       Объявляет — const __typeof__(r_.values) diff_sat = HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (b_.values > a_.values) ^ INT64_MAX);
516       Объявляет — const __typeof__(r_.values) diff = a_.values - b_.values;
517       Объявляет — const __typeof__(r_.values) saturate = diff_sat ^ diff;
518       Объявляет — const __typeof__(r_.values) m = saturate >> 63;
519       Записывает в r_.values значение (diff_sat & m) | (diff & ~m)
520       Ветка препроцессора — #else
521         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
522         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
522         Фрагмент с неоднозначным синтаксисом — i++)
523         Записывает в r_.values[i] значение simde_vqsubd_s64(a_.values[i], b_.values[i])
527     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100517"></a>

## simde_vqsubq_u8

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 537 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqsubq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 537–564

```
538 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
539   Возвращает vqsubq_u8(a, b)
540   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
541     Возвращает vec_subs(a, b)
542     Ветка препроцессора — #else
543       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
548       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
549         Записывает в r_.v128 значение wasm_u8x16_sub_sat(a_.v128, b_.v128)
550         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
551           Записывает в r_.m128i значение _mm_subs_epu8(a_.m128i, b_.m128i)
552           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
553             Записывает в r_.values значение a_.values - b_.values
554             Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values <= a_.values)
555             Ветка препроцессора — #else
556               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
557               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
557               Фрагмент с неоднозначным синтаксисом — i++)
558               Записывает в r_.values[i] значение simde_vqsubb_u8(a_.values[i], b_.values[i])
562       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100518"></a>

## simde_vqsubq_u16

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 572 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vqsubq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 572–599

```
573 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
574   Возвращает vqsubq_u16(a, b)
575   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
576     Возвращает vec_subs(a, b)
577     Ветка препроцессора — #else
578       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
583       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
584         Записывает в r_.v128 значение wasm_u16x8_sub_sat(a_.v128, b_.v128)
585         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
586           Записывает в r_.m128i значение _mm_subs_epu16(a_.m128i, b_.m128i)
587           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
588             Записывает в r_.values значение a_.values - b_.values
589             Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), r_.values <= a_.values)
590             Ветка препроцессора — #else
591               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
592               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
592               Фрагмент с неоднозначным синтаксисом — i++)
593               Записывает в r_.values[i] значение simde_vqsubh_u16(a_.values[i], b_.values[i])
597       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100519"></a>

## simde_vqsubq_u32

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 607 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vqsubq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 607–647

```
608 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
609   Возвращает vqsubq_u32(a, b)
610   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
611     Возвращает vec_subs(a, b)
612     Ветка препроцессора — #else
613       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
618       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
619         Объявляет — const __m128i i32_min = _mm_set1_epi32(INT32_MIN);
620         Объявляет — const __m128i difference = _mm_sub_epi32(a_.m128i, b_.m128i);
621         Записывает в r_.m128i значение _mm_and_si128( difference, _mm_xor_si128( _mm_cmpgt_epi32( _mm_xor_si128(difference, i32_min), _mm_xor_si128(a_.m128i, i32_min) ), _mm_set1_epi32(~INT32_C(0)) ) )
632         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
633           Записывает в r_.values значение a_.values - b_.values
634           Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (r_.values <= a_.values))
635           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
636             Записывает в r_.values значение a_.values - b_.values
637             Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (r_.values <= a_.values))
638             Ветка препроцессора — #else
639               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
640               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
640               Фрагмент с неоднозначным синтаксисом — i++)
641               Записывает в r_.values[i] значение simde_vqsubs_u32(a_.values[i], b_.values[i])
645       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100520"></a>

## simde_vqsubq_u64

Source/ThirdParty/simde/include/simde/arm/neon/qsub.h, строка 655 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vqsubq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 655–676

```
656 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
657   Возвращает vqsubq_u64(a, b)
658   Ветка препроцессора — #else
659     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
664     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
665       Записывает в r_.values значение a_.values - b_.values
666       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (r_.values <= a_.values))
667       Ветка препроцессора — #else
668         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
669         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
669         Фрагмент с неоднозначным синтаксисом — i++)
670         Записывает в r_.values[i] значение simde_vqsubd_u64(a_.values[i], b_.values[i])
674     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100521"></a>

## simde_vqtbl1_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 40 · function

```
simde_vqtbl1_u8(simde_uint8x16_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 40–66

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vqtbl1_u8(t, idx)
43   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44     Объявляет — uint8x8x2_t split;
45     Вызывает simde_memcpy(&split, &t, sizeof(split))
46     Возвращает vtbl2_u8(split, idx)
47     Ветка препроцессора — #else
48       Объявляет — simde_uint8x16_private t_ = simde_uint8x16_to_private(t);
49       Объявляет — simde_uint8x8_private r_, idx_ = simde_uint8x8_to_private(idx);
53       Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
54         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
55         Объявляет — __m128i r128 = _mm_shuffle_epi8(t_.m128i, _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(15))));
56         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
57         Ветка препроцессора — #else
58           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
59           Фрагмент с неоднозначным синтаксисом — i++)
60           Записывает в r_.values[i] значение (idx_.values[i] < 16) ? t_.values[idx_.values[i]] : 0
64       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100522"></a>

## simde_vqtbl1_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbl1_s8(simde_int8x16_t t,simde_uint8x8_t idx)
```

AST · строки 74–80

```
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
76   Возвращает vqtbl1_s8(t, idx)
77   Ветка препроцессора — #else
78     Возвращает simde_vreinterpret_s8_u8(simde_vqtbl1_u8(simde_vreinterpretq_u8_s8(t), idx))
```

<a id="sym-2100523"></a>

## simde_vqtbl2_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqtbl2_u8(simde_uint8x16x2_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 90–119

```
91 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
92   Возвращает vqtbl2_u8(t, idx)
93   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
94     Объявляет — uint8x8x4_t split;
95     Вызывает simde_memcpy(&split, &t, sizeof(split))
96     Возвращает vtbl4_u8(split, idx)
97     Ветка препроцессора — #else
98       Объявляет — simde_uint8x16_private t_[2] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]) };
99       Объявляет — simde_uint8x8_private r_, idx_ = simde_uint8x8_to_private(idx);
103       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
104         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
105         Записывает в idx128 значение _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(31)))
106         Объявляет — __m128i r128_0 = _mm_shuffle_epi8(t_[0].m128i, idx128);
107         Объявляет — __m128i r128_1 = _mm_shuffle_epi8(t_[1].m128i, idx128);
108         Объявляет — __m128i r128 = _mm_blendv_epi8(r128_0, r128_1, _mm_slli_epi32(idx128, 3));
109         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
110         Ветка препроцессора — #else
111           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
112           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
112           Фрагмент с неоднозначным синтаксисом — i++)
113           Записывает в r_.values[i] значение (idx_.values[i] < 32) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : 0
117       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100524"></a>

## simde_vqtbl2_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbl2_s8(simde_int8x16x2_t t,simde_uint8x8_t idx)
```

AST · строки 127–135

```
128 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
129   Возвращает vqtbl2_s8(t, idx)
130   Ветка препроцессора — #else
131     Объявляет — simde_uint8x16x2_t t_;
132     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
133     Возвращает simde_vreinterpret_s8_u8(simde_vqtbl2_u8(t_, idx))
```

<a id="sym-2100525"></a>

## simde_vqtbl3_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqtbl3_u8(simde_uint8x16x3_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 143–180

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
145   Возвращает vqtbl3_u8(t, idx)
146   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
147     Объявляет — uint8x8_t idx_hi = vsub_u8(idx, vdup_n_u8(32));
148     Объявляет — uint8x8x4_t split_lo;
149     Объявляет — uint8x8x2_t split_hi;
150     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
151     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
152     Объявляет — uint8x8_t lo = vtbl4_u8(split_lo, idx);
153     Объявляет — uint8x8_t hi = vtbl2_u8(split_hi, idx_hi);
154     Возвращает vorr_u8(lo, hi)
155     Ветка препроцессора — #else
156       Объявляет — simde_uint8x16_private t_[3] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]) };
158       Объявляет — simde_uint8x8_private r_, idx_ = simde_uint8x8_to_private(idx);
162       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
163         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
164         Записывает в idx128 значение _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(47)))
165         Объявляет — __m128i r128_0 = _mm_shuffle_epi8(t_[0].m128i, idx128);
166         Объявляет — __m128i r128_1 = _mm_shuffle_epi8(t_[1].m128i, idx128);
167         Объявляет — __m128i r128_01 = _mm_blendv_epi8(r128_0, r128_1, _mm_slli_epi32(idx128, 3));
168         Объявляет — __m128i r128_2 = _mm_shuffle_epi8(t_[2].m128i, idx128);
169         Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_2, _mm_slli_epi32(idx128, 2));
170         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
171         Ветка препроцессора — #else
172           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
173           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
173           Фрагмент с неоднозначным синтаксисом — i++)
174           Записывает в r_.values[i] значение (idx_.values[i] < 48) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : 0
178       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100526"></a>

## simde_vqtbl3_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbl3_s8(simde_int8x16x3_t t,simde_uint8x8_t idx)
```

AST · строки 188–196

```
189 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
190   Возвращает vqtbl3_s8(t, idx)
191   Ветка препроцессора — #else
192     Объявляет — simde_uint8x16x3_t t_;
193     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
194     Возвращает simde_vreinterpret_s8_u8(simde_vqtbl3_u8(t_, idx))
```

<a id="sym-2100527"></a>

## simde_vqtbl4_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 204 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqtbl4_u8(simde_uint8x16x4_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 204–244

```
205 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
206   Возвращает vqtbl4_u8(t, idx)
207   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
208     Объявляет — uint8x8_t idx_hi = vsub_u8(idx, vdup_n_u8(32));
209     Объявляет — uint8x8x4_t split_lo;
210     Объявляет — uint8x8x4_t split_hi;
211     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
212     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
213     Объявляет — uint8x8_t lo = vtbl4_u8(split_lo, idx);
214     Объявляет — uint8x8_t hi = vtbl4_u8(split_hi, idx_hi);
215     Возвращает vorr_u8(lo, hi)
216     Ветка препроцессора — #else
217       Объявляет — simde_uint8x16_private t_[4] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]), simde_uint8x16_to_private(t.val[3]) };
219       Объявляет — simde_uint8x8_private r_, idx_ = simde_uint8x8_to_private(idx);
223       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
224         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
225         Записывает в idx128 значение _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(63)))
226         Объявляет — __m128i idx128_shl3 = _mm_slli_epi32(idx128, 3);
227         Объявляет — __m128i r128_0 = _mm_shuffle_epi8(t_[0].m128i, idx128);
228         Объявляет — __m128i r128_1 = _mm_shuffle_epi8(t_[1].m128i, idx128);
229         Объявляет — __m128i r128_01 = _mm_blendv_epi8(r128_0, r128_1, idx128_shl3);
230         Объявляет — __m128i r128_2 = _mm_shuffle_epi8(t_[2].m128i, idx128);
231         Объявляет — __m128i r128_3 = _mm_shuffle_epi8(t_[3].m128i, idx128);
232         Объявляет — __m128i r128_23 = _mm_blendv_epi8(r128_2, r128_3, idx128_shl3);
233         Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_23, _mm_slli_epi32(idx128, 2));
234         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
235         Ветка препроцессора — #else
236           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
237           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
237           Фрагмент с неоднозначным синтаксисом — i++)
238           Записывает в r_.values[i] значение (idx_.values[i] < 64) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : 0
242       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100528"></a>

## simde_vqtbl4_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbl4_s8(simde_int8x16x4_t t,simde_uint8x8_t idx)
```

AST · строки 252–260

```
253 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
254   Возвращает vqtbl4_s8(t, idx)
255   Ветка препроцессора — #else
256     Объявляет — simde_uint8x16x4_t t_;
257     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
258     Возвращает simde_vreinterpret_s8_u8(simde_vqtbl4_u8(t_, idx))
```

<a id="sym-2100529"></a>

## simde_vqtbl1q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbl1q_u8(simde_uint8x16_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 270–300

```
271 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
272   Возвращает vqtbl1q_u8(t, idx)
273   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
274     Объявляет — uint8x8x2_t split;
275     Вызывает simde_memcpy(&split, &t, sizeof(split))
276     Объявляет — uint8x8_t lo = vtbl2_u8(split, vget_low_u8(idx));
277     Объявляет — uint8x8_t hi = vtbl2_u8(split, vget_high_u8(idx));
278     Возвращает vcombine_u8(lo, hi)
279     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
280       Возвращает vec_and(vec_perm(t, t, idx), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 16))))
281       Ветка препроцессора — #else
282         Объявляет — simde_uint8x16_private t_ = simde_uint8x16_to_private(t);
283         Объявляет — simde_uint8x16_private r_, idx_ = simde_uint8x16_to_private(idx);
287         Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
288           Записывает в r_.m128i значение _mm_shuffle_epi8(t_.m128i, _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(15))))
289           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
290             Записывает в r_.v128 значение wasm_i8x16_swizzle(t_.v128, idx_.v128)
291             Ветка препроцессора — #else
292               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
293               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
293               Фрагмент с неоднозначным синтаксисом — i++)
294               Записывает в r_.values[i] значение (idx_.values[i] < 16) ? t_.values[idx_.values[i]] : 0
298         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100530"></a>

## simde_vqtbl1q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 308 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbl1q_s8(simde_int8x16_t t,simde_uint8x16_t idx)
```

AST · строки 308–314

```
309 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
310   Возвращает vqtbl1q_s8(t, idx)
311   Ветка препроцессора — #else
312     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbl1q_u8(simde_vreinterpretq_u8_s8(t), idx))
```

<a id="sym-2100531"></a>

## simde_vqtbl2q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 324 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbl2q_u8(simde_uint8x16x2_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 324–359

```
325 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
326   Возвращает vqtbl2q_u8(t, idx)
327   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
328     Объявляет — uint8x8x4_t split;
329     Вызывает simde_memcpy(&split, &t, sizeof(split))
330     Объявляет — uint8x8_t lo = vtbl4_u8(split, vget_low_u8(idx));
331     Объявляет — uint8x8_t hi = vtbl4_u8(split, vget_high_u8(idx));
332     Возвращает vcombine_u8(lo, hi)
333     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
334       Возвращает vec_and(vec_perm(t.val[0], t.val[1], idx), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 32))))
336       Ветка препроцессора — #else
337         Объявляет — simde_uint8x16_private t_[2] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]) };
338         Объявляет — simde_uint8x16_private r_, idx_ = simde_uint8x16_to_private(idx);
342         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
343           Записывает в idx_.m128i значение _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(31)))
344           Объявляет — __m128i r_0 = _mm_shuffle_epi8(t_[0].m128i, idx_.m128i);
345           Объявляет — __m128i r_1 = _mm_shuffle_epi8(t_[1].m128i, idx_.m128i);
346           Записывает в r_.m128i значение _mm_blendv_epi8(r_0, r_1, _mm_slli_epi32(idx_.m128i, 3))
347           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
348             Записывает в r_.v128 значение wasm_v128_or(wasm_i8x16_swizzle(t_[0].v128, idx_.v128), wasm_i8x16_swizzle(t_[1].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(16))))
350             Ветка препроцессора — #else
351               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
352               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
352               Фрагмент с неоднозначным синтаксисом — i++)
353               Записывает в r_.values[i] значение (idx_.values[i] < 32) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : 0
357         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100532"></a>

## simde_vqtbl2q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 367 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbl2q_s8(simde_int8x16x2_t t,simde_uint8x16_t idx)
```

AST · строки 367–375

```
368 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
369   Возвращает vqtbl2q_s8(t, idx)
370   Ветка препроцессора — #else
371     Объявляет — simde_uint8x16x2_t t_;
372     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
373     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbl2q_u8(t_, idx))
```

<a id="sym-2100533"></a>

## simde_vqtbl3q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 383 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbl3q_u8(simde_uint8x16x3_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 383–429

```
384 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
385   Возвращает vqtbl3q_u8(t, idx)
386   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
387     Объявляет — uint8x16_t idx_hi = vsubq_u8(idx, vdupq_n_u8(32));
388     Объявляет — uint8x8x4_t split_lo;
389     Объявляет — uint8x8x2_t split_hi;
390     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
391     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
392     Объявляет — uint8x8_t hi_lo = vtbl2_u8(split_hi, vget_low_u8(idx_hi));
393     Объявляет — uint8x8_t hi_hi = vtbl2_u8(split_hi, vget_high_u8(idx_hi));
394     Объявляет — uint8x8_t lo = vtbx4_u8(hi_lo, split_lo, vget_low_u8(idx));
395     Объявляет — uint8x8_t hi = vtbx4_u8(hi_hi, split_lo, vget_high_u8(idx));
396     Возвращает vcombine_u8(lo, hi)
397     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
398       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
398       Записывает в r_01 значение vec_perm(t.val[0], t.val[1], idx)
399       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
399       Записывает в r_2 значение vec_perm(t.val[2], t.val[2], idx)
400       Возвращает vec_and(vec_sel(r_01, r_2, vec_cmpgt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 31)))), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 48))))
402       Ветка препроцессора — #else
403         Объявляет — simde_uint8x16_private t_[3] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]) };
405         Объявляет — simde_uint8x16_private r_, idx_ = simde_uint8x16_to_private(idx);
409         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
410           Записывает в idx_.m128i значение _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(47)))
411           Объявляет — __m128i r_0 = _mm_shuffle_epi8(t_[0].m128i, idx_.m128i);
412           Объявляет — __m128i r_1 = _mm_shuffle_epi8(t_[1].m128i, idx_.m128i);
413           Объявляет — __m128i r_01 = _mm_blendv_epi8(r_0, r_1, _mm_slli_epi32(idx_.m128i, 3));
414           Объявляет — __m128i r_2 = _mm_shuffle_epi8(t_[2].m128i, idx_.m128i);
415           Записывает в r_.m128i значение _mm_blendv_epi8(r_01, r_2, _mm_slli_epi32(idx_.m128i, 2))
416           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
417             Записывает в r_.v128 значение wasm_v128_or(wasm_v128_or(wasm_i8x16_swizzle(t_[0].v128, idx_.v128), wasm_i8x16_swizzle(t_[1].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(16)))), wasm_i8x16_swizzle(t_[2].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(32))))
420             Ветка препроцессора — #else
421               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
422               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
422               Фрагмент с неоднозначным синтаксисом — i++)
423               Записывает в r_.values[i] значение (idx_.values[i] < 48) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : 0
427         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100534"></a>

## simde_vqtbl3q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 437 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbl3q_s8(simde_int8x16x3_t t,simde_uint8x16_t idx)
```

AST · строки 437–445

```
438 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
439   Возвращает vqtbl3q_s8(t, idx)
440   Ветка препроцессора — #else
441     Объявляет — simde_uint8x16x3_t t_;
442     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
443     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbl3q_u8(t_, idx))
```

<a id="sym-2100535"></a>

## simde_vqtbl4q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 453 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbl4q_u8(simde_uint8x16x4_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 453–503

```
454 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
455   Возвращает vqtbl4q_u8(t, idx)
456   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
457     Объявляет — uint8x16_t idx_hi = vsubq_u8(idx, vdupq_n_u8(32));
458     Объявляет — uint8x8x4_t split_lo;
459     Объявляет — uint8x8x4_t split_hi;
460     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
461     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
462     Объявляет — uint8x8_t lo_lo = vtbl4_u8(split_lo, vget_low_u8(idx));
463     Объявляет — uint8x8_t lo_hi = vtbl4_u8(split_lo, vget_high_u8(idx));
464     Объявляет — uint8x8_t lo = vtbx4_u8(lo_lo, split_hi, vget_low_u8(idx_hi));
465     Объявляет — uint8x8_t hi = vtbx4_u8(lo_hi, split_hi, vget_high_u8(idx_hi));
466     Возвращает vcombine_u8(lo, hi)
467     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
468       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
468       Записывает в r_01 значение vec_perm(t.val[0], t.val[1], idx)
469       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
469       Записывает в r_23 значение vec_perm(t.val[2], t.val[3], idx)
470       Возвращает vec_and(vec_sel(r_01, r_23, vec_cmpgt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 31)))), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 64))))
472       Ветка препроцессора — #else
473         Объявляет — simde_uint8x16_private t_[4] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]), simde_uint8x16_to_private(t.val[3]) };
475         Объявляет — simde_uint8x16_private r_, idx_ = simde_uint8x16_to_private(idx);
479         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
480           Записывает в idx_.m128i значение _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(63)))
481           Объявляет — __m128i idx_shl3 = _mm_slli_epi32(idx_.m128i, 3);
482           Объявляет — __m128i r_0 = _mm_shuffle_epi8(t_[0].m128i, idx_.m128i);
483           Объявляет — __m128i r_1 = _mm_shuffle_epi8(t_[1].m128i, idx_.m128i);
484           Объявляет — __m128i r_01 = _mm_blendv_epi8(r_0, r_1, idx_shl3);
485           Объявляет — __m128i r_2 = _mm_shuffle_epi8(t_[2].m128i, idx_.m128i);
486           Объявляет — __m128i r_3 = _mm_shuffle_epi8(t_[3].m128i, idx_.m128i);
487           Объявляет — __m128i r_23 = _mm_blendv_epi8(r_2, r_3, idx_shl3);
488           Записывает в r_.m128i значение _mm_blendv_epi8(r_01, r_23, _mm_slli_epi32(idx_.m128i, 2))
489           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
490             Записывает в r_.v128 значение wasm_v128_or(wasm_v128_or(wasm_i8x16_swizzle(t_[0].v128, idx_.v128), wasm_i8x16_swizzle(t_[1].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(16)))), wasm_v128_or(wasm_i8x16_swizzle(t_[2].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(32))), wasm_i8x16_swizzle(t_[3].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(48)))))
494             Ветка препроцессора — #else
495               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
496               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
496               Фрагмент с неоднозначным синтаксисом — i++)
497               Записывает в r_.values[i] значение (idx_.values[i] < 64) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : 0
501         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100536"></a>

## simde_vqtbl4q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbl.h, строка 511 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbl4q_s8(simde_int8x16x4_t t,simde_uint8x16_t idx)
```

AST · строки 511–519

```
512 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
513   Возвращает vqtbl4q_s8(t, idx)
514   Ветка препроцессора — #else
515     Объявляет — simde_uint8x16x4_t t_;
516     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
517     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbl4q_u8(t_, idx))
```

<a id="sym-2100537"></a>

## simde_vqtbx1_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 40 · function

```
simde_vqtbx1_u8(simde_uint8x8_t a,simde_uint8x16_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 40–69

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vqtbx1_u8(a, t, idx)
43   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44     Объявляет — uint8x8x2_t split;
45     Вызывает simde_memcpy(&split, &t, sizeof(split))
46     Возвращает vtbx2_u8(a, split, idx)
47     Ветка препроцессора — #else
48       Объявляет — simde_uint8x16_private t_ = simde_uint8x16_to_private(t);
49       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), idx_ = simde_uint8x8_to_private(idx);
54       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
55         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
56         Записывает в idx128 значение _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(15)))
57         Объявляет — __m128i r128 = _mm_shuffle_epi8(t_.m128i, idx128);
58         Записывает в r128 значение _mm_blendv_epi8(r128, _mm_set1_epi64(a_.m64), idx128)
59         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
60         Ветка препроцессора — #else
61           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
62           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
62           Фрагмент с неоднозначным синтаксисом — i++)
63           Записывает в r_.values[i] значение (idx_.values[i] < 16) ? t_.values[idx_.values[i]] : a_.values[i]
67       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100538"></a>

## simde_vqtbx1_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbx1_s8(simde_int8x8_t a,simde_int8x16_t t,simde_uint8x8_t idx)
```

AST · строки 77–83

```
78 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
79   Возвращает vqtbx1_s8(a, t, idx)
80   Ветка препроцессора — #else
81     Возвращает simde_vreinterpret_s8_u8(simde_vqtbx1_u8(simde_vreinterpret_u8_s8(a), simde_vreinterpretq_u8_s8(t), idx))
```

<a id="sym-2100539"></a>

## simde_vqtbx2_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqtbx2_u8(simde_uint8x8_t a,simde_uint8x16x2_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 93–124

```
94 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
95   Возвращает vqtbx2_u8(a, t, idx)
96   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
97     Объявляет — uint8x8x4_t split;
98     Вызывает simde_memcpy(&split, &t, sizeof(split))
99     Возвращает vtbx4_u8(a, split, idx)
100     Ветка препроцессора — #else
101       Объявляет — simde_uint8x16_private t_[2] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]) };
102       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), idx_ = simde_uint8x8_to_private(idx);
107       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
108         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
109         Записывает в idx128 значение _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(31)))
110         Объявляет — __m128i r128_0 = _mm_shuffle_epi8(t_[0].m128i, idx128);
111         Объявляет — __m128i r128_1 = _mm_shuffle_epi8(t_[1].m128i, idx128);
112         Объявляет — __m128i r128 = _mm_blendv_epi8(r128_0, r128_1, _mm_slli_epi32(idx128, 3));
113         Записывает в r128 значение _mm_blendv_epi8(r128, _mm_set1_epi64(a_.m64), idx128)
114         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
115         Ветка препроцессора — #else
116           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
117           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
117           Фрагмент с неоднозначным синтаксисом — i++)
118           Записывает в r_.values[i] значение (idx_.values[i] < 32) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : a_.values[i]
122       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100540"></a>

## simde_vqtbx2_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 132 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbx2_s8(simde_int8x8_t a,simde_int8x16x2_t t,simde_uint8x8_t idx)
```

AST · строки 132–140

```
133 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
134   Возвращает vqtbx2_s8(a, t, idx)
135   Ветка препроцессора — #else
136     Объявляет — simde_uint8x16x2_t t_;
137     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
138     Возвращает simde_vreinterpret_s8_u8(simde_vqtbx2_u8(simde_vreinterpret_u8_s8(a), t_, idx))
```

<a id="sym-2100541"></a>

## simde_vqtbx3_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 148 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqtbx3_u8(simde_uint8x8_t a,simde_uint8x16x3_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 148–185

```
149 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
150   Возвращает vqtbx3_u8(a, t, idx)
151   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
152     Объявляет — uint8x8_t idx_hi = vsub_u8(idx, vdup_n_u8(32));
153     Объявляет — uint8x8x4_t split_lo;
154     Объявляет — uint8x8x2_t split_hi;
155     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
156     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
157     Объявляет — uint8x8_t hi = vtbx2_u8(a, split_hi, idx_hi);
158     Возвращает vtbx4_u8(hi, split_lo, idx)
159     Ветка препроцессора — #else
160       Объявляет — simde_uint8x16_private t_[3] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]) };
161       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), idx_ = simde_uint8x8_to_private(idx);
166       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
167         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
168         Записывает в idx128 значение _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(47)))
169         Объявляет — __m128i r128_0 = _mm_shuffle_epi8(t_[0].m128i, idx128);
170         Объявляет — __m128i r128_1 = _mm_shuffle_epi8(t_[1].m128i, idx128);
171         Объявляет — __m128i r128_01 = _mm_blendv_epi8(r128_0, r128_1, _mm_slli_epi32(idx128, 3));
172         Объявляет — __m128i r128_2 = _mm_shuffle_epi8(t_[2].m128i, idx128);
173         Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_2, _mm_slli_epi32(idx128, 2));
174         Записывает в r128 значение _mm_blendv_epi8(r128, _mm_set1_epi64(a_.m64), idx128)
175         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
176         Ветка препроцессора — #else
177           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
178           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
178           Фрагмент с неоднозначным синтаксисом — i++)
179           Записывает в r_.values[i] значение (idx_.values[i] < 48) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : a_.values[i]
183       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100542"></a>

## simde_vqtbx3_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 193 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbx3_s8(simde_int8x8_t a,simde_int8x16x3_t t,simde_uint8x8_t idx)
```

AST · строки 193–201

```
194 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
195   Возвращает vqtbx3_s8(a, t, idx)
196   Ветка препроцессора — #else
197     Объявляет — simde_uint8x16x3_t t_;
198     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
199     Возвращает simde_vreinterpret_s8_u8(simde_vqtbx3_u8(simde_vreinterpret_u8_s8(a), t_, idx))
```

<a id="sym-2100543"></a>

## simde_vqtbx4_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vqtbx4_u8(simde_uint8x8_t a,simde_uint8x16x4_t t,simde_uint8x8_t idx)
```

AST с фрагментами · строки 209–249

```
210 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
211   Возвращает vqtbx4_u8(a, t, idx)
212   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
213     Объявляет — uint8x8_t idx_hi = vsub_u8(idx, vdup_n_u8(32));
214     Объявляет — uint8x8x4_t split_lo;
215     Объявляет — uint8x8x4_t split_hi;
216     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
217     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
218     Объявляет — uint8x8_t lo = vtbx4_u8(a, split_lo, idx);
219     Возвращает vtbx4_u8(lo, split_hi, idx_hi)
220     Ветка препроцессора — #else
221       Объявляет — simde_uint8x16_private t_[4] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]), simde_uint8x16_to_private(t.val[3]) };
222       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), idx_ = simde_uint8x8_to_private(idx);
227       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
228         Объявляет — __m128i idx128 = _mm_set1_epi64(idx_.m64);
229         Записывает в idx128 значение _mm_or_si128(idx128, _mm_cmpgt_epi8(idx128, _mm_set1_epi8(63)))
230         Объявляет — __m128i idx128_shl3 = _mm_slli_epi32(idx128, 3);
231         Объявляет — __m128i r128_0 = _mm_shuffle_epi8(t_[0].m128i, idx128);
232         Объявляет — __m128i r128_1 = _mm_shuffle_epi8(t_[1].m128i, idx128);
233         Объявляет — __m128i r128_01 = _mm_blendv_epi8(r128_0, r128_1, idx128_shl3);
234         Объявляет — __m128i r128_2 = _mm_shuffle_epi8(t_[2].m128i, idx128);
235         Объявляет — __m128i r128_3 = _mm_shuffle_epi8(t_[3].m128i, idx128);
236         Объявляет — __m128i r128_23 = _mm_blendv_epi8(r128_2, r128_3, idx128_shl3);
237         Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_23, _mm_slli_epi32(idx128, 2));
238         Записывает в r128 значение _mm_blendv_epi8(r128, _mm_set1_epi64(a_.m64), idx128)
239         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
240         Ветка препроцессора — #else
241           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
242           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
242           Фрагмент с неоднозначным синтаксисом — i++)
243           Записывает в r_.values[i] значение (idx_.values[i] < 64) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : a_.values[i]
247       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100544"></a>

## simde_vqtbx4_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 257 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vqtbx4_s8(simde_int8x8_t a,simde_int8x16x4_t t,simde_uint8x8_t idx)
```

AST · строки 257–265

```
258 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
259   Возвращает vqtbx4_s8(a, t, idx)
260   Ветка препроцессора — #else
261     Объявляет — simde_uint8x16x4_t t_;
262     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
263     Возвращает simde_vreinterpret_s8_u8(simde_vqtbx4_u8(simde_vreinterpret_u8_s8(a), t_, idx))
```

<a id="sym-2100545"></a>

## simde_vqtbx1q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 275 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbx1q_u8(simde_uint8x16_t a,simde_uint8x16_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 275–310

```
276 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
277   Возвращает vqtbx1q_u8(a, t, idx)
278   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
279     Объявляет — uint8x8x2_t split;
280     Вызывает simde_memcpy(&split, &t, sizeof(split))
281     Объявляет — uint8x8_t lo = vtbx2_u8(vget_low_u8(a), split, vget_low_u8(idx));
282     Объявляет — uint8x8_t hi = vtbx2_u8(vget_high_u8(a), split, vget_high_u8(idx));
283     Возвращает vcombine_u8(lo, hi)
284     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
285       Возвращает vec_sel(a, vec_perm(t, t, idx), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 16))))
288       Ветка препроцессора — #else
289         Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), t_ = simde_uint8x16_to_private(t), idx_ = simde_uint8x16_to_private(idx);
295         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
296           Записывает в idx_.m128i значение _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(15)))
297           Записывает в r_.m128i значение _mm_blendv_epi8(_mm_shuffle_epi8(t_.m128i, idx_.m128i), a_.m128i, idx_.m128i)
298           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
299             Записывает в r_.v128 значение wasm_v128_or(wasm_i8x16_swizzle(t_.v128, idx_.v128), wasm_v128_and(a_.v128, wasm_u8x16_gt(idx_.v128, wasm_i8x16_splat(15))))
301             Ветка препроцессора — #else
302               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
303               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
303               Фрагмент с неоднозначным синтаксисом — i++)
304               Записывает в r_.values[i] значение (idx_.values[i] < 16) ? t_.values[idx_.values[i]] : a_.values[i]
308         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100546"></a>

## simde_vqtbx1q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 318 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbx1q_s8(simde_int8x16_t a,simde_int8x16_t t,simde_uint8x16_t idx)
```

AST · строки 318–324

```
319 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
320   Возвращает vqtbx1q_s8(a, t, idx)
321   Ветка препроцессора — #else
322     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbx1q_u8(simde_vreinterpretq_u8_s8(a), simde_vreinterpretq_u8_s8(t), idx))
```

<a id="sym-2100547"></a>

## simde_vqtbx2q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 334 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbx2q_u8(simde_uint8x16_t a,simde_uint8x16x2_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 334–372

```
335 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
336   Возвращает vqtbx2q_u8(a, t, idx)
337   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
338     Объявляет — uint8x8x4_t split;
339     Вызывает simde_memcpy(&split, &t, sizeof(split))
340     Объявляет — uint8x8_t lo = vtbx4_u8(vget_low_u8(a), split, vget_low_u8(idx));
341     Объявляет — uint8x8_t hi = vtbx4_u8(vget_high_u8(a), split, vget_high_u8(idx));
342     Возвращает vcombine_u8(lo, hi)
343     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
344       Возвращает vec_sel(a, vec_perm(t.val[0], t.val[1], idx), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 32))))
346       Ветка препроцессора — #else
347         Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), t_[2] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]) }, idx_ = simde_uint8x16_to_private(idx);
353         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
354           Записывает в idx_.m128i значение _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(31)))
355           Объявляет — __m128i r_0 = _mm_shuffle_epi8(t_[0].m128i, idx_.m128i);
356           Объявляет — __m128i r_1 = _mm_shuffle_epi8(t_[1].m128i, idx_.m128i);
357           Объявляет — __m128i r = _mm_blendv_epi8(r_0, r_1, _mm_slli_epi32(idx_.m128i, 3));
358           Записывает в r_.m128i значение _mm_blendv_epi8(r, a_.m128i, idx_.m128i)
359           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
360             Записывает в r_.v128 значение wasm_v128_or(wasm_v128_or(wasm_i8x16_swizzle(t_[0].v128, idx_.v128), wasm_i8x16_swizzle(t_[1].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(16)))), wasm_v128_and(a_.v128, wasm_u8x16_gt(idx_.v128, wasm_i8x16_splat(31))))
363             Ветка препроцессора — #else
364               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
365               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
365               Фрагмент с неоднозначным синтаксисом — i++)
366               Записывает в r_.values[i] значение (idx_.values[i] < 32) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : a_.values[i]
370         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100548"></a>

## simde_vqtbx2q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 380 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbx2q_s8(simde_int8x16_t a,simde_int8x16x2_t t,simde_uint8x16_t idx)
```

AST · строки 380–388

```
381 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
382   Возвращает vqtbx2q_s8(a, t, idx)
383   Ветка препроцессора — #else
384     Объявляет — simde_uint8x16x2_t t_;
385     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
386     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbx2q_u8(simde_vreinterpretq_u8_s8(a), t_, idx))
```

<a id="sym-2100549"></a>

## simde_vqtbx3q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 396 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbx3q_u8(simde_uint8x16_t a,simde_uint8x16x3_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 396–445

```
397 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
398   Возвращает vqtbx3q_u8(a, t, idx)
399   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
400     Объявляет — uint8x16_t idx_hi = vsubq_u8(idx, vdupq_n_u8(32));
401     Объявляет — uint8x8x4_t split_lo;
402     Объявляет — uint8x8x2_t split_hi;
403     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
404     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
405     Объявляет — uint8x8_t hi_lo = vtbx2_u8(vget_low_u8(a), split_hi, vget_low_u8(idx_hi));
406     Объявляет — uint8x8_t hi_hi = vtbx2_u8(vget_high_u8(a), split_hi, vget_high_u8(idx_hi));
407     Объявляет — uint8x8_t lo_lo = vtbx4_u8(hi_lo, split_lo, vget_low_u8(idx));
408     Объявляет — uint8x8_t lo_hi = vtbx4_u8(hi_hi, split_lo, vget_high_u8(idx));
409     Возвращает vcombine_u8(lo_lo, lo_hi)
410     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
411       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
411       Записывает в r_01 значение vec_perm(t.val[0], t.val[1], idx)
412       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
412       Записывает в r_2 значение vec_perm(t.val[2], t.val[2], idx)
413       Возвращает vec_sel(a, vec_sel(r_01, r_2, vec_cmpgt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 31)))), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 48))))
416       Ветка препроцессора — #else
417         Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), t_[3] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]) }, idx_ = simde_uint8x16_to_private(idx);
423         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
424           Записывает в idx_.m128i значение _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(47)))
425           Объявляет — __m128i r_0 = _mm_shuffle_epi8(t_[0].m128i, idx_.m128i);
426           Объявляет — __m128i r_1 = _mm_shuffle_epi8(t_[1].m128i, idx_.m128i);
427           Объявляет — __m128i r_01 = _mm_blendv_epi8(r_0, r_1, _mm_slli_epi32(idx_.m128i, 3));
428           Объявляет — __m128i r_2 = _mm_shuffle_epi8(t_[2].m128i, idx_.m128i);
429           Объявляет — __m128i r = _mm_blendv_epi8(r_01, r_2, _mm_slli_epi32(idx_.m128i, 2));
430           Записывает в r_.m128i значение _mm_blendv_epi8(r, a_.m128i, idx_.m128i)
431           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
432             Записывает в r_.v128 значение wasm_v128_or(wasm_v128_or(wasm_i8x16_swizzle(t_[0].v128, idx_.v128), wasm_i8x16_swizzle(t_[1].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(16)))), wasm_v128_or(wasm_i8x16_swizzle(t_[2].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(32))) , wasm_v128_and(a_.v128, wasm_u8x16_gt(idx_.v128, wasm_i8x16_splat(47)))))
436             Ветка препроцессора — #else
437               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
438               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
438               Фрагмент с неоднозначным синтаксисом — i++)
439               Записывает в r_.values[i] значение (idx_.values[i] < 48) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : a_.values[i]
443         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100550"></a>

## simde_vqtbx3q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 453 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbx3q_s8(simde_int8x16_t a,simde_int8x16x3_t t,simde_uint8x16_t idx)
```

AST · строки 453–461

```
454 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
455   Возвращает vqtbx3q_s8(a, t, idx)
456   Ветка препроцессора — #else
457     Объявляет — simde_uint8x16x3_t t_;
458     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
459     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbx3q_u8(simde_vreinterpretq_u8_s8(a), t_, idx))
```

<a id="sym-2100551"></a>

## simde_vqtbx4q_u8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 469 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vqtbx4q_u8(simde_uint8x16_t a,simde_uint8x16x4_t t,simde_uint8x16_t idx)
```

AST с фрагментами · строки 469–522

```
470 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
471   Возвращает vqtbx4q_u8(a, t, idx)
472   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
473     Объявляет — uint8x16_t idx_hi = vsubq_u8(idx, vdupq_n_u8(32));
474     Объявляет — uint8x8x4_t split_lo;
475     Объявляет — uint8x8x4_t split_hi;
476     Вызывает simde_memcpy(&split_lo, &t.val[0], sizeof(split_lo))
477     Вызывает simde_memcpy(&split_hi, &t.val[2], sizeof(split_hi))
478     Объявляет — uint8x8_t lo_lo = vtbx4_u8(vget_low_u8(a), split_lo, vget_low_u8(idx));
479     Объявляет — uint8x8_t lo_hi = vtbx4_u8(vget_high_u8(a), split_lo, vget_high_u8(idx));
480     Объявляет — uint8x8_t lo = vtbx4_u8(lo_lo, split_hi, vget_low_u8(idx_hi));
481     Объявляет — uint8x8_t hi = vtbx4_u8(lo_hi, split_hi, vget_high_u8(idx_hi));
482     Возвращает vcombine_u8(lo, hi)
483     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
484       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
484       Записывает в r_01 значение vec_perm(t.val[0], t.val[1], idx)
485       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
485       Записывает в r_23 значение vec_perm(t.val[2], t.val[3], idx)
486       Возвращает vec_sel(a, vec_sel(r_01, r_23, vec_cmpgt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 31)))), vec_cmplt(idx, vec_splats(HEDLEY_STATIC_CAST(unsigned char, 64))))
489       Ветка препроцессора — #else
490         Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), t_[4] = { simde_uint8x16_to_private(t.val[0]), simde_uint8x16_to_private(t.val[1]), simde_uint8x16_to_private(t.val[2]), simde_uint8x16_to_private(t.val[3]) }, idx_ = simde_uint8x16_to_private(idx);
496         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
497           Записывает в idx_.m128i значение _mm_or_si128(idx_.m128i, _mm_cmpgt_epi8(idx_.m128i, _mm_set1_epi8(63)))
498           Объявляет — __m128i idx_shl3 = _mm_slli_epi32(idx_.m128i, 3);
499           Объявляет — __m128i r_0 = _mm_shuffle_epi8(t_[0].m128i, idx_.m128i);
500           Объявляет — __m128i r_1 = _mm_shuffle_epi8(t_[1].m128i, idx_.m128i);
501           Объявляет — __m128i r_01 = _mm_blendv_epi8(r_0, r_1, idx_shl3);
502           Объявляет — __m128i r_2 = _mm_shuffle_epi8(t_[2].m128i, idx_.m128i);
503           Объявляет — __m128i r_3 = _mm_shuffle_epi8(t_[3].m128i, idx_.m128i);
504           Объявляет — __m128i r_23 = _mm_blendv_epi8(r_2, r_3, idx_shl3);
505           Объявляет — __m128i r = _mm_blendv_epi8(r_01, r_23, _mm_slli_epi32(idx_.m128i, 2));
506           Записывает в r_.m128i значение _mm_blendv_epi8(r, a_.m128i, idx_.m128i)
507           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
508             Записывает в r_.v128 значение wasm_v128_or(wasm_v128_or(wasm_v128_or(wasm_i8x16_swizzle(t_[0].v128, idx_.v128), wasm_i8x16_swizzle(t_[1].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(16)))), wasm_v128_or(wasm_i8x16_swizzle(t_[2].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(32))), wasm_i8x16_swizzle(t_[3].v128, wasm_i8x16_sub(idx_.v128, wasm_i8x16_splat(48))))), wasm_v128_and(a_.v128, wasm_u8x16_gt(idx_.v128, wasm_i8x16_splat(63))))
513             Ветка препроцессора — #else
514               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
515               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
515               Фрагмент с неоднозначным синтаксисом — i++)
516               Записывает в r_.values[i] значение (idx_.values[i] < 64) ? t_[idx_.values[i] / 16].values[idx_.values[i] & 15] : a_.values[i]
520         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100552"></a>

## simde_vqtbx4q_s8

Source/ThirdParty/simde/include/simde/arm/neon/qtbx.h, строка 530 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vqtbx4q_s8(simde_int8x16_t a,simde_int8x16x4_t t,simde_uint8x16_t idx)
```

AST · строки 530–538

```
531 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
532   Возвращает vqtbx4q_s8(a, t, idx)
533   Ветка препроцессора — #else
534     Объявляет — simde_uint8x16x4_t t_;
535     Вызывает simde_memcpy(&t_, &t, sizeof(t_))
536     Возвращает simde_vreinterpretq_s8_u8(simde_vqtbx4q_u8(simde_vreinterpretq_u8_s8(a), t_, idx))
```

<a id="sym-2100553"></a>

## simde_vrbit_u8

Source/ThirdParty/simde/include/simde/arm/neon/rbit.h, строка 44 · function

```
simde_vrbit_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 44–77

```
45 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
46   Возвращает vrbit_u8(a)
47   Ветка препроцессора — #else
48     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
52     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && defined(SIMDE_X86_GFNI_NATIVE)
53       Объявляет — __m128i tmp = _mm_movpi64_epi64(a_.m64);
54       Записывает в tmp значение _mm_gf2p8affine_epi64_epi8(tmp, _mm_set1_epi64x(HEDLEY_STATIC_CAST(int64_t, UINT64_C(0x8040201008040201))), 0)
55       Записывает в r_.m64 значение _mm_movepi64_pi64(tmp)
56       Ветка препроцессора — #elif defined(SIMDE_X86_MMX_NATIVE)
57         Объявляет — __m64 mask;
58         Записывает в mask значение _mm_set1_pi8(0x55)
59         Записывает в a_.m64 значение _mm_or_si64(_mm_andnot_si64(mask, _mm_slli_pi16(a_.m64, 1)), _mm_and_si64(mask, _mm_srli_pi16(a_.m64, 1)))
60         Записывает в mask значение _mm_set1_pi8(0x33)
61         Записывает в a_.m64 значение _mm_or_si64(_mm_andnot_si64(mask, _mm_slli_pi16(a_.m64, 2)), _mm_and_si64(mask, _mm_srli_pi16(a_.m64, 2)))
62         Записывает в mask значение _mm_set1_pi8(0x0F)
63         Записывает в r_.m64 значение _mm_or_si64(_mm_andnot_si64(mask, _mm_slli_pi16(a_.m64, 4)), _mm_and_si64(mask, _mm_srli_pi16(a_.m64, 4)))
64         Ветка препроцессора — #else
65           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
66           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
66           Фрагмент с неоднозначным синтаксисом — i++)
67           Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_bitreverse8) && !defined(HEDLEY_IBM_VERSION)
68             Записывает в r_.values[i] значение __builtin_bitreverse8(a_.values[i])
69             Ветка препроцессора — #else
70               Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, (((a_.values[i] * UINT64_C(0x80200802)) & UINT64_C(0x0884422110)) * UINT64_C(0x0101010101)) >> 32)
75     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100554"></a>

## simde_vrbit_s8

Source/ThirdParty/simde/include/simde/arm/neon/rbit.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vrbit_s8(simde_int8x8_t a)
```

AST · строки 85–91

```
86 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
87   Возвращает vrbit_s8(a)
88   Ветка препроцессора — #else
89     Возвращает simde_vreinterpret_s8_u8(simde_vrbit_u8(simde_vreinterpret_u8_s8(a)))
```

<a id="sym-2100555"></a>

## simde_vrbitq_u8

Source/ThirdParty/simde/include/simde/arm/neon/rbit.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vrbitq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 99–142

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
101   Возвращает vrbitq_u8(a)
102   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
103     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
103     Операция — shift
104     Записывает в shift значение vec_splat_u8(1)
105     Записывает в a значение vec_sel(vec_sl(a, shift), vec_sr(a, shift), vec_splats(HEDLEY_STATIC_CAST(unsigned char, 0x55)))
106     Записывает в shift значение vec_splat_u8(2)
107     Записывает в a значение vec_sel(vec_sl(a, shift), vec_sr(a, shift), vec_splats(HEDLEY_STATIC_CAST(unsigned char, 0x33)))
108     Записывает в shift значение vec_splat_u8(4)
109     Возвращает vec_or(vec_sl(a, shift), vec_sr(a, shift))
110     Ветка препроцессора — #else
111       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
115       Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE)
116         Записывает в r_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set1_epi64x(HEDLEY_STATIC_CAST(int64_t, UINT64_C(0x8040201008040201))), 0)
117         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
118           Объявляет — __m128i mask;
119           Записывает в mask значение _mm_set1_epi8(0x55)
120           Записывает в a_.m128i значение _mm_or_si128(_mm_andnot_si128(mask, _mm_slli_epi16(a_.m128i, 1)), _mm_and_si128(mask, _mm_srli_epi16(a_.m128i, 1)))
121           Записывает в mask значение _mm_set1_epi8(0x33)
122           Записывает в a_.m128i значение _mm_or_si128(_mm_andnot_si128(mask, _mm_slli_epi16(a_.m128i, 2)), _mm_and_si128(mask, _mm_srli_epi16(a_.m128i, 2)))
123           Записывает в mask значение _mm_set1_epi8(0x0F)
124           Записывает в r_.m128i значение _mm_or_si128(_mm_andnot_si128(mask, _mm_slli_epi16(a_.m128i, 4)), _mm_and_si128(mask, _mm_srli_epi16(a_.m128i, 4)))
125           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
126             Записывает в a_.v128 значение wasm_v128_bitselect(wasm_u8x16_shr(a_.v128, 1), wasm_i8x16_shl(a_.v128, 1), wasm_i8x16_splat(0x55))
127             Записывает в a_.v128 значение wasm_v128_bitselect(wasm_u8x16_shr(a_.v128, 2), wasm_i8x16_shl(a_.v128, 2), wasm_i8x16_splat(0x33))
128             Записывает в r_.v128 значение wasm_v128_or(wasm_u8x16_shr(a_.v128, 4), wasm_i8x16_shl(a_.v128, 4))
129             Ветка препроцессора — #else
130               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
131               Фрагмент с неоднозначным синтаксисом — i++)
132               Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_bitreverse8) && !defined(HEDLEY_IBM_VERSION)
133                 Записывает в r_.values[i] значение __builtin_bitreverse8(a_.values[i])
134                 Ветка препроцессора — #else
135                   Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, (((a_.values[i] * UINT64_C(0x80200802)) & UINT64_C(0x0884422110)) * UINT64_C(0x0101010101)) >> 32)
140       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100556"></a>

## simde_vrbitq_s8

Source/ThirdParty/simde/include/simde/arm/neon/rbit.h, строка 150 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vrbitq_s8(simde_int8x16_t a)
```

AST · строки 150–156

```
151 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
152   Возвращает vrbitq_s8(a)
153   Ветка препроцессора — #else
154     Возвращает simde_vreinterpretq_s8_u8(simde_vrbitq_u8(simde_vreinterpretq_u8_s8(a)))
```

<a id="sym-2100557"></a>

## simde_vrecpes_f32

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 39 · function

```
simde_vrecpes_f32(simde_float32_t a)
```

AST · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vrecpes_f32(a)
42   Ветка препроцессора — #else
43     Возвращает SIMDE_FLOAT32_C(1.0) / a
```

<a id="sym-2100558"></a>

## simde_vrecped_f64

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vrecped_f64(simde_float64_t a)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
55   Возвращает vrecped_f64(a)
56   Ветка препроцессора — #else
57     Возвращает SIMDE_FLOAT64_C(1.0) / a
```

<a id="sym-2100559"></a>

## simde_vrecpe_f32

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vrecpe_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 67–98

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
69   Возвращает vrecpe_f32(a)
70   Ветка препроцессора — #else
71     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
75     Ветка препроцессора — #if defined(SIMDE_IEEE754_STORAGE)
77       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
78       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
78       Фрагмент с неоднозначным синтаксисом — i++)
79       Объявляет — int32_t ix;
80       Объявляет — simde_float32 fx = a_.values[i];
81       Вызывает simde_memcpy(&ix, &fx, sizeof(ix))
82       Объявляет — int32_t x = INT32_C(0x7EF311C3) - ix;
83       Объявляет — simde_float32 temp;
84       Вызывает simde_memcpy(&temp, &x, sizeof(temp))
85       Записывает в r_.values[i] значение temp * (SIMDE_FLOAT32_C(2.0) - temp * fx)
87       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
88         Записывает в r_.f32 значение 1.0f / a_.f32
89         Ветка препроцессора — #else
90           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
91           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
91           Фрагмент с неоднозначным синтаксисом — i++)
92           Записывает в r_.values[i] значение simde_vrecpes_f32(a_.values[i])
96     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100560"></a>

## simde_vrecpe_f64

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrecpe_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 106–125

```
107 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
108   Возвращает vrecpe_f64(a)
109   Ветка препроцессора — #else
110     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
114     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
115       Записывает в r_.values значение 1.0 / a_.values
116       Ветка препроцессора — #else
117         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
118         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
118         Фрагмент с неоднозначным синтаксисом — i++)
119         Записывает в r_.values[i] значение simde_vrecped_f64(a_.values[i])
123     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100561"></a>

## simde_vrecpeq_f64

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrecpeq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 133–152

```
134 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
135   Возвращает vrecpeq_f64(a)
136   Ветка препроцессора — #else
137     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
141     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
142       Записывает в r_.values значение 1.0 / a_.values
143       Ветка препроцессора — #else
144         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
145         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
145         Фрагмент с неоднозначным синтаксисом — i++)
146         Записывает в r_.values[i] значение simde_vrecped_f64(a_.values[i])
150     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100562"></a>

## simde_vrecpeq_f32

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrecpeq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 160–195

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162   Возвращает vrecpeq_f32(a)
163   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
164     Возвращает vec_re(a)
165     Ветка препроцессора — #else
166       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
170       Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
171         Записывает в r_.m128 значение _mm_rcp_ps(a_.m128)
172         Ветка препроцессора — #elif defined(SIMDE_IEEE754_STORAGE)
174           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
175           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
175           Фрагмент с неоднозначным синтаксисом — i++)
176           Объявляет — int32_t ix;
177           Объявляет — simde_float32 fx = a_.values[i];
178           Вызывает simde_memcpy(&ix, &fx, sizeof(ix))
179           Объявляет — int32_t x = INT32_C(0x7EF311C3) - ix;
180           Объявляет — simde_float32 temp;
181           Вызывает simde_memcpy(&temp, &x, sizeof(temp))
182           Записывает в r_.values[i] значение temp * (SIMDE_FLOAT32_C(2.0) - temp * fx)
184           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
185             Записывает в r_.f32 значение 1.0f / a_.f32
186             Ветка препроцессора — #else
187               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
188               Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
188               Фрагмент с неоднозначным синтаксисом — i++)
189               Записывает в r_.values[i] значение simde_vrecpes_f32(a_.values[i])
193       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100563"></a>

## simde_vrecpe_u32

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vrecpe_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 203–226

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
205   Возвращает vrecpe_u32(a)
206   Ветка препроцессора — #else
207     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), r_;
211     Объявляет — SIMDE_VECTORIZE for(size_t i = 0 ;
212     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
212     Фрагмент с неоднозначным синтаксисом — i++)
213     Если (a_.values[i] <= 0x7FFFFFFF)
214       Записывает в r_.values[i] значение UINT32_MAX
215     Иначе
216       Объявляет — uint32_t a_temp = (a_.values[i] >> 23) & 511;
217       Записывает в a_temp значение a_temp * 2 + 1
218       Объявляет — uint32_t b = (1 << 19) / a_temp;
219       Записывает в r_.values[i] значение (b+1) / 2
220       Записывает в r_.values[i] значение r_.values[i] << 23
224     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100564"></a>

## simde_vrecpeq_u32

Source/ThirdParty/simde/include/simde/arm/neon/recpe.h, строка 234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vrecpeq_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 234–257

```
235 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
236   Возвращает vrecpeq_u32(a)
237   Ветка препроцессора — #else
238     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a), r_;
242     Объявляет — SIMDE_VECTORIZE for(size_t i = 0 ;
243     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
243     Фрагмент с неоднозначным синтаксисом — i++)
244     Если (a_.values[i] <= 0x7FFFFFFF)
245       Записывает в r_.values[i] значение UINT32_MAX
246     Иначе
247       Объявляет — uint32_t a_temp = (a_.values[i] >> 23) & 511;
248       Записывает в a_temp значение a_temp * 2 + 1
249       Объявляет — uint32_t b = (1 << 19) / a_temp;
250       Записывает в r_.values[i] значение (b+1) / 2
251       Записывает в r_.values[i] значение r_.values[i] << 23
255     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100565"></a>

## simde_vrecpss_f32

Source/ThirdParty/simde/include/simde/arm/neon/recps.h, строка 40 · function

```
simde_vrecpss_f32(simde_float32_t a,simde_float32_t b)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vrecpss_f32(a, b)
43   Ветка препроцессора — #else
44     Возвращает SIMDE_FLOAT32_C(2.0) - (a * b)
```

<a id="sym-2100566"></a>

## simde_vrecpsd_f64

Source/ThirdParty/simde/include/simde/arm/neon/recps.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vrecpsd_f64(simde_float64_t a,simde_float64_t b)
```

AST · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
56   Возвращает vrecpsd_f64(a, b)
57   Ветка препроцессора — #else
58     Возвращает SIMDE_FLOAT64_C(2.0) - (a * b)
```

<a id="sym-2100567"></a>

## simde_vrecps_f64

Source/ThirdParty/simde/include/simde/arm/neon/recps.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrecps_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
70   Возвращает vrecps_f64(a, b)
71   Ветка препроцессора — #else
72     Возвращает simde_vmls_f64(simde_vdup_n_f64(SIMDE_FLOAT64_C(2.0)), a, b)
```

<a id="sym-2100568"></a>

## simde_vrecps_f32

Source/ThirdParty/simde/include/simde/arm/neon/recps.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vrecps_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
84   Возвращает vrecps_f32(a, b)
85   Ветка препроцессора — #else
86     Возвращает simde_vmls_f32(simde_vdup_n_f32(SIMDE_FLOAT32_C(2.0)), a, b)
```

<a id="sym-2100569"></a>

## simde_vrecpsq_f64

Source/ThirdParty/simde/include/simde/arm/neon/recps.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrecpsq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 96–102

```
97 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
98   Возвращает vrecpsq_f64(a, b)
99   Ветка препроцессора — #else
100     Возвращает simde_vmlsq_f64(simde_vdupq_n_f64(SIMDE_FLOAT64_C(2.0)), a, b)
```

<a id="sym-2100570"></a>

## simde_vrecpsq_f32

Source/ThirdParty/simde/include/simde/arm/neon/recps.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrecpsq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 110–116

```
111 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
112   Возвращает vrecpsq_f32(a, b)
113   Ветка препроцессора — #else
114     Возвращает simde_vmlsq_f32(simde_vdupq_n_f32(SIMDE_FLOAT32_C(2.0)), a, b)
```

<a id="sym-2100571"></a>

## simde_vreinterpret_s8_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 40 · function

```
simde_vreinterpret_s8_s16(simde_int16x4_t a)
```

AST · строки 40–49

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vreinterpret_s8_s16(a)
43   Ветка препроцессора — #else
44     Объявляет — simde_int8x8_private r_;
45     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
46     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
47     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100572"></a>

## simde_vreinterpret_s8_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_s32(simde_int32x2_t a)
```

AST · строки 57–66

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
59   Возвращает vreinterpret_s8_s32(a)
60   Ветка препроцессора — #else
61     Объявляет — simde_int8x8_private r_;
62     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
63     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
64     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100573"></a>

## simde_vreinterpret_s8_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_s64(simde_int64x1_t a)
```

AST · строки 74–83

```
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
76   Возвращает vreinterpret_s8_s64(a)
77   Ветка препроцессора — #else
78     Объявляет — simde_int8x8_private r_;
79     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
80     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
81     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100574"></a>

## simde_vreinterpret_s8_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_u8(simde_uint8x8_t a)
```

AST · строки 91–100

```
92 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
93   Возвращает vreinterpret_s8_u8(a)
94   Ветка препроцессора — #else
95     Объявляет — simde_int8x8_private r_;
96     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
97     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
98     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100575"></a>

## simde_vreinterpret_s8_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_u16(simde_uint16x4_t a)
```

AST · строки 108–117

```
109 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
110   Возвращает vreinterpret_s8_u16(a)
111   Ветка препроцессора — #else
112     Объявляет — simde_int8x8_private r_;
113     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
114     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
115     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100576"></a>

## simde_vreinterpret_s8_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_u32(simde_uint32x2_t a)
```

AST · строки 125–134

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127   Возвращает vreinterpret_s8_u32(a)
128   Ветка препроцессора — #else
129     Объявляет — simde_int8x8_private r_;
130     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
131     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
132     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100577"></a>

## simde_vreinterpret_s8_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_u64(simde_uint64x1_t a)
```

AST · строки 142–151

```
143 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
144   Возвращает vreinterpret_s8_u64(a)
145   Ветка препроцессора — #else
146     Объявляет — simde_int8x8_private r_;
147     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
148     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
149     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100578"></a>

## simde_vreinterpret_s8_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_f32(simde_float32x2_t a)
```

AST · строки 159–168

```
160 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
161   Возвращает vreinterpret_s8_f32(a)
162   Ветка препроцессора — #else
163     Объявляет — simde_int8x8_private r_;
164     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
165     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
166     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100579"></a>

## simde_vreinterpret_s8_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 176 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vreinterpret_s8_f64(simde_float64x1_t a)
```

AST · строки 176–185

```
177 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
178   Возвращает vreinterpret_s8_f64(a)
179   Ветка препроцессора — #else
180     Объявляет — simde_int8x8_private r_;
181     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
182     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
183     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100580"></a>

## simde_vreinterpretq_s8_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 193 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_s16(simde_int16x8_t a)
```

AST · строки 193–202

```
194 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
195   Возвращает vreinterpretq_s8_s16(a)
196   Ветка препроцессора — #else
197     Объявляет — simde_int8x16_private r_;
198     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
199     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
200     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100581"></a>

## simde_vreinterpretq_s8_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_s32(simde_int32x4_t a)
```

AST · строки 210–219

```
211 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
212   Возвращает vreinterpretq_s8_s32(a)
213   Ветка препроцессора — #else
214     Объявляет — simde_int8x16_private r_;
215     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
216     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
217     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100582"></a>

## simde_vreinterpretq_s8_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 227 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_s64(simde_int64x2_t a)
```

AST · строки 227–236

```
228 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
229   Возвращает vreinterpretq_s8_s64(a)
230   Ветка препроцессора — #else
231     Объявляет — simde_int8x16_private r_;
232     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
233     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
234     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100583"></a>

## simde_vreinterpretq_s8_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 244 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_u8(simde_uint8x16_t a)
```

AST · строки 244–253

```
245 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
246   Возвращает vreinterpretq_s8_u8(a)
247   Ветка препроцессора — #else
248     Объявляет — simde_int8x16_private r_;
249     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
250     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
251     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100584"></a>

## simde_vreinterpretq_s8_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 261 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_u16(simde_uint16x8_t a)
```

AST · строки 261–270

```
262 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
263   Возвращает vreinterpretq_s8_u16(a)
264   Ветка препроцессора — #else
265     Объявляет — simde_int8x16_private r_;
266     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
267     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
268     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100585"></a>

## simde_vreinterpretq_s8_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 278 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_u32(simde_uint32x4_t a)
```

AST · строки 278–287

```
279 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
280   Возвращает vreinterpretq_s8_u32(a)
281   Ветка препроцессора — #else
282     Объявляет — simde_int8x16_private r_;
283     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
284     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
285     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100586"></a>

## simde_vreinterpretq_s8_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 295 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_u64(simde_uint64x2_t a)
```

AST · строки 295–304

```
296 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
297   Возвращает vreinterpretq_s8_u64(a)
298   Ветка препроцессора — #else
299     Объявляет — simde_int8x16_private r_;
300     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
301     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
302     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100587"></a>

## simde_vreinterpretq_s8_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 312 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_f32(simde_float32x4_t a)
```

AST · строки 312–321

```
313 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
314   Возвращает vreinterpretq_s8_f32(a)
315   Ветка препроцессора — #else
316     Объявляет — simde_int8x16_private r_;
317     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
318     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
319     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100588"></a>

## simde_vreinterpretq_s8_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vreinterpretq_s8_f64(simde_float64x2_t a)
```

AST · строки 329–338

```
330 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
331   Возвращает vreinterpretq_s8_f64(a)
332   Ветка препроцессора — #else
333     Объявляет — simde_int8x16_private r_;
334     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
335     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
336     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100589"></a>

## simde_vreinterpret_s16_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 346 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_s8(simde_int8x8_t a)
```

AST · строки 346–355

```
347 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
348   Возвращает vreinterpret_s16_s8(a)
349   Ветка препроцессора — #else
350     Объявляет — simde_int16x4_private r_;
351     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
352     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
353     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100590"></a>

## simde_vreinterpret_s16_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_s32(simde_int32x2_t a)
```

AST · строки 363–372

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
365   Возвращает vreinterpret_s16_s32(a)
366   Ветка препроцессора — #else
367     Объявляет — simde_int16x4_private r_;
368     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
369     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
370     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100591"></a>

## simde_vreinterpret_s16_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 380 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_s64(simde_int64x1_t a)
```

AST · строки 380–389

```
381 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
382   Возвращает vreinterpret_s16_s64(a)
383   Ветка препроцессора — #else
384     Объявляет — simde_int16x4_private r_;
385     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
386     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
387     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100592"></a>

## simde_vreinterpret_s16_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 397 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_u8(simde_uint8x8_t a)
```

AST · строки 397–406

```
398 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
399   Возвращает vreinterpret_s16_u8(a)
400   Ветка препроцессора — #else
401     Объявляет — simde_int16x4_private r_;
402     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
403     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
404     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100593"></a>

## simde_vreinterpret_s16_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 414 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_u16(simde_uint16x4_t a)
```

AST · строки 414–423

```
415 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
416   Возвращает vreinterpret_s16_u16(a)
417   Ветка препроцессора — #else
418     Объявляет — simde_int16x4_private r_;
419     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
420     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
421     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100594"></a>

## simde_vreinterpret_s16_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 431 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_u32(simde_uint32x2_t a)
```

AST · строки 431–440

```
432 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
433   Возвращает vreinterpret_s16_u32(a)
434   Ветка препроцессора — #else
435     Объявляет — simde_int16x4_private r_;
436     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
437     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
438     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100595"></a>

## simde_vreinterpret_s16_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 448 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_u64(simde_uint64x1_t a)
```

AST · строки 448–457

```
449 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
450   Возвращает vreinterpret_s16_u64(a)
451   Ветка препроцессора — #else
452     Объявляет — simde_int16x4_private r_;
453     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
454     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
455     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100596"></a>

## simde_vreinterpret_s16_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 465 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_f32(simde_float32x2_t a)
```

AST · строки 465–474

```
466 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
467   Возвращает vreinterpret_s16_f32(a)
468   Ветка препроцессора — #else
469     Объявляет — simde_int16x4_private r_;
470     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
471     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
472     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100597"></a>

## simde_vreinterpret_s16_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 482 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vreinterpret_s16_f64(simde_float64x1_t a)
```

AST · строки 482–491

```
483 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
484   Возвращает vreinterpret_s16_f64(a)
485   Ветка препроцессора — #else
486     Объявляет — simde_int16x4_private r_;
487     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
488     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
489     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100598"></a>

## simde_vreinterpretq_s16_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 499 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_s8(simde_int8x16_t a)
```

AST · строки 499–508

```
500 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
501   Возвращает vreinterpretq_s16_s8(a)
502   Ветка препроцессора — #else
503     Объявляет — simde_int16x8_private r_;
504     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
505     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
506     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100599"></a>

## simde_vreinterpretq_s16_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 516 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_s32(simde_int32x4_t a)
```

AST · строки 516–525

```
517 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
518   Возвращает vreinterpretq_s16_s32(a)
519   Ветка препроцессора — #else
520     Объявляет — simde_int16x8_private r_;
521     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
522     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
523     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100600"></a>

## simde_vreinterpretq_s16_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 533 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_s64(simde_int64x2_t a)
```

AST · строки 533–542

```
534 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
535   Возвращает vreinterpretq_s16_s64(a)
536   Ветка препроцессора — #else
537     Объявляет — simde_int16x8_private r_;
538     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
539     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
540     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100601"></a>

## simde_vreinterpretq_s16_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 550 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_u8(simde_uint8x16_t a)
```

AST · строки 550–559

```
551 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
552   Возвращает vreinterpretq_s16_u8(a)
553   Ветка препроцессора — #else
554     Объявляет — simde_int16x8_private r_;
555     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
556     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
557     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100602"></a>

## simde_vreinterpretq_s16_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 567 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_u16(simde_uint16x8_t a)
```

AST · строки 567–576

```
568 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
569   Возвращает vreinterpretq_s16_u16(a)
570   Ветка препроцессора — #else
571     Объявляет — simde_int16x8_private r_;
572     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
573     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
574     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100603"></a>

## simde_vreinterpretq_s16_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 584 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_u32(simde_uint32x4_t a)
```

AST · строки 584–593

```
585 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
586   Возвращает vreinterpretq_s16_u32(a)
587   Ветка препроцессора — #else
588     Объявляет — simde_int16x8_private r_;
589     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
590     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
591     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100604"></a>

## simde_vreinterpretq_s16_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 601 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_u64(simde_uint64x2_t a)
```

AST · строки 601–610

```
602 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
603   Возвращает vreinterpretq_s16_u64(a)
604   Ветка препроцессора — #else
605     Объявляет — simde_int16x8_private r_;
606     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
607     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
608     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100605"></a>

## simde_vreinterpretq_s16_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 618 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_f32(simde_float32x4_t a)
```

AST · строки 618–627

```
619 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
620   Возвращает vreinterpretq_s16_f32(a)
621   Ветка препроцессора — #else
622     Объявляет — simde_int16x8_private r_;
623     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
624     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
625     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100606"></a>

## simde_vreinterpretq_s16_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 635 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vreinterpretq_s16_f64(simde_float64x2_t a)
```

AST · строки 635–644

```
636 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
637   Возвращает vreinterpretq_s16_f64(a)
638   Ветка препроцессора — #else
639     Объявляет — simde_int16x8_private r_;
640     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
641     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
642     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100607"></a>

## simde_vreinterpret_s32_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 652 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_s8(simde_int8x8_t a)
```

AST · строки 652–661

```
653 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
654   Возвращает vreinterpret_s32_s8(a)
655   Ветка препроцессора — #else
656     Объявляет — simde_int32x2_private r_;
657     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
658     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
659     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100608"></a>

## simde_vreinterpret_s32_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 669 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_s16(simde_int16x4_t a)
```

AST · строки 669–678

```
670 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
671   Возвращает vreinterpret_s32_s16(a)
672   Ветка препроцессора — #else
673     Объявляет — simde_int32x2_private r_;
674     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
675     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
676     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100609"></a>

## simde_vreinterpret_s32_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 686 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_s64(simde_int64x1_t a)
```

AST · строки 686–695

```
687 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
688   Возвращает vreinterpret_s32_s64(a)
689   Ветка препроцессора — #else
690     Объявляет — simde_int32x2_private r_;
691     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
692     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
693     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100610"></a>

## simde_vreinterpret_s32_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 703 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_u8(simde_uint8x8_t a)
```

AST · строки 703–712

```
704 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
705   Возвращает vreinterpret_s32_u8(a)
706   Ветка препроцессора — #else
707     Объявляет — simde_int32x2_private r_;
708     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
709     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
710     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100611"></a>

## simde_vreinterpret_s32_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 720 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_u16(simde_uint16x4_t a)
```

AST · строки 720–729

```
721 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
722   Возвращает vreinterpret_s32_u16(a)
723   Ветка препроцессора — #else
724     Объявляет — simde_int32x2_private r_;
725     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
726     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
727     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100612"></a>

## simde_vreinterpret_s32_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 737 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_u32(simde_uint32x2_t a)
```

AST · строки 737–746

```
738 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
739   Возвращает vreinterpret_s32_u32(a)
740   Ветка препроцессора — #else
741     Объявляет — simde_int32x2_private r_;
742     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
743     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
744     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100613"></a>

## simde_vreinterpret_s32_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 754 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_u64(simde_uint64x1_t a)
```

AST · строки 754–763

```
755 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
756   Возвращает vreinterpret_s32_u64(a)
757   Ветка препроцессора — #else
758     Объявляет — simde_int32x2_private r_;
759     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
760     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
761     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100614"></a>

## simde_vreinterpret_s32_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 771 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_f32(simde_float32x2_t a)
```

AST · строки 771–780

```
772 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
773   Возвращает vreinterpret_s32_f32(a)
774   Ветка препроцессора — #else
775     Объявляет — simde_int32x2_private r_;
776     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
777     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
778     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100615"></a>

## simde_vreinterpret_s32_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 788 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vreinterpret_s32_f64(simde_float64x1_t a)
```

AST · строки 788–797

```
789 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
790   Возвращает vreinterpret_s32_f64(a)
791   Ветка препроцессора — #else
792     Объявляет — simde_int32x2_private r_;
793     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
794     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
795     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100616"></a>

## simde_vreinterpretq_s32_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 805 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_s8(simde_int8x16_t a)
```

AST · строки 805–814

```
806 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
807   Возвращает vreinterpretq_s32_s8(a)
808   Ветка препроцессора — #else
809     Объявляет — simde_int32x4_private r_;
810     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
811     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
812     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100617"></a>

## simde_vreinterpretq_s32_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 822 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_s16(simde_int16x8_t a)
```

AST · строки 822–831

```
823 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
824   Возвращает vreinterpretq_s32_s16(a)
825   Ветка препроцессора — #else
826     Объявляет — simde_int32x4_private r_;
827     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
828     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
829     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100618"></a>

## simde_vreinterpretq_s32_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 839 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_s64(simde_int64x2_t a)
```

AST · строки 839–848

```
840 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
841   Возвращает vreinterpretq_s32_s64(a)
842   Ветка препроцессора — #else
843     Объявляет — simde_int32x4_private r_;
844     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
845     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
846     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100619"></a>

## simde_vreinterpretq_s32_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 856 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_u8(simde_uint8x16_t a)
```

AST · строки 856–865

```
857 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
858   Возвращает vreinterpretq_s32_u8(a)
859   Ветка препроцессора — #else
860     Объявляет — simde_int32x4_private r_;
861     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
862     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
863     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100620"></a>

## simde_vreinterpretq_s32_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 873 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_u16(simde_uint16x8_t a)
```

AST · строки 873–882

```
874 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
875   Возвращает vreinterpretq_s32_u16(a)
876   Ветка препроцессора — #else
877     Объявляет — simde_int32x4_private r_;
878     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
879     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
880     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100621"></a>

## simde_vreinterpretq_s32_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 890 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_u32(simde_uint32x4_t a)
```

AST · строки 890–899

```
891 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
892   Возвращает vreinterpretq_s32_u32(a)
893   Ветка препроцессора — #else
894     Объявляет — simde_int32x4_private r_;
895     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
896     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
897     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100622"></a>

## simde_vreinterpretq_s32_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 907 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_u64(simde_uint64x2_t a)
```

AST · строки 907–916

```
908 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
909   Возвращает vreinterpretq_s32_u64(a)
910   Ветка препроцессора — #else
911     Объявляет — simde_int32x4_private r_;
912     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
913     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
914     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100623"></a>

## simde_vreinterpretq_s32_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 924 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_f32(simde_float32x4_t a)
```

AST · строки 924–933

```
925 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
926   Возвращает vreinterpretq_s32_f32(a)
927   Ветка препроцессора — #else
928     Объявляет — simde_int32x4_private r_;
929     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
930     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
931     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100624"></a>

## simde_vreinterpretq_s32_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 941 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vreinterpretq_s32_f64(simde_float64x2_t a)
```

AST · строки 941–950

```
942 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
943   Возвращает vreinterpretq_s32_f64(a)
944   Ветка препроцессора — #else
945     Объявляет — simde_int32x4_private r_;
946     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
947     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
948     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100625"></a>

## simde_vreinterpret_s64_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 958 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_s8(simde_int8x8_t a)
```

AST · строки 958–967

```
959 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
960   Возвращает vreinterpret_s64_s8(a)
961   Ветка препроцессора — #else
962     Объявляет — simde_int64x1_private r_;
963     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
964     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
965     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100626"></a>

## simde_vreinterpret_s64_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 975 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_s16(simde_int16x4_t a)
```

AST · строки 975–984

```
976 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
977   Возвращает vreinterpret_s64_s16(a)
978   Ветка препроцессора — #else
979     Объявляет — simde_int64x1_private r_;
980     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
981     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
982     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100627"></a>

## simde_vreinterpret_s64_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 992 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_s32(simde_int32x2_t a)
```

AST · строки 992–1001

```
993 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
994   Возвращает vreinterpret_s64_s32(a)
995   Ветка препроцессора — #else
996     Объявляет — simde_int64x1_private r_;
997     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
998     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
999     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100628"></a>

## simde_vreinterpret_s64_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1009 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_u8(simde_uint8x8_t a)
```

AST · строки 1009–1018

```
1010 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1011   Возвращает vreinterpret_s64_u8(a)
1012   Ветка препроцессора — #else
1013     Объявляет — simde_int64x1_private r_;
1014     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
1015     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1016     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100629"></a>

## simde_vreinterpret_s64_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1026 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_u16(simde_uint16x4_t a)
```

AST · строки 1026–1035

```
1027 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1028   Возвращает vreinterpret_s64_u16(a)
1029   Ветка препроцессора — #else
1030     Объявляет — simde_int64x1_private r_;
1031     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
1032     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1033     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100630"></a>

## simde_vreinterpret_s64_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1043 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_u32(simde_uint32x2_t a)
```

AST · строки 1043–1052

```
1044 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1045   Возвращает vreinterpret_s64_u32(a)
1046   Ветка препроцессора — #else
1047     Объявляет — simde_int64x1_private r_;
1048     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
1049     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1050     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100631"></a>

## simde_vreinterpret_s64_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1060 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_u64(simde_uint64x1_t a)
```

AST · строки 1060–1069

```
1061 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1062   Возвращает vreinterpret_s64_u64(a)
1063   Ветка препроцессора — #else
1064     Объявляет — simde_int64x1_private r_;
1065     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
1066     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1067     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100632"></a>

## simde_vreinterpret_s64_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1077 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_f32(simde_float32x2_t a)
```

AST · строки 1077–1086

```
1078 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1079   Возвращает vreinterpret_s64_f32(a)
1080   Ветка препроцессора — #else
1081     Объявляет — simde_int64x1_private r_;
1082     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
1083     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1084     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100633"></a>

## simde_vreinterpret_s64_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1094 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vreinterpret_s64_f64(simde_float64x1_t a)
```

AST · строки 1094–1103

```
1095 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1096   Возвращает vreinterpret_s64_f64(a)
1097   Ветка препроцессора — #else
1098     Объявляет — simde_int64x1_private r_;
1099     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
1100     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1101     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100634"></a>

## simde_vreinterpretq_s64_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_s8(simde_int8x16_t a)
```

AST · строки 1111–1120

```
1112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1113   Возвращает vreinterpretq_s64_s8(a)
1114   Ветка препроцессора — #else
1115     Объявляет — simde_int64x2_private r_;
1116     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
1117     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1118     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100635"></a>

## simde_vreinterpretq_s64_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_s16(simde_int16x8_t a)
```

AST · строки 1128–1137

```
1129 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1130   Возвращает vreinterpretq_s64_s16(a)
1131   Ветка препроцессора — #else
1132     Объявляет — simde_int64x2_private r_;
1133     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
1134     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1135     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100636"></a>

## simde_vreinterpretq_s64_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_s32(simde_int32x4_t a)
```

AST · строки 1145–1154

```
1146 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1147   Возвращает vreinterpretq_s64_s32(a)
1148   Ветка препроцессора — #else
1149     Объявляет — simde_int64x2_private r_;
1150     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
1151     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1152     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100637"></a>

## simde_vreinterpretq_s64_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_u8(simde_uint8x16_t a)
```

AST · строки 1162–1171

```
1163 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1164   Возвращает vreinterpretq_s64_u8(a)
1165   Ветка препроцессора — #else
1166     Объявляет — simde_int64x2_private r_;
1167     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
1168     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1169     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100638"></a>

## simde_vreinterpretq_s64_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1179 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_u16(simde_uint16x8_t a)
```

AST · строки 1179–1188

```
1180 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1181   Возвращает vreinterpretq_s64_u16(a)
1182   Ветка препроцессора — #else
1183     Объявляет — simde_int64x2_private r_;
1184     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
1185     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1186     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100639"></a>

## simde_vreinterpretq_s64_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_u32(simde_uint32x4_t a)
```

AST · строки 1196–1205

```
1197 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1198   Возвращает vreinterpretq_s64_u32(a)
1199   Ветка препроцессора — #else
1200     Объявляет — simde_int64x2_private r_;
1201     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
1202     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1203     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100640"></a>

## simde_vreinterpretq_s64_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_u64(simde_uint64x2_t a)
```

AST · строки 1213–1222

```
1214 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1215   Возвращает vreinterpretq_s64_u64(a)
1216   Ветка препроцессора — #else
1217     Объявляет — simde_int64x2_private r_;
1218     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
1219     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1220     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100641"></a>

## simde_vreinterpretq_s64_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1230 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_f32(simde_float32x4_t a)
```

AST · строки 1230–1239

```
1231 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1232   Возвращает vreinterpretq_s64_f32(a)
1233   Ветка препроцессора — #else
1234     Объявляет — simde_int64x2_private r_;
1235     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
1236     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1237     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100642"></a>

## simde_vreinterpretq_s64_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vreinterpretq_s64_f64(simde_float64x2_t a)
```

AST · строки 1247–1256

```
1248 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1249   Возвращает vreinterpretq_s64_f64(a)
1250   Ветка препроцессора — #else
1251     Объявляет — simde_int64x2_private r_;
1252     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
1253     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1254     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100643"></a>

## simde_vreinterpret_u8_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1264 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_s8(simde_int8x8_t a)
```

AST · строки 1264–1273

```
1265 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1266   Возвращает vreinterpret_u8_s8(a)
1267   Ветка препроцессора — #else
1268     Объявляет — simde_uint8x8_private r_;
1269     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
1270     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1271     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100644"></a>

## simde_vreinterpret_u8_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_s16(simde_int16x4_t a)
```

AST · строки 1281–1290

```
1282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1283   Возвращает vreinterpret_u8_s16(a)
1284   Ветка препроцессора — #else
1285     Объявляет — simde_uint8x8_private r_;
1286     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
1287     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1288     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100645"></a>

## simde_vreinterpret_u8_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1298 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_s32(simde_int32x2_t a)
```

AST · строки 1298–1307

```
1299 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1300   Возвращает vreinterpret_u8_s32(a)
1301   Ветка препроцессора — #else
1302     Объявляет — simde_uint8x8_private r_;
1303     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
1304     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1305     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100646"></a>

## simde_vreinterpret_u8_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_s64(simde_int64x1_t a)
```

AST · строки 1315–1324

```
1316 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1317   Возвращает vreinterpret_u8_s64(a)
1318   Ветка препроцессора — #else
1319     Объявляет — simde_uint8x8_private r_;
1320     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
1321     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1322     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100647"></a>

## simde_vreinterpret_u8_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1332 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_u16(simde_uint16x4_t a)
```

AST · строки 1332–1341

```
1333 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1334   Возвращает vreinterpret_u8_u16(a)
1335   Ветка препроцессора — #else
1336     Объявляет — simde_uint8x8_private r_;
1337     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
1338     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1339     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100648"></a>

## simde_vreinterpret_u8_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1349 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_u32(simde_uint32x2_t a)
```

AST · строки 1349–1358

```
1350 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1351   Возвращает vreinterpret_u8_u32(a)
1352   Ветка препроцессора — #else
1353     Объявляет — simde_uint8x8_private r_;
1354     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
1355     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1356     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100649"></a>

## simde_vreinterpret_u8_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1366 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_u64(simde_uint64x1_t a)
```

AST · строки 1366–1375

```
1367 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1368   Возвращает vreinterpret_u8_u64(a)
1369   Ветка препроцессора — #else
1370     Объявляет — simde_uint8x8_private r_;
1371     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
1372     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1373     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100650"></a>

## simde_vreinterpret_u8_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1383 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_f32(simde_float32x2_t a)
```

AST · строки 1383–1392

```
1384 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1385   Возвращает vreinterpret_u8_f32(a)
1386   Ветка препроцессора — #else
1387     Объявляет — simde_uint8x8_private r_;
1388     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
1389     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1390     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100651"></a>

## simde_vreinterpret_u8_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1400 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vreinterpret_u8_f64(simde_float64x1_t a)
```

AST · строки 1400–1409

```
1401 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1402   Возвращает vreinterpret_u8_f64(a)
1403   Ветка препроцессора — #else
1404     Объявляет — simde_uint8x8_private r_;
1405     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
1406     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1407     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100652"></a>

## simde_vreinterpretq_u8_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_s8(simde_int8x16_t a)
```

AST · строки 1417–1426

```
1418 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1419   Возвращает vreinterpretq_u8_s8(a)
1420   Ветка препроцессора — #else
1421     Объявляет — simde_uint8x16_private r_;
1422     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
1423     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1424     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100653"></a>

## simde_vreinterpretq_u8_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1434 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_s16(simde_int16x8_t a)
```

AST · строки 1434–1443

```
1435 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1436   Возвращает vreinterpretq_u8_s16(a)
1437   Ветка препроцессора — #else
1438     Объявляет — simde_uint8x16_private r_;
1439     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
1440     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1441     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100654"></a>

## simde_vreinterpretq_u8_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1451 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_s32(simde_int32x4_t a)
```

AST · строки 1451–1460

```
1452 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1453   Возвращает vreinterpretq_u8_s32(a)
1454   Ветка препроцессора — #else
1455     Объявляет — simde_uint8x16_private r_;
1456     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
1457     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1458     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100655"></a>

## simde_vreinterpretq_u8_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1468 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_s64(simde_int64x2_t a)
```

AST · строки 1468–1477

```
1469 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1470   Возвращает vreinterpretq_u8_s64(a)
1471   Ветка препроцессора — #else
1472     Объявляет — simde_uint8x16_private r_;
1473     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
1474     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1475     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100656"></a>

## simde_vreinterpretq_u8_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1485 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_u16(simde_uint16x8_t a)
```

AST · строки 1485–1494

```
1486 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1487   Возвращает vreinterpretq_u8_u16(a)
1488   Ветка препроцессора — #else
1489     Объявляет — simde_uint8x16_private r_;
1490     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
1491     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1492     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100657"></a>

## simde_vreinterpretq_u8_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1502 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_u32(simde_uint32x4_t a)
```

AST · строки 1502–1511

```
1503 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1504   Возвращает vreinterpretq_u8_u32(a)
1505   Ветка препроцессора — #else
1506     Объявляет — simde_uint8x16_private r_;
1507     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
1508     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1509     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100658"></a>

## simde_vreinterpretq_u8_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1519 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_u64(simde_uint64x2_t a)
```

AST · строки 1519–1528

```
1520 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1521   Возвращает vreinterpretq_u8_u64(a)
1522   Ветка препроцессора — #else
1523     Объявляет — simde_uint8x16_private r_;
1524     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
1525     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1526     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100659"></a>

## simde_vreinterpretq_u8_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1536 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_f32(simde_float32x4_t a)
```

AST · строки 1536–1545

```
1537 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1538   Возвращает vreinterpretq_u8_f32(a)
1539   Ветка препроцессора — #else
1540     Объявляет — simde_uint8x16_private r_;
1541     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
1542     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1543     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100660"></a>

## simde_vreinterpretq_u8_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1553 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vreinterpretq_u8_f64(simde_float64x2_t a)
```

AST · строки 1553–1562

```
1554 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1555   Возвращает vreinterpretq_u8_f64(a)
1556   Ветка препроцессора — #else
1557     Объявляет — simde_uint8x16_private r_;
1558     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
1559     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1560     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100661"></a>

## simde_vreinterpret_u16_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1570 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_s8(simde_int8x8_t a)
```

AST · строки 1570–1579

```
1571 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1572   Возвращает vreinterpret_u16_s8(a)
1573   Ветка препроцессора — #else
1574     Объявляет — simde_uint16x4_private r_;
1575     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
1576     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1577     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100662"></a>

## simde_vreinterpret_u16_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1587 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_s16(simde_int16x4_t a)
```

AST · строки 1587–1596

```
1588 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1589   Возвращает vreinterpret_u16_s16(a)
1590   Ветка препроцессора — #else
1591     Объявляет — simde_uint16x4_private r_;
1592     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
1593     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1594     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100663"></a>

## simde_vreinterpret_u16_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1604 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_s32(simde_int32x2_t a)
```

AST · строки 1604–1613

```
1605 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1606   Возвращает vreinterpret_u16_s32(a)
1607   Ветка препроцессора — #else
1608     Объявляет — simde_uint16x4_private r_;
1609     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
1610     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1611     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100664"></a>

## simde_vreinterpret_u16_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1621 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_s64(simde_int64x1_t a)
```

AST · строки 1621–1630

```
1622 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1623   Возвращает vreinterpret_u16_s64(a)
1624   Ветка препроцессора — #else
1625     Объявляет — simde_uint16x4_private r_;
1626     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
1627     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1628     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100665"></a>

## simde_vreinterpret_u16_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1638 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_u8(simde_uint8x8_t a)
```

AST · строки 1638–1647

```
1639 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1640   Возвращает vreinterpret_u16_u8(a)
1641   Ветка препроцессора — #else
1642     Объявляет — simde_uint16x4_private r_;
1643     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
1644     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1645     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100666"></a>

## simde_vreinterpret_u16_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1655 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_u32(simde_uint32x2_t a)
```

AST · строки 1655–1664

```
1656 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1657   Возвращает vreinterpret_u16_u32(a)
1658   Ветка препроцессора — #else
1659     Объявляет — simde_uint16x4_private r_;
1660     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
1661     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1662     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100667"></a>

## simde_vreinterpret_u16_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1672 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_u64(simde_uint64x1_t a)
```

AST · строки 1672–1681

```
1673 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1674   Возвращает vreinterpret_u16_u64(a)
1675   Ветка препроцессора — #else
1676     Объявляет — simde_uint16x4_private r_;
1677     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
1678     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1679     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100668"></a>

## simde_vreinterpret_u16_f16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1689 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_f16(simde_float16x4_t a)
```

AST · строки 1689–1698

```
1690 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
1691   Возвращает vreinterpret_u16_f16(a)
1692   Ветка препроцессора — #else
1693     Объявляет — simde_uint16x4_private r_;
1694     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a);
1695     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1696     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100669"></a>

## simde_vreinterpret_u16_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1706 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_f32(simde_float32x2_t a)
```

AST · строки 1706–1715

```
1707 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1708   Возвращает vreinterpret_u16_f32(a)
1709   Ветка препроцессора — #else
1710     Объявляет — simde_uint16x4_private r_;
1711     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
1712     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1713     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100670"></a>

## simde_vreinterpret_u16_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1723 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vreinterpret_u16_f64(simde_float64x1_t a)
```

AST · строки 1723–1732

```
1724 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1725   Возвращает vreinterpret_u16_f64(a)
1726   Ветка препроцессора — #else
1727     Объявляет — simde_uint16x4_private r_;
1728     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
1729     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1730     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100671"></a>

## simde_vreinterpretq_u16_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1740 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_s8(simde_int8x16_t a)
```

AST · строки 1740–1749

```
1741 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1742   Возвращает vreinterpretq_u16_s8(a)
1743   Ветка препроцессора — #else
1744     Объявляет — simde_uint16x8_private r_;
1745     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
1746     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1747     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100672"></a>

## simde_vreinterpretq_u16_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1757 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_s16(simde_int16x8_t a)
```

AST · строки 1757–1766

```
1758 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1759   Возвращает vreinterpretq_u16_s16(a)
1760   Ветка препроцессора — #else
1761     Объявляет — simde_uint16x8_private r_;
1762     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
1763     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1764     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100673"></a>

## simde_vreinterpretq_u16_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1774 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_s32(simde_int32x4_t a)
```

AST · строки 1774–1783

```
1775 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1776   Возвращает vreinterpretq_u16_s32(a)
1777   Ветка препроцессора — #else
1778     Объявляет — simde_uint16x8_private r_;
1779     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
1780     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1781     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100674"></a>

## simde_vreinterpretq_u16_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1791 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_s64(simde_int64x2_t a)
```

AST · строки 1791–1800

```
1792 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1793   Возвращает vreinterpretq_u16_s64(a)
1794   Ветка препроцессора — #else
1795     Объявляет — simde_uint16x8_private r_;
1796     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
1797     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1798     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100675"></a>

## simde_vreinterpretq_u16_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1808 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_u8(simde_uint8x16_t a)
```

AST · строки 1808–1817

```
1809 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1810   Возвращает vreinterpretq_u16_u8(a)
1811   Ветка препроцессора — #else
1812     Объявляет — simde_uint16x8_private r_;
1813     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
1814     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1815     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100676"></a>

## simde_vreinterpretq_u16_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1825 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_u32(simde_uint32x4_t a)
```

AST · строки 1825–1834

```
1826 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1827   Возвращает vreinterpretq_u16_u32(a)
1828   Ветка препроцессора — #else
1829     Объявляет — simde_uint16x8_private r_;
1830     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
1831     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1832     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100677"></a>

## simde_vreinterpretq_u16_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1842 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_u64(simde_uint64x2_t a)
```

AST · строки 1842–1851

```
1843 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1844   Возвращает vreinterpretq_u16_u64(a)
1845   Ветка препроцессора — #else
1846     Объявляет — simde_uint16x8_private r_;
1847     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
1848     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1849     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100678"></a>

## simde_vreinterpretq_u16_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1859 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_f32(simde_float32x4_t a)
```

AST · строки 1859–1868

```
1860 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1861   Возвращает vreinterpretq_u16_f32(a)
1862   Ветка препроцессора — #else
1863     Объявляет — simde_uint16x8_private r_;
1864     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
1865     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1866     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100679"></a>

## simde_vreinterpretq_u16_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1876 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_f64(simde_float64x2_t a)
```

AST · строки 1876–1885

```
1877 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1878   Возвращает vreinterpretq_u16_f64(a)
1879   Ветка препроцессора — #else
1880     Объявляет — simde_uint16x8_private r_;
1881     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
1882     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1883     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100680"></a>

## simde_vreinterpret_u32_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1893 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_s8(simde_int8x8_t a)
```

AST · строки 1893–1902

```
1894 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1895   Возвращает vreinterpret_u32_s8(a)
1896   Ветка препроцессора — #else
1897     Объявляет — simde_uint32x2_private r_;
1898     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
1899     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1900     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100681"></a>

## simde_vreinterpret_u32_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1910 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_s16(simde_int16x4_t a)
```

AST · строки 1910–1919

```
1911 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1912   Возвращает vreinterpret_u32_s16(a)
1913   Ветка препроцессора — #else
1914     Объявляет — simde_uint32x2_private r_;
1915     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
1916     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1917     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100682"></a>

## simde_vreinterpret_u32_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1927 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_s32(simde_int32x2_t a)
```

AST · строки 1927–1936

```
1928 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1929   Возвращает vreinterpret_u32_s32(a)
1930   Ветка препроцессора — #else
1931     Объявляет — simde_uint32x2_private r_;
1932     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
1933     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1934     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100683"></a>

## simde_vreinterpret_u32_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1944 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_s64(simde_int64x1_t a)
```

AST · строки 1944–1953

```
1945 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1946   Возвращает vreinterpret_u32_s64(a)
1947   Ветка препроцессора — #else
1948     Объявляет — simde_uint32x2_private r_;
1949     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
1950     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1951     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100684"></a>

## simde_vreinterpret_u32_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1961 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_u8(simde_uint8x8_t a)
```

AST · строки 1961–1970

```
1962 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1963   Возвращает vreinterpret_u32_u8(a)
1964   Ветка препроцессора — #else
1965     Объявляет — simde_uint32x2_private r_;
1966     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
1967     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1968     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100685"></a>

## simde_vreinterpret_u32_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1978 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_u16(simde_uint16x4_t a)
```

AST · строки 1978–1987

```
1979 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1980   Возвращает vreinterpret_u32_u16(a)
1981   Ветка препроцессора — #else
1982     Объявляет — simde_uint32x2_private r_;
1983     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
1984     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
1985     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100686"></a>

## simde_vreinterpret_u32_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 1995 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_u64(simde_uint64x1_t a)
```

AST · строки 1995–2004

```
1996 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1997   Возвращает vreinterpret_u32_u64(a)
1998   Ветка препроцессора — #else
1999     Объявляет — simde_uint32x2_private r_;
2000     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
2001     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2002     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100687"></a>

## simde_vreinterpret_u32_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2012 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_f32(simde_float32x2_t a)
```

AST · строки 2012–2021

```
2013 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2014   Возвращает vreinterpret_u32_f32(a)
2015   Ветка препроцессора — #else
2016     Объявляет — simde_uint32x2_private r_;
2017     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
2018     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2019     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100688"></a>

## simde_vreinterpret_u32_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2029 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vreinterpret_u32_f64(simde_float64x1_t a)
```

AST · строки 2029–2038

```
2030 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2031   Возвращает vreinterpret_u32_f64(a)
2032   Ветка препроцессора — #else
2033     Объявляет — simde_uint32x2_private r_;
2034     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
2035     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2036     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100689"></a>

## simde_vreinterpretq_u32_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2046 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_s8(simde_int8x16_t a)
```

AST · строки 2046–2055

```
2047 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2048   Возвращает vreinterpretq_u32_s8(a)
2049   Ветка препроцессора — #else
2050     Объявляет — simde_uint32x4_private r_;
2051     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
2052     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2053     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100690"></a>

## simde_vreinterpretq_u32_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2063 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_s16(simde_int16x8_t a)
```

AST · строки 2063–2072

```
2064 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2065   Возвращает vreinterpretq_u32_s16(a)
2066   Ветка препроцессора — #else
2067     Объявляет — simde_uint32x4_private r_;
2068     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
2069     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2070     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100691"></a>

## simde_vreinterpretq_u32_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2080 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_s32(simde_int32x4_t a)
```

AST · строки 2080–2089

```
2081 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2082   Возвращает vreinterpretq_u32_s32(a)
2083   Ветка препроцессора — #else
2084     Объявляет — simde_uint32x4_private r_;
2085     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
2086     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2087     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100692"></a>

## simde_vreinterpretq_u32_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2097 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_s64(simde_int64x2_t a)
```

AST · строки 2097–2106

```
2098 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2099   Возвращает vreinterpretq_u32_s64(a)
2100   Ветка препроцессора — #else
2101     Объявляет — simde_uint32x4_private r_;
2102     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
2103     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2104     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100693"></a>

## simde_vreinterpretq_u32_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_u8(simde_uint8x16_t a)
```

AST · строки 2114–2123

```
2115 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2116   Возвращает vreinterpretq_u32_u8(a)
2117   Ветка препроцессора — #else
2118     Объявляет — simde_uint32x4_private r_;
2119     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
2120     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2121     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100694"></a>

## simde_vreinterpretq_u32_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_u16(simde_uint16x8_t a)
```

AST · строки 2131–2140

```
2132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2133   Возвращает vreinterpretq_u32_u16(a)
2134   Ветка препроцессора — #else
2135     Объявляет — simde_uint32x4_private r_;
2136     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
2137     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2138     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100695"></a>

## simde_vreinterpretq_u32_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2148 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_u64(simde_uint64x2_t a)
```

AST · строки 2148–2157

```
2149 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2150   Возвращает vreinterpretq_u32_u64(a)
2151   Ветка препроцессора — #else
2152     Объявляет — simde_uint32x4_private r_;
2153     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
2154     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2155     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100696"></a>

## simde_vreinterpretq_u16_f16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vreinterpretq_u16_f16(simde_float16x8_t a)
```

AST · строки 2165–2174

```
2166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
2167   Возвращает vreinterpretq_u16_f16(a)
2168   Ветка препроцессора — #else
2169     Объявляет — simde_uint16x8_private r_;
2170     Объявляет — simde_float16x8_private a_ = simde_float16x8_to_private(a);
2171     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2172     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100697"></a>

## simde_vreinterpretq_u32_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_f32(simde_float32x4_t a)
```

AST · строки 2182–2191

```
2183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2184   Возвращает vreinterpretq_u32_f32(a)
2185   Ветка препроцессора — #else
2186     Объявляет — simde_uint32x4_private r_;
2187     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
2188     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2189     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100698"></a>

## simde_vreinterpretq_u32_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vreinterpretq_u32_f64(simde_float64x2_t a)
```

AST · строки 2199–2208

```
2200 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2201   Возвращает vreinterpretq_u32_f64(a)
2202   Ветка препроцессора — #else
2203     Объявляет — simde_uint32x4_private r_;
2204     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
2205     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2206     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100699"></a>

## simde_vreinterpret_u64_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_s8(simde_int8x8_t a)
```

AST · строки 2216–2225

```
2217 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2218   Возвращает vreinterpret_u64_s8(a)
2219   Ветка препроцессора — #else
2220     Объявляет — simde_uint64x1_private r_;
2221     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
2222     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2223     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100700"></a>

## simde_vreinterpret_u64_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_s16(simde_int16x4_t a)
```

AST · строки 2233–2242

```
2234 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2235   Возвращает vreinterpret_u64_s16(a)
2236   Ветка препроцессора — #else
2237     Объявляет — simde_uint64x1_private r_;
2238     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
2239     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2240     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100701"></a>

## simde_vreinterpret_u64_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_s32(simde_int32x2_t a)
```

AST · строки 2250–2259

```
2251 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2252   Возвращает vreinterpret_u64_s32(a)
2253   Ветка препроцессора — #else
2254     Объявляет — simde_uint64x1_private r_;
2255     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
2256     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2257     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100702"></a>

## simde_vreinterpret_u64_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2267 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_s64(simde_int64x1_t a)
```

AST · строки 2267–2276

```
2268 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2269   Возвращает vreinterpret_u64_s64(a)
2270   Ветка препроцессора — #else
2271     Объявляет — simde_uint64x1_private r_;
2272     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
2273     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2274     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100703"></a>

## simde_vreinterpret_u64_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_u8(simde_uint8x8_t a)
```

AST · строки 2284–2293

```
2285 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2286   Возвращает vreinterpret_u64_u8(a)
2287   Ветка препроцессора — #else
2288     Объявляет — simde_uint64x1_private r_;
2289     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
2290     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2291     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100704"></a>

## simde_vreinterpret_u64_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_u16(simde_uint16x4_t a)
```

AST · строки 2301–2310

```
2302 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2303   Возвращает vreinterpret_u64_u16(a)
2304   Ветка препроцессора — #else
2305     Объявляет — simde_uint64x1_private r_;
2306     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
2307     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2308     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100705"></a>

## simde_vreinterpret_u64_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2318 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_u32(simde_uint32x2_t a)
```

AST · строки 2318–2327

```
2319 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2320   Возвращает vreinterpret_u64_u32(a)
2321   Ветка препроцессора — #else
2322     Объявляет — simde_uint64x1_private r_;
2323     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
2324     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2325     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100706"></a>

## simde_vreinterpret_u64_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_f32(simde_float32x2_t a)
```

AST · строки 2335–2344

```
2336 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2337   Возвращает vreinterpret_u64_f32(a)
2338   Ветка препроцессора — #else
2339     Объявляет — simde_uint64x1_private r_;
2340     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
2341     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2342     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100707"></a>

## simde_vreinterpret_u64_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2352 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vreinterpret_u64_f64(simde_float64x1_t a)
```

AST · строки 2352–2361

```
2353 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2354   Возвращает vreinterpret_u64_f64(a)
2355   Ветка препроцессора — #else
2356     Объявляет — simde_uint64x1_private r_;
2357     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
2358     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2359     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100708"></a>

## simde_vreinterpretq_u64_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2369 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_s8(simde_int8x16_t a)
```

AST · строки 2369–2378

```
2370 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2371   Возвращает vreinterpretq_u64_s8(a)
2372   Ветка препроцессора — #else
2373     Объявляет — simde_uint64x2_private r_;
2374     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
2375     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2376     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100709"></a>

## simde_vreinterpretq_u64_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2386 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_s16(simde_int16x8_t a)
```

AST · строки 2386–2395

```
2387 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2388   Возвращает vreinterpretq_u64_s16(a)
2389   Ветка препроцессора — #else
2390     Объявляет — simde_uint64x2_private r_;
2391     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
2392     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2393     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100710"></a>

## simde_vreinterpretq_u64_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2403 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_s32(simde_int32x4_t a)
```

AST · строки 2403–2412

```
2404 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2405   Возвращает vreinterpretq_u64_s32(a)
2406   Ветка препроцессора — #else
2407     Объявляет — simde_uint64x2_private r_;
2408     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
2409     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2410     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100711"></a>

## simde_vreinterpretq_u64_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2420 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_s64(simde_int64x2_t a)
```

AST · строки 2420–2429

```
2421 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2422   Возвращает vreinterpretq_u64_s64(a)
2423   Ветка препроцессора — #else
2424     Объявляет — simde_uint64x2_private r_;
2425     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
2426     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2427     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100712"></a>

## simde_vreinterpretq_u64_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2437 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_u8(simde_uint8x16_t a)
```

AST · строки 2437–2446

```
2438 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2439   Возвращает vreinterpretq_u64_u8(a)
2440   Ветка препроцессора — #else
2441     Объявляет — simde_uint64x2_private r_;
2442     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
2443     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2444     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100713"></a>

## simde_vreinterpretq_u64_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_u16(simde_uint16x8_t a)
```

AST · строки 2454–2463

```
2455 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2456   Возвращает vreinterpretq_u64_u16(a)
2457   Ветка препроцессора — #else
2458     Объявляет — simde_uint64x2_private r_;
2459     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
2460     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2461     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100714"></a>

## simde_vreinterpretq_u64_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2471 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_u32(simde_uint32x4_t a)
```

AST · строки 2471–2480

```
2472 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2473   Возвращает vreinterpretq_u64_u32(a)
2474   Ветка препроцессора — #else
2475     Объявляет — simde_uint64x2_private r_;
2476     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
2477     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2478     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100715"></a>

## simde_vreinterpretq_u64_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2488 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_f32(simde_float32x4_t a)
```

AST · строки 2488–2497

```
2489 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2490   Возвращает vreinterpretq_u64_f32(a)
2491   Ветка препроцессора — #else
2492     Объявляет — simde_uint64x2_private r_;
2493     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
2494     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2495     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100716"></a>

## simde_vreinterpretq_u64_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2505 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vreinterpretq_u64_f64(simde_float64x2_t a)
```

AST · строки 2505–2514

```
2506 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2507   Возвращает vreinterpretq_u64_f64(a)
2508   Ветка препроцессора — #else
2509     Объявляет — simde_uint64x2_private r_;
2510     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
2511     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2512     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100717"></a>

## simde_vreinterpret_f32_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2522 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_s8(simde_int8x8_t a)
```

AST · строки 2522–2531

```
2523 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2524   Возвращает vreinterpret_f32_s8(a)
2525   Ветка препроцессора — #else
2526     Объявляет — simde_float32x2_private r_;
2527     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
2528     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2529     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100718"></a>

## simde_vreinterpret_f32_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2539 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_s16(simde_int16x4_t a)
```

AST · строки 2539–2548

```
2540 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2541   Возвращает vreinterpret_f32_s16(a)
2542   Ветка препроцессора — #else
2543     Объявляет — simde_float32x2_private r_;
2544     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
2545     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2546     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100719"></a>

## simde_vreinterpret_f32_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2556 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_s32(simde_int32x2_t a)
```

AST · строки 2556–2565

```
2557 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2558   Возвращает vreinterpret_f32_s32(a)
2559   Ветка препроцессора — #else
2560     Объявляет — simde_float32x2_private r_;
2561     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
2562     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2563     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100720"></a>

## simde_vreinterpret_f32_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2573 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_s64(simde_int64x1_t a)
```

AST · строки 2573–2582

```
2574 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2575   Возвращает vreinterpret_f32_s64(a)
2576   Ветка препроцессора — #else
2577     Объявляет — simde_float32x2_private r_;
2578     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
2579     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2580     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100721"></a>

## simde_vreinterpret_f32_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2590 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_u8(simde_uint8x8_t a)
```

AST · строки 2590–2599

```
2591 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2592   Возвращает vreinterpret_f32_u8(a)
2593   Ветка препроцессора — #else
2594     Объявляет — simde_float32x2_private r_;
2595     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
2596     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2597     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100722"></a>

## simde_vreinterpret_f32_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2607 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_u16(simde_uint16x4_t a)
```

AST · строки 2607–2616

```
2608 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2609   Возвращает vreinterpret_f32_u16(a)
2610   Ветка препроцессора — #else
2611     Объявляет — simde_float32x2_private r_;
2612     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
2613     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2614     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100723"></a>

## simde_vreinterpret_f16_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2624 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x4_t simde_vreinterpret_f16_u16(simde_uint16x4_t a)
```

AST · строки 2624–2633

```
2625 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
2626   Возвращает vreinterpret_f16_u16(a)
2627   Ветка препроцессора — #else
2628     Объявляет — simde_float16x4_private r_;
2629     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
2630     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2631     Возвращает simde_float16x4_from_private(r_)
```

<a id="sym-2100724"></a>

## simde_vreinterpret_f32_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2641 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_u32(simde_uint32x2_t a)
```

AST · строки 2641–2650

```
2642 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2643   Возвращает vreinterpret_f32_u32(a)
2644   Ветка препроцессора — #else
2645     Объявляет — simde_float32x2_private r_;
2646     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
2647     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2648     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100725"></a>

## simde_vreinterpret_f32_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2658 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_u64(simde_uint64x1_t a)
```

AST · строки 2658–2667

```
2659 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2660   Возвращает vreinterpret_f32_u64(a)
2661   Ветка препроцессора — #else
2662     Объявляет — simde_float32x2_private r_;
2663     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
2664     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2665     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100726"></a>

## simde_vreinterpret_f32_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2675 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vreinterpret_f32_f64(simde_float64x1_t a)
```

AST · строки 2675–2684

```
2676 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2677   Возвращает vreinterpret_f32_f64(a)
2678   Ветка препроцессора — #else
2679     Объявляет — simde_float32x2_private r_;
2680     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
2681     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2682     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100727"></a>

## simde_vreinterpretq_f32_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2692 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_s8(simde_int8x16_t a)
```

AST · строки 2692–2701

```
2693 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2694   Возвращает vreinterpretq_f32_s8(a)
2695   Ветка препроцессора — #else
2696     Объявляет — simde_float32x4_private r_;
2697     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
2698     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2699     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100728"></a>

## simde_vreinterpretq_f32_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2709 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_s16(simde_int16x8_t a)
```

AST · строки 2709–2718

```
2710 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2711   Возвращает vreinterpretq_f32_s16(a)
2712   Ветка препроцессора — #else
2713     Объявляет — simde_float32x4_private r_;
2714     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
2715     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2716     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100729"></a>

## simde_vreinterpretq_f32_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2726 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_s32(simde_int32x4_t a)
```

AST · строки 2726–2735

```
2727 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2728   Возвращает vreinterpretq_f32_s32(a)
2729   Ветка препроцессора — #else
2730     Объявляет — simde_float32x4_private r_;
2731     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
2732     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2733     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100730"></a>

## simde_vreinterpretq_f32_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2743 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_s64(simde_int64x2_t a)
```

AST · строки 2743–2752

```
2744 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2745   Возвращает vreinterpretq_f32_s64(a)
2746   Ветка препроцессора — #else
2747     Объявляет — simde_float32x4_private r_;
2748     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
2749     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2750     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100731"></a>

## simde_vreinterpretq_f32_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2760 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_u8(simde_uint8x16_t a)
```

AST · строки 2760–2769

```
2761 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2762   Возвращает vreinterpretq_f32_u8(a)
2763   Ветка препроцессора — #else
2764     Объявляет — simde_float32x4_private r_;
2765     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
2766     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2767     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100732"></a>

## simde_vreinterpretq_f32_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2777 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_u16(simde_uint16x8_t a)
```

AST · строки 2777–2786

```
2778 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2779   Возвращает vreinterpretq_f32_u16(a)
2780   Ветка препроцессора — #else
2781     Объявляет — simde_float32x4_private r_;
2782     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
2783     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2784     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100733"></a>

## simde_vreinterpretq_f16_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2794 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x8_t simde_vreinterpretq_f16_u16(simde_uint16x8_t a)
```

AST · строки 2794–2803

```
2795 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
2796   Возвращает vreinterpretq_f16_u16(a)
2797   Ветка препроцессора — #else
2798     Объявляет — simde_float16x8_private r_;
2799     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
2800     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2801     Возвращает simde_float16x8_from_private(r_)
```

<a id="sym-2100734"></a>

## simde_vreinterpretq_f32_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2811 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_u32(simde_uint32x4_t a)
```

AST · строки 2811–2820

```
2812 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2813   Возвращает vreinterpretq_f32_u32(a)
2814   Ветка препроцессора — #else
2815     Объявляет — simde_float32x4_private r_;
2816     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
2817     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2818     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100735"></a>

## simde_vreinterpretq_f32_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2828 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_u64(simde_uint64x2_t a)
```

AST · строки 2828–2837

```
2829 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2830   Возвращает vreinterpretq_f32_u64(a)
2831   Ветка препроцессора — #else
2832     Объявляет — simde_float32x4_private r_;
2833     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
2834     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2835     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100736"></a>

## simde_vreinterpretq_f32_f64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2845 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vreinterpretq_f32_f64(simde_float64x2_t a)
```

AST · строки 2845–2854

```
2846 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2847   Возвращает vreinterpretq_f32_f64(a)
2848   Ветка препроцессора — #else
2849     Объявляет — simde_float32x4_private r_;
2850     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
2851     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2852     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100737"></a>

## simde_vreinterpret_f64_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2862 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_s8(simde_int8x8_t a)
```

AST · строки 2862–2871

```
2863 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2864   Возвращает vreinterpret_f64_s8(a)
2865   Ветка препроцессора — #else
2866     Объявляет — simde_float64x1_private r_;
2867     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
2868     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2869     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100738"></a>

## simde_vreinterpret_f64_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2879 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_s16(simde_int16x4_t a)
```

AST · строки 2879–2888

```
2880 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2881   Возвращает vreinterpret_f64_s16(a)
2882   Ветка препроцессора — #else
2883     Объявляет — simde_float64x1_private r_;
2884     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
2885     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2886     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100739"></a>

## simde_vreinterpret_f64_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2896 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_s32(simde_int32x2_t a)
```

AST · строки 2896–2905

```
2897 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2898   Возвращает vreinterpret_f64_s32(a)
2899   Ветка препроцессора — #else
2900     Объявляет — simde_float64x1_private r_;
2901     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
2902     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2903     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100740"></a>

## simde_vreinterpret_f64_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2913 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_s64(simde_int64x1_t a)
```

AST · строки 2913–2922

```
2914 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2915   Возвращает vreinterpret_f64_s64(a)
2916   Ветка препроцессора — #else
2917     Объявляет — simde_float64x1_private r_;
2918     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
2919     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2920     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100741"></a>

## simde_vreinterpret_f64_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2930 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_u8(simde_uint8x8_t a)
```

AST · строки 2930–2939

```
2931 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2932   Возвращает vreinterpret_f64_u8(a)
2933   Ветка препроцессора — #else
2934     Объявляет — simde_float64x1_private r_;
2935     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
2936     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2937     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100742"></a>

## simde_vreinterpret_f64_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2947 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_u16(simde_uint16x4_t a)
```

AST · строки 2947–2956

```
2948 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2949   Возвращает vreinterpret_f64_u16(a)
2950   Ветка препроцессора — #else
2951     Объявляет — simde_float64x1_private r_;
2952     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
2953     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2954     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100743"></a>

## simde_vreinterpret_f64_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2964 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_u32(simde_uint32x2_t a)
```

AST · строки 2964–2973

```
2965 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2966   Возвращает vreinterpret_f64_u32(a)
2967   Ветка препроцессора — #else
2968     Объявляет — simde_float64x1_private r_;
2969     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
2970     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2971     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100744"></a>

## simde_vreinterpret_f64_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2981 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_u64(simde_uint64x1_t a)
```

AST · строки 2981–2990

```
2982 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2983   Возвращает vreinterpret_f64_u64(a)
2984   Ветка препроцессора — #else
2985     Объявляет — simde_float64x1_private r_;
2986     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
2987     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
2988     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100745"></a>

## simde_vreinterpret_f64_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 2998 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vreinterpret_f64_f32(simde_float32x2_t a)
```

AST · строки 2998–3007

```
2999 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3000   Возвращает vreinterpret_f64_f32(a)
3001   Ветка препроцессора — #else
3002     Объявляет — simde_float64x1_private r_;
3003     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
3004     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3005     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100746"></a>

## simde_vreinterpretq_f64_s8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3015 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_s8(simde_int8x16_t a)
```

AST · строки 3015–3024

```
3016 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3017   Возвращает vreinterpretq_f64_s8(a)
3018   Ветка препроцессора — #else
3019     Объявляет — simde_float64x2_private r_;
3020     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
3021     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3022     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100747"></a>

## simde_vreinterpretq_f64_s16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3032 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_s16(simde_int16x8_t a)
```

AST · строки 3032–3041

```
3033 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3034   Возвращает vreinterpretq_f64_s16(a)
3035   Ветка препроцессора — #else
3036     Объявляет — simde_float64x2_private r_;
3037     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
3038     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3039     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100748"></a>

## simde_vreinterpretq_f64_s32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3049 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_s32(simde_int32x4_t a)
```

AST · строки 3049–3058

```
3050 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3051   Возвращает vreinterpretq_f64_s32(a)
3052   Ветка препроцессора — #else
3053     Объявляет — simde_float64x2_private r_;
3054     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
3055     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3056     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100749"></a>

## simde_vreinterpretq_f64_s64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3066 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_s64(simde_int64x2_t a)
```

AST · строки 3066–3075

```
3067 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3068   Возвращает vreinterpretq_f64_s64(a)
3069   Ветка препроцессора — #else
3070     Объявляет — simde_float64x2_private r_;
3071     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
3072     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3073     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100750"></a>

## simde_vreinterpretq_f64_u8

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3083 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_u8(simde_uint8x16_t a)
```

AST · строки 3083–3092

```
3084 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3085   Возвращает vreinterpretq_f64_u8(a)
3086   Ветка препроцессора — #else
3087     Объявляет — simde_float64x2_private r_;
3088     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
3089     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3090     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100751"></a>

## simde_vreinterpretq_f64_u16

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_u16(simde_uint16x8_t a)
```

AST · строки 3100–3109

```
3101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3102   Возвращает vreinterpretq_f64_u16(a)
3103   Ветка препроцессора — #else
3104     Объявляет — simde_float64x2_private r_;
3105     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
3106     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3107     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100752"></a>

## simde_vreinterpretq_f64_u32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_u32(simde_uint32x4_t a)
```

AST · строки 3117–3126

```
3118 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3119   Возвращает vreinterpretq_f64_u32(a)
3120   Ветка препроцессора — #else
3121     Объявляет — simde_float64x2_private r_;
3122     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
3123     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3124     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100753"></a>

## simde_vreinterpretq_f64_u64

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3134 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_u64(simde_uint64x2_t a)
```

AST · строки 3134–3143

```
3135 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3136   Возвращает vreinterpretq_f64_u64(a)
3137   Ветка препроцессора — #else
3138     Объявляет — simde_float64x2_private r_;
3139     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
3140     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3141     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100754"></a>

## simde_vreinterpretq_f64_f32

Source/ThirdParty/simde/include/simde/arm/neon/reinterpret.h, строка 3151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vreinterpretq_f64_f32(simde_float32x4_t a)
```

AST · строки 3151–3160

```
3152 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
3153   Возвращает vreinterpretq_f64_f32(a)
3154   Ветка препроцессора — #else
3155     Объявляет — simde_float64x2_private r_;
3156     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
3157     Вызывает simde_memcpy(&r_, &a_, sizeof(r_))
3158     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100755"></a>

## simde_vrev16_s8

Source/ThirdParty/simde/include/simde/arm/neon/rev16.h, строка 40 · function

```
simde_vrev16_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 40–61

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vrev16_s8(a)
43   Ветка препроцессора — #else
44     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
48     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
49       Записывает в r_.m64 значение _mm_shuffle_pi8(a_.m64, _mm_set_pi8(6, 7, 4, 5, 2, 3, 0, 1))
50       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
51         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, a_.values, 1, 0, 3, 2, 5, 4, 7, 6)
52         Ветка препроцессора — #else
53           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54           Фрагмент с неоднозначным синтаксисом — i++)
55           Записывает в r_.values[i] значение a_.values[i ^ 1]
59     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100756"></a>

## simde_vrev16_u8

Source/ThirdParty/simde/include/simde/arm/neon/rev16.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vrev16_u8(simde_uint8x8_t a)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vrev16_u8(a)
72   Ветка препроцессора — #else
73     Возвращает simde_vreinterpret_u8_s8(simde_vrev16_s8(simde_vreinterpret_s8_u8(a)))
```

<a id="sym-2100757"></a>

## simde_vrev16q_s8

Source/ThirdParty/simde/include/simde/arm/neon/rev16.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vrev16q_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 83–112

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
85   Возвращает vrev16q_s8(a)
86   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
87     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_revb(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed short), a)))
89     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
90       Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_reve(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed short), vec_reve(a))))
92       Ветка препроцессора — #else
93         Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
97         Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
98           Записывает в r_.m128i значение _mm_shuffle_epi8(a_.m128i, _mm_set_epi8(14, 15, 12, 13, 10, 11, 8, 9, 6, 7, 4, 5, 2, 3, 0, 1))
99           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
100             Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, a_.v128, 1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14)
101             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
102               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, a_.values, 1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14)
103               Ветка препроцессора — #else
104                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
105                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
105                 Фрагмент с неоднозначным синтаксисом — i++)
106                 Записывает в r_.values[i] значение a_.values[i ^ 1]
110         Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100758"></a>

## simde_vrev16q_u8

Source/ThirdParty/simde/include/simde/arm/neon/rev16.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vrev16q_u8(simde_uint8x16_t a)
```

AST · строки 120–126

```
121 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
122   Возвращает vrev16q_u8(a)
123   Ветка препроцессора — #else
124     Возвращает simde_vreinterpretq_u8_s8(simde_vrev16q_s8(simde_vreinterpretq_s8_u8(a)))
```

<a id="sym-2100759"></a>

## simde_vrev32_s8

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 40 · function

```
simde_vrev32_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 40–61

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vrev32_s8(a)
43   Ветка препроцессора — #else
44     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
48     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
49       Записывает в r_.m64 значение _mm_shuffle_pi8(a_.m64, _mm_set_pi8(4, 5, 6, 7, 0, 1, 2, 3))
50       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
51         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, a_.values, 3, 2, 1, 0, 7, 6, 5, 4)
52         Ветка препроцессора — #else
53           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54           Фрагмент с неоднозначным синтаксисом — i++)
55           Записывает в r_.values[i] значение a_.values[i ^ 3]
59     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100760"></a>

## simde_vrev32_s16

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vrev32_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 69–90

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vrev32_s16(a)
72   Ветка препроцессора — #else
73     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
77     Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
78       Записывает в r_.m64 значение _mm_shuffle_pi16(a_.m64, (2 << 6) | (3 << 4) | (0 << 2) | (1 << 0))
79       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
80         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, a_.values, 1, 0, 3, 2)
81         Ветка препроцессора — #else
82           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
83           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
83           Фрагмент с неоднозначным синтаксисом — i++)
84           Записывает в r_.values[i] значение a_.values[i ^ 1]
88     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100761"></a>

## simde_vrev32_u8

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vrev32_u8(simde_uint8x8_t a)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vrev32_u8(a)
101   Ветка препроцессора — #else
102     Возвращает simde_vreinterpret_u8_s8(simde_vrev32_s8(simde_vreinterpret_s8_u8(a)))
```

<a id="sym-2100762"></a>

## simde_vrev32_u16

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vrev32_u16(simde_uint16x4_t a)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vrev32_u16(a)
115   Ветка препроцессора — #else
116     Возвращает simde_vreinterpret_u16_s16(simde_vrev32_s16(simde_vreinterpret_s16_u16(a)))
```

<a id="sym-2100763"></a>

## simde_vrev32q_s8

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vrev32q_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 126–156

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vrev32q_s8(a)
129   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
130     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_revb(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), a)))
132     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
133       Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_reve(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), vec_reve(a))))
135       Ветка препроцессора — #else
136         Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
140         Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
141           Записывает в r_.m128i значение _mm_shuffle_epi8(a_.m128i, _mm_set_epi8(12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3))
143           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
144             Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, a_.v128, 3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12)
145             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
146               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, a_.values, 3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12)
147               Ветка препроцессора — #else
148                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
149                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
149                 Фрагмент с неоднозначным синтаксисом — i++)
150                 Записывает в r_.values[i] значение a_.values[i ^ 3]
154         Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100764"></a>

## simde_vrev32q_s16

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vrev32q_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 164–195

```
165 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
166   Возвращает vrev32q_s16(a)
167   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
168     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed short), vec_reve(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), vec_reve(a))))
170     Ветка препроцессора — #else
171       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
175       Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
176         Записывает в r_.m128i значение _mm_shuffle_epi8(a_.m128i, _mm_set_epi8(13, 12, 15, 14, 9, 8, 11, 10, 5, 4, 7, 6, 1, 0, 3, 2))
178         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
179           Записывает в r_.m128i значение _mm_shufflehi_epi16(_mm_shufflelo_epi16(a_.m128i, (2 << 6) | (3 << 4) | (0 << 2) | (1 << 0)), (2 << 6) | (3 << 4) | (0 << 2) | (1 << 0))
182           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
183             Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, a_.v128, 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13)
184             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
185               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, a_.values, 1, 0, 3, 2, 5, 4, 7, 6)
186               Ветка препроцессора — #else
187                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
188                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
188                 Фрагмент с неоднозначным синтаксисом — i++)
189                 Записывает в r_.values[i] значение a_.values[i ^ 1]
193       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100765"></a>

## simde_vrev32q_u8

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vrev32q_u8(simde_uint8x16_t a)
```

AST · строки 203–209

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
205   Возвращает vrev32q_u8(a)
206   Ветка препроцессора — #else
207     Возвращает simde_vreinterpretq_u8_s8(simde_vrev32q_s8(simde_vreinterpretq_s8_u8(a)))
```

<a id="sym-2100766"></a>

## simde_vrev32q_u16

Source/ThirdParty/simde/include/simde/arm/neon/rev32.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vrev32q_u16(simde_uint16x8_t a)
```

AST · строки 217–223

```
218 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
219   Возвращает vrev32q_u16(a)
220   Ветка препроцессора — #else
221     Возвращает simde_vreinterpretq_u16_s16(simde_vrev32q_s16(simde_vreinterpretq_s16_u16(a)))
```

<a id="sym-2100767"></a>

## simde_vrev64_s8

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 43 · function

```
simde_vrev64_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 43–64

```
44 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
45   Возвращает vrev64_s8(a)
46   Ветка препроцессора — #else
47     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
51     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
52       Записывает в r_.m64 значение _mm_shuffle_pi8(a_.m64, _mm_set_pi8(0, 1, 2, 3, 4, 5, 6, 7))
53       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
54         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, a_.values, 7, 6, 5, 4, 3, 2, 1, 0)
55         Ветка препроцессора — #else
56           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
57           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
57           Фрагмент с неоднозначным синтаксисом — i++)
58           Записывает в r_.values[i] значение a_.values[i ^ 7]
62     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100768"></a>

## simde_vrev64_s16

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vrev64_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 72–93

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
74   Возвращает vrev64_s16(a)
75   Ветка препроцессора — #else
76     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
80     Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
81       Записывает в r_.m64 значение _mm_shuffle_pi16(a_.m64, (0 << 6) | (1 << 4) | (2 << 2) | (3 << 0))
82       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
83         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, a_.values, 3, 2, 1, 0)
84         Ветка препроцессора — #else
85           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
86           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
86           Фрагмент с неоднозначным синтаксисом — i++)
87           Записывает в r_.values[i] значение a_.values[i ^ 3]
91     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100769"></a>

## simde_vrev64_s32

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vrev64_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 101–122

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Возвращает vrev64_s32(a)
104   Ветка препроцессора — #else
105     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
109     Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
110       Записывает в r_.m64 значение _mm_shuffle_pi16(a_.m64, (1 << 6) | (0 << 4) | (3 << 2) | (2 << 0))
111       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
112         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, a_.values, 1, 0)
113         Ветка препроцессора — #else
114           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
115           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
115           Фрагмент с неоднозначным синтаксисом — i++)
116           Записывает в r_.values[i] значение a_.values[i ^ 1]
120     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100770"></a>

## simde_vrev64_u8

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vrev64_u8(simde_uint8x8_t a)
```

AST · строки 130–136

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
132   Возвращает vrev64_u8(a)
133   Ветка препроцессора — #else
134     Возвращает simde_vreinterpret_u8_s8(simde_vrev64_s8(simde_vreinterpret_s8_u8(a)))
```

<a id="sym-2100771"></a>

## simde_vrev64_u16

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vrev64_u16(simde_uint16x4_t a)
```

AST · строки 144–150

```
145 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
146   Возвращает vrev64_u16(a)
147   Ветка препроцессора — #else
148     Возвращает simde_vreinterpret_u16_s16(simde_vrev64_s16(simde_vreinterpret_s16_u16(a)))
```

<a id="sym-2100772"></a>

## simde_vrev64_u32

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vrev64_u32(simde_uint32x2_t a)
```

AST · строки 158–164

```
159 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
160   Возвращает vrev64_u32(a)
161   Ветка препроцессора — #else
162     Возвращает simde_vreinterpret_u32_s32(simde_vrev64_s32(simde_vreinterpret_s32_u32(a)))
```

<a id="sym-2100773"></a>

## simde_vrev64_f32

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 172 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vrev64_f32(simde_float32x2_t a)
```

AST · строки 172–178

```
173 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
174   Возвращает vrev64_f32(a)
175   Ветка препроцессора — #else
176     Возвращает simde_vreinterpret_f32_s32(simde_vrev64_s32(simde_vreinterpret_s32_f32(a)))
```

<a id="sym-2100774"></a>

## simde_vrev64q_s8

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 186 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vrev64q_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 186–216

```
187 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
188   Возвращает vrev64q_s8(a)
189   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
190     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_revb(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), a)))
192     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
193       Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_reve(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), vec_reve(a))))
195       Ветка препроцессора — #else
196         Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
200         Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
201           Записывает в r_.m128i значение _mm_shuffle_epi8(a_.m128i, _mm_set_epi8(8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7))
203           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
204             Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, a_.v128, 7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8)
205             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
206               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, a_.values, 7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8)
207               Ветка препроцессора — #else
208                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
209                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
209                 Фрагмент с неоднозначным синтаксисом — i++)
210                 Записывает в r_.values[i] значение a_.values[i ^ 7]
214         Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100775"></a>

## simde_vrev64q_s16

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vrev64q_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 224–255

```
225 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
226   Возвращает vrev64q_s16(a)
227   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
228     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed short), vec_reve(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), vec_reve(a))))
230     Ветка препроцессора — #else
231       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
235       Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
236         Записывает в r_.m128i значение _mm_shuffle_epi8(a_.m128i, _mm_set_epi8(9, 8, 11, 10, 13, 12, 15, 14, 1, 0, 3, 2, 5, 4, 7, 6))
238         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
239           Записывает в r_.m128i значение _mm_shufflehi_epi16(_mm_shufflelo_epi16(a_.m128i, (0 << 6) | (1 << 4) | (2 << 2) | (3 << 0)), (0 << 6) | (1 << 4) | (2 << 2) | (3 << 0))
242           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
243             Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, a_.v128, 6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9)
244             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
245               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, a_.values, 3, 2, 1, 0, 7, 6, 5, 4)
246               Ветка препроцессора — #else
247                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
248                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
248                 Фрагмент с неоднозначным синтаксисом — i++)
249                 Записывает в r_.values[i] значение a_.values[i ^ 3]
253       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100776"></a>

## simde_vrev64q_s32

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vrev64q_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 263–289

```
264 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
265   Возвращает vrev64q_s32(a)
266   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
267     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), vec_reve(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), vec_reve(a))))
269     Ветка препроцессора — #else
270       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
274       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
275         Записывает в r_.m128i значение _mm_shuffle_epi32(a_.m128i, (2 << 6) | (3 << 4) | (0 << 2) | (1 << 0))
276         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
277           Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, a_.v128, 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11)
278           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
279             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 1, 0, 3, 2)
280             Ветка препроцессора — #else
281               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
282               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
282               Фрагмент с неоднозначным синтаксисом — i++)
283               Записывает в r_.values[i] значение a_.values[i ^ 1]
287       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100777"></a>

## simde_vrev64q_u8

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 297 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vrev64q_u8(simde_uint8x16_t a)
```

AST · строки 297–303

```
298 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
299   Возвращает vrev64q_u8(a)
300   Ветка препроцессора — #else
301     Возвращает simde_vreinterpretq_u8_s8(simde_vrev64q_s8(simde_vreinterpretq_s8_u8(a)))
```

<a id="sym-2100778"></a>

## simde_vrev64q_u16

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 311 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vrev64q_u16(simde_uint16x8_t a)
```

AST · строки 311–317

```
312 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
313   Возвращает vrev64q_u16(a)
314   Ветка препроцессора — #else
315     Возвращает simde_vreinterpretq_u16_s16(simde_vrev64q_s16(simde_vreinterpretq_s16_u16(a)))
```

<a id="sym-2100779"></a>

## simde_vrev64q_u32

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 325 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vrev64q_u32(simde_uint32x4_t a)
```

AST · строки 325–331

```
326 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
327   Возвращает vrev64q_u32(a)
328   Ветка препроцессора — #else
329     Возвращает simde_vreinterpretq_u32_s32(simde_vrev64q_s32(simde_vreinterpretq_s32_u32(a)))
```

<a id="sym-2100780"></a>

## simde_vrev64q_f32

Source/ThirdParty/simde/include/simde/arm/neon/rev64.h, строка 339 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrev64q_f32(simde_float32x4_t a)
```

AST · строки 339–345

```
340 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
341   Возвращает vrev64q_f32(a)
342   Ветка препроцессора — #else
343     Возвращает simde_vreinterpretq_f32_s32(simde_vrev64q_s32(simde_vreinterpretq_s32_f32(a)))
```

<a id="sym-2100781"></a>

## simde_vrhadd_s8

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 53 · function

```
simde_vrhadd_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 53–73

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
55   Возвращает vrhadd_s8(a, b)
56   Ветка препроцессора — #else
57     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
62     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
63       Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(int8_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(int8_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(int8_t, 1)))
64       Ветка препроцессора — #else
65         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
66         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
66         Фрагмент с неоднозначным синтаксисом — i++)
67         Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(int8_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(int8_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(int8_t, 1)))
71     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100782"></a>

## simde_vrhadd_s16

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vrhadd_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 81–104

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
83   Возвращает vrhadd_s16(a, b)
84   Ветка препроцессора — #else
85     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
90     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
91       Записывает в r_.m64 значение _mm_add_pi16(_m_pand(_m_por(a_.m64, b_.m64), _mm_set1_pi16(HEDLEY_STATIC_CAST(int16_t, 1))), _mm_add_pi16(_m_psrawi(a_.m64, 1), _m_psrawi(b_.m64, 1)))
93       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100760)
94         Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(int16_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(int16_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(int16_t, 1)))
95         Ветка препроцессора — #else
96           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
97           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
97           Фрагмент с неоднозначным синтаксисом — i++)
98           Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(int16_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(int16_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(int16_t, 1)))
102     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100783"></a>

## simde_vrhadd_s32

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vrhadd_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 112–135

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vrhadd_s32(a, b)
115   Ветка препроцессора — #else
116     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
121     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
122       Записывает в r_.m64 значение _mm_add_pi32(_m_pand(_m_por(a_.m64, b_.m64), _mm_set1_pi32(HEDLEY_STATIC_CAST(int32_t, 1))), _mm_add_pi32(_m_psradi(a_.m64, 1), _m_psradi(b_.m64, 1)))
124       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100760)
125         Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(int32_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(int32_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(int32_t, 1)))
126         Ветка препроцессора — #else
127           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
128           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
128           Фрагмент с неоднозначным синтаксисом — i++)
129           Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(int32_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(int32_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(int32_t, 1)))
133     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100784"></a>

## simde_vrhadd_u8

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vrhadd_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 143–163

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
145   Возвращает vrhadd_u8(a, b)
146   Ветка препроцессора — #else
147     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
152     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
153       Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(uint8_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(uint8_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(uint8_t, 1)))
154       Ветка препроцессора — #else
155         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
156         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
156         Фрагмент с неоднозначным синтаксисом — i++)
157         Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(uint8_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(uint8_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(uint8_t, 1)))
161     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100785"></a>

## simde_vrhadd_u16

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vrhadd_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 171–194

```
172 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
173   Возвращает vrhadd_u16(a, b)
174   Ветка препроцессора — #else
175     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
180     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
181       Записывает в r_.m64 значение _mm_add_pi16(_m_pand(_m_por(a_.m64, b_.m64), _mm_set1_pi16(HEDLEY_STATIC_CAST(int16_t, 1))), _mm_add_pi16(_mm_srli_pi16(a_.m64, 1), _mm_srli_pi16(b_.m64, 1)))
183       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100760)
184         Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(uint16_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(uint16_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(uint16_t, 1)))
185         Ветка препроцессора — #else
186           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
187           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
187           Фрагмент с неоднозначным синтаксисом — i++)
188           Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(uint16_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(uint16_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(uint16_t, 1)))
192     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100786"></a>

## simde_vrhadd_u32

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vrhadd_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 202–225

```
203 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
204   Возвращает vrhadd_u32(a, b)
205   Ветка препроцессора — #else
206     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
211     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
212       Записывает в r_.m64 значение _mm_add_pi32(_m_pand(_m_por(a_.m64, b_.m64), _mm_set1_pi32(HEDLEY_STATIC_CAST(int32_t, 1))), _mm_add_pi32(_mm_srli_pi32(a_.m64, 1), _mm_srli_pi32(b_.m64, 1)))
214       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100760)
215         Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(uint32_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(uint32_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(uint32_t, 1)))
216         Ветка препроцессора — #else
217           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
218           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
218           Фрагмент с неоднозначным синтаксисом — i++)
219           Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(uint32_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(uint32_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(uint32_t, 1)))
223     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100787"></a>

## simde_vrhaddq_s8

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vrhaddq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 233–259

```
234 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
235   Возвращает vrhaddq_s8(a, b)
236   Ветка препроцессора — #else
237     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
242     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
243       Объявляет — const __m128i msb = _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, -128));
244       Записывает в r_.m128i значение _mm_xor_si128(_mm_avg_epu8(_mm_xor_si128(a_.m128i, msb), _mm_xor_si128(b_.m128i, msb)), msb)
245       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
246         Объявляет — const v128_t msb = wasm_i8x16_splat(HEDLEY_STATIC_CAST(int8_t, -128));
247         Записывает в r_.v128 значение wasm_v128_xor(wasm_u8x16_avgr(wasm_v128_xor(a_.v128, msb), wasm_v128_xor(b_.v128, msb)), msb)
248         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
249           Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(int8_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(int8_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(int8_t, 1)))
250           Ветка препроцессора — #else
251             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
252             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
252             Фрагмент с неоднозначным синтаксисом — i++)
253             Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(int8_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(int8_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(int8_t, 1)))
257     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100788"></a>

## simde_vrhaddq_s16

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 267 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vrhaddq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 267–293

```
268 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
269   Возвращает vrhaddq_s16(a, b)
270   Ветка препроцессора — #else
271     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
276     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
277       Объявляет — const __m128i msb = _mm_set1_epi16(HEDLEY_STATIC_CAST(int16_t, -32768));
278       Записывает в r_.m128i значение _mm_xor_si128(_mm_avg_epu16(_mm_xor_si128(a_.m128i, msb), _mm_xor_si128(b_.m128i, msb)), msb)
279       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
280         Объявляет — const v128_t msb = wasm_i16x8_splat(HEDLEY_STATIC_CAST(int16_t, -32768));
281         Записывает в r_.v128 значение wasm_v128_xor(wasm_u16x8_avgr(wasm_v128_xor(a_.v128, msb), wasm_v128_xor(b_.v128, msb)), msb)
282         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
283           Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(int16_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(int16_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(int16_t, 1)))
284           Ветка препроцессора — #else
285             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
286             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
286             Фрагмент с неоднозначным синтаксисом — i++)
287             Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(int16_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(int16_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(int16_t, 1)))
291     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100789"></a>

## simde_vrhaddq_s32

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vrhaddq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 301–327

```
302 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
303   Возвращает vrhaddq_s32(a, b)
304   Ветка препроцессора — #else
305     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
310     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
311       Записывает в r_.m128i значение _mm_add_epi32(_mm_and_si128(_mm_or_si128(a_.m128i, b_.m128i), _mm_set1_epi32(1)), _mm_add_epi32(_mm_srai_epi32(a_.m128i, 1), _mm_srai_epi32(b_.m128i, 1)))
313       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
314         Записывает в r_.v128 значение wasm_i32x4_add(wasm_v128_and(wasm_v128_or(a_.v128, b_.v128), wasm_i32x4_splat(1)), wasm_i32x4_add(wasm_i32x4_shr(a_.v128, 1), wasm_i32x4_shr(b_.v128, 1)))
316         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
317           Записывает в r_.values значение (((a_.values >> HEDLEY_STATIC_CAST(int32_t, 1)) + (b_.values >> HEDLEY_STATIC_CAST(int32_t, 1))) + ((a_.values | b_.values) & HEDLEY_STATIC_CAST(int32_t, 1)))
318           Ветка препроцессора — #else
319             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
320             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
320             Фрагмент с неоднозначным синтаксисом — i++)
321             Записывает в r_.values[i] значение (((a_.values[i] >> HEDLEY_STATIC_CAST(int32_t, 1)) + (b_.values[i] >> HEDLEY_STATIC_CAST(int32_t, 1))) + ((a_.values[i] | b_.values[i]) & HEDLEY_STATIC_CAST(int32_t, 1)))
325     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100790"></a>

## simde_vrhaddq_u8

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vrhaddq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 335–359

```
336 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
337   Возвращает vrhaddq_u8(a, b)
338   Ветка препроцессора — #else
339     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
344     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
345       Записывает в r_.m128i значение _mm_avg_epu8(a_.m128i, b_.m128i)
346       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
347         Записывает в r_.v128 значение wasm_u8x16_avgr(a_.v128, b_.v128)
348         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
349           Записывает в r_.values значение (a_.values | b_.values) - ((a_.values ^ b_.values) >> HEDLEY_STATIC_CAST(uint8_t, 1))
350           Ветка препроцессора — #else
351             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
352             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
352             Фрагмент с неоднозначным синтаксисом — i++)
353             Записывает в r_.values[i] значение (a_.values[i] | b_.values[i]) - ((a_.values[i] ^ b_.values[i]) >> HEDLEY_STATIC_CAST(uint8_t, 1))
357     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100791"></a>

## simde_vrhaddq_u16

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 367 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vrhaddq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 367–391

```
368 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
369   Возвращает vrhaddq_u16(a, b)
370   Ветка препроцессора — #else
371     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
376     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
377       Записывает в r_.m128i значение _mm_avg_epu16(a_.m128i, b_.m128i)
378       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
379         Записывает в r_.v128 значение wasm_u16x8_avgr(a_.v128, b_.v128)
380         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
381           Записывает в r_.values значение (a_.values | b_.values) - ((a_.values ^ b_.values) >> HEDLEY_STATIC_CAST(uint16_t, 1))
382           Ветка препроцессора — #else
383             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
384             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
384             Фрагмент с неоднозначным синтаксисом — i++)
385             Записывает в r_.values[i] значение (a_.values[i] | b_.values[i]) - ((a_.values[i] ^ b_.values[i]) >> HEDLEY_STATIC_CAST(uint16_t, 1))
389     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100792"></a>

## simde_vrhaddq_u32

Source/ThirdParty/simde/include/simde/arm/neon/rhadd.h, строка 399 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vrhaddq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 399–423

```
400 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
401   Возвращает vrhaddq_u32(a, b)
402   Ветка препроцессора — #else
403     Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
408     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
409       Записывает в r_.m128i значение _mm_sub_epi32(_mm_or_si128(a_.m128i, b_.m128i), _mm_srli_epi32(_mm_xor_si128(a_.m128i, b_.m128i), 1))
410       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
411         Записывает в r_.v128 значение wasm_i32x4_sub(wasm_v128_or(a_.v128, b_.v128), wasm_u32x4_shr(wasm_v128_xor(a_.v128, b_.v128), 1))
412         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
413           Записывает в r_.values значение (a_.values | b_.values) - ((a_.values ^ b_.values) >> HEDLEY_STATIC_CAST(uint32_t, 1))
414           Ветка препроцессора — #else
415             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
416             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
416             Фрагмент с неоднозначным синтаксисом — i++)
417             Записывает в r_.values[i] значение (a_.values[i] | b_.values[i]) - ((a_.values[i] ^ b_.values[i]) >> HEDLEY_STATIC_CAST(uint32_t, 1))
421     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100793"></a>

## simde_vrnd_f32

Source/ThirdParty/simde/include/simde/arm/neon/rnd.h, строка 38 · function

```
simde_vrnd_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 38–53

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
40   Возвращает vrnd_f32(a)
41   Ветка препроцессора — #else
42     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
46     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
47     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
47     Фрагмент с неоднозначным синтаксисом — i++)
48     Записывает в r_.values[i] значение simde_math_truncf(a_.values[i])
51     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100794"></a>

## simde_vrnd_f64

Source/ThirdParty/simde/include/simde/arm/neon/rnd.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrnd_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 61–76

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
63   Возвращает vrnd_f64(a)
64   Ветка препроцессора — #else
65     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
69     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
70     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
70     Фрагмент с неоднозначным синтаксисом — i++)
71     Записывает в r_.values[i] значение simde_math_trunc(a_.values[i])
74     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100795"></a>

## simde_vrndq_f32

Source/ThirdParty/simde/include/simde/arm/neon/rnd.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrndq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 84–107

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
86   Возвращает vrndq_f32(a)
87   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
88     Возвращает vec_trunc(a)
89     Ветка препроцессора — #else
90       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
94       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
95         Записывает в r_.m128 значение _mm_round_ps(a_.m128, _MM_FROUND_TO_ZERO)
96         Ветка препроцессора — #elif defined(SIMDE_X86_SVML_NATIVE) && defined(SIMDE_X86_SSE_NATIVE)
97           Записывает в r_.m128 значение _mm_trunc_ps(a_.m128)
98           Ветка препроцессора — #else
99             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
100             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
100             Фрагмент с неоднозначным синтаксисом — i++)
101             Записывает в r_.values[i] значение simde_math_truncf(a_.values[i])
105       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100796"></a>

## simde_vrndq_f64

Source/ThirdParty/simde/include/simde/arm/neon/rnd.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrndq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 115–138

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
117   Возвращает vrndq_f64(a)
118   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
119     Возвращает vec_trunc(a)
120     Ветка препроцессора — #else
121       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
125       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
126         Записывает в r_.m128d значение _mm_round_pd(a_.m128d, _MM_FROUND_TO_ZERO)
127         Ветка препроцессора — #elif defined(SIMDE_X86_SVML_NATIVE) && defined(SIMDE_X86_SSE_NATIVE)
128           Записывает в r_.m128d значение _mm_trunc_pd(a_.m128d)
129           Ветка препроцессора — #else
130             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
131             Фрагмент с неоднозначным синтаксисом — i++)
132             Записывает в r_.values[i] значение simde_math_trunc(a_.values[i])
136       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100797"></a>

## simde_vrndi_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndi.h, строка 38 · function

```
simde_vrndi_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 38–53

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && !defined(SIMDE_BUG_GCC_95399)
40   Возвращает vrndi_f32(a)
41   Ветка препроцессора — #else
42     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
46     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
47     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
47     Фрагмент с неоднозначным синтаксисом — i++)
48     Записывает в r_.values[i] значение simde_math_nearbyintf(a_.values[i])
51     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100798"></a>

## simde_vrndi_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndi.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrndi_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 61–76

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_GCC_95399)
63   Возвращает vrndi_f64(a)
64   Ветка препроцессора — #else
65     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
69     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
70     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
70     Фрагмент с неоднозначным синтаксисом — i++)
71     Записывает в r_.values[i] значение simde_math_nearbyint(a_.values[i])
74     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100799"></a>

## simde_vrndiq_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndi.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrndiq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 84–103

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && !defined(SIMDE_BUG_GCC_95399)
86   Возвращает vrndiq_f32(a)
87   Ветка препроцессора — #else
88     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
92     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
93       Записывает в r_.m128 значение _mm_round_ps(a_.m128, _MM_FROUND_CUR_DIRECTION)
94       Ветка препроцессора — #else
95         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
96         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
96         Фрагмент с неоднозначным синтаксисом — i++)
97         Записывает в r_.values[i] значение simde_math_nearbyintf(a_.values[i])
101     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100800"></a>

## simde_vrndiq_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndi.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrndiq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 111–130

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_GCC_95399)
113   Возвращает vrndiq_f64(a)
114   Ветка препроцессора — #else
115     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
119     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
120       Записывает в r_.m128d значение _mm_round_pd(a_.m128d, _MM_FROUND_CUR_DIRECTION)
121       Ветка препроцессора — #else
122         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
123         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
123         Фрагмент с неоднозначным синтаксисом — i++)
124         Записывает в r_.values[i] значение simde_math_nearbyint(a_.values[i])
128     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100801"></a>

## simde_vrndm_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndm.h, строка 38 · function

```
simde_vrndm_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 38–53

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
40   Возвращает vrndm_f32(a)
41   Ветка препроцессора — #else
42     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
46     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
47     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
47     Фрагмент с неоднозначным синтаксисом — i++)
48     Записывает в r_.values[i] значение simde_math_floorf(a_.values[i])
51     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100802"></a>

## simde_vrndm_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndm.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrndm_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 61–76

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
63   Возвращает vrndm_f64(a)
64   Ветка препроцессора — #else
65     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
69     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
70     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
70     Фрагмент с неоднозначным синтаксисом — i++)
71     Записывает в r_.values[i] значение simde_math_floor(a_.values[i])
74     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100803"></a>

## simde_vrndmq_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndm.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrndmq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 84–107

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
86   Возвращает vrndmq_f32(a)
87   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
88     Возвращает vec_floor(a)
89     Ветка препроцессора — #else
90       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
94       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
95         Записывает в r_.m128 значение _mm_round_ps(a_.m128, _MM_FROUND_TO_NEG_INF)
96         Ветка препроцессора — #elif defined(SIMDE_X86_SVML_NATIVE) && defined(SIMDE_X86_SSE_NATIVE)
97           Записывает в r_.m128 значение _mm_floor_ps(a_.m128)
98           Ветка препроцессора — #else
99             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
100             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
100             Фрагмент с неоднозначным синтаксисом — i++)
101             Записывает в r_.values[i] значение simde_math_floorf(a_.values[i])
105       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100804"></a>

## simde_vrndmq_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndm.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrndmq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 115–138

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
117   Возвращает vrndmq_f64(a)
118   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
119     Возвращает vec_floor(a)
120     Ветка препроцессора — #else
121       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
125       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
126         Записывает в r_.m128d значение _mm_round_pd(a_.m128d, _MM_FROUND_TO_NEG_INF)
127         Ветка препроцессора — #elif defined(SIMDE_X86_SVML_NATIVE) && defined(SIMDE_X86_SSE_NATIVE)
128           Записывает в r_.m128d значение _mm_floor_pd(a_.m128d)
129           Ветка препроцессора — #else
130             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
131             Фрагмент с неоднозначным синтаксисом — i++)
132             Записывает в r_.values[i] значение simde_math_floor(a_.values[i])
136       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100805"></a>

## simde_vrndns_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndn.h, строка 38 · function

```
simde_vrndns_f32(simde_float32_t a)
```

AST · строки 38–47

```
39 Ветка препроцессора — #if \
40   Операция — defined(SIMDE_ARM_NEON_A32V8_NATIVE) && \ (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0)) && \ (!defined(HEDLEY_GCC_VERSION) || (defined(SIMDE_ARM_NEON_A64V8_NATIVE) && HEDLEY_GCC_VERSION_CHECK(8,0,0)))
43   Возвращает vrndns_f32(a)
44   Ветка препроцессора — #else
45     Возвращает simde_math_roundevenf(a)
```

<a id="sym-2100806"></a>

## simde_vrndn_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndn.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vrndn_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 55–70

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
57   Возвращает vrndn_f32(a)
58   Ветка препроцессора — #else
59     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
63     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
64     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
64     Фрагмент с неоднозначным синтаксисом — i++)
65     Записывает в r_.values[i] значение simde_vrndns_f32(a_.values[i])
68     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100807"></a>

## simde_vrndn_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndn.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrndn_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 78–94

```
79 Ветка препроцессора — #if \
80   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE)
81   Возвращает vrndn_f64(a)
82   Ветка препроцессора — #else
83     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
87     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
88     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
88     Фрагмент с неоднозначным синтаксисом — i++)
89     Записывает в r_.values[i] значение simde_math_roundeven(a_.values[i])
92     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100808"></a>

## simde_vrndnq_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndn.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrndnq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 102–121

```
103 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
104   Возвращает vrndnq_f32(a)
105   Ветка препроцессора — #else
106     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
110     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
111       Записывает в r_.m128 значение _mm_round_ps(a_.m128, _MM_FROUND_TO_NEAREST_INT)
112       Ветка препроцессора — #else
113         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114         Фрагмент с неоднозначным синтаксисом — i++)
115         Записывает в r_.values[i] значение simde_vrndns_f32(a_.values[i])
119     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100809"></a>

## simde_vrndnq_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndn.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrndnq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 129–149

```
130 Ветка препроцессора — #if \
131   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE)
132   Возвращает vrndnq_f64(a)
133   Ветка препроцессора — #else
134     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
138     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
139       Записывает в r_.m128d значение _mm_round_pd(a_.m128d, _MM_FROUND_TO_NEAREST_INT)
140       Ветка препроцессора — #else
141         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
142         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
142         Фрагмент с неоднозначным синтаксисом — i++)
143         Записывает в r_.values[i] значение simde_math_roundeven(a_.values[i])
147     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100810"></a>

## simde_vrndp_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndp.h, строка 38 · function

```
simde_vrndp_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 38–53

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
40   Возвращает vrndp_f32(a)
41   Ветка препроцессора — #else
42     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
46     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
47     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
47     Фрагмент с неоднозначным синтаксисом — i++)
48     Записывает в r_.values[i] значение simde_math_ceilf(a_.values[i])
51     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100811"></a>

## simde_vrndp_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndp.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrndp_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 61–76

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
63   Возвращает vrndp_f64(a)
64   Ветка препроцессора — #else
65     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
69     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
70     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
70     Фрагмент с неоднозначным синтаксисом — i++)
71     Записывает в r_.values[i] значение simde_math_ceil(a_.values[i])
74     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100812"></a>

## simde_vrndpq_f32

Source/ThirdParty/simde/include/simde/arm/neon/rndp.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrndpq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 84–107

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
86   Возвращает vrndpq_f32(a)
87   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
88     Возвращает vec_ceil(a)
89     Ветка препроцессора — #else
90       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
94       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
95         Записывает в r_.m128 значение _mm_round_ps(a_.m128, _MM_FROUND_TO_POS_INF)
96         Ветка препроцессора — #elif defined(SIMDE_X86_SVML_NATIVE) && defined(SIMDE_X86_SSE_NATIVE)
97           Записывает в r_.m128 значение _mm_ceil_ps(a_.m128)
98           Ветка препроцессора — #else
99             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
100             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
100             Фрагмент с неоднозначным синтаксисом — i++)
101             Записывает в r_.values[i] значение simde_math_ceilf(a_.values[i])
105       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100813"></a>

## simde_vrndpq_f64

Source/ThirdParty/simde/include/simde/arm/neon/rndp.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrndpq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 115–138

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
117   Возвращает vrndpq_f64(a)
118   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
119     Возвращает vec_ceil(a)
120     Ветка препроцессора — #else
121       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
125       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
126         Записывает в r_.m128d значение _mm_round_pd(a_.m128d, _MM_FROUND_TO_POS_INF)
127         Ветка препроцессора — #elif defined(SIMDE_X86_SVML_NATIVE) && defined(SIMDE_X86_SSE_NATIVE)
128           Записывает в r_.m128d значение _mm_ceil_pd(a_.m128d)
129           Ветка препроцессора — #else
130             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
131             Фрагмент с неоднозначным синтаксисом — i++)
132             Записывает в r_.values[i] значение simde_math_ceil(a_.values[i])
136       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100814"></a>

## simde_vrshld_s64

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 77 · function

```
simde_vrshld_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 77–89

```
78 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
79   Возвращает vrshld_s64(a, b)
80   Ветка препроцессора — #else
81     Записывает в b значение HEDLEY_STATIC_CAST(int8_t, b)
82     Возвращает (simde_math_llabs(b) >= 64) ? 0 : (b >= 0) ? (a << b) : ((a + (INT64_C(1) << (-b - 1))) >> -b)
```

<a id="sym-2100815"></a>

## simde_vrshld_u64

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vrshld_u64(uint64_t a,int64_t b)
```

AST с фрагментами · строки 97–107

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
99   Возвращает vrshld_u64(a, HEDLEY_STATIC_CAST(int64_t, b))
100   Ветка препроцессора — #else
101     Записывает в b значение HEDLEY_STATIC_CAST(int8_t, b)
102     Возвращает (b >= 64) ? 0 : (b >= 0) ? (a << b) : (b >= -64) ? (((b == -64) ? 0 : (a >> -b)) + ((a >> (-b - 1)) & 1)) : 0
```

<a id="sym-2100816"></a>

## simde_vrshl_s8

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vrshl_s8(const simde_int8x8_t a,const simde_int8x8_t b)
```

AST с фрагментами · строки 115–157

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
117   Возвращает vrshl_s8(a, b)
118   Ветка препроцессора — #else
119     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
124     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
125       Объявляет — const __m128i zero = _mm_setzero_si128();
126       Объявляет — const __m128i ff = _mm_cmpeq_epi16(zero, zero);
127       Объявляет — __m128i a128 = _mm_cvtepi8_epi16(_mm_movpi64_epi64(a_.m64));
128       Объявляет — __m128i b128 = _mm_cvtepi8_epi16(_mm_movpi64_epi64(b_.m64));
129       Объявляет — __m128i a128_shr = _mm_srav_epi16(a128, _mm_xor_si128(b128, ff));
130       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi16(a128, b128), _mm_srai_epi16(_mm_sub_epi16(a128_shr, ff), 1), _mm_cmpgt_epi16(zero, b128));
133       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_cvtepi16_epi8(r128))
134       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
135         Объявляет — const __m256i zero = _mm256_setzero_si256();
136         Объявляет — const __m256i ff = _mm256_cmpeq_epi32(zero, zero);
137         Объявляет — __m256i a256 = _mm256_cvtepi8_epi32(_mm_movpi64_epi64(a_.m64));
138         Объявляет — __m256i b256 = _mm256_cvtepi8_epi32(_mm_movpi64_epi64(b_.m64));
139         Объявляет — __m256i a256_shr = _mm256_srav_epi32(a256, _mm256_xor_si256(b256, ff));
140         Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srai_epi32(_mm256_sub_epi32(a256_shr, ff), 1), _mm256_cmpgt_epi32(zero, b256));
143         Записывает в r256 значение _mm256_shuffle_epi8(r256, _mm256_set1_epi32(0x0C080400))
144         Записывает в r_.m64 значение _mm_set_pi32(simde_mm256_extract_epi32(r256, 4), simde_mm256_extract_epi32(r256, 0))
145         Ветка препроцессора — #else
146           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
147           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
147           Фрагмент с неоднозначным синтаксисом — i++)
148           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, (simde_math_abs(b_.values[i]) >= 8) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : ((a_.values[i] + (1 << (-b_.values[i] - 1))) >> -b_.values[i]))
155     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100817"></a>

## simde_vrshl_s16

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vrshl_s16(const simde_int16x4_t a,const simde_int16x4_t b)
```

AST с фрагментами · строки 165–198

```
166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
167   Возвращает vrshl_s16(a, b)
168   Ветка препроцессора — #else
169     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
174     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
175       Объявляет — const __m128i zero = _mm_setzero_si128();
176       Объявляет — const __m128i ff = _mm_cmpeq_epi32(zero, zero);
177       Объявляет — __m128i a128 = _mm_cvtepi16_epi32(_mm_movpi64_epi64(a_.m64));
178       Объявляет — __m128i b128 = _mm_cvtepi16_epi32(_mm_movpi64_epi64(b_.m64));
179       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
180       Объявляет — __m128i a128_shr = _mm_srav_epi32(a128, _mm_xor_si128(b128, ff));
181       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srai_epi32(_mm_sub_epi32(a128_shr, ff), 1), _mm_cmpgt_epi32(zero, b128));
184       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_shuffle_epi8(r128, _mm_set1_epi64x(0x0D0C090805040100)))
185       Ветка препроцессора — #else
186         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
187         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
187         Фрагмент с неоднозначным синтаксисом — i++)
188         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
189         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, (simde_math_abs(b_.values[i]) >= 16) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : ((a_.values[i] + (1 << (-b_.values[i] - 1))) >> -b_.values[i]))
196     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100818"></a>

## simde_vrshl_s32

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vrshl_s32(const simde_int32x2_t a,const simde_int32x2_t b)
```

AST с фрагментами · строки 206–239

```
207 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
208   Возвращает vrshl_s32(a, b)
209   Ветка препроцессора — #else
210     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
215     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
216       Объявляет — const __m128i zero = _mm_setzero_si128();
217       Объявляет — const __m128i ff = _mm_cmpeq_epi32(zero, zero);
218       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
219       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
220       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
221       Объявляет — __m128i a128_shr = _mm_srav_epi32(a128, _mm_xor_si128(b128, ff));
222       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srai_epi32(_mm_sub_epi32(a128_shr, ff), 1), _mm_cmpgt_epi32(zero, b128));
225       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
226       Ветка препроцессора — #else
227         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
228         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
228         Фрагмент с неоднозначным синтаксисом — i++)
229         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
230         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, (simde_math_abs(b_.values[i]) >= 32) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : ((a_.values[i] + (1 << (-b_.values[i] - 1))) >> -b_.values[i]))
237     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100819"></a>

## simde_vrshl_s64

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vrshl_s64(const simde_int64x1_t a,const simde_int64x1_t b)
```

AST с фрагментами · строки 247–288

```
248 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
249   Возвращает vrshl_s64(a, b)
250   Ветка препроцессора — #else
251     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
256     Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
257       Объявляет — const __m128i zero = _mm_setzero_si128();
258       Объявляет — const __m128i ff = _mm_cmpeq_epi64(zero, zero);
259       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
260       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
261       Записывает в b128 значение _mm_srai_epi64(_mm_slli_epi64(b128, 56), 56)
262       Объявляет — __m128i a128_shr = _mm_srav_epi64(a128, _mm_xor_si128(b128, ff));
263       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b128), _mm_srai_epi64(_mm_sub_epi64(a128_shr, ff), 1), _mm_cmpgt_epi64(zero, b128));
266       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
267       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
268         Объявляет — const __m128i zero = _mm_setzero_si128();
269         Объявляет — const __m128i ones = _mm_set1_epi64x(1);
270         Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
271         Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
272         Объявляет — __m128i maska = _mm_cmpgt_epi64(zero, a128);
273         Объявляет — __m128i b128_abs = _mm_and_si128(_mm_abs_epi8(b128), _mm_set1_epi64x(0xFF));
274         Объявляет — __m128i a128_rnd = _mm_and_si128(_mm_srlv_epi64(a128, _mm_sub_epi64(b128_abs, ones)), ones);
275         Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b128_abs), _mm_add_epi64(_mm_xor_si128(_mm_srlv_epi64(_mm_xor_si128(a128, maska), b128_abs), maska), a128_rnd), _mm_cmpgt_epi64(zero, _mm_slli_epi64(b128, 56)));
278         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
279         Ветка препроцессора — #else
280           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
281           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
281           Фрагмент с неоднозначным синтаксисом — i++)
282           Записывает в r_.values[i] значение simde_vrshld_s64(a_.values[i], b_.values[i])
286     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100820"></a>

## simde_vrshl_u8

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vrshl_u8(const simde_uint8x8_t a,const simde_int8x8_t b)
```

AST с фрагментами · строки 296–339

```
297 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
298   Возвращает vrshl_u8(a, b)
299   Ветка препроцессора — #else
300     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
303     Объявляет — simde_int8x8_private b_ = simde_int8x8_to_private(b);
305     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
306       Объявляет — const __m128i zero = _mm_setzero_si128();
307       Объявляет — const __m128i ff = _mm_cmpeq_epi16(zero, zero);
308       Объявляет — __m128i a128 = _mm_cvtepu8_epi16(_mm_movpi64_epi64(a_.m64));
309       Объявляет — __m128i b128 = _mm_cvtepi8_epi16(_mm_movpi64_epi64(b_.m64));
310       Объявляет — __m128i a128_shr = _mm_srlv_epi16(a128, _mm_xor_si128(b128, ff));
311       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi16(a128, b128), _mm_srli_epi16(_mm_sub_epi16(a128_shr, ff), 1), _mm_cmpgt_epi16(zero, b128));
314       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_cvtepi16_epi8(r128))
315       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
316         Объявляет — const __m256i zero = _mm256_setzero_si256();
317         Объявляет — const __m256i ff = _mm256_cmpeq_epi32(zero, zero);
318         Объявляет — __m256i a256 = _mm256_cvtepu8_epi32(_mm_movpi64_epi64(a_.m64));
319         Объявляет — __m256i b256 = _mm256_cvtepi8_epi32(_mm_movpi64_epi64(b_.m64));
320         Объявляет — __m256i a256_shr = _mm256_srlv_epi32(a256, _mm256_xor_si256(b256, ff));
321         Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srli_epi32(_mm256_sub_epi32(a256_shr, ff), 1), _mm256_cmpgt_epi32(zero, b256));
324         Записывает в r256 значение _mm256_shuffle_epi8(r256, _mm256_set1_epi32(0x0C080400))
325         Записывает в r_.m64 значение _mm_set_pi32(simde_mm256_extract_epi32(r256, 4), simde_mm256_extract_epi32(r256, 0))
326         Ветка препроцессора — #else
327           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
328           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
328           Фрагмент с неоднозначным синтаксисом — i++)
329           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, (b_.values[i] >= 8) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (b_.values[i] >= -8) ? (((b_.values[i] == -8) ? 0 : (a_.values[i] >> -b_.values[i])) + ((a_.values[i] >> (-b_.values[i] - 1)) & 1)) : 0)
337     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100821"></a>

## simde_vrshl_u16

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vrshl_u16(const simde_uint16x4_t a,const simde_int16x4_t b)
```

AST с фрагментами · строки 347–381

```
348 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
349   Возвращает vrshl_u16(a, b)
350   Ветка препроцессора — #else
351     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
354     Объявляет — simde_int16x4_private b_ = simde_int16x4_to_private(b);
356     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
357       Объявляет — const __m128i zero = _mm_setzero_si128();
358       Объявляет — const __m128i ff = _mm_cmpeq_epi32(zero, zero);
359       Объявляет — __m128i a128 = _mm_cvtepu16_epi32(_mm_movpi64_epi64(a_.m64));
360       Объявляет — __m128i b128 = _mm_cvtepi16_epi32(_mm_movpi64_epi64(b_.m64));
361       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
362       Объявляет — __m128i a128_shr = _mm_srlv_epi32(a128, _mm_xor_si128(b128, ff));
363       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srli_epi32(_mm_sub_epi32(a128_shr, ff), 1), _mm_cmpgt_epi32(zero, b128));
366       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_shuffle_epi8(r128, _mm_set1_epi64x(0x0D0C090805040100)))
367       Ветка препроцессора — #else
368         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
369         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
369         Фрагмент с неоднозначным синтаксисом — i++)
370         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
371         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, (b_.values[i] >= 16) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (b_.values[i] >= -16) ? (((b_.values[i] == -16) ? 0 : (a_.values[i] >> -b_.values[i])) + ((a_.values[i] >> (-b_.values[i] - 1)) & 1)) : 0)
379     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100822"></a>

## simde_vrshl_u32

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 389 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vrshl_u32(const simde_uint32x2_t a,const simde_int32x2_t b)
```

AST с фрагментами · строки 389–423

```
390 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
391   Возвращает vrshl_u32(a, b)
392   Ветка препроцессора — #else
393     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
396     Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
398     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
399       Объявляет — const __m128i zero = _mm_setzero_si128();
400       Объявляет — const __m128i ff = _mm_cmpeq_epi32(zero, zero);
401       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
402       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
403       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
404       Объявляет — __m128i a128_shr = _mm_srlv_epi32(a128, _mm_xor_si128(b128, ff));
405       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srli_epi32(_mm_sub_epi32(a128_shr, ff), 1), _mm_cmpgt_epi32(zero, b128));
408       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
409       Ветка препроцессора — #else
410         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
411         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
411         Фрагмент с неоднозначным синтаксисом — i++)
412         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
413         Записывает в r_.values[i] значение (b_.values[i] >= 32) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (b_.values[i] >= -32) ? (((b_.values[i] == -32) ? 0 : (a_.values[i] >> -b_.values[i])) + ((a_.values[i] >> (-b_.values[i] - 1)) & 1)) : 0
421     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100823"></a>

## simde_vrshl_u64

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 431 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vrshl_u64(const simde_uint64x1_t a,const simde_int64x1_t b)
```

AST с фрагментами · строки 431–470

```
432 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
433   Возвращает vrshl_u64(a, b)
434   Ветка препроцессора — #else
435     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a);
438     Объявляет — simde_int64x1_private b_ = simde_int64x1_to_private(b);
440     Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
441       Объявляет — const __m128i zero = _mm_setzero_si128();
442       Объявляет — const __m128i ff = _mm_cmpeq_epi64(zero, zero);
443       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
444       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
445       Записывает в b128 значение _mm_srai_epi64(_mm_slli_epi64(b128, 56), 56)
446       Объявляет — __m128i a128_shr = _mm_srlv_epi64(a128, _mm_xor_si128(b128, ff));
447       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b128), _mm_srli_epi64(_mm_sub_epi64(a128_shr, ff), 1), _mm_cmpgt_epi64(zero, b128));
450       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
451       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
452         Объявляет — const __m128i ones = _mm_set1_epi64x(1);
453         Объявляет — const __m128i a128 = _mm_movpi64_epi64(a_.m64);
454         Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
455         Объявляет — __m128i b128_abs = _mm_and_si128(_mm_abs_epi8(b128), _mm_set1_epi64x(0xFF));
456         Объявляет — __m128i a128_shr = _mm_srlv_epi64(a128, _mm_sub_epi64(b128_abs, ones));
457         Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b128_abs), _mm_srli_epi64(_mm_add_epi64(a128_shr, ones), 1), _mm_cmpgt_epi64(_mm_setzero_si128(), _mm_slli_epi64(b128, 56)));
460         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
461         Ветка препроцессора — #else
462           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
463           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
463           Фрагмент с неоднозначным синтаксисом — i++)
464           Записывает в r_.values[i] значение simde_vrshld_u64(a_.values[i], b_.values[i])
468     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100824"></a>

## simde_vrshlq_s8

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 478 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vrshlq_s8(const simde_int8x16_t a,const simde_int8x16_t b)
```

AST с фрагментами · строки 478–522

```
479 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
480   Возвращает vrshlq_s8(a, b)
481   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
482     Вложенное определение — const SIMDE_POWER_ALTIVEC_VECTOR( signed char) zero = vec_splats(HEDLEY_STATIC_CAST( signed char, 0));
520 Возвращает simde_int8x16_from_private(r_)
521 Операция — #endif
```

<a id="sym-2100825"></a>

## simde_vrshlq_s16

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 530 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vrshlq_s16(const simde_int16x8_t a,const simde_int16x8_t b)
```

AST с фрагментами · строки 530–589

```
531 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
532   Возвращает vrshlq_s16(a, b)
533   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
534   Фрагмент с неоднозначным синтаксисом — const SIMDE_POWER_ALTIVEC_VECTOR( signed short) zero = vec_splats(HEDLEY_STATIC_CAST( signed short, 0)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) ones = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 1)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) shift = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 16 - 8)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) max = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 16)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) ff = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0xFF)); SIMDE_POWER_ALTIVEC_VECTOR(signed short) a_shr; SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) b_abs; b_abs = vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), ff); a_shr = vec_sra(a, vec_sub(b_abs, ones)); return vec_and(vec_sel(vec_sl(a, b_abs), vec_add(vec_sra(a_shr, ones), vec_and(a_shr, HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed short), ones))), vec_cmplt(vec_sl(b, shift), zero)), vec_cmplt(b_abs, max)); #else simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b); #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) const __m128i zero = _mm_setzero_si128(); const __m128i ff = _mm_cmpeq_epi16(zero, zero); __m128i B = _mm_srai_epi16(_mm_slli_epi16(b_.m128i, 8), 8); __m128i a_shr = _mm_srav_epi16(a_.m128i, _mm_xor_si128(B, ff)); r_.m128i = _mm_blendv_epi8(_mm_sllv_epi16(a_.m128i, B), _mm_srai_epi16(_mm_sub_epi16(a_shr, ff), 1), _mm_cmpgt_epi16(zero, B)); #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_ARCH_AMD64) const __m256i zero = _mm256_setzero_si256(); const __m256i ff = _mm256_cmpeq_epi32(zero, zero); __m256i a256 = _mm256_cvtepi16_epi32(a_.m128i); __m256i b256 = _mm256_cvtepi16_epi32(b_.m128i); b256 = _mm256_srai_epi32(_mm256_slli_epi32(b256, 24), 24); __m256i a256_shr = _mm256_srav_epi32(a256, _mm256_xor_si256(b256, ff)); __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srai_epi32(_mm256_sub_epi32(a256_shr, ff), 1), _mm256_cmpgt_epi32(zero, b256)); r256 = _mm256_shuffle_epi8(r256, _mm256_set1_epi64x(0x0D0C090805040100)); r_.m128i = _mm_set_epi64x(simde_mm256_extract_epi64(r256, 2), simde_mm256_extract_epi64(r256, 0)); #else SIMDE_VECTORIZE for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++) { b_.values[i] = HEDLEY_STATIC_CAST(int8_t, b_.values[i]); r_.values[i] = HEDLEY_STATIC_CAST(int16_t, (simde_math_abs(b_.values[i]) >= 16) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : ((a_.values[i] + (1 << (-b_.values[i] - 1))) >> -b_.values[i])); } #endif return simde_int16x8_from_private(r_);
```

<a id="sym-2100826"></a>

## simde_vrshlq_s32

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 597 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vrshlq_s32(const simde_int32x4_t a,const simde_int32x4_t b)
```

AST с фрагментами · строки 597–644

```
598 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
599   Возвращает vrshlq_s32(a, b)
600   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
601   Фрагмент с неоднозначным синтаксисом — const SIMDE_POWER_ALTIVEC_VECTOR( signed int) zero = vec_splats(HEDLEY_STATIC_CAST( signed int, 0)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) ones = vec_splats(HEDLEY_STATIC_CAST(unsigned int, 1)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) shift = vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32 - 8)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) max = vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) ff = vec_splats(HEDLEY_STATIC_CAST(unsigned int, 0xFF)); SIMDE_POWER_ALTIVEC_VECTOR(signed int) a_shr; SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) b_abs; b_abs = vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), ff); a_shr = vec_sra(a, vec_sub(b_abs, ones)); return vec_and(vec_sel(vec_sl(a, b_abs), vec_add(vec_sra(a_shr, ones), vec_and(a_shr, HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), ones))), vec_cmplt(vec_sl(b, shift), zero)), vec_cmplt(b_abs, max)); #else simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b); #if defined(SIMDE_X86_AVX2_NATIVE) const __m128i zero = _mm_setzero_si128(); const __m128i ff = _mm_cmpeq_epi32(zero, zero); __m128i B = _mm_srai_epi32(_mm_slli_epi32(b_.m128i, 24), 24); __m128i a_shr = _mm_srav_epi32(a_.m128i, _mm_xor_si128(B, ff)); r_.m128i = _mm_blendv_epi8(_mm_sllv_epi32(a_.m128i, B), _mm_srai_epi32(_mm_sub_epi32(a_shr, ff), 1), _mm_cmpgt_epi32(zero, B)); #else SIMDE_VECTORIZE for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++) { b_.values[i] = HEDLEY_STATIC_CAST(int8_t, b_.values[i]); r_.values[i] = HEDLEY_STATIC_CAST(int32_t, (simde_math_abs(b_.values[i]) >= 32) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : ((a_.values[i] + (1 << (-b_.values[i] - 1))) >> -b_.values[i])); } #endif return simde_int32x4_from_private(r_);
```

<a id="sym-2100827"></a>

## simde_vrshlq_s64

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 652 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vrshlq_s64(const simde_int64x2_t a,const simde_int64x2_t b)
```

AST с фрагментами · строки 652–710

```
653 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
654   Возвращает vrshlq_s64(a, b)
655   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
656     Вложенное определение — const SIMDE_POWER_ALTIVEC_VECTOR( signed long long) zero = vec_splats(HEDLEY_STATIC_CAST( signed long long, 0));
708 Возвращает simde_int64x2_from_private(r_)
709 Операция — #endif
```

<a id="sym-2100828"></a>

## simde_vrshlq_u8

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 718 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vrshlq_u8(const simde_uint8x16_t a,const simde_int8x16_t b)
```

AST с фрагментами · строки 718–762

```
719 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
720   Возвращает vrshlq_u8(a, b)
721   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
722     Вложенное определение — const SIMDE_POWER_ALTIVEC_VECTOR( signed char) zero = vec_splats(HEDLEY_STATIC_CAST( signed char, 0));
760 Возвращает simde_uint8x16_from_private(r_)
761 Операция — #endif
```

<a id="sym-2100829"></a>

## simde_vrshlq_u16

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 770 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vrshlq_u16(const simde_uint16x8_t a,const simde_int16x8_t b)
```

AST с фрагментами · строки 770–829

```
771 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
772   Возвращает vrshlq_u16(a, b)
773   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
774   Фрагмент с неоднозначным синтаксисом — const SIMDE_POWER_ALTIVEC_VECTOR( signed short) zero = vec_splats(HEDLEY_STATIC_CAST( signed short, 0)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) ones = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 1)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) shift = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 16 - 8)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) max = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 16)); const SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) ff = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0xFF)); SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) b_abs, b_abs_dec, a_shr; b_abs = vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), ff); b_abs_dec = vec_sub(b_abs, ones); a_shr = vec_and(vec_sr(a, b_abs_dec), vec_cmplt(b_abs_dec, max)); return vec_sel(vec_and(vec_sl(a, b_abs), vec_cmplt(b_abs, max)), vec_sr(vec_add(a_shr, ones), ones), vec_cmplt(vec_sl(b, shift), zero)); #else simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a); simde_int16x8_private b_ = simde_int16x8_to_private(b); #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) const __m128i zero = _mm_setzero_si128(); const __m128i ff = _mm_cmpeq_epi16(zero, zero); __m128i B = _mm_srai_epi16(_mm_slli_epi16(b_.m128i, 8), 8); __m128i a_shr = _mm_srlv_epi16(a_.m128i, _mm_xor_si128(B, ff)); r_.m128i = _mm_blendv_epi8(_mm_sllv_epi16(a_.m128i, B), _mm_srli_epi16(_mm_sub_epi16(a_shr, ff), 1), _mm_cmpgt_epi16(zero, B)); #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_ARCH_AMD64) const __m256i zero = _mm256_setzero_si256(); const __m256i ff = _mm256_cmpeq_epi32(zero, zero); __m256i a256 = _mm256_cvtepu16_epi32(a_.m128i); __m256i b256 = _mm256_cvtepi16_epi32(b_.m128i); b256 = _mm256_srai_epi32(_mm256_slli_epi32(b256, 24), 24); __m256i a256_shr = _mm256_srlv_epi32(a256, _mm256_xor_si256(b256, ff)); __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srli_epi32(_mm256_sub_epi32(a256_shr, ff), 1), _mm256_cmpgt_epi32(zero, b256)); r256 = _mm256_shuffle_epi8(r256, _mm256_set1_epi64x(0x0D0C090805040100)); r_.m128i = _mm_set_epi64x(simde_mm256_extract_epi64(r256, 2), simde_mm256_extract_epi64(r256, 0)); #else SIMDE_VECTORIZE for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++) { b_.values[i] = HEDLEY_STATIC_CAST(int8_t, b_.values[i]); r_.values[i] = HEDLEY_STATIC_CAST(uint16_t, (b_.values[i] >= 16) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (b_.values[i] >= -16) ? (((b_.values[i] == -16) ? 0 : (a_.values[i] >> -b_.values[i])) + ((a_.values[i] >> (-b_.values[i] - 1)) & 1)) : 0); } #endif return simde_uint16x8_from_private(r_);
```

<a id="sym-2100830"></a>

## simde_vrshlq_u32

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 837 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vrshlq_u32(const simde_uint32x4_t a,const simde_int32x4_t b)
```

Текст тела в диапазоне Ctags · строки 837–884

```
838 Директива препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
839 Возвращает — return vrshlq_u32(a, b);
840 Директива препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
841 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(  signed int) zero  = vec_splats(HEDLEY_STATIC_CAST(  signed int,      0));
842 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) ones  = vec_splats(HEDLEY_STATIC_CAST(unsigned int,      1));
843 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) shift = vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32 - 8));
844 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) max   = vec_splats(HEDLEY_STATIC_CAST(unsigned int,     32));
845 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) ff    = vec_splats(HEDLEY_STATIC_CAST(unsigned int,   0xFF));
846 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) b_abs, b_abs_dec, a_shr;
848 Строка реализации — b_abs = vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int),
849 Строка реализации — vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))),
850 Строка реализации — ff);
851 Строка реализации — b_abs_dec = vec_sub(b_abs, ones);
852 Строка реализации — a_shr = vec_and(vec_sr(a, b_abs_dec), vec_cmplt(b_abs_dec, max));
853 Возвращает — return vec_sel(vec_and(vec_sl(a, b_abs), vec_cmplt(b_abs, max)),
854 Строка реализации — vec_sr(vec_add(a_shr, ones), ones),
855 Строка реализации — vec_cmplt(vec_sl(b, shift), zero));
856 Директива препроцессора — #else
857 Строка реализации — simde_uint32x4_private
858 Строка реализации — r_,
859 Строка реализации — a_ = simde_uint32x4_to_private(a);
860 Строка реализации — simde_int32x4_private b_ = simde_int32x4_to_private(b);
862 Директива препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
863 Строка реализации — const __m128i zero = _mm_setzero_si128();
864 Строка реализации — const __m128i ff   = _mm_cmpeq_epi32(zero, zero);
865 Строка реализации — __m128i B = _mm_srai_epi32(_mm_slli_epi32(b_.m128i, 24), 24);
866 Строка реализации — __m128i a_shr = _mm_srlv_epi32(a_.m128i, _mm_xor_si128(B, ff));
867 Строка реализации — r_.m128i = _mm_blendv_epi8(_mm_sllv_epi32(a_.m128i, B),
868 Строка реализации — _mm_srli_epi32(_mm_sub_epi32(a_shr, ff), 1),
869 Строка реализации — _mm_cmpgt_epi32(zero, B));
870 Директива препроцессора — #else
871 Строка реализации — SIMDE_VECTORIZE
872 Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++) {
873 Строка реализации — b_.values[i] = HEDLEY_STATIC_CAST(int8_t, b_.values[i]);
874 Строка реализации — r_.values[i] =
875 Строка реализации — (b_.values[i] >=  32) ? 0 :
876 Строка реализации — (b_.values[i] >=   0) ? (a_.values[i] << b_.values[i]) :
877 Строка реализации — (b_.values[i] >= -32) ? (((b_.values[i] == -32) ? 0 : (a_.values[i] >> -b_.values[i])) + ((a_.values[i] >> (-b_.values[i] - 1)) & 1)) :
878 Строка реализации — 0;
880 Директива препроцессора — #endif
882 Возвращает — return simde_uint32x4_from_private(r_);
883 Директива препроцессора — #endif
```

<a id="sym-2100831"></a>

## simde_vrshlq_u64

Source/ThirdParty/simde/include/simde/arm/neon/rshl.h, строка 892 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vrshlq_u64(const simde_uint64x2_t a,const simde_int64x2_t b)
```

AST с фрагментами · строки 892–946

```
893 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
894   Возвращает vrshlq_u64(a, b)
895   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
896     Вложенное определение — const SIMDE_POWER_ALTIVEC_VECTOR( signed long long) zero = vec_splats(HEDLEY_STATIC_CAST( signed long long, 0));
944 Возвращает simde_uint64x2_from_private(r_)
945 Операция — #endif
```

<a id="sym-2100832"></a>

## simde_x_vrshrs_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 46 · function

```
simde_x_vrshrs_n_s32(int32_t a,const int n)
```

Границы Ctags с фрагментами · строки 46–49

```
48 Возвращает (a >> ((n == 32) ? 31 : n)) + ((a & HEDLEY_STATIC_CAST(int32_t, UINT32_C(1) << (n - 1))) != 0)
```

<a id="sym-2100833"></a>

## simde_x_vrshrs_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_x_vrshrs_n_u32(uint32_t a,const int n)
```

Границы Ctags · строки 53–56

```
55 Возвращает ((n == 32) ? 0 : (a >> n)) + ((a & (UINT32_C(1) << (n - 1))) != 0)
```

<a id="sym-2100834"></a>

## simde_vrshrd_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vrshrd_n_s64(int64_t a,const int n)
```

Границы Ctags с фрагментами · строки 60–63

```
62 Возвращает (a >> ((n == 64) ? 63 : n)) + ((a & HEDLEY_STATIC_CAST(int64_t, UINT64_C(1) << (n - 1))) != 0)
```

<a id="sym-2100835"></a>

## simde_vrshrd_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vrshrd_n_u64(uint64_t a,const int n)
```

Границы Ctags · строки 74–77

```
76 Возвращает ((n == 64) ? 0 : (a >> n)) + ((a & (UINT64_C(1) << (n - 1))) != 0)
```

<a id="sym-2100836"></a>

## simde_vrshrq_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vrshrq_n_s8(const simde_int8x16_t a,const int n)
```

Границы Ctags с фрагментами · строки 88–100

```
90 Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
94 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
95 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
95 Фрагмент с неоднозначным синтаксисом — i++)
96 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, (a_.values[i] + (1 << (n - 1))) >> n)
99 Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100837"></a>

## simde_vrshrq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vrshrq_n_s16(const simde_int16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 115–127

```
117 Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
121 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
122 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
122 Фрагмент с неоднозначным синтаксисом — i++)
123 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, (a_.values[i] + (1 << (n - 1))) >> n)
126 Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100838"></a>

## simde_vrshrq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vrshrq_n_s32(const simde_int32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 142–154

```
144 Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
148 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
149 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
149 Фрагмент с неоднозначным синтаксисом — i++)
150 Записывает в r_.values[i] значение (a_.values[i] >> ((n == 32) ? 31 : n)) + ((a_.values[i] & HEDLEY_STATIC_CAST(int32_t, UINT32_C(1) << (n - 1))) != 0)
153 Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100839"></a>

## simde_vrshrq_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 169 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vrshrq_n_s64(const simde_int64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 169–181

```
171 Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a);
175 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
176 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
176 Фрагмент с неоднозначным синтаксисом — i++)
177 Записывает в r_.values[i] значение (a_.values[i] >> ((n == 64) ? 63 : n)) + ((a_.values[i] & HEDLEY_STATIC_CAST(int64_t, UINT64_C(1) << (n - 1))) != 0)
180 Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100840"></a>

## simde_vrshrq_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vrshrq_n_u8(const simde_uint8x16_t a,const int n)
```

Границы Ctags с фрагментами · строки 196–208

```
198 Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
202 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
203 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
203 Фрагмент с неоднозначным синтаксисом — i++)
204 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, (a_.values[i] + (1 << (n - 1))) >> n)
207 Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100841"></a>

## simde_vrshrq_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vrshrq_n_u16(const simde_uint16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 222–234

```
224 Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
228 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
229 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
229 Фрагмент с неоднозначным синтаксисом — i++)
230 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, (a_.values[i] + (1 << (n - 1))) >> n)
233 Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100842"></a>

## simde_vrshrq_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 248 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vrshrq_n_u32(const simde_uint32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 248–260

```
250 Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
254 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
255 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
255 Фрагмент с неоднозначным синтаксисом — i++)
256 Записывает в r_.values[i] значение ((n == 32) ? 0 : (a_.values[i] >> n)) + ((a_.values[i] & (UINT32_C(1) << (n - 1))) != 0)
259 Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100843"></a>

## simde_vrshrq_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 274 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vrshrq_n_u64(const simde_uint64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 274–286

```
276 Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a);
280 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
281 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
281 Фрагмент с неоднозначным синтаксисом — i++)
282 Записывает в r_.values[i] значение ((n == 64) ? 0 : (a_.values[i] >> n)) + ((a_.values[i] & (UINT64_C(1) << (n - 1))) != 0)
285 Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100844"></a>

## simde_vrshr_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 300 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vrshr_n_s8(const simde_int8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 300–312

```
302 Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
306 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
307 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
307 Фрагмент с неоднозначным синтаксисом — i++)
308 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, (a_.values[i] + (1 << (n - 1))) >> n)
311 Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100845"></a>

## simde_vrshr_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vrshr_n_s16(const simde_int16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 327–339

```
329 Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
333 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
334 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
334 Фрагмент с неоднозначным синтаксисом — i++)
335 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, (a_.values[i] + (1 << (n - 1))) >> n)
338 Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100846"></a>

## simde_vrshr_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 354 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vrshr_n_s32(const simde_int32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 354–366

```
356 Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
360 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
361 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
361 Фрагмент с неоднозначным синтаксисом — i++)
362 Записывает в r_.values[i] значение (a_.values[i] >> ((n == 32) ? 31 : n)) + ((a_.values[i] & HEDLEY_STATIC_CAST(int32_t, UINT32_C(1) << (n - 1))) != 0)
365 Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100847"></a>

## simde_vrshr_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 381 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vrshr_n_s64(const simde_int64x1_t a,const int n)
```

Границы Ctags с фрагментами · строки 381–393

```
383 Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a);
387 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
388 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
388 Фрагмент с неоднозначным синтаксисом — i++)
389 Записывает в r_.values[i] значение (a_.values[i] >> ((n == 64) ? 63 : n)) + ((a_.values[i] & HEDLEY_STATIC_CAST(int64_t, UINT64_C(1) << (n - 1))) != 0)
392 Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100848"></a>

## simde_vrshr_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 408 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vrshr_n_u8(const simde_uint8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 408–420

```
410 Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
414 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
415 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
415 Фрагмент с неоднозначным синтаксисом — i++)
416 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, (a_.values[i] + (1 << (n - 1))) >> n)
419 Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100849"></a>

## simde_vrshr_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 434 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vrshr_n_u16(const simde_uint16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 434–446

```
436 Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
440 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
441 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
441 Фрагмент с неоднозначным синтаксисом — i++)
442 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, (a_.values[i] + (1 << (n - 1))) >> n)
445 Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100850"></a>

## simde_vrshr_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 460 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vrshr_n_u32(const simde_uint32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 460–472

```
462 Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
466 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
467 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
467 Фрагмент с неоднозначным синтаксисом — i++)
468 Записывает в r_.values[i] значение ((n == 32) ? 0 : (a_.values[i] >> n)) + ((a_.values[i] & (UINT32_C(1) << (n - 1))) != 0)
471 Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100851"></a>

## simde_vrshr_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/rshr_n.h, строка 486 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vrshr_n_u64(const simde_uint64x1_t a,const int n)
```

Границы Ctags с фрагментами · строки 486–498

```
488 Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a);
492 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
493 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
493 Фрагмент с неоднозначным синтаксисом — i++)
494 Записывает в r_.values[i] значение ((n == 64) ? 0 : (a_.values[i] >> n)) + ((a_.values[i] & (UINT64_C(1) << (n - 1))) != 0)
497 Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100852"></a>

## simde_vrsqrtes_f32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 39 · function

```
simde_vrsqrtes_f32(simde_float32_t a)
```

AST · строки 39–75

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vrsqrtes_f32(a)
42   Ветка препроцессора — #else
43     Ветка препроцессора — #if defined(SIMDE_IEEE754_STORAGE)
46       Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE <= 0
47         Возвращает (INT32_C(0x5F37624F) - (a >> 1))
48         Ветка препроцессора — #else
49           Объявляет — simde_float32 x = a;
50           Объявляет — simde_float32 xhalf = SIMDE_FLOAT32_C(0.5) * x;
51           Объявляет — int32_t ix;
53           Вызывает simde_memcpy(&ix, &x, sizeof(ix))
55           Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE == 1
56             Записывает в ix значение INT32_C(0x5F375A82) - (ix >> 1)
57             Ветка препроцессора — #else
58               Записывает в ix значение INT32_C(0x5F37599E) - (ix >> 1)
61           Вызывает simde_memcpy(&x, &ix, sizeof(x))
63           Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE >= 2
64             Записывает в x значение x * (SIMDE_FLOAT32_C(1.5008909) - xhalf * x * x)
66           Записывает в x значение x * (SIMDE_FLOAT32_C(1.5008909) - xhalf * x * x)
67           Возвращает x
69       Ветка препроцессора — #elif defined(simde_math_sqrtf)
70         Возвращает 1.0f / simde_math_sqrtf(a)
71         Ветка препроцессора — #else
72           Вызывает HEDLEY_UNREACHABLE()
```

<a id="sym-2100853"></a>

## simde_vrsqrted_f64

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vrsqrted_f64(simde_float64_t a)
```

AST · строки 83–105

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
85   Возвращает vrsqrted_f64(a)
86   Ветка препроцессора — #else
87     Ветка препроцессора — #if defined(SIMDE_IEEE754_STORAGE)
89       Объявляет — simde_float64_t x = a;
90       Объявляет — simde_float64_t xhalf = SIMDE_FLOAT64_C(0.5) * x;
91       Объявляет — int64_t ix;
93       Вызывает simde_memcpy(&ix, &x, sizeof(ix))
94       Записывает в ix значение INT64_C(0x5FE6ED2102DCBFDA) - (ix >> 1)
95       Вызывает simde_memcpy(&x, &ix, sizeof(x))
96       Записывает в x значение x * (SIMDE_FLOAT64_C(1.50087895511633457) - xhalf * x * x)
97       Записывает в x значение x * (SIMDE_FLOAT64_C(1.50000057967625766) - xhalf * x * x)
98       Возвращает x
99       Ветка препроцессора — #elif defined(simde_math_sqrtf)
100         Возвращает SIMDE_FLOAT64_C(1.0) / simde_math_sqrt(a_.values[i])
101         Ветка препроцессора — #else
102           Вызывает HEDLEY_UNREACHABLE()
```

<a id="sym-2100854"></a>

## simde_vrsqrte_u32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vrsqrte_u32(simde_uint32x2_t a)
```

AST · строки 113–141

```
114 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
115   Возвращает vrsqrte_u32(a)
116   Ветка препроцессора — #else
117     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), r_;
121     Цикл — for(size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[i])) ; i++)
122       Если (a_.values[i] < 0x3FFFFFFF)
123         Записывает в r_.values[i] значение UINT32_MAX
124       Иначе
125         Объявляет — uint32_t a_temp = (a_.values[i] >> 23) & 511;
126         Если (a_temp < 256)
127           Записывает в a_temp значение a_temp * 2 + 1
128         Иначе
129           Записывает в a_temp значение (a_temp >> 1) << 1
130           Записывает в a_temp значение (a_temp + 1) * 2
132         Объявляет — uint32_t b = 512;
133         Цикл с условием — while((a_temp * (b + 1) * (b + 1)) < (1 << 28))
134           Записывает в b значение b + 1
135         Записывает в r_.values[i] значение (b + 1) / 2
136         Записывает в r_.values[i] значение r_.values[i] << 23
139     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100855"></a>

## simde_vrsqrte_f32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 149 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vrsqrte_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 149–198

```
150 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
151   Возвращает vrsqrte_f32(a)
152   Ветка препроцессора — #else
153     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
157     Ветка препроцессора — #if defined(SIMDE_IEEE754_STORAGE)
160       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
161       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
161       Фрагмент с неоднозначным синтаксисом — i++)
162       Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE <= 0
163         Записывает в r_.i32[i] значение INT32_C(0x5F37624F) - (a_.i32[i] >> 1)
164         Ветка препроцессора — #else
165           Объявляет — simde_float32 x = a_.values[i];
166           Объявляет — simde_float32 xhalf = SIMDE_FLOAT32_C(0.5) * x;
167           Объявляет — int32_t ix;
169           Вызывает simde_memcpy(&ix, &x, sizeof(ix))
171           Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE == 1
172             Записывает в ix значение INT32_C(0x5F375A82) - (ix >> 1)
173             Ветка препроцессора — #else
174               Записывает в ix значение INT32_C(0x5F37599E) - (ix >> 1)
177           Вызывает simde_memcpy(&x, &ix, sizeof(x))
179           Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE >= 2
180             Записывает в x значение x * (SIMDE_FLOAT32_C(1.5008909) - xhalf * x * x)
182           Записывает в x значение x * (SIMDE_FLOAT32_C(1.5008909) - xhalf * x * x)
184           Записывает в r_.values[i] значение x
187       Ветка препроцессора — #elif defined(simde_math_sqrtf)
188         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
189         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
189         Фрагмент с неоднозначным синтаксисом — i++)
190         Записывает в r_.f32[i] значение 1.0f / simde_math_sqrtf(a_.f32[i])
192         Ветка препроцессора — #else
193           Вызывает HEDLEY_UNREACHABLE()
196     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2100856"></a>

## simde_vrsqrte_f64

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrsqrte_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 206–240

```
207 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
208   Возвращает vrsqrte_f64(a)
209   Ветка препроцессора — #else
210     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
214     Ветка препроцессора — #if defined(SIMDE_IEEE754_STORAGE)
216       Объявляет — SIMDE_VECTORIZE for(size_t i = 0 ;
217       Операция — i < (sizeof(r_.values)/sizeof(r_.values[0]))
217       Фрагмент с неоднозначным синтаксисом — i++)
218       Объявляет — simde_float64_t x = a_.values[i];
219       Объявляет — simde_float64_t xhalf = SIMDE_FLOAT64_C(0.5) * x;
220       Объявляет — int64_t ix;
222       Вызывает simde_memcpy(&ix, &x, sizeof(ix))
223       Записывает в ix значение INT64_C(0x5FE6ED2102DCBFDA) - (ix >> 1)
224       Вызывает simde_memcpy(&x, &ix, sizeof(x))
225       Записывает в x значение x * (SIMDE_FLOAT64_C(1.50087895511633457) - xhalf * x * x)
226       Записывает в x значение x * (SIMDE_FLOAT64_C(1.50000057967625766) - xhalf * x * x)
227       Записывает в r_.values[i] значение x
229       Ветка препроцессора — #elif defined(simde_math_sqrtf)
230         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
231         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
231         Фрагмент с неоднозначным синтаксисом — i++)
232         Записывает в r_.values[i] значение SIMDE_FLOAT64_C(1.0) / simde_math_sqrt(a_.values[i])
234         Ветка препроцессора — #else
235           Вызывает HEDLEY_UNREACHABLE()
238     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2100857"></a>

## simde_vrsqrteq_u32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 248 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vrsqrteq_u32(simde_uint32x4_t a)
```

AST · строки 248–276

```
249 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
250   Возвращает vrsqrteq_u32(a)
251   Ветка препроцессора — #else
252     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a), r_;
256     Цикл — for(size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[i])) ; i++)
257       Если (a_.values[i] < 0x3FFFFFFF)
258         Записывает в r_.values[i] значение UINT32_MAX
259       Иначе
260         Объявляет — uint32_t a_temp = (a_.values[i] >> 23) & 511;
261         Если (a_temp < 256)
262           Записывает в a_temp значение a_temp * 2 + 1
263         Иначе
264           Записывает в a_temp значение (a_temp >> 1) << 1
265           Записывает в a_temp значение (a_temp + 1) * 2
267         Объявляет — uint32_t b = 512;
268         Цикл с условием — while((a_temp * (b + 1) * (b + 1)) < (1 << 28))
269           Записывает в b значение b + 1
270         Записывает в r_.values[i] значение (b + 1) / 2
271         Записывает в r_.values[i] значение r_.values[i] << 23
274     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100858"></a>

## simde_vrsqrteq_f32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrsqrteq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 284–337

```
285 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
286   Возвращает vrsqrteq_f32(a)
287   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
288     Возвращает vec_rsqrte(a)
289     Ветка препроцессора — #else
290       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
294       Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
295         Записывает в r_.m128 значение _mm_rsqrt_ps(a_.m128)
296         Ветка препроцессора — #elif defined(SIMDE_IEEE754_STORAGE)
299           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
300           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
300           Фрагмент с неоднозначным синтаксисом — i++)
301           Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE <= 0
302             Записывает в r_.i32[i] значение INT32_C(0x5F37624F) - (a_.i32[i] >> 1)
303             Ветка препроцессора — #else
304               Объявляет — simde_float32 x = a_.values[i];
305               Объявляет — simde_float32 xhalf = SIMDE_FLOAT32_C(0.5) * x;
306               Объявляет — int32_t ix;
308               Вызывает simde_memcpy(&ix, &x, sizeof(ix))
310               Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE == 1
311                 Записывает в ix значение INT32_C(0x5F375A82) - (ix >> 1)
312                 Ветка препроцессора — #else
313                   Записывает в ix значение INT32_C(0x5F37599E) - (ix >> 1)
316               Вызывает simde_memcpy(&x, &ix, sizeof(x))
318               Ветка препроцессора — #if SIMDE_ACCURACY_PREFERENCE >= 2
319                 Записывает в x значение x * (SIMDE_FLOAT32_C(1.5008909) - xhalf * x * x)
321               Записывает в x значение x * (SIMDE_FLOAT32_C(1.5008909) - xhalf * x * x)
323               Записывает в r_.values[i] значение x
326           Ветка препроцессора — #elif defined(simde_math_sqrtf)
327             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
328             Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
328             Фрагмент с неоднозначным синтаксисом — i++)
329             Записывает в r_.f32[i] значение 1.0f / simde_math_sqrtf(a_.f32[i])
331             Ветка препроцессора — #else
332               Вызывает HEDLEY_UNREACHABLE()
335       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2100859"></a>

## simde_vrsqrteq_f64

Source/ThirdParty/simde/include/simde/arm/neon/rsqrte.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrsqrteq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 345–379

```
346 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
347   Возвращает vrsqrteq_f64(a)
348   Ветка препроцессора — #else
349     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
353     Ветка препроцессора — #if defined(SIMDE_IEEE754_STORAGE)
355       Объявляет — SIMDE_VECTORIZE for(size_t i = 0 ;
356       Операция — i < (sizeof(r_.values)/sizeof(r_.values[0]))
356       Фрагмент с неоднозначным синтаксисом — i++)
357       Объявляет — simde_float64_t x = a_.values[i];
358       Объявляет — simde_float64_t xhalf = SIMDE_FLOAT64_C(0.5) * x;
359       Объявляет — int64_t ix;
361       Вызывает simde_memcpy(&ix, &x, sizeof(ix))
362       Записывает в ix значение INT64_C(0x5FE6ED2102DCBFDA) - (ix >> 1)
363       Вызывает simde_memcpy(&x, &ix, sizeof(x))
364       Записывает в x значение x * (SIMDE_FLOAT64_C(1.50087895511633457) - xhalf * x * x)
365       Записывает в x значение x * (SIMDE_FLOAT64_C(1.50000057967625766) - xhalf * x * x)
366       Записывает в r_.values[i] значение x
368       Ветка препроцессора — #elif defined(simde_math_sqrtf)
369         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
370         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
370         Фрагмент с неоднозначным синтаксисом — i++)
371         Записывает в r_.values[i] значение SIMDE_FLOAT64_C(1.0) / simde_math_sqrt(a_.values[i])
373         Ветка препроцессора — #else
374           Вызывает HEDLEY_UNREACHABLE()
377     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2100860"></a>

## simde_vrsqrtss_f32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrts.h, строка 42 · function

```
simde_vrsqrtss_f32(simde_float32_t a,simde_float32_t b)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
44   Возвращает vrsqrtss_f32(a, b)
45   Ветка препроцессора — #else
46     Возвращает SIMDE_FLOAT32_C(0.5) * (SIMDE_FLOAT32_C(3.0) - (a * b))
```

<a id="sym-2100861"></a>

## simde_vrsqrtsd_f64

Source/ThirdParty/simde/include/simde/arm/neon/rsqrts.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vrsqrtsd_f64(simde_float64_t a,simde_float64_t b)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
58   Возвращает vrsqrtsd_f64(a, b)
59   Ветка препроцессора — #else
60     Возвращает SIMDE_FLOAT64_C(0.5) * (SIMDE_FLOAT64_C(3.0) - (a * b))
```

<a id="sym-2100862"></a>

## simde_vrsqrts_f32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrts.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vrsqrts_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 70–83

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vrsqrts_f32(a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_vmul_n_f32( simde_vmls_f32( simde_vdup_n_f32(SIMDE_FLOAT32_C(3.0)), a, b), SIMDE_FLOAT32_C(0.5) )
```

<a id="sym-2100863"></a>

## simde_vrsqrts_f64

Source/ThirdParty/simde/include/simde/arm/neon/rsqrts.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vrsqrts_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST · строки 91–104

```
92 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
93   Возвращает vrsqrts_f64(a, b)
94   Ветка препроцессора — #else
95     Возвращает simde_vmul_n_f64( simde_vmls_f64( simde_vdup_n_f64(SIMDE_FLOAT64_C(3.0)), a, b), SIMDE_FLOAT64_C(0.5) )
```

<a id="sym-2100864"></a>

## simde_vrsqrtsq_f32

Source/ThirdParty/simde/include/simde/arm/neon/rsqrts.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vrsqrtsq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 112–125

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vrsqrtsq_f32(a, b)
115   Ветка препроцессора — #else
116     Возвращает simde_vmulq_n_f32( simde_vmlsq_f32( simde_vdupq_n_f32(SIMDE_FLOAT32_C(3.0)), a, b), SIMDE_FLOAT32_C(0.5) )
```

<a id="sym-2100865"></a>

## simde_vrsqrtsq_f64

Source/ThirdParty/simde/include/simde/arm/neon/rsqrts.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vrsqrtsq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 133–146

```
134 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
135   Возвращает vrsqrtsq_f64(a, b)
136   Ветка препроцессора — #else
137     Возвращает simde_vmulq_n_f64( simde_vmlsq_f64( simde_vdupq_n_f64(SIMDE_FLOAT64_C(3.0)), a, b), SIMDE_FLOAT64_C(0.5) )
```

<a id="sym-2100866"></a>

## simde_vset_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 38 · function

```
simde_vset_lane_f32(simde_float32_t a,simde_float32x2_t v,const int lane)
```

Границы Ctags · строки 38–49

```
40 Объявляет — simde_float32x2_t r;
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Вызывает SIMDE_CONSTIFY_2_(vset_lane_f32, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private v_ = simde_float32x2_to_private(v);
45     Записывает в v_.values[lane] значение a
46     Записывает в r значение simde_float32x2_from_private(v_)
48 Возвращает r
```

<a id="sym-2100867"></a>

## simde_vset_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vset_lane_f64(simde_float64_t a,simde_float64x1_t v,const int lane)
```

Границы Ctags · строки 57–69

```
59 Объявляет — simde_float64x1_t r;
60 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
61   Операция — (void) lane
62   Записывает в r значение vset_lane_f64(a, v, 0)
63   Ветка препроцессора — #else
64     Объявляет — simde_float64x1_private v_ = simde_float64x1_to_private(v);
65     Записывает в v_.values[lane] значение a
66     Записывает в r значение simde_float64x1_from_private(v_)
68 Возвращает r
```

<a id="sym-2100868"></a>

## simde_vset_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vset_lane_s8(int8_t a,simde_int8x8_t v,const int lane)
```

Границы Ctags · строки 77–88

```
79 Объявляет — simde_int8x8_t r;
80 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
81   Вызывает SIMDE_CONSTIFY_8_(vset_lane_s8, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
82   Ветка препроцессора — #else
83     Объявляет — simde_int8x8_private v_ = simde_int8x8_to_private(v);
84     Записывает в v_.values[lane] значение a
85     Записывает в r значение simde_int8x8_from_private(v_)
87 Возвращает r
```

<a id="sym-2100869"></a>

## simde_vset_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vset_lane_s16(int16_t a,simde_int16x4_t v,const int lane)
```

Границы Ctags · строки 96–107

```
98 Объявляет — simde_int16x4_t r;
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Вызывает SIMDE_CONSTIFY_4_(vset_lane_s16, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
101   Ветка препроцессора — #else
102     Объявляет — simde_int16x4_private v_ = simde_int16x4_to_private(v);
103     Записывает в v_.values[lane] значение a
104     Записывает в r значение simde_int16x4_from_private(v_)
106 Возвращает r
```

<a id="sym-2100870"></a>

## simde_vset_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vset_lane_s32(int32_t a,simde_int32x2_t v,const int lane)
```

Границы Ctags · строки 115–126

```
117 Объявляет — simde_int32x2_t r;
118 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
119   Вызывает SIMDE_CONSTIFY_2_(vset_lane_s32, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
120   Ветка препроцессора — #else
121     Объявляет — simde_int32x2_private v_ = simde_int32x2_to_private(v);
122     Записывает в v_.values[lane] значение a
123     Записывает в r значение simde_int32x2_from_private(v_)
125 Возвращает r
```

<a id="sym-2100871"></a>

## simde_vset_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 134 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vset_lane_s64(int64_t a,simde_int64x1_t v,const int lane)
```

Границы Ctags · строки 134–146

```
136 Объявляет — simde_int64x1_t r;
137 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
138   Операция — (void) lane
139   Записывает в r значение vset_lane_s64(a, v, 0)
140   Ветка препроцессора — #else
141     Объявляет — simde_int64x1_private v_ = simde_int64x1_to_private(v);
142     Записывает в v_.values[lane] значение a
143     Записывает в r значение simde_int64x1_from_private(v_)
145 Возвращает r
```

<a id="sym-2100872"></a>

## simde_vset_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vset_lane_u8(uint8_t a,simde_uint8x8_t v,const int lane)
```

Границы Ctags · строки 154–165

```
156 Объявляет — simde_uint8x8_t r;
157 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
158   Вызывает SIMDE_CONSTIFY_8_(vset_lane_u8, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
159   Ветка препроцессора — #else
160     Объявляет — simde_uint8x8_private v_ = simde_uint8x8_to_private(v);
161     Записывает в v_.values[lane] значение a
162     Записывает в r значение simde_uint8x8_from_private(v_)
164 Возвращает r
```

<a id="sym-2100873"></a>

## simde_vset_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vset_lane_u16(uint16_t a,simde_uint16x4_t v,const int lane)
```

Границы Ctags · строки 173–184

```
175 Объявляет — simde_uint16x4_t r;
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
177   Вызывает SIMDE_CONSTIFY_4_(vset_lane_u16, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
178   Ветка препроцессора — #else
179     Объявляет — simde_uint16x4_private v_ = simde_uint16x4_to_private(v);
180     Записывает в v_.values[lane] значение a
181     Записывает в r значение simde_uint16x4_from_private(v_)
183 Возвращает r
```

<a id="sym-2100874"></a>

## simde_vset_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 192 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vset_lane_u32(uint32_t a,simde_uint32x2_t v,const int lane)
```

Границы Ctags · строки 192–203

```
194 Объявляет — simde_uint32x2_t r;
195 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
196   Вызывает SIMDE_CONSTIFY_2_(vset_lane_u32, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
197   Ветка препроцессора — #else
198     Объявляет — simde_uint32x2_private v_ = simde_uint32x2_to_private(v);
199     Записывает в v_.values[lane] значение a
200     Записывает в r значение simde_uint32x2_from_private(v_)
202 Возвращает r
```

<a id="sym-2100875"></a>

## simde_vset_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 211 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vset_lane_u64(uint64_t a,simde_uint64x1_t v,const int lane)
```

Границы Ctags · строки 211–223

```
213 Объявляет — simde_uint64x1_t r;
214 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
215   Операция — (void) lane
216   Записывает в r значение vset_lane_u64(a, v, 0)
217   Ветка препроцессора — #else
218     Объявляет — simde_uint64x1_private v_ = simde_uint64x1_to_private(v);
219     Записывает в v_.values[lane] значение a
220     Записывает в r значение simde_uint64x1_from_private(v_)
222 Возвращает r
```

<a id="sym-2100876"></a>

## simde_vsetq_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vsetq_lane_f32(simde_float32_t a,simde_float32x4_t v,const int lane)
```

Границы Ctags · строки 231–242

```
233 Объявляет — simde_float32x4_t r;
234 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
235   Вызывает SIMDE_CONSTIFY_4_(vsetq_lane_f32, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
236   Ветка препроцессора — #else
237     Объявляет — simde_float32x4_private v_ = simde_float32x4_to_private(v);
238     Записывает в v_.values[lane] значение a
239     Записывает в r значение simde_float32x4_from_private(v_)
241 Возвращает r
```

<a id="sym-2100877"></a>

## simde_vsetq_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vsetq_lane_f64(simde_float64_t a,simde_float64x2_t v,const int lane)
```

Границы Ctags · строки 250–261

```
252 Объявляет — simde_float64x2_t r;
253 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
254   Вызывает SIMDE_CONSTIFY_2_(vsetq_lane_f64, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
255   Ветка препроцессора — #else
256     Объявляет — simde_float64x2_private v_ = simde_float64x2_to_private(v);
257     Записывает в v_.values[lane] значение a
258     Записывает в r значение simde_float64x2_from_private(v_)
260 Возвращает r
```

<a id="sym-2100878"></a>

## simde_vsetq_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vsetq_lane_s8(int8_t a,simde_int8x16_t v,const int lane)
```

Границы Ctags · строки 269–280

```
271 Объявляет — simde_int8x16_t r;
272 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
273   Вызывает SIMDE_CONSTIFY_16_(vsetq_lane_s8, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
274   Ветка препроцессора — #else
275     Объявляет — simde_int8x16_private v_ = simde_int8x16_to_private(v);
276     Записывает в v_.values[lane] значение a
277     Записывает в r значение simde_int8x16_from_private(v_)
279 Возвращает r
```

<a id="sym-2100879"></a>

## simde_vsetq_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vsetq_lane_s16(int16_t a,simde_int16x8_t v,const int lane)
```

Границы Ctags · строки 288–299

```
290 Объявляет — simde_int16x8_t r;
291 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
292   Вызывает SIMDE_CONSTIFY_8_(vsetq_lane_s16, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
293   Ветка препроцессора — #else
294     Объявляет — simde_int16x8_private v_ = simde_int16x8_to_private(v);
295     Записывает в v_.values[lane] значение a
296     Записывает в r значение simde_int16x8_from_private(v_)
298 Возвращает r
```

<a id="sym-2100880"></a>

## simde_vsetq_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vsetq_lane_s32(int32_t a,simde_int32x4_t v,const int lane)
```

Границы Ctags · строки 307–318

```
309 Объявляет — simde_int32x4_t r;
310 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
311   Вызывает SIMDE_CONSTIFY_4_(vsetq_lane_s32, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
312   Ветка препроцессора — #else
313     Объявляет — simde_int32x4_private v_ = simde_int32x4_to_private(v);
314     Записывает в v_.values[lane] значение a
315     Записывает в r значение simde_int32x4_from_private(v_)
317 Возвращает r
```

<a id="sym-2100881"></a>

## simde_vsetq_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 326 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vsetq_lane_s64(int64_t a,simde_int64x2_t v,const int lane)
```

Границы Ctags · строки 326–337

```
328 Объявляет — simde_int64x2_t r;
329 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
330   Вызывает SIMDE_CONSTIFY_2_(vsetq_lane_s64, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
331   Ветка препроцессора — #else
332     Объявляет — simde_int64x2_private v_ = simde_int64x2_to_private(v);
333     Записывает в v_.values[lane] значение a
334     Записывает в r значение simde_int64x2_from_private(v_)
336 Возвращает r
```

<a id="sym-2100882"></a>

## simde_vsetq_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vsetq_lane_u8(uint8_t a,simde_uint8x16_t v,const int lane)
```

Границы Ctags · строки 345–356

```
347 Объявляет — simde_uint8x16_t r;
348 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
349   Вызывает SIMDE_CONSTIFY_16_(vsetq_lane_u8, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
350   Ветка препроцессора — #else
351     Объявляет — simde_uint8x16_private v_ = simde_uint8x16_to_private(v);
352     Записывает в v_.values[lane] значение a
353     Записывает в r значение simde_uint8x16_from_private(v_)
355 Возвращает r
```

<a id="sym-2100883"></a>

## simde_vsetq_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 364 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vsetq_lane_u16(uint16_t a,simde_uint16x8_t v,const int lane)
```

Границы Ctags · строки 364–375

```
366 Объявляет — simde_uint16x8_t r;
367 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
368   Вызывает SIMDE_CONSTIFY_8_(vsetq_lane_u16, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
369   Ветка препроцессора — #else
370     Объявляет — simde_uint16x8_private v_ = simde_uint16x8_to_private(v);
371     Записывает в v_.values[lane] значение a
372     Записывает в r значение simde_uint16x8_from_private(v_)
374 Возвращает r
```

<a id="sym-2100884"></a>

## simde_vsetq_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 383 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vsetq_lane_u32(uint32_t a,simde_uint32x4_t v,const int lane)
```

Границы Ctags · строки 383–394

```
385 Объявляет — simde_uint32x4_t r;
386 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
387   Вызывает SIMDE_CONSTIFY_4_(vsetq_lane_u32, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
388   Ветка препроцессора — #else
389     Объявляет — simde_uint32x4_private v_ = simde_uint32x4_to_private(v);
390     Записывает в v_.values[lane] значение a
391     Записывает в r значение simde_uint32x4_from_private(v_)
393 Возвращает r
```

<a id="sym-2100885"></a>

## simde_vsetq_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/set_lane.h, строка 402 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vsetq_lane_u64(uint64_t a,simde_uint64x2_t v,const int lane)
```

Границы Ctags · строки 402–413

```
404 Объявляет — simde_uint64x2_t r;
405 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
406   Вызывает SIMDE_CONSTIFY_2_(vsetq_lane_u64, r, (HEDLEY_UNREACHABLE(), v), lane, a, v)
407   Ветка препроцессора — #else
408     Объявляет — simde_uint64x2_private v_ = simde_uint64x2_to_private(v);
409     Записывает в v_.values[lane] значение a
410     Записывает в r значение simde_uint64x2_from_private(v_)
412 Возвращает r
```

<a id="sym-2100886"></a>

## simde_vshld_s64

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 79 · function

```
simde_vshld_s64(const int64_t a,const int64_t b)
```

AST с фрагментами · строки 79–93

```
80 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
81   Возвращает vshld_s64(a, b)
82   Ветка препроцессора — #else
83     Объявляет — int8_t b_ = HEDLEY_STATIC_CAST(int8_t, b);
84     Возвращает (b_ >= 0) ? (b_ >= 64) ? 0 : (a << b_) : (b_ <= -64) ? (a >> 63) : (a >> -b_)
```

<a id="sym-2100887"></a>

## simde_vshld_u64

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vshld_u64(const uint64_t a,const int64_t b)
```

AST с фрагментами · строки 101–113

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
103   Возвращает vshld_u64(a, HEDLEY_STATIC_CAST(int64_t, b))
104   Ветка препроцессора — #else
105     Объявляет — int8_t b_ = HEDLEY_STATIC_CAST(int8_t, b);
106     Возвращает (simde_math_llabs(b_) >= 64) ? 0 : (b_ >= 0) ? (a << b_) : (a >> -b_)
```

<a id="sym-2100888"></a>

## simde_vshl_s8

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vshl_s8(const simde_int8x8_t a,const simde_int8x8_t b)
```

AST с фрагментами · строки 121–157

```
122 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
123   Возвращает vshl_s8(a, b)
124   Ветка препроцессора — #else
125     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
130     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
131       Объявляет — __m128i a128 = _mm_cvtepi8_epi16(_mm_movpi64_epi64(a_.m64));
132       Объявляет — __m128i b128 = _mm_cvtepi8_epi16(_mm_movpi64_epi64(b_.m64));
133       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi16(a128, b128), _mm_srav_epi16(a128, _mm_abs_epi16(b128)), _mm_cmpgt_epi16(_mm_setzero_si128(), b128));
136       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_cvtepi16_epi8(r128))
137       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
138         Объявляет — __m256i a256 = _mm256_cvtepi8_epi32(_mm_movpi64_epi64(a_.m64));
139         Объявляет — __m256i b256 = _mm256_cvtepi8_epi32(_mm_movpi64_epi64(b_.m64));
140         Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srav_epi32(a256, _mm256_abs_epi32(b256)), _mm256_cmpgt_epi32(_mm256_setzero_si256(), b256));
143         Записывает в r256 значение _mm256_shuffle_epi8(r256, _mm256_set1_epi32(0x0C080400))
144         Записывает в r_.m64 значение _mm_set_pi32(simde_mm256_extract_epi32(r256, 4), simde_mm256_extract_epi32(r256, 0))
145         Ветка препроцессора — #else
146           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
147           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
147           Фрагмент с неоднозначным синтаксисом — i++)
148           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, (b_.values[i] >= 0) ? (b_.values[i] >= 8) ? 0 : (a_.values[i] << b_.values[i]) : (b_.values[i] <= -8) ? (a_.values[i] >> 7) : (a_.values[i] >> -b_.values[i]))
155     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100889"></a>

## simde_vshl_s16

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vshl_s16(const simde_int16x4_t a,const simde_int16x4_t b)
```

AST с фрагментами · строки 165–195

```
166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
167   Возвращает vshl_s16(a, b)
168   Ветка препроцессора — #else
169     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
174     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
175       Объявляет — __m128i a128 = _mm_cvtepi16_epi32(_mm_movpi64_epi64(a_.m64));
176       Объявляет — __m128i b128 = _mm_cvtepi16_epi32(_mm_movpi64_epi64(b_.m64));
177       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
178       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srav_epi32(a128, _mm_abs_epi32(b128)), _mm_cmpgt_epi32(_mm_setzero_si128(), b128));
181       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_shuffle_epi8(r128, _mm_set1_epi64x(0x0D0C090805040100)))
182       Ветка препроцессора — #else
183         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
184         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
184         Фрагмент с неоднозначным синтаксисом — i++)
185         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
186         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, (b_.values[i] >= 0) ? (b_.values[i] >= 16) ? 0 : (a_.values[i] << b_.values[i]) : (b_.values[i] <= -16) ? (a_.values[i] >> 15) : (a_.values[i] >> -b_.values[i]))
193     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100890"></a>

## simde_vshl_s32

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vshl_s32(const simde_int32x2_t a,const simde_int32x2_t b)
```

AST с фрагментами · строки 203–233

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
205   Возвращает vshl_s32(a, b)
206   Ветка препроцессора — #else
207     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
212     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
213       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
214       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
215       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
216       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srav_epi32(a128, _mm_abs_epi32(b128)), _mm_cmpgt_epi32(_mm_setzero_si128(), b128));
219       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
220       Ветка препроцессора — #else
221         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
222         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
222         Фрагмент с неоднозначным синтаксисом — i++)
223         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
224         Записывает в r_.values[i] значение (b_.values[i] >= 0) ? (b_.values[i] >= 32) ? 0 : (a_.values[i] << b_.values[i]) : (b_.values[i] <= -32) ? (a_.values[i] >> 31) : (a_.values[i] >> -b_.values[i])
231     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100891"></a>

## simde_vshl_s64

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vshl_s64(const simde_int64x1_t a,const simde_int64x1_t b)
```

AST с фрагментами · строки 241–278

```
242 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
243   Возвращает vshl_s64(a, b)
244   Ветка препроцессора — #else
245     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
250     Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
251       Объявляет — __m128i zero = _mm_setzero_si128();
252       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
253       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
254       Записывает в b128 значение _mm_srai_epi64(_mm_slli_epi64(b128, 56), 56)
255       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b128), _mm_srav_epi64(a128, _mm_sub_epi64(zero, b128)), _mm_cmpgt_epi64(zero, b128));
258       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
259       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
260         Объявляет — __m128i zero = _mm_setzero_si128();
261         Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
262         Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
263         Объявляет — __m128i maska = _mm_cmpgt_epi64(zero, a128);
264         Объявляет — __m128i b_abs = _mm_and_si128(_mm_abs_epi8(b128), _mm_set1_epi64x(0xFF));
265         Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b_abs), _mm_xor_si128(_mm_srlv_epi64(_mm_xor_si128(a128, maska), b_abs), maska), _mm_cmpgt_epi64(zero, _mm_slli_epi64(b128, 56)));
268         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
269         Ветка препроцессора — #else
270           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
271           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
271           Фрагмент с неоднозначным синтаксисом — i++)
272           Записывает в r_.values[i] значение simde_vshld_s64(a_.values[i], b_.values[i])
276     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100892"></a>

## simde_vshl_u8

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 286 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vshl_u8(const simde_uint8x8_t a,const simde_int8x8_t b)
```

AST с фрагментами · строки 286–322

```
287 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
288   Возвращает vshl_u8(a, b)
289   Ветка препроцессора — #else
290     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
293     Объявляет — simde_int8x8_private b_ = simde_int8x8_to_private(b);
295     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
296       Объявляет — __m128i a128 = _mm_cvtepu8_epi16(_mm_movpi64_epi64(a_.m64));
297       Объявляет — __m128i b128 = _mm_cvtepi8_epi16(_mm_movpi64_epi64(b_.m64));
298       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi16(a128, b128), _mm_srlv_epi16(a128, _mm_abs_epi16(b128)), _mm_cmpgt_epi16(_mm_setzero_si128(), b128));
301       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_cvtepi16_epi8(r128))
302       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
303         Объявляет — __m256i a256 = _mm256_cvtepu8_epi32(_mm_movpi64_epi64(a_.m64));
304         Объявляет — __m256i b256 = _mm256_cvtepi8_epi32(_mm_movpi64_epi64(b_.m64));
305         Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srlv_epi32(a256, _mm256_abs_epi32(b256)), _mm256_cmpgt_epi32(_mm256_setzero_si256(), b256));
308         Записывает в r256 значение _mm256_shuffle_epi8(r256, _mm256_set1_epi32(0x0C080400))
309         Записывает в r_.m64 значение _mm_set_pi32(simde_mm256_extract_epi32(r256, 4), simde_mm256_extract_epi32(r256, 0))
310         Ветка препроцессора — #else
311           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
312           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
312           Фрагмент с неоднозначным синтаксисом — i++)
313           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, (simde_math_abs(b_.values[i]) >= 8) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (a_.values[i] >> -b_.values[i]))
320     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100893"></a>

## simde_vshl_u16

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vshl_u16(const simde_uint16x4_t a,const simde_int16x4_t b)
```

AST с фрагментами · строки 330–360

```
331 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
332   Возвращает vshl_u16(a, b)
333   Ветка препроцессора — #else
334     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
337     Объявляет — simde_int16x4_private b_ = simde_int16x4_to_private(b);
339     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
340       Объявляет — __m128i a128 = _mm_cvtepu16_epi32(_mm_movpi64_epi64(a_.m64));
341       Объявляет — __m128i b128 = _mm_cvtepi16_epi32(_mm_movpi64_epi64(b_.m64));
342       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
343       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srlv_epi32(a128, _mm_abs_epi32(b128)), _mm_cmpgt_epi32(_mm_setzero_si128(), b128));
346       Записывает в r_.m64 значение _mm_movepi64_pi64(_mm_shuffle_epi8(r128, _mm_set1_epi64x(0x0D0C090805040100)))
347       Ветка препроцессора — #else
348         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
349         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
349         Фрагмент с неоднозначным синтаксисом — i++)
350         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
351         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, (simde_math_abs(b_.values[i]) >= 16) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (a_.values[i] >> -b_.values[i]))
358     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100894"></a>

## simde_vshl_u32

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 368 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vshl_u32(const simde_uint32x2_t a,const simde_int32x2_t b)
```

AST с фрагментами · строки 368–398

```
369 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
370   Возвращает vshl_u32(a, b)
371   Ветка препроцессора — #else
372     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
375     Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
377     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
378       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
379       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
380       Записывает в b128 значение _mm_srai_epi32(_mm_slli_epi32(b128, 24), 24)
381       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi32(a128, b128), _mm_srlv_epi32(a128, _mm_abs_epi32(b128)), _mm_cmpgt_epi32(_mm_setzero_si128(), b128));
384       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
385       Ветка препроцессора — #else
386         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
387         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
387         Фрагмент с неоднозначным синтаксисом — i++)
388         Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
389         Записывает в r_.values[i] значение (simde_math_abs(b_.values[i]) >= 32) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (a_.values[i] >> -b_.values[i])
396     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100895"></a>

## simde_vshl_u64

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 406 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vshl_u64(const simde_uint64x1_t a,const simde_int64x1_t b)
```

AST с фрагментами · строки 406–441

```
407 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
408   Возвращает vshl_u64(a, b)
409   Ветка препроцессора — #else
410     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a);
413     Объявляет — simde_int64x1_private b_ = simde_int64x1_to_private(b);
415     Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
416       Объявляет — __m128i zero = _mm_setzero_si128();
417       Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
418       Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
419       Записывает в b128 значение _mm_srai_epi64(_mm_slli_epi64(b128, 56), 56)
420       Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b128), _mm_srlv_epi64(a128, _mm_sub_epi64(zero, b128)), _mm_cmpgt_epi64(zero, b128));
423       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
424       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
425         Объявляет — __m128i a128 = _mm_movpi64_epi64(a_.m64);
426         Объявляет — __m128i b128 = _mm_movpi64_epi64(b_.m64);
427         Объявляет — __m128i b_abs = _mm_and_si128(_mm_abs_epi8(b128), _mm_set1_epi64x(0xFF));
428         Объявляет — __m128i r128 = _mm_blendv_epi8(_mm_sllv_epi64(a128, b_abs), _mm_srlv_epi64(a128, b_abs), _mm_cmpgt_epi64(_mm_setzero_si128(), _mm_slli_epi64(b128, 56)));
431         Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
432         Ветка препроцессора — #else
433           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
434           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
434           Фрагмент с неоднозначным синтаксисом — i++)
435           Записывает в r_.values[i] значение simde_vshld_u64(a_.values[i], b_.values[i])
439     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100896"></a>

## simde_vshlq_s8

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vshlq_s8(const simde_int8x16_t a,const simde_int8x16_t b)
```

AST с фрагментами · строки 449–491

```
450 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
451   Возвращает vshlq_s8(a, b)
452   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
453     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed char)
453     Операция — a_shl, a_shr
454     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
454     Операция — b_abs, b_max
455     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL char)
455     Операция — b_mask
456     Записывает в b_abs значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_abs(b))
457     Записывает в b_max значение vec_splat_u8(7)
458     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
459       Записывает в a_shl значение vec_and(vec_sl(a, b_abs), vec_cmple(b_abs, b_max))
460       Ветка препроцессора — #else
461         Записывает в a_shl значение vec_and(vec_sl(a, b_abs), vec_cmplt(b_abs, vec_splat_u8(8)))
463     Записывает в a_shr значение vec_sra(a, vec_min(b_abs, b_max))
464     Записывает в b_mask значение vec_cmplt(b, vec_splat_s8(0))
465     Возвращает vec_sel(a_shl, a_shr, b_mask)
466     Ветка препроцессора — #else
467       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
472       Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
473         Объявляет — __m256i a256 = _mm256_cvtepi8_epi16(a_.m128i);
474         Объявляет — __m256i b256 = _mm256_cvtepi8_epi16(b_.m128i);
475         Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi16(a256, b256), _mm256_srav_epi16(a256, _mm256_abs_epi16(b256)), _mm256_cmpgt_epi16(_mm256_setzero_si256(), b256));
478         Записывает в r_.m128i значение _mm256_cvtepi16_epi8(r256)
479         Ветка препроцессора — #else
480           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
481           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
481           Фрагмент с неоднозначным синтаксисом — i++)
482           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, (b_.values[i] >= 0) ? (b_.values[i] >= 8) ? 0 : (a_.values[i] << b_.values[i]) : (b_.values[i] <= -8) ? (a_.values[i] >> 7) : (a_.values[i] >> -b_.values[i]))
489       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100897"></a>

## simde_vshlq_s16

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 499 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vshlq_s16(const simde_int16x8_t a,const simde_int16x8_t b)
```

AST с фрагментами · строки 499–551

```
500 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
501   Возвращает vshlq_s16(a, b)
502   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
503     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed short)
503     Операция — a_shl, a_shr
504     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
504     Операция — b_abs, b_max
505     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL short)
505     Операция — b_mask
506     Записывает в b_abs значение vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0xFF)))
509     Записывает в b_max значение vec_splat_u16(15)
510     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
511       Записывает в a_shl значение vec_and(vec_sl(a, b_abs), vec_cmple(b_abs, b_max))
512       Ветка препроцессора — #else
513         Записывает в a_shl значение vec_and(vec_sl(a, b_abs), vec_cmplt(b_abs, vec_splats(HEDLEY_STATIC_CAST(unsigned short, 16))))
515     Записывает в a_shr значение vec_sra(a, vec_min(b_abs, b_max))
516     Записывает в b_mask значение vec_cmplt(vec_sl(b, vec_splat_u16(8)), vec_splat_s16(0))
517     Возвращает vec_sel(a_shl, a_shr, b_mask)
518     Ветка препроцессора — #else
519       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
524       Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
525         Объявляет — __m128i B = _mm_srai_epi16(_mm_slli_epi16(b_.m128i, 8), 8);
526         Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi16(a_.m128i, B), _mm_srav_epi16(a_.m128i, _mm_abs_epi16(B)), _mm_cmpgt_epi16(_mm_setzero_si128(), B))
529         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_ARCH_AMD64)
530           Объявляет — __m256i a256 = _mm256_cvtepi16_epi32(a_.m128i);
531           Объявляет — __m256i b256 = _mm256_cvtepi16_epi32(b_.m128i);
532           Записывает в b256 значение _mm256_srai_epi32(_mm256_slli_epi32(b256, 24), 24)
533           Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srav_epi32(a256, _mm256_abs_epi32(b256)), _mm256_cmpgt_epi32(_mm256_setzero_si256(), b256));
536           Записывает в r256 значение _mm256_shuffle_epi8(r256, _mm256_set1_epi64x(0x0D0C090805040100))
537           Записывает в r_.m128i значение _mm_set_epi64x(simde_mm256_extract_epi64(r256, 2), simde_mm256_extract_epi64(r256, 0))
538           Ветка препроцессора — #else
539             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
540             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
540             Фрагмент с неоднозначным синтаксисом — i++)
541             Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
542             Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, (b_.values[i] >= 0) ? (b_.values[i] >= 16) ? 0 : (a_.values[i] << b_.values[i]) : (b_.values[i] <= -16) ? (a_.values[i] >> 15) : (a_.values[i] >> -b_.values[i]))
549       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100898"></a>

## simde_vshlq_s32

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 559 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vshlq_s32(const simde_int32x4_t a,const simde_int32x4_t b)
```

AST с фрагментами · строки 559–603

```
560 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
561   Возвращает vshlq_s32(a, b)
562   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
563     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed int)
563     Операция — a_shl, a_shr
564     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
564     Операция — b_abs, b_max
565     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL int)
565     Операция — b_mask
566     Записывает в b_abs значение vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), vec_splats(HEDLEY_STATIC_CAST(unsigned int, 0xFF)))
569     Записывает в b_max значение vec_splats(HEDLEY_STATIC_CAST(unsigned int, 31))
570     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
571       Записывает в a_shl значение vec_and(vec_sl(a, b_abs), vec_cmple(b_abs, b_max))
572       Ветка препроцессора — #else
573         Записывает в a_shl значение vec_and(vec_sl(a, b_abs), vec_cmplt(b_abs, vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32))))
575     Записывает в a_shr значение vec_sra(a, vec_min(b_abs, b_max))
576     Записывает в b_mask значение vec_cmplt(vec_sl(b, vec_splats(HEDLEY_STATIC_CAST(unsigned int, 24))), vec_splat_s32(0))
578     Возвращает vec_sel(a_shl, a_shr, b_mask)
579     Ветка препроцессора — #else
580       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
585       Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
586         Объявляет — __m128i B = _mm_srai_epi32(_mm_slli_epi32(b_.m128i, 24), 24);
587         Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi32(a_.m128i, B), _mm_srav_epi32(a_.m128i, _mm_abs_epi32(B)), _mm_cmpgt_epi32(_mm_setzero_si128(), B))
590         Ветка препроцессора — #else
591           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
592           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
592           Фрагмент с неоднозначным синтаксисом — i++)
593           Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
594           Записывает в r_.values[i] значение (b_.values[i] >= 0) ? (b_.values[i] >= 32) ? 0 : (a_.values[i] << b_.values[i]) : (b_.values[i] <= -32) ? (a_.values[i] >> 31) : (a_.values[i] >> -b_.values[i])
601       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100899"></a>

## simde_vshlq_s64

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 611 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vshlq_s64(const simde_int64x2_t a,const simde_int64x2_t b)
```

AST с фрагментами · строки 611–660

```
612 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
613   Возвращает vshlq_s64(a, b)
614   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
615     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
615     Операция — a_shl, a_shr
616     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
616     Операция — b_abs, b_max
617     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL long long)
617     Операция — b_mask
618     Записывает в b_abs значение vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 0xFF)))
621     Записывает в b_max значение vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 63))
622     Записывает в a_shl значение vec_and(vec_sl(a, b_abs), vec_cmple(b_abs, b_max))
623     Записывает в a_shr значение vec_sra(a, vec_min(b_abs, b_max))
624     Записывает в b_mask значение vec_cmplt(vec_sl(b, vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 56))), vec_splats(HEDLEY_STATIC_CAST(signed long long, 0)))
626     Операция — HEDLEY_DIAGNOSTIC_PUSH
627     Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_46770)
628       Операция — SIMDE_DIAGNOSTIC_DISABLE_VECTOR_CONVERSION_
630     Возвращает vec_sel(a_shl, a_shr, b_mask)
631     Операция — HEDLEY_DIAGNOSTIC_POP
632     Ветка препроцессора — #else
633       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
638       Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
639         Объявляет — __m128i zero = _mm_setzero_si128();
640         Объявляет — __m128i B = _mm_srai_epi64(_mm_slli_epi64(b_.m128i, 56), 56);
641         Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi64(a_.m128i, B), _mm_srav_epi64(a_.m128i, _mm_sub_epi64(zero, B)), _mm_cmpgt_epi64(zero, B))
644         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
645           Объявляет — __m128i zero = _mm_setzero_si128();
646           Объявляет — __m128i maska = _mm_cmpgt_epi64(zero, a_.m128i);
647           Объявляет — __m128i b_abs = _mm_and_si128(_mm_abs_epi8(b_.m128i), _mm_set1_epi64x(0xFF));
648           Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi64(a_.m128i, b_abs), _mm_xor_si128(_mm_srlv_epi64(_mm_xor_si128(a_.m128i, maska), b_abs), maska), _mm_cmpgt_epi64(zero, _mm_slli_epi64(b_.m128i, 56)))
651           Ветка препроцессора — #else
652             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
653             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
653             Фрагмент с неоднозначным синтаксисом — i++)
654             Записывает в r_.values[i] значение simde_vshld_s64(a_.values[i], b_.values[i])
658       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100900"></a>

## simde_vshlq_u8

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 668 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vshlq_u8(const simde_uint8x16_t a,const simde_int8x16_t b)
```

AST с фрагментами · строки 668–703

```
669 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
670   Возвращает vshlq_u8(a, b)
671   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
672     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
672     Операция — b_abs
673     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL char)
673     Операция — b_mask
674     Записывает в b_abs значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_abs(b))
675     Записывает в b_mask значение vec_cmplt(b, vec_splat_s8(0))
676     Возвращает vec_and(vec_sel(vec_sl(a, b_abs), vec_sr(a, b_abs), b_mask), vec_cmplt(b_abs, vec_splat_u8(8)))
678     Ветка препроцессора — #else
679       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
682       Объявляет — simde_int8x16_private b_ = simde_int8x16_to_private(b);
684       Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
685         Объявляет — __m256i a256 = _mm256_cvtepu8_epi16(a_.m128i);
686         Объявляет — __m256i b256 = _mm256_cvtepi8_epi16(b_.m128i);
687         Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi16(a256, b256), _mm256_srlv_epi16(a256, _mm256_abs_epi16(b256)), _mm256_cmpgt_epi16(_mm256_setzero_si256(), b256));
690         Записывает в r_.m128i значение _mm256_cvtepi16_epi8(r256)
691         Ветка препроцессора — #else
692           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
693           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
693           Фрагмент с неоднозначным синтаксисом — i++)
694           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, (simde_math_abs(b_.values[i]) >= 8) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (a_.values[i] >> -b_.values[i]))
701       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100901"></a>

## simde_vshlq_u16

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 711 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vshlq_u16(const simde_uint16x8_t a,const simde_int16x8_t b)
```

AST с фрагментами · строки 711–761

```
712 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
713   Возвращает vshlq_u16(a, b)
714   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
715     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
715     Операция — b_abs
716     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL short)
716     Операция — b_mask
717     Записывает в b_abs значение vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0xFF)))
720     Записывает в b_mask значение vec_cmplt(vec_sl(b, vec_splat_u16(8)), vec_splat_s16(0))
721     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
722       Возвращает vec_and(vec_sel(vec_sl(a, b_abs), vec_sr(a, b_abs), b_mask), vec_cmple(b_abs, vec_splat_u16(15)))
724       Ветка препроцессора — #else
725         Возвращает vec_and(vec_sel(vec_sl(a, b_abs), vec_sr(a, b_abs), b_mask), vec_cmplt(b_abs, vec_splats(HEDLEY_STATIC_CAST(unsigned short, 16))))
728     Ветка препроцессора — #else
729       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
732       Объявляет — simde_int16x8_private b_ = simde_int16x8_to_private(b);
734       Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
735         Объявляет — __m128i B = _mm_srai_epi16(_mm_slli_epi16(b_.m128i, 8), 8);
736         Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi16(a_.m128i, B), _mm_srlv_epi16(a_.m128i, _mm_abs_epi16(B)), _mm_cmpgt_epi16(_mm_setzero_si128(), B))
739         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE) && defined(SIMDE_ARCH_AMD64)
740           Объявляет — __m256i a256 = _mm256_cvtepu16_epi32(a_.m128i);
741           Объявляет — __m256i b256 = _mm256_cvtepi16_epi32(b_.m128i);
742           Записывает в b256 значение _mm256_srai_epi32(_mm256_slli_epi32(b256, 24), 24)
743           Объявляет — __m256i r256 = _mm256_blendv_epi8(_mm256_sllv_epi32(a256, b256), _mm256_srlv_epi32(a256, _mm256_abs_epi32(b256)), _mm256_cmpgt_epi32(_mm256_setzero_si256(), b256));
746           Записывает в r256 значение _mm256_shuffle_epi8(r256, _mm256_set1_epi64x(0x0D0C090805040100))
747           Записывает в r_.m128i значение _mm_set_epi64x(simde_mm256_extract_epi64(r256, 2), simde_mm256_extract_epi64(r256, 0))
748           Ветка препроцессора — #else
749             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
750             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
750             Фрагмент с неоднозначным синтаксисом — i++)
751             Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
752             Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, (simde_math_abs(b_.values[i]) >= 16) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (a_.values[i] >> -b_.values[i]))
759       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100902"></a>

## simde_vshlq_u32

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 769 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vshlq_u32(const simde_uint32x4_t a,const simde_int32x4_t b)
```

AST с фрагментами · строки 769–804

```
770 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
771   Возвращает vshlq_u32(a, b)
772   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
773     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
773     Операция — b_abs
774     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL int)
774     Операция — b_mask
775     Записывает в b_abs значение vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), vec_splats(HEDLEY_STATIC_CAST(unsigned int, 0xFF)))
778     Записывает в b_mask значение vec_cmplt(vec_sl(b, vec_splats(HEDLEY_STATIC_CAST(unsigned int, 24))), vec_splat_s32(0))
779     Возвращает vec_and(vec_sel(vec_sl(a, b_abs), vec_sr(a, b_abs), b_mask), vec_cmplt(b_abs, vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32))))
781     Ветка препроцессора — #else
782       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
785       Объявляет — simde_int32x4_private b_ = simde_int32x4_to_private(b);
787       Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
788         Объявляет — __m128i B = _mm_srai_epi32(_mm_slli_epi32(b_.m128i, 24), 24);
789         Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi32(a_.m128i, B), _mm_srlv_epi32(a_.m128i, _mm_abs_epi32(B)), _mm_cmpgt_epi32(_mm_setzero_si128(), B))
792         Ветка препроцессора — #else
793           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
794           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
794           Фрагмент с неоднозначным синтаксисом — i++)
795           Записывает в b_.values[i] значение HEDLEY_STATIC_CAST(int8_t, b_.values[i])
796           Записывает в r_.values[i] значение (simde_math_abs(b_.values[i]) >= 32) ? 0 : (b_.values[i] >= 0) ? (a_.values[i] << b_.values[i]) : (a_.values[i] >> -b_.values[i])
802       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100903"></a>

## simde_vshlq_u64

Source/ThirdParty/simde/include/simde/arm/neon/shl.h, строка 812 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vshlq_u64(const simde_uint64x2_t a,const simde_int64x2_t b)
```

AST с фрагментами · строки 812–856

```
813 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
814   Возвращает vshlq_u64(a, b)
815   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
816     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
816     Операция — b_abs
817     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL long long)
817     Операция — b_mask
818     Записывает в b_abs значение vec_and(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_abs(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), b))), vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 0xFF)))
821     Записывает в b_mask значение vec_cmplt(vec_sl(b, vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 56))), vec_splats(HEDLEY_STATIC_CAST(signed long long, 0)))
823     Операция — HEDLEY_DIAGNOSTIC_PUSH
824     Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_46770)
825       Операция — SIMDE_DIAGNOSTIC_DISABLE_VECTOR_CONVERSION_
827     Возвращает vec_and(vec_sel(vec_sl(a, b_abs), vec_sr(a, b_abs), b_mask), vec_cmplt(b_abs, vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 64))))
829     Операция — HEDLEY_DIAGNOSTIC_POP
830     Ветка препроцессора — #else
831       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a);
834       Объявляет — simde_int64x2_private b_ = simde_int64x2_to_private(b);
836       Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
837         Объявляет — __m128i zero = _mm_setzero_si128();
838         Объявляет — __m128i B = _mm_srai_epi64(_mm_slli_epi64(b_.m128i, 56), 56);
839         Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi64(a_.m128i, B), _mm_srlv_epi64(a_.m128i, _mm_sub_epi64(zero, B)), _mm_cmpgt_epi64(zero, B))
842         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
843           Объявляет — __m128i b_abs = _mm_and_si128(_mm_abs_epi8(b_.m128i), _mm_set1_epi64x(0xFF));
844           Записывает в r_.m128i значение _mm_blendv_epi8(_mm_sllv_epi64(a_.m128i, b_abs), _mm_srlv_epi64(a_.m128i, b_abs), _mm_cmpgt_epi64(_mm_setzero_si128(), _mm_slli_epi64(b_.m128i, 56)))
847           Ветка препроцессора — #else
848             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
849             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
849             Фрагмент с неоднозначным синтаксисом — i++)
850             Записывает в r_.values[i] значение simde_vshld_u64(a_.values[i], b_.values[i])
854       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100904"></a>

## simde_vshld_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 39 · function

```
simde_vshld_n_s64(const int64_t a,const int n)
```

Возвращает результат HEDLEY_STATIC_CAST с аргументами int64_t, a << n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 39–42

```
41 Возвращает HEDLEY_STATIC_CAST(int64_t, a << n)
```

<a id="sym-2100905"></a>

## simde_vshld_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vshld_n_u64(const uint64_t a,const int n)
```

Возвращает результат HEDLEY_STATIC_CAST с аргументами uint64_t, a << n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 53–56

```
55 Возвращает HEDLEY_STATIC_CAST(uint64_t, a << n)
```

<a id="sym-2100906"></a>

## simde_vshl_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vshl_n_s8(const simde_int8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 67–83

```
69 Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
73 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
74   Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(int8_t, n)
75   Ветка препроцессора — #else
76     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
77     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
77     Фрагмент с неоднозначным синтаксисом — i++)
78     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, a_.values[i] << n)
82 Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100907"></a>

## simde_vshl_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vshl_n_s16(const simde_int16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 97–113

```
99 Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
103 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
104   Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(int16_t, n)
105   Ветка препроцессора — #else
106     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
107     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
107     Фрагмент с неоднозначным синтаксисом — i++)
108     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, a_.values[i] << n)
112 Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100908"></a>

## simde_vshl_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vshl_n_s32(const simde_int32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 126–142

```
128 Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
132 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
133   Записывает в r_.values значение a_.values << n
134   Ветка препроцессора — #else
135     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
136     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
136     Фрагмент с неоднозначным синтаксисом — i++)
137     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, a_.values[i] << n)
141 Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100909"></a>

## simde_vshl_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vshl_n_s64(const simde_int64x1_t a,const int n)
```

Границы Ctags с фрагментами · строки 155–171

```
157 Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a);
161 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
162   Записывает в r_.values значение a_.values << n
163   Ветка препроцессора — #else
164     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
165     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
165     Фрагмент с неоднозначным синтаксисом — i++)
166     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int64_t, a_.values[i] << n)
170 Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100910"></a>

## simde_vshl_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vshl_n_u8(const simde_uint8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 184–200

```
186 Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
190 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
191   Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(uint8_t, n)
192   Ветка препроцессора — #else
193     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
194     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
194     Фрагмент с неоднозначным синтаксисом — i++)
195     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.values[i] << n)
199 Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100911"></a>

## simde_vshl_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vshl_n_u16(const simde_uint16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 214–230

```
216 Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
220 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
221   Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(uint16_t, n)
222   Ветка препроцессора — #else
223     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
224     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
224     Фрагмент с неоднозначным синтаксисом — i++)
225     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.values[i] << n)
229 Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100912"></a>

## simde_vshl_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vshl_n_u32(const simde_uint32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 243–259

```
245 Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
249 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
250   Записывает в r_.values значение a_.values << n
251   Ветка препроцессора — #else
252     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
253     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
253     Фрагмент с неоднозначным синтаксисом — i++)
254     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i] << n)
258 Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100913"></a>

## simde_vshl_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 272 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vshl_n_u64(const simde_uint64x1_t a,const int n)
```

Границы Ctags с фрагментами · строки 272–288

```
274 Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a);
278 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
279   Записывает в r_.values значение a_.values << n
280   Ветка препроцессора — #else
281     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
282     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
282     Фрагмент с неоднозначным синтаксисом — i++)
283     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i] << n)
287 Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100914"></a>

## simde_vshlq_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vshlq_n_s8(const simde_int8x16_t a,const int n)
```

Границы Ctags с фрагментами · строки 301–324

```
303 Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
307 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE)
309   Записывает в r_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set1_epi64x(INT64_C(0x0102040810204080) >> (n * 8)), 0)
310   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
311     Записывает в r_.m128i значение _mm_andnot_si128(_mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, (1 << n) - 1)), _mm_slli_epi64(a_.m128i, n))
312     Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
313       Записывает в r_.v128 значение wasm_i8x16_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
314       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
315         Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(int8_t, n)
316         Ветка препроцессора — #else
317           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
318           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
318           Фрагмент с неоднозначным синтаксисом — i++)
319           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, a_.values[i] << n)
323 Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100915"></a>

## simde_vshlq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 337 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vshlq_n_s16(const simde_int16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 337–357

```
339 Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
343 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
344   Записывает в r_.m128i значение _mm_slli_epi16(a_.m128i, (n))
345   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
346     Записывает в r_.v128 значение wasm_i16x8_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
347     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
348       Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(int16_t, n)
349       Ветка препроцессора — #else
350         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
351         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
351         Фрагмент с неоднозначным синтаксисом — i++)
352         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, a_.values[i] << n)
356 Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100916"></a>

## simde_vshlq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 370 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vshlq_n_s32(const simde_int32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 370–390

```
372 Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
376 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
377   Записывает в r_.m128i значение _mm_slli_epi32(a_.m128i, (n))
378   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
379     Записывает в r_.v128 значение wasm_i32x4_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
380     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
381       Записывает в r_.values значение a_.values << n
382       Ветка препроцессора — #else
383         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
384         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
384         Фрагмент с неоднозначным синтаксисом — i++)
385         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, a_.values[i] << n)
389 Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100917"></a>

## simde_vshlq_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 403 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vshlq_n_s64(const simde_int64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 403–423

```
405 Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a);
409 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
410   Записывает в r_.m128i значение _mm_slli_epi64(a_.m128i, (n))
411   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
412     Записывает в r_.v128 значение wasm_i64x2_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
413     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
414       Записывает в r_.values значение a_.values << n
415       Ветка препроцессора — #else
416         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
417         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
417         Фрагмент с неоднозначным синтаксисом — i++)
418         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int64_t, a_.values[i] << n)
422 Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100918"></a>

## simde_vshlq_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 436 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vshlq_n_u8(const simde_uint8x16_t a,const int n)
```

Границы Ctags с фрагментами · строки 436–459

```
438 Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
442 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE)
444   Записывает в r_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set1_epi64x(INT64_C(0x0102040810204080) >> (n * 8)), 0)
445   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
446     Записывает в r_.m128i значение _mm_andnot_si128(_mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, (1 << n) - 1)), _mm_slli_epi64(a_.m128i, (n)))
447     Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
448       Записывает в r_.v128 значение wasm_i8x16_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
449       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
450         Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(uint8_t, n)
451         Ветка препроцессора — #else
452           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
453           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
453           Фрагмент с неоднозначным синтаксисом — i++)
454           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.values[i] << n)
458 Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100919"></a>

## simde_vshlq_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 472 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vshlq_n_u16(const simde_uint16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 472–492

```
474 Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
478 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
479   Записывает в r_.m128i значение _mm_slli_epi16(a_.m128i, (n))
480   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
481     Записывает в r_.v128 значение wasm_i16x8_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
482     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
483       Записывает в r_.values значение a_.values << HEDLEY_STATIC_CAST(uint16_t, n)
484       Ветка препроцессора — #else
485         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
486         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
486         Фрагмент с неоднозначным синтаксисом — i++)
487         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.values[i] << n)
491 Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100920"></a>

## simde_vshlq_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 505 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vshlq_n_u32(const simde_uint32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 505–525

```
507 Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
511 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
512   Записывает в r_.m128i значение _mm_slli_epi32(a_.m128i, (n))
513   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
514     Записывает в r_.v128 значение wasm_i32x4_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
515     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
516       Записывает в r_.values значение a_.values << n
517       Ветка препроцессора — #else
518         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
519         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
519         Фрагмент с неоднозначным синтаксисом — i++)
520         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i] << n)
524 Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100921"></a>

## simde_vshlq_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/shl_n.h, строка 538 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vshlq_n_u64(const simde_uint64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 538–558

```
540 Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a);
544 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
545   Записывает в r_.m128i значение _mm_slli_epi64(a_.m128i, (n))
546   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
547     Записывает в r_.v128 значение wasm_i64x2_shl(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n))
548     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
549       Записывает в r_.values значение a_.values << n
550       Ветка препроцессора — #else
551         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
552         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
552         Фрагмент с неоднозначным синтаксисом — i++)
553         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i] << n)
557 Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100922"></a>

## simde_vshll_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/shll_n.h, строка 48 · function

```
simde_vshll_n_s8(const simde_int8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 48–59

```
50 Объявляет — simde_int16x8_private r_;
51 Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
53 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54 Фрагмент с неоднозначным синтаксисом — i++)
55 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, HEDLEY_STATIC_CAST(int16_t, a_.values[i]) << n)
58 Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100923"></a>

## simde_vshll_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/shll_n.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vshll_n_s16(const simde_int16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 70–81

```
72 Объявляет — simde_int32x4_private r_;
73 Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
75 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
76 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
76 Фрагмент с неоднозначным синтаксисом — i++)
77 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, a_.values[i]) << n
80 Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100924"></a>

## simde_vshll_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/shll_n.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vshll_n_s32(const simde_int32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 92–103

```
94 Объявляет — simde_int64x2_private r_;
95 Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
97 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
98 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
98 Фрагмент с неоднозначным синтаксисом — i++)
99 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int64_t, a_.values[i]) << n
102 Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100925"></a>

## simde_vshll_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/shll_n.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vshll_n_u8(const simde_uint8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 114–125

```
116 Объявляет — simde_uint16x8_private r_;
117 Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
119 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
120 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
120 Фрагмент с неоднозначным синтаксисом — i++)
121 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, HEDLEY_STATIC_CAST(uint16_t, a_.values[i]) << n)
124 Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100926"></a>

## simde_vshll_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/shll_n.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vshll_n_u16(const simde_uint16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 136–147

```
138 Объявляет — simde_uint32x4_private r_;
139 Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
141 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
142 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
142 Фрагмент с неоднозначным синтаксисом — i++)
143 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.values[i]) << n
146 Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100927"></a>

## simde_vshll_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/shll_n.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vshll_n_u32(const simde_uint32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 158–169

```
160 Объявляет — simde_uint64x2_private r_;
161 Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
163 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
164 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
164 Фрагмент с неоднозначным синтаксисом — i++)
165 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.values[i]) << n
168 Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100928"></a>

## simde_x_vshrs_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 39 · function

```
simde_x_vshrs_n_s32(int32_t a,const int n)
```

Границы Ctags · строки 39–42

```
41 Возвращает a >> ((n == 32) ? 31 : n)
```

<a id="sym-2100929"></a>

## simde_x_vshrs_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 46 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_x_vshrs_n_u32(uint32_t a,const int n)
```

Границы Ctags · строки 46–49

```
48 Возвращает (n == 32) ? 0 : a >> n
```

<a id="sym-2100930"></a>

## simde_vshrd_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vshrd_n_s64(int64_t a,const int n)
```

Границы Ctags · строки 53–56

```
55 Возвращает a >> ((n == 64) ? 63 : n)
```

<a id="sym-2100931"></a>

## simde_vshrd_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vshrd_n_u64(uint64_t a,const int n)
```

Границы Ctags · строки 67–70

```
69 Возвращает (n == 64) ? 0 : a >> n
```

<a id="sym-2100932"></a>

## simde_vshr_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vshr_n_s8(const simde_int8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 81–98

```
83 Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
86 Объявляет — int32_t n_ = (n == 8) ? 7 : n;
88 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
89   Записывает в r_.values значение a_.values >> n_
90   Ветка препроцессора — #else
91     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
92     Фрагмент с неоднозначным синтаксисом — i++)
93     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, a_.values[i] >> n_)
97 Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100933"></a>

## simde_vshr_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vshr_n_s16(const simde_int16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 114–131

```
116 Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
119 Объявляет — int32_t n_ = (n == 16) ? 15 : n;
121 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
122   Записывает в r_.values значение a_.values >> n_
123   Ветка препроцессора — #else
124     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
125     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
125     Фрагмент с неоднозначным синтаксисом — i++)
126     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, a_.values[i] >> n_)
130 Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100934"></a>

## simde_vshr_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vshr_n_s32(const simde_int32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 144–161

```
146 Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
149 Объявляет — int32_t n_ = (n == 32) ? 31 : n;
151 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
152   Записывает в r_.values значение a_.values >> n_
153   Ветка препроцессора — #else
154     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
155     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
155     Фрагмент с неоднозначным синтаксисом — i++)
156     Записывает в r_.values[i] значение a_.values[i] >> n_
160 Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100935"></a>

## simde_vshr_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vshr_n_s64(const simde_int64x1_t a,const int n)
```

Границы Ctags с фрагментами · строки 174–191

```
176 Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a);
179 Объявляет — int32_t n_ = (n == 64) ? 63 : n;
181 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
182   Записывает в r_.values значение a_.values >> n_
183   Ветка препроцессора — #else
184     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
185     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
185     Фрагмент с неоднозначным синтаксисом — i++)
186     Записывает в r_.values[i] значение a_.values[i] >> n_
190 Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2100936"></a>

## simde_vshr_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vshr_n_u8(const simde_uint8x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 202–222

```
204 Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
208 Если (n == 8)
209   Вызывает simde_memset(&r_, 0, sizeof(r_))
210 Иначе
211   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
212     Записывает в r_.values значение a_.values >> n
213     Ветка препроцессора — #else
214       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
215       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
215       Фрагмент с неоднозначным синтаксисом — i++)
216       Записывает в r_.values[i] значение a_.values[i] >> n
221 Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100937"></a>

## simde_vshr_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vshr_n_u16(const simde_uint16x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 236–256

```
238 Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
242 Если (n == 16)
243   Вызывает simde_memset(&r_, 0, sizeof(r_))
244 Иначе
245   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
246     Записывает в r_.values значение a_.values >> n
247     Ветка препроцессора — #else
248       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
249       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
249       Фрагмент с неоднозначным синтаксисом — i++)
250       Записывает в r_.values[i] значение a_.values[i] >> n
255 Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100938"></a>

## simde_vshr_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vshr_n_u32(const simde_uint32x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 269–289

```
271 Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
275 Если (n == 32)
276   Вызывает simde_memset(&r_, 0, sizeof(r_))
277 Иначе
278   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
279     Записывает в r_.values значение a_.values >> n
280     Ветка препроцессора — #else
281       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
282       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
282       Фрагмент с неоднозначным синтаксисом — i++)
283       Записывает в r_.values[i] значение a_.values[i] >> n
288 Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100939"></a>

## simde_vshr_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vshr_n_u64(const simde_uint64x1_t a,const int n)
```

Границы Ctags с фрагментами · строки 302–322

```
304 Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a);
308 Если (n == 64)
309   Вызывает simde_memset(&r_, 0, sizeof(r_))
310 Иначе
311   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
312     Записывает в r_.values значение a_.values >> n
313     Ветка препроцессора — #else
314       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
315       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
315       Фрагмент с неоднозначным синтаксисом — i++)
316       Записывает в r_.values[i] значение a_.values[i] >> n
321 Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100940"></a>

## simde_vshrq_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vshrq_n_s8(const simde_int8x16_t a,const int n)
```

Границы Ctags с фрагментами · строки 335–367

```
337 Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
341 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE)
343   Объявляет — const int shift = (n <= 7) ? n : 7;
344   Объявляет — const uint64_t matrix = (UINT64_C(0x8182848890A0C000) << (shift * 8)) ^ UINT64_C(0x8080808080808080);
345   Записывает в r_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set1_epi64x(HEDLEY_STATIC_CAST(int64_t, matrix)), 0)
346   Ветка препроцессора — #elif defined(SIMDE_X86_SSE4_1_NATIVE)
347     Записывает в r_.m128i значение _mm_blendv_epi8(_mm_srai_epi16(a_.m128i, n), _mm_srai_epi16(_mm_slli_epi16(a_.m128i, 8), 8 + (n)), _mm_set1_epi16(0x00FF))
351     Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
352       Записывает в r_.m128i значение _mm_or_si128(_mm_andnot_si128(_mm_set1_epi16(0x00FF), _mm_srai_epi16(a_.m128i, n)), _mm_and_si128(_mm_set1_epi16(0x00FF), _mm_srai_epi16(_mm_slli_epi16(a_.m128i, 8), 8 + (n))))
355       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
356         Записывает в r_.v128 значение wasm_i8x16_shr(a_.v128, ((n) == 8) ? 7 : HEDLEY_STATIC_CAST(uint32_t, n))
357         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
358           Записывает в r_.values значение a_.values >> ((n == 8) ? 7 : n)
359           Ветка препроцессора — #else
360             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
361             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
361             Фрагмент с неоднозначным синтаксисом — i++)
362             Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, a_.values[i] >> ((n == 8) ? 7 : n))
366 Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2100941"></a>

## simde_vshrq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 380 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vshrq_n_s16(const simde_int16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 380–400

```
382 Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
386 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
387   Записывает в r_.m128i значение _mm_srai_epi16(a_.m128i, n)
388   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
389     Записывает в r_.v128 значение wasm_i16x8_shr(a_.v128, ((n) == 16) ? 15 : HEDLEY_STATIC_CAST(uint32_t, n))
390     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
391       Записывает в r_.values значение a_.values >> ((n == 16) ? 15 : n)
392       Ветка препроцессора — #else
393         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
394         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
394         Фрагмент с неоднозначным синтаксисом — i++)
395         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, a_.values[i] >> ((n == 16) ? 15 : n))
399 Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2100942"></a>

## simde_vshrq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 413 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vshrq_n_s32(const simde_int32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 413–433

```
415 Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
419 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
420   Записывает в r_.m128i значение _mm_srai_epi32(a_.m128i, n)
421   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
422     Записывает в r_.v128 значение wasm_i32x4_shr(a_.v128, ((n) == 32) ? 31 : HEDLEY_STATIC_CAST(uint32_t, n))
423     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
424       Записывает в r_.values значение a_.values >> ((n == 32) ? 31 : n)
425       Ветка препроцессора — #else
426         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
427         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
427         Фрагмент с неоднозначным синтаксисом — i++)
428         Записывает в r_.values[i] значение a_.values[i] >> ((n == 32) ? 31 : n)
432 Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2100943"></a>

## simde_vshrq_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vshrq_n_s64(const simde_int64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 447–465

```
449 Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a);
453 Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
454   Записывает в r_.v128 значение wasm_i64x2_shr(a_.v128, ((n) == 64) ? 63 : HEDLEY_STATIC_CAST(uint32_t, n))
455   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
456     Записывает в r_.values значение a_.values >> ((n == 64) ? 63 : n)
457     Ветка препроцессора — #else
458       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
459       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
459       Фрагмент с неоднозначным синтаксисом — i++)
460       Записывает в r_.values[i] значение a_.values[i] >> ((n == 64) ? 63 : n)
464 Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2100944"></a>

## simde_vshrq_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 479 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vshrq_n_u8(const simde_uint8x16_t a,const int n)
```

Границы Ctags с фрагментами · строки 479–508

```
481 Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
485 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE)
487   Записывает в r_.m128i значение (n > 7) ? _mm_setzero_si128() : _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set1_epi64x(INT64_C(0x0102040810204080) << (n * 8)), 0)
488   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
489     Записывает в r_.m128i значение _mm_and_si128(_mm_srli_epi64(a_.m128i, (n)), _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, (1 << (8 - (n))) - 1)))
490     Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
491       Записывает в r_.v128 значение (((n) == 8) ? wasm_i8x16_splat(0) : wasm_u8x16_shr(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n)))
492       Ветка препроцессора — #else
493         Если (n == 8)
494           Вызывает simde_memset(&r_, 0, sizeof(r_))
495         Иначе
496           Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
497             Записывает в r_.values значение a_.values >> n
498             Ветка препроцессора — #else
499               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
500               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
500               Фрагмент с неоднозначным синтаксисом — i++)
501               Записывает в r_.values[i] значение a_.values[i] >> n
507 Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100945"></a>

## simde_vshrq_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 522 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vshrq_n_u16(const simde_uint16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 522–548

```
524 Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
528 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
529   Записывает в r_.m128i значение _mm_srli_epi16(a_.m128i, n)
530   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
531     Записывает в r_.v128 значение (((n) == 16) ? wasm_i16x8_splat(0) : wasm_u16x8_shr(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n)))
532     Ветка препроцессора — #else
533       Если (n == 16)
534         Вызывает simde_memset(&r_, 0, sizeof(r_))
535       Иначе
536         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
537           Записывает в r_.values значение a_.values >> n
538           Ветка препроцессора — #else
539             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
540             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
540             Фрагмент с неоднозначным синтаксисом — i++)
541             Записывает в r_.values[i] значение a_.values[i] >> n
547 Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100946"></a>

## simde_vshrq_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 562 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vshrq_n_u32(const simde_uint32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 562–588

```
564 Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
568 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
569   Записывает в r_.m128i значение _mm_srli_epi32(a_.m128i, n)
570   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
571     Записывает в r_.v128 значение (((n) == 32) ? wasm_i32x4_splat(0) : wasm_u32x4_shr(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n)))
572     Ветка препроцессора — #else
573       Если (n == 32)
574         Вызывает simde_memset(&r_, 0, sizeof(r_))
575       Иначе
576         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
577           Записывает в r_.values значение a_.values >> n
578           Ветка препроцессора — #else
579             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
580             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
580             Фрагмент с неоднозначным синтаксисом — i++)
581             Записывает в r_.values[i] значение a_.values[i] >> n
587 Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100947"></a>

## simde_vshrq_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/shr_n.h, строка 602 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vshrq_n_u64(const simde_uint64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 602–628

```
604 Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a);
608 Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
609   Записывает в r_.m128i значение _mm_srli_epi64(a_.m128i, n)
610   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
611     Записывает в r_.v128 значение (((n) == 64) ? wasm_i64x2_splat(0) : wasm_u64x2_shr(a_.v128, HEDLEY_STATIC_CAST(uint32_t, n)))
612     Ветка препроцессора — #else
613       Если (n == 64)
614         Вызывает simde_memset(&r_, 0, sizeof(r_))
615       Иначе
616         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_97248)
617           Записывает в r_.values значение a_.values >> n
618           Ветка препроцессора — #else
619             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
620             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
620             Фрагмент с неоднозначным синтаксисом — i++)
621             Записывает в r_.values[i] значение a_.values[i] >> n
627 Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100948"></a>

## simde_vshrn_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/shrn_n.h, строка 42 · function

```
simde_vshrn_n_s16(const simde_int16x8_t a,const int n)
```

Границы Ctags с фрагментами · строки 42–51

```
44 Объявляет — simde_int8x8_private r_;
45 Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
46 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
47 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
47 Фрагмент с неоднозначным синтаксисом — i++)
48 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, (a_.values[i] >> n) & UINT8_MAX)
50 Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2100949"></a>

## simde_vshrn_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/shrn_n.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vshrn_n_s32(const simde_int32x4_t a,const int n)
```

Границы Ctags с фрагментами · строки 64–75

```
66 Объявляет — simde_int16x4_private r_;
67 Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
69 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
70 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
70 Фрагмент с неоднозначным синтаксисом — i++)
71 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int16_t, (a_.values[i] >> n) & UINT16_MAX)
74 Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2100950"></a>

## simde_vshrn_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/shrn_n.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vshrn_n_s64(const simde_int64x2_t a,const int n)
```

Границы Ctags с фрагментами · строки 88–99

```
90 Объявляет — simde_int32x2_private r_;
91 Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
93 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
94 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
94 Фрагмент с неоднозначным синтаксисом — i++)
95 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, (a_.values[i] >> n) & UINT32_MAX)
98 Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2100951"></a>

## simde_vsqaddb_u8

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 52 · function

```
simde_vsqaddb_u8(uint8_t a,int8_t b)
```

AST с фрагментами · строки 52–63

```
53 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
54   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_REV_365298)
55     Возвращает vsqaddb_u8(a, HEDLEY_STATIC_CAST(uint8_t, b))
56     Ветка препроцессора — #else
57       Возвращает vsqaddb_u8(a, b)
59   Ветка препроцессора — #else
60     Объявляет — int16_t r_ = HEDLEY_STATIC_CAST(int16_t, a) + HEDLEY_STATIC_CAST(int16_t, b);
61     Возвращает (r_ < 0) ? 0 : ((r_ > UINT8_MAX) ? UINT8_MAX : HEDLEY_STATIC_CAST(uint8_t, r_))
```

<a id="sym-2100952"></a>

## simde_vsqaddh_u16

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vsqaddh_u16(uint16_t a,int16_t b)
```

AST с фрагментами · строки 71–82

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_REV_365298)
74     Возвращает vsqaddh_u16(a, HEDLEY_STATIC_CAST(uint16_t, b))
75     Ветка препроцессора — #else
76       Возвращает vsqaddh_u16(a, b)
78   Ветка препроцессора — #else
79     Объявляет — int32_t r_ = HEDLEY_STATIC_CAST(int32_t, a) + HEDLEY_STATIC_CAST(int32_t, b);
80     Возвращает (r_ < 0) ? 0 : ((r_ > UINT16_MAX) ? UINT16_MAX : HEDLEY_STATIC_CAST(uint16_t, r_))
```

<a id="sym-2100953"></a>

## simde_vsqadds_u32

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vsqadds_u32(uint32_t a,int32_t b)
```

AST с фрагментами · строки 90–101

```
91 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
92   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_REV_365298)
93     Возвращает vsqadds_u32(a, HEDLEY_STATIC_CAST(uint32_t, b))
94     Ветка препроцессора — #else
95       Возвращает vsqadds_u32(a, b)
97   Ветка препроцессора — #else
98     Объявляет — int64_t r_ = HEDLEY_STATIC_CAST(int64_t, a) + HEDLEY_STATIC_CAST(int64_t, b);
99     Возвращает (r_ < 0) ? 0 : ((r_ > UINT32_MAX) ? UINT32_MAX : HEDLEY_STATIC_CAST(uint32_t, r_))
```

<a id="sym-2100954"></a>

## simde_vsqaddd_u64

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vsqaddd_u64(uint64_t a,int64_t b)
```

AST с фрагментами · строки 109–128

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
111   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_REV_365298)
112     Возвращает vsqaddd_u64(a, HEDLEY_STATIC_CAST(uint64_t, b))
113     Ветка препроцессора — #else
114       Возвращает vsqaddd_u64(a, b)
116   Ветка препроцессора — #else
117     Объявляет — uint64_t r_;
119     Если (b > 0)
120       Объявляет — uint64_t ub = HEDLEY_STATIC_CAST(uint64_t, b);
121       Записывает в r_ значение ((UINT64_MAX - a) < ub) ? UINT64_MAX : a + ub
122     Иначе
123       Объявляет — uint64_t nb = HEDLEY_STATIC_CAST(uint64_t, -b);
124       Записывает в r_ значение (nb > a) ? 0 : a - nb
126     Возвращает r_
```

<a id="sym-2100955"></a>

## simde_vsqadd_u8

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vsqadd_u8(simde_uint8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 136–152

```
137 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
138   Возвращает vsqadd_u8(a, b)
139   Ветка препроцессора — #else
140     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
143     Объявляет — simde_int8x8_private b_ = simde_int8x8_to_private(b);
145     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
146     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
146     Фрагмент с неоднозначным синтаксисом — i++)
147     Записывает в r_.values[i] значение simde_vsqaddb_u8(a_.values[i], b_.values[i])
150     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2100956"></a>

## simde_vsqadd_u16

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vsqadd_u16(simde_uint16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 160–176

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
162   Возвращает vsqadd_u16(a, b)
163   Ветка препроцессора — #else
164     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a);
167     Объявляет — simde_int16x4_private b_ = simde_int16x4_to_private(b);
169     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
170     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
170     Фрагмент с неоднозначным синтаксисом — i++)
171     Записывает в r_.values[i] значение simde_vsqaddh_u16(a_.values[i], b_.values[i])
174     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2100957"></a>

## simde_vsqadd_u32

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vsqadd_u32(simde_uint32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 184–200

```
185 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
186   Возвращает vsqadd_u32(a, b)
187   Ветка препроцессора — #else
188     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a);
191     Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
193     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
194     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
194     Фрагмент с неоднозначным синтаксисом — i++)
195     Записывает в r_.values[i] значение simde_vsqadds_u32(a_.values[i], b_.values[i])
198     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2100958"></a>

## simde_vsqadd_u64

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 208 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vsqadd_u64(simde_uint64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 208–224

```
209 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
210   Возвращает vsqadd_u64(a, b)
211   Ветка препроцессора — #else
212     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a);
215     Объявляет — simde_int64x1_private b_ = simde_int64x1_to_private(b);
217     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
218     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
218     Фрагмент с неоднозначным синтаксисом — i++)
219     Записывает в r_.values[i] значение simde_vsqaddd_u64(a_.values[i], b_.values[i])
222     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2100959"></a>

## simde_vsqaddq_u8

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vsqaddq_u8(simde_uint8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 232–248

```
233 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
234   Возвращает vsqaddq_u8(a, b)
235   Ветка препроцессора — #else
236     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a);
239     Объявляет — simde_int8x16_private b_ = simde_int8x16_to_private(b);
241     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
242     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
242     Фрагмент с неоднозначным синтаксисом — i++)
243     Записывает в r_.values[i] значение simde_vsqaddb_u8(a_.values[i], b_.values[i])
246     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2100960"></a>

## simde_vsqaddq_u16

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 256 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vsqaddq_u16(simde_uint16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 256–272

```
257 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
258   Возвращает vsqaddq_u16(a, b)
259   Ветка препроцессора — #else
260     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a);
263     Объявляет — simde_int16x8_private b_ = simde_int16x8_to_private(b);
265     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
266     Фрагмент с неоднозначным синтаксисом — i++)
267     Записывает в r_.values[i] значение simde_vsqaddh_u16(a_.values[i], b_.values[i])
270     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2100961"></a>

## simde_vsqaddq_u32

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vsqaddq_u32(simde_uint32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 280–296

```
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
282   Возвращает vsqaddq_u32(a, b)
283   Ветка препроцессора — #else
284     Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a);
287     Объявляет — simde_int32x4_private b_ = simde_int32x4_to_private(b);
289     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
290     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
290     Фрагмент с неоднозначным синтаксисом — i++)
291     Записывает в r_.values[i] значение simde_vsqadds_u32(a_.values[i], b_.values[i])
294     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2100962"></a>

## simde_vsqaddq_u64

Source/ThirdParty/simde/include/simde/arm/neon/sqadd.h, строка 304 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vsqaddq_u64(simde_uint64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 304–320

```
305 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
306   Возвращает vsqaddq_u64(a, b)
307   Ветка препроцессора — #else
308     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a);
311     Объявляет — simde_int64x2_private b_ = simde_int64x2_to_private(b);
313     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
314     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
314     Фрагмент с неоднозначным синтаксисом — i++)
315     Записывает в r_.values[i] значение simde_vsqaddd_u64(a_.values[i], b_.values[i])
318     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2100963"></a>

## simde_vst1_f16

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 38 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_f16(simde_float16_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_float16x4_t val)
```

AST · строки 38–45

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
40   Вызывает vst1_f16(ptr, val)
41   Ветка препроцессора — #else
42     Объявляет — simde_float16x4_private val_ = simde_float16x4_to_private(val);
43     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100964"></a>

## simde_vst1_f32

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_float32x2_t val)
```

AST · строки 53–60

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
55   Вызывает vst1_f32(ptr, val)
56   Ветка препроцессора — #else
57     Объявляет — simde_float32x2_private val_ = simde_float32x2_to_private(val);
58     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100965"></a>

## simde_vst1_f64

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (1)],simde_float64x1_t val)
```

AST · строки 68–75

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
70   Вызывает vst1_f64(ptr, val)
71   Ветка препроцессора — #else
72     Объявляет — simde_float64x1_private val_ = simde_float64x1_to_private(val);
73     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100966"></a>

## simde_vst1_s8

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (8)],simde_int8x8_t val)
```

AST · строки 83–90

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
85   Вызывает vst1_s8(ptr, val)
86   Ветка препроцессора — #else
87     Объявляет — simde_int8x8_private val_ = simde_int8x8_to_private(val);
88     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100967"></a>

## simde_vst1_s16

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int16x4_t val)
```

AST · строки 98–105

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Вызывает vst1_s16(ptr, val)
101   Ветка препроцессора — #else
102     Объявляет — simde_int16x4_private val_ = simde_int16x4_to_private(val);
103     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100968"></a>

## simde_vst1_s32

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int32x2_t val)
```

AST · строки 113–120

```
114 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
115   Вызывает vst1_s32(ptr, val)
116   Ветка препроцессора — #else
117     Объявляет — simde_int32x2_private val_ = simde_int32x2_to_private(val);
118     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100969"></a>

## simde_vst1_s64

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (1)],simde_int64x1_t val)
```

AST · строки 128–135

```
129 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
130   Вызывает vst1_s64(ptr, val)
131   Ветка препроцессора — #else
132     Объявляет — simde_int64x1_private val_ = simde_int64x1_to_private(val);
133     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100970"></a>

## simde_vst1_u8

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (8)],simde_uint8x8_t val)
```

AST · строки 143–150

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
145   Вызывает vst1_u8(ptr, val)
146   Ветка препроцессора — #else
147     Объявляет — simde_uint8x8_private val_ = simde_uint8x8_to_private(val);
148     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100971"></a>

## simde_vst1_u16

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint16x4_t val)
```

AST · строки 158–165

```
159 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
160   Вызывает vst1_u16(ptr, val)
161   Ветка препроцессора — #else
162     Объявляет — simde_uint16x4_private val_ = simde_uint16x4_to_private(val);
163     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100972"></a>

## simde_vst1_u32

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint32x2_t val)
```

AST · строки 173–180

```
174 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
175   Вызывает vst1_u32(ptr, val)
176   Ветка препроцессора — #else
177     Объявляет — simde_uint32x2_private val_ = simde_uint32x2_to_private(val);
178     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100973"></a>

## simde_vst1_u64

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (1)],simde_uint64x1_t val)
```

AST · строки 188–195

```
189 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
190   Вызывает vst1_u64(ptr, val)
191   Ветка препроцессора — #else
192     Объявляет — simde_uint64x1_private val_ = simde_uint64x1_to_private(val);
193     Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100974"></a>

## simde_vst1q_f16

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_f16(simde_float16_t ptr[HEDLEY_ARRAY_PARAM (8)],simde_float16x8_t val)
```

AST · строки 203–215

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
205   Вызывает vst1q_f16(ptr, val)
206   Ветка препроцессора — #else
207     Объявляет — simde_float16x8_private val_ = simde_float16x8_to_private(val);
209     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
210       Вызывает wasm_v128_store(ptr, val_.v128)
211       Ветка препроцессора — #else
212         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100975"></a>

## simde_vst1q_f32

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_float32x4_t val)
```

AST · строки 223–235

```
224 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
225   Вызывает vst1q_f32(ptr, val)
226   Ветка препроцессора — #else
227     Объявляет — simde_float32x4_private val_ = simde_float32x4_to_private(val);
229     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
230       Вызывает wasm_v128_store(ptr, val_.v128)
231       Ветка препроцессора — #else
232         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100976"></a>

## simde_vst1q_f64

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_float64x2_t val)
```

AST · строки 243–255

```
244 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
245   Вызывает vst1q_f64(ptr, val)
246   Ветка препроцессора — #else
247     Объявляет — simde_float64x2_private val_ = simde_float64x2_to_private(val);
249     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
250       Вызывает wasm_v128_store(ptr, val_.v128)
251       Ветка препроцессора — #else
252         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100977"></a>

## simde_vst1q_s8

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (16)],simde_int8x16_t val)
```

AST · строки 263–275

```
264 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
265   Вызывает vst1q_s8(ptr, val)
266   Ветка препроцессора — #else
267     Объявляет — simde_int8x16_private val_ = simde_int8x16_to_private(val);
269     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
270       Вызывает wasm_v128_store(ptr, val_.v128)
271       Ветка препроцессора — #else
272         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100978"></a>

## simde_vst1q_s16

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (8)],simde_int16x8_t val)
```

AST · строки 283–295

```
284 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
285   Вызывает vst1q_s16(ptr, val)
286   Ветка препроцессора — #else
287     Объявляет — simde_int16x8_private val_ = simde_int16x8_to_private(val);
289     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
290       Вызывает wasm_v128_store(ptr, val_.v128)
291       Ветка препроцессора — #else
292         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100979"></a>

## simde_vst1q_s32

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int32x4_t val)
```

AST · строки 303–315

```
304 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
305   Вызывает vst1q_s32(ptr, val)
306   Ветка препроцессора — #else
307     Объявляет — simde_int32x4_private val_ = simde_int32x4_to_private(val);
309     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
310       Вызывает wasm_v128_store(ptr, val_.v128)
311       Ветка препроцессора — #else
312         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100980"></a>

## simde_vst1q_s64

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 323 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int64x2_t val)
```

AST · строки 323–335

```
324 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
325   Вызывает vst1q_s64(ptr, val)
326   Ветка препроцессора — #else
327     Объявляет — simde_int64x2_private val_ = simde_int64x2_to_private(val);
329     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
330       Вызывает wasm_v128_store(ptr, val_.v128)
331       Ветка препроцессора — #else
332         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100981"></a>

## simde_vst1q_u8

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 343 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (16)],simde_uint8x16_t val)
```

AST · строки 343–355

```
344 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
345   Вызывает vst1q_u8(ptr, val)
346   Ветка препроцессора — #else
347     Объявляет — simde_uint8x16_private val_ = simde_uint8x16_to_private(val);
349     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
350       Вызывает wasm_v128_store(ptr, val_.v128)
351       Ветка препроцессора — #else
352         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100982"></a>

## simde_vst1q_u16

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (8)],simde_uint16x8_t val)
```

AST · строки 363–375

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
365   Вызывает vst1q_u16(ptr, val)
366   Ветка препроцессора — #else
367     Объявляет — simde_uint16x8_private val_ = simde_uint16x8_to_private(val);
369     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
370       Вызывает wasm_v128_store(ptr, val_.v128)
371       Ветка препроцессора — #else
372         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100983"></a>

## simde_vst1q_u32

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 383 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint32x4_t val)
```

AST · строки 383–395

```
384 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
385   Вызывает vst1q_u32(ptr, val)
386   Ветка препроцессора — #else
387     Объявляет — simde_uint32x4_private val_ = simde_uint32x4_to_private(val);
389     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
390       Вызывает wasm_v128_store(ptr, val_.v128)
391       Ветка препроцессора — #else
392         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100984"></a>

## simde_vst1q_u64

Source/ThirdParty/simde/include/simde/arm/neon/st1.h, строка 403 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint64x2_t val)
```

AST · строки 403–415

```
404 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
405   Вызывает vst1q_u64(ptr, val)
406   Ветка препроцессора — #else
407     Объявляет — simde_uint64x2_private val_ = simde_uint64x2_to_private(val);
409     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
410       Вызывает wasm_v128_store(ptr, val_.v128)
411       Ветка препроцессора — #else
412         Вызывает simde_memcpy(ptr, &val_, sizeof(val_))
```

<a id="sym-2100985"></a>

## simde_vst1_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 38 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_f32(simde_float32_t * ptr,simde_float32x2_t val,const int lane)
```

Границы Ctags · строки 38–46

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst1_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x2_private val_ = simde_float32x2_to_private(val);
44     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100986"></a>

## simde_vst1_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_f64(simde_float64_t * ptr,simde_float64x1_t val,const int lane)
```

Границы Ctags · строки 54–63

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Операция — (void) lane
58   Вызывает vst1_lane_f64(ptr, val, 0)
59   Ветка препроцессора — #else
60     Объявляет — simde_float64x1_private val_ = simde_float64x1_to_private(val);
61     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100987"></a>

## simde_vst1_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_s8(int8_t * ptr,simde_int8x8_t val,const int lane)
```

Границы Ctags · строки 71–79

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
74   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst1_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
75   Ветка препроцессора — #else
76     Объявляет — simde_int8x8_private val_ = simde_int8x8_to_private(val);
77     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100988"></a>

## simde_vst1_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_s16(int16_t * ptr,simde_int16x4_t val,const int lane)
```

Границы Ctags · строки 87–95

```
89 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
90   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst1_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
91   Ветка препроцессора — #else
92     Объявляет — simde_int16x4_private val_ = simde_int16x4_to_private(val);
93     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100989"></a>

## simde_vst1_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_s32(int32_t * ptr,simde_int32x2_t val,const int lane)
```

Границы Ctags · строки 103–111

```
105 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
106   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst1_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
107   Ветка препроцессора — #else
108     Объявляет — simde_int32x2_private val_ = simde_int32x2_to_private(val);
109     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100990"></a>

## simde_vst1_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 119 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_s64(int64_t * ptr,simde_int64x1_t val,const int lane)
```

Границы Ctags · строки 119–128

```
121 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
122   Операция — (void) lane
123   Вызывает vst1_lane_s64(ptr, val, 0)
124   Ветка препроцессора — #else
125     Объявляет — simde_int64x1_private val_ = simde_int64x1_to_private(val);
126     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100991"></a>

## simde_vst1_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_u8(uint8_t * ptr,simde_uint8x8_t val,const int lane)
```

Границы Ctags · строки 136–144

```
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
139   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst1_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
140   Ветка препроцессора — #else
141     Объявляет — simde_uint8x8_private val_ = simde_uint8x8_to_private(val);
142     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100992"></a>

## simde_vst1_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_u16(uint16_t * ptr,simde_uint16x4_t val,const int lane)
```

Границы Ctags · строки 152–160

```
154 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
155   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst1_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
156   Ветка препроцессора — #else
157     Объявляет — simde_uint16x4_private val_ = simde_uint16x4_to_private(val);
158     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100993"></a>

## simde_vst1_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_u32(uint32_t * ptr,simde_uint32x2_t val,const int lane)
```

Границы Ctags · строки 168–176

```
170 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
171   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst1_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
172   Ветка препроцессора — #else
173     Объявляет — simde_uint32x2_private val_ = simde_uint32x2_to_private(val);
174     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100994"></a>

## simde_vst1_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1_lane_u64(uint64_t * ptr,simde_uint64x1_t val,const int lane)
```

Границы Ctags · строки 184–193

```
186 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
187   Операция — (void) lane
188   Вызывает vst1_lane_u64(ptr, val, 0)
189   Ветка препроцессора — #else
190     Объявляет — simde_uint64x1_private val_ = simde_uint64x1_to_private(val);
191     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100995"></a>

## simde_vst1q_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_f32(simde_float32_t * ptr,simde_float32x4_t val,const int lane)
```

Границы Ctags · строки 201–209

```
203 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
204   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst1q_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
205   Ветка препроцессора — #else
206     Объявляет — simde_float32x4_private val_ = simde_float32x4_to_private(val);
207     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100996"></a>

## simde_vst1q_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_f64(simde_float64_t * ptr,simde_float64x2_t val,const int lane)
```

Границы Ctags · строки 217–225

```
219 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
220   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst1q_lane_f64, HEDLEY_UNREACHABLE(), lane, ptr, val)
221   Ветка препроцессора — #else
222     Объявляет — simde_float64x2_private val_ = simde_float64x2_to_private(val);
223     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100997"></a>

## simde_vst1q_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_s8(int8_t * ptr,simde_int8x16_t val,const int lane)
```

Границы Ctags · строки 233–241

```
235 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
236   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst1q_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
237   Ветка препроцессора — #else
238     Объявляет — simde_int8x16_private val_ = simde_int8x16_to_private(val);
239     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100998"></a>

## simde_vst1q_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 249 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_s16(int16_t * ptr,simde_int16x8_t val,const int lane)
```

Границы Ctags · строки 249–257

```
251 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
252   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst1q_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
253   Ветка препроцессора — #else
254     Объявляет — simde_int16x8_private val_ = simde_int16x8_to_private(val);
255     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2100999"></a>

## simde_vst1q_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 265 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_s32(int32_t * ptr,simde_int32x4_t val,const int lane)
```

Границы Ctags · строки 265–273

```
267 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
268   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst1q_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
269   Ветка препроцессора — #else
270     Объявляет — simde_int32x4_private val_ = simde_int32x4_to_private(val);
271     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2101000"></a>

## simde_vst1q_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_s64(int64_t * ptr,simde_int64x2_t val,const int lane)
```

Границы Ctags · строки 281–289

```
283 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
284   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst1q_lane_s64, HEDLEY_UNREACHABLE(), lane, ptr, val)
285   Ветка препроцессора — #else
286     Объявляет — simde_int64x2_private val_ = simde_int64x2_to_private(val);
287     Записывает в *ptr значение val_.values[lane]
```

