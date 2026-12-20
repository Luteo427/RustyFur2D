# Записи 2103001–2104000

[По модулям](README.md) · [Предыдущий том](symbols-2103.md) · [Следующий том](symbols-2105.md)

<a id="sym-2103001"></a>

## simde_mm_maskstore_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 2957 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm_maskstore_epi64(int64_t mem_addr[HEDLEY_ARRAY_PARAM (2)],simde__m128i mask,simde__m128i a)
```

AST с фрагментами · строки 2957–2970

```
2958 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
2959   Фрагмент с неоднозначным синтаксисом — _mm_maskstore_epi64(HEDLEY_REINTERPRET_CAST(long long *, mem_addr), mask, a)
2959   Операция — ;
2960   Ветка препроцессора — #else
2961     Объявляет — simde__m128i_private mask_ = simde__m128i_to_private(mask);
2962     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
2964     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2965     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
2965     Фрагмент с неоднозначным синтаксисом — i++)
2966     Если (mask_.u64[i] >> 63)
2967       Записывает в mem_addr[i] значение a_.i64[i]
```

<a id="sym-2103002"></a>

## simde_mm256_maskstore_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 2978 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_maskstore_epi64(int64_t mem_addr[HEDLEY_ARRAY_PARAM (4)],simde__m256i mask,simde__m256i a)
```

AST с фрагментами · строки 2978–2991

```
2979 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
2980   Фрагмент с неоднозначным синтаксисом — _mm256_maskstore_epi64(HEDLEY_REINTERPRET_CAST(long long *, mem_addr), mask, a)
2980   Операция — ;
2981   Ветка препроцессора — #else
2982     Объявляет — simde__m256i_private mask_ = simde__m256i_to_private(mask);
2983     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
2985     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2986     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
2986     Фрагмент с неоднозначным синтаксисом — i++)
2987     Если (mask_.u64[i] & (UINT64_C(1) << 63))
2988       Записывает в mem_addr[i] значение a_.i64[i]
```

<a id="sym-2103003"></a>

## simde_mm256_max_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 2999 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_max_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 2999–3020

```
3000 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && !defined(__PGI)
3001   Возвращает _mm256_max_epi8(a, b)
3002   Ветка препроцессора — #else
3003     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3008     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3009       Записывает в r_.m128i[0] значение simde_mm_max_epi8(a_.m128i[0], b_.m128i[0])
3010       Записывает в r_.m128i[1] значение simde_mm_max_epi8(a_.m128i[1], b_.m128i[1])
3011       Ветка препроцессора — #else
3012         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3013         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
3013         Фрагмент с неоднозначным синтаксисом — i++)
3014         Записывает в r_.i8[i] значение a_.i8[i] > b_.i8[i] ? a_.i8[i] : b_.i8[i]
3018     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103004"></a>

## simde_mm256_max_epu8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3028 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_max_epu8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3028–3049

```
3029 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3030   Возвращает _mm256_max_epu8(a, b)
3031   Ветка препроцессора — #else
3032     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3037     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3038       Записывает в r_.m128i[0] значение simde_mm_max_epu8(a_.m128i[0], b_.m128i[0])
3039       Записывает в r_.m128i[1] значение simde_mm_max_epu8(a_.m128i[1], b_.m128i[1])
3040       Ветка препроцессора — #else
3041         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3042         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
3042         Фрагмент с неоднозначным синтаксисом — i++)
3043         Записывает в r_.u8[i] значение (a_.u8[i] > b_.u8[i]) ? a_.u8[i] : b_.u8[i]
3047     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103005"></a>

## simde_mm256_max_epu16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3057 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_max_epu16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3057–3078

```
3058 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3059   Возвращает _mm256_max_epu16(a, b)
3060   Ветка препроцессора — #else
3061     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3066     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3067       Записывает в r_.m128i[0] значение simde_mm_max_epu16(a_.m128i[0], b_.m128i[0])
3068       Записывает в r_.m128i[1] значение simde_mm_max_epu16(a_.m128i[1], b_.m128i[1])
3069       Ветка препроцессора — #else
3070         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3071         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
3071         Фрагмент с неоднозначным синтаксисом — i++)
3072         Записывает в r_.u16[i] значение (a_.u16[i] > b_.u16[i]) ? a_.u16[i] : b_.u16[i]
3076     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103006"></a>

## simde_mm256_max_epu32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3086 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_max_epu32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3086–3107

```
3087 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3088   Возвращает _mm256_max_epu32(a, b)
3089   Ветка препроцессора — #else
3090     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3095     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3096       Записывает в r_.m128i[0] значение simde_mm_max_epu32(a_.m128i[0], b_.m128i[0])
3097       Записывает в r_.m128i[1] значение simde_mm_max_epu32(a_.m128i[1], b_.m128i[1])
3098       Ветка препроцессора — #else
3099         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3100         Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
3100         Фрагмент с неоднозначным синтаксисом — i++)
3101         Записывает в r_.u32[i] значение (a_.u32[i] > b_.u32[i]) ? a_.u32[i] : b_.u32[i]
3105     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103007"></a>

## simde_mm256_max_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_max_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3115–3136

```
3116 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3117   Возвращает _mm256_max_epi16(a, b)
3118   Ветка препроцессора — #else
3119     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3124     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3125       Записывает в r_.m128i[0] значение simde_mm_max_epi16(a_.m128i[0], b_.m128i[0])
3126       Записывает в r_.m128i[1] значение simde_mm_max_epi16(a_.m128i[1], b_.m128i[1])
3127       Ветка препроцессора — #else
3128         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3129         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
3129         Фрагмент с неоднозначным синтаксисом — i++)
3130         Записывает в r_.i16[i] значение (a_.i16[i] > b_.i16[i]) ? a_.i16[i] : b_.i16[i]
3134     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103008"></a>

## simde_mm256_max_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_max_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3144–3165

```
3145 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3146   Возвращает _mm256_max_epi32(a, b)
3147   Ветка препроцессора — #else
3148     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3153     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3154       Записывает в r_.m128i[0] значение simde_mm_max_epi32(a_.m128i[0], b_.m128i[0])
3155       Записывает в r_.m128i[1] значение simde_mm_max_epi32(a_.m128i[1], b_.m128i[1])
3156       Ветка препроцессора — #else
3157         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3158         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
3158         Фрагмент с неоднозначным синтаксисом — i++)
3159         Записывает в r_.i32[i] значение a_.i32[i] > b_.i32[i] ? a_.i32[i] : b_.i32[i]
3163     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103009"></a>

## simde_mm256_min_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_min_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3173–3194

```
3174 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE) && !defined(__PGI)
3175   Возвращает _mm256_min_epi8(a, b)
3176   Ветка препроцессора — #else
3177     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3182     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3183       Записывает в r_.m128i[0] значение simde_mm_min_epi8(a_.m128i[0], b_.m128i[0])
3184       Записывает в r_.m128i[1] значение simde_mm_min_epi8(a_.m128i[1], b_.m128i[1])
3185       Ветка препроцессора — #else
3186         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3187         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
3187         Фрагмент с неоднозначным синтаксисом — i++)
3188         Записывает в r_.i8[i] значение a_.i8[i] < b_.i8[i] ? a_.i8[i] : b_.i8[i]
3192     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103010"></a>

## simde_mm256_min_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_min_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3202–3223

```
3203 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3204   Возвращает _mm256_min_epi16(a, b)
3205   Ветка препроцессора — #else
3206     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3211     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3212       Записывает в r_.m128i[0] значение simde_mm_min_epi16(a_.m128i[0], b_.m128i[0])
3213       Записывает в r_.m128i[1] значение simde_mm_min_epi16(a_.m128i[1], b_.m128i[1])
3214       Ветка препроцессора — #else
3215         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3216         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
3216         Фрагмент с неоднозначным синтаксисом — i++)
3217         Записывает в r_.i16[i] значение (a_.i16[i] < b_.i16[i]) ? a_.i16[i] : b_.i16[i]
3221     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103011"></a>

## simde_mm256_min_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_min_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3231–3252

```
3232 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3233   Возвращает _mm256_min_epi32(a, b)
3234   Ветка препроцессора — #else
3235     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3240     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3241       Записывает в r_.m128i[0] значение simde_mm_min_epi32(a_.m128i[0], b_.m128i[0])
3242       Записывает в r_.m128i[1] значение simde_mm_min_epi32(a_.m128i[1], b_.m128i[1])
3243       Ветка препроцессора — #else
3244         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3245         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
3245         Фрагмент с неоднозначным синтаксисом — i++)
3246         Записывает в r_.i32[i] значение a_.i32[i] < b_.i32[i] ? a_.i32[i] : b_.i32[i]
3250     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103012"></a>

## simde_mm256_min_epu8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3260 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_min_epu8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3260–3281

```
3261 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3262   Возвращает _mm256_min_epu8(a, b)
3263   Ветка препроцессора — #else
3264     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3269     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3270       Записывает в r_.m128i[0] значение simde_mm_min_epu8(a_.m128i[0], b_.m128i[0])
3271       Записывает в r_.m128i[1] значение simde_mm_min_epu8(a_.m128i[1], b_.m128i[1])
3272       Ветка препроцессора — #else
3273         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3274         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
3274         Фрагмент с неоднозначным синтаксисом — i++)
3275         Записывает в r_.u8[i] значение (a_.u8[i] < b_.u8[i]) ? a_.u8[i] : b_.u8[i]
3279     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103013"></a>

## simde_mm256_min_epu16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3289 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_min_epu16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3289–3310

```
3290 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3291   Возвращает _mm256_min_epu16(a, b)
3292   Ветка препроцессора — #else
3293     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3298     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3299       Записывает в r_.m128i[0] значение simde_mm_min_epu16(a_.m128i[0], b_.m128i[0])
3300       Записывает в r_.m128i[1] значение simde_mm_min_epu16(a_.m128i[1], b_.m128i[1])
3301       Ветка препроцессора — #else
3302         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3303         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
3303         Фрагмент с неоднозначным синтаксисом — i++)
3304         Записывает в r_.u16[i] значение (a_.u16[i] < b_.u16[i]) ? a_.u16[i] : b_.u16[i]
3308     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103014"></a>

## simde_mm256_min_epu32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3318 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_min_epu32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3318–3339

```
3319 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3320   Возвращает _mm256_min_epu32(a, b)
3321   Ветка препроцессора — #else
3322     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3327     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3328       Записывает в r_.m128i[0] значение simde_mm_min_epu32(a_.m128i[0], b_.m128i[0])
3329       Записывает в r_.m128i[1] значение simde_mm_min_epu32(a_.m128i[1], b_.m128i[1])
3330       Ветка препроцессора — #else
3331         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3332         Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
3332         Фрагмент с неоднозначным синтаксисом — i++)
3333         Записывает в r_.u32[i] значение (a_.u32[i] < b_.u32[i]) ? a_.u32[i] : b_.u32[i]
3337     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103015"></a>

## simde_mm256_movemask_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3347 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_mm256_movemask_epi8(simde__m256i a)
```

AST с фрагментами · строки 3347–3368

```
3348 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3349   Возвращает _mm256_movemask_epi8(a)
3350   Ветка препроцессора — #else
3351     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
3352     Объявляет — uint32_t r = 0;
3354     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3355       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m128i) / sizeof(a_.m128i[0])) ; i++)
3356         Обновляет r операцией |= с HEDLEY_STATIC_CAST(uint32_t,simde_mm_movemask_epi8(a_.m128i[i])) << (16 * i)
3358       Ветка препроцессора — #else
3359         Записывает в r значение 0
3360         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
3361         Цикл — for (size_t i = 0 ; i < (sizeof(a_.u8) / sizeof(a_.u8[0])) ; i++)
3362           Обновляет r операцией |= с HEDLEY_STATIC_CAST(uint32_t, (a_.u8[31 - i] >> 7)) << (31 - i)
3366     Возвращает HEDLEY_STATIC_CAST(int32_t, r)
```

<a id="sym-2103016"></a>

## simde_mm256_mpsadbw_epu8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3376 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mpsadbw_epu8(simde__m256i a,simde__m256i b,const int imm8)
```

Границы Ctags с фрагментами · строки 3376–3407

```
3378 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3383 Объявляет — const int a_offset1 = imm8 & 4;
3384 Объявляет — const int b_offset1 = (imm8 & 3) << 2;
3385 Объявляет — const int a_offset2 = (imm8 >> 3) & 4;
3386 Объявляет — const int b_offset2 = ((imm8 >> 3) & 3) << 2;
3388 Ветка препроцессора — #if defined(simde_math_abs)
3389   Объявляет — const int halfway_point = HEDLEY_STATIC_CAST(int, (sizeof(r_.u16) / sizeof(r_.u16[0])) ) / 2;
3390   Цикл — for (int i = 0 ; i < halfway_point ; i++)
3391     Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[a_offset1 + i + 0] - b_.u8[b_offset1 + 0]))) + HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[a_offset1 + i + 1] - b_.u8[b_offset1 + 1]))) + HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[a_offset1 + i + 2] - b_.u8[b_offset1 + 2]))) + HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[a_offset1 + i + 3] - b_.u8[b_offset1 + 3])))
3396     Записывает в r_.u16[halfway_point + i] значение HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[2 * halfway_point + a_offset2 + i + 0] - b_.u8[2 * halfway_point + b_offset2 + 0]))) + HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[2 * halfway_point + a_offset2 + i + 1] - b_.u8[2 * halfway_point + b_offset2 + 1]))) + HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[2 * halfway_point + a_offset2 + i + 2] - b_.u8[2 * halfway_point + b_offset2 + 2]))) + HEDLEY_STATIC_CAST(uint16_t, simde_math_abs(HEDLEY_STATIC_CAST(int, a_.u8[2 * halfway_point + a_offset2 + i + 3] - b_.u8[2 * halfway_point + b_offset2 + 3])))
3402   Ветка препроцессора — #else
3403     Вызывает HEDLEY_UNREACHABLE()
3406 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103017"></a>

## simde_mm256_mul_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3423 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mul_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3423–3446

```
3424 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3425   Возвращает _mm256_mul_epi32(a, b)
3426   Ветка препроцессора — #else
3427     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3432     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3433       Записывает в r_.m128i[0] значение simde_mm_mul_epi32(a_.m128i[0], b_.m128i[0])
3434       Записывает в r_.m128i[1] значение simde_mm_mul_epi32(a_.m128i[1], b_.m128i[1])
3435       Ветка препроцессора — #else
3436         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3437         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
3437         Фрагмент с неоднозначным синтаксисом — i++)
3438         Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i32[i * 2]) * HEDLEY_STATIC_CAST(int64_t, b_.i32[i * 2])
3444     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103018"></a>

## simde_mm256_mul_epu32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3453 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mul_epu32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3453–3474

```
3454 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3455   Возвращает _mm256_mul_epu32(a, b)
3456   Ветка препроцессора — #else
3457     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3462     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3463       Записывает в r_.m128i[0] значение simde_mm_mul_epu32(a_.m128i[0], b_.m128i[0])
3464       Записывает в r_.m128i[1] значение simde_mm_mul_epu32(a_.m128i[1], b_.m128i[1])
3465       Ветка препроцессора — #else
3466         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3467         Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
3467         Фрагмент с неоднозначным синтаксисом — i++)
3468         Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.u32[i * 2]) * HEDLEY_STATIC_CAST(uint64_t, b_.u32[i * 2])
3472     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103019"></a>

## simde_mm256_mulhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3481 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mulhi_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3481–3497

```
3482 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3483   Возвращает _mm256_mulhi_epi16(a, b)
3484   Ветка препроцессора — #else
3485     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3490     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3491     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
3491     Фрагмент с неоднозначным синтаксисом — i++)
3492     Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST
3495     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103020"></a>

## simde_mm256_mulhi_epu16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3504 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mulhi_epu16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3504–3520

```
3505 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3506   Возвращает _mm256_mulhi_epu16(a, b)
3507   Ветка препроцессора — #else
3508     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3513     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3514     Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
3514     Фрагмент с неоднозначным синтаксисом — i++)
3515     Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, HEDLEY_STATIC_CAST(uint32_t, a_.u16[i]) * HEDLEY_STATIC_CAST(uint32_t, b_.u16[i]) >> 16)
3518     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103021"></a>

## simde_mm256_mulhrs_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3527 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mulhrs_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3527–3543

```
3528 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3529   Возвращает _mm256_mulhrs_epi16(a, b)
3530   Ветка препроцессора — #else
3531     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3536     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3537     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
3537     Фрагмент с неоднозначным синтаксисом — i++)
3538     Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, (((HEDLEY_STATIC_CAST(int32_t, a_.i16[i]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i])) + 0x4000) >> 15))
3541     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103022"></a>

## simde_mm256_mullo_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3550 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mullo_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3550–3566

```
3551 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3552   Возвращает _mm256_mullo_epi16(a, b)
3553   Ветка препроцессора — #else
3554     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
3559     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3560     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
3560     Фрагмент с неоднозначным синтаксисом — i++)
3561     Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i16[i] * b_.i16[i])
3564     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103023"></a>

## simde_mm256_mullo_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3574 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mullo_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3574–3590

```
3575 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3576   Возвращает _mm256_mullo_epi32(a, b)
3577   Ветка препроцессора — #else
3578     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
3583     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3584     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
3584     Фрагмент с неоднозначным синтаксисом — i++)
3585     Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i32[i] * b_.i32[i])
3588     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103024"></a>

## simde_x_mm256_mullo_epu32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3598 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_mullo_epu32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3598–3614

```
3599 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3604 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
3605   Записывает в r_.u32 значение a_.u32 * b_.u32
3606   Ветка препроцессора — #else
3607     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3608     Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
3608     Фрагмент с неоднозначным синтаксисом — i++)
3609     Записывает в r_.u32[i] значение a_.u32[i] * b_.u32[i]
3613 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103025"></a>

## simde_mm256_or_si256

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3618 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_or_si256(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3618–3641

```
3619 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3620   Возвращает _mm256_or_si256(a, b)
3621   Ветка препроцессора — #else
3622     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3627     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3628       Записывает в r_.m128i[0] значение simde_mm_or_si128(a_.m128i[0], b_.m128i[0])
3629       Записывает в r_.m128i[1] значение simde_mm_or_si128(a_.m128i[1], b_.m128i[1])
3630       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
3631         Записывает в r_.i32f значение a_.i32f | b_.i32f
3632         Ветка препроцессора — #else
3633           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3634           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
3634           Фрагмент с неоднозначным синтаксисом — i++)
3635           Записывает в r_.i32f[i] значение a_.i32f[i] | b_.i32f[i]
3639     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103026"></a>

## simde_mm256_packs_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3649 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_packs_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3649–3675

```
3650 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3651   Возвращает _mm256_packs_epi16(a, b)
3652   Ветка препроцессора — #else
3653     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3658     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3659       Записывает в r_.m128i[0] значение simde_mm_packs_epi16(a_.m128i[0], b_.m128i[0])
3660       Записывает в r_.m128i[1] значение simde_mm_packs_epi16(a_.m128i[1], b_.m128i[1])
3661       Ветка препроцессора — #else
3662         Объявляет — const size_t halfway_point = (sizeof(r_.i8) / sizeof(r_.i8[0]))/2;
3663         Объявляет — const size_t quarter_point = (sizeof(r_.i8) / sizeof(r_.i8[0]))/4;
3664         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3665         Операция — i < quarter_point
3665         Фрагмент с неоднозначным синтаксисом — i++)
3666         Записывает в r_.i8[i] значение (a_.i16[i] > INT8_MAX) ? INT8_MAX : ((a_.i16[i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, a_.i16[i]))
3667         Записывает в r_.i8[i + quarter_point] значение (b_.i16[i] > INT8_MAX) ? INT8_MAX : ((b_.i16[i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, b_.i16[i]))
3668         Записывает в r_.i8[halfway_point + i] значение (a_.i16[quarter_point + i] > INT8_MAX) ? INT8_MAX : ((a_.i16[quarter_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, a_.i16[quarter_point + i]))
3669         Записывает в r_.i8[halfway_point + i + quarter_point] значение (b_.i16[quarter_point + i] > INT8_MAX) ? INT8_MAX : ((b_.i16[quarter_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, b_.i16[quarter_point + i]))
3673     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103027"></a>

## simde_mm256_packs_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3683 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_packs_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3683–3707

```
3684 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3685   Возвращает _mm256_packs_epi32(a, b)
3686   Ветка препроцессора — #else
3687     Объявляет — simde__m256i_private r_, v_[] = { simde__m256i_to_private(a), simde__m256i_to_private(b) };
3694     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3695       Записывает в r_.m128i[0] значение simde_mm_packs_epi32(v_[0].m128i[0], v_[1].m128i[0])
3696       Записывает в r_.m128i[1] значение simde_mm_packs_epi32(v_[0].m128i[1], v_[1].m128i[1])
3697       Ветка препроцессора — #else
3698         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3699         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
3699         Фрагмент с неоднозначным синтаксисом — i++)
3700         Объявляет — const int32_t v = v_[(i >> 2) & 1].i32[(i & 11) - ((i & 8) >> 1)];
3701         Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, (v > INT16_MAX) ? INT16_MAX : ((v < INT16_MIN) ? INT16_MIN : v))
3705     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103028"></a>

## simde_mm256_packus_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3715 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_packus_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3715–3741

```
3716 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3717   Возвращает _mm256_packus_epi16(a, b)
3718   Ветка препроцессора — #else
3719     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3724     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3725       Записывает в r_.m128i[0] значение simde_mm_packus_epi16(a_.m128i[0], b_.m128i[0])
3726       Записывает в r_.m128i[1] значение simde_mm_packus_epi16(a_.m128i[1], b_.m128i[1])
3727       Ветка препроцессора — #else
3728         Объявляет — const size_t halfway_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 2;
3729         Объявляет — const size_t quarter_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 4;
3730         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3731         Операция — i < quarter_point
3731         Фрагмент с неоднозначным синтаксисом — i++)
3732         Записывает в r_.u8[i] значение (a_.i16[i] > UINT8_MAX) ? UINT8_MAX : ((a_.i16[i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, a_.i16[i]))
3733         Записывает в r_.u8[i + quarter_point] значение (b_.i16[i] > UINT8_MAX) ? UINT8_MAX : ((b_.i16[i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, b_.i16[i]))
3734         Записывает в r_.u8[halfway_point + i] значение (a_.i16[quarter_point + i] > UINT8_MAX) ? UINT8_MAX : ((a_.i16[quarter_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, a_.i16[quarter_point + i]))
3735         Записывает в r_.u8[halfway_point + i + quarter_point] значение (b_.i16[quarter_point + i] > UINT8_MAX) ? UINT8_MAX : ((b_.i16[quarter_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, b_.i16[quarter_point + i]))
3739     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103029"></a>

## simde_mm256_packus_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3749 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_packus_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3749–3775

```
3750 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3751   Возвращает _mm256_packus_epi32(a, b)
3752   Ветка препроцессора — #else
3753     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3758     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3759       Записывает в r_.m128i[0] значение simde_mm_packus_epi32(a_.m128i[0], b_.m128i[0])
3760       Записывает в r_.m128i[1] значение simde_mm_packus_epi32(a_.m128i[1], b_.m128i[1])
3761       Ветка препроцессора — #else
3762         Объявляет — const size_t halfway_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 2;
3763         Объявляет — const size_t quarter_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 4;
3764         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3765         Операция — i < quarter_point
3765         Фрагмент с неоднозначным синтаксисом — i++)
3766         Записывает в r_.u16[i] значение (a_.i32[i] > UINT16_MAX) ? UINT16_MAX : ((a_.i32[i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, a_.i32[i]))
3767         Записывает в r_.u16[i + quarter_point] значение (b_.i32[i] > UINT16_MAX) ? UINT16_MAX : ((b_.i32[i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, b_.i32[i]))
3768         Записывает в r_.u16[halfway_point + i] значение (a_.i32[quarter_point + i] > UINT16_MAX) ? UINT16_MAX : ((a_.i32[quarter_point + i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, a_.i32[quarter_point + i]))
3769         Записывает в r_.u16[halfway_point + i + quarter_point] значение (b_.i32[quarter_point + i] > UINT16_MAX) ? UINT16_MAX : ((b_.i32[quarter_point + i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, b_.i32[quarter_point + i]))
3773     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103030"></a>

## simde_mm256_permute2x128_si256

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3783 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permute2x128_si256(simde__m256i a,simde__m256i b,const int imm8)
```

Границы Ctags · строки 3783–3794

```
3785 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3790 Записывает в r_.m128i_private[0] значение (imm8 & 0x08) ? simde__m128i_to_private(simde_mm_setzero_si128()) : ((imm8 & 0x02) ? b_.m128i_private[(imm8 ) & 1] : a_.m128i_private[(imm8 ) & 1])
3791 Записывает в r_.m128i_private[1] значение (imm8 & 0x80) ? simde__m128i_to_private(simde_mm_setzero_si128()) : ((imm8 & 0x20) ? b_.m128i_private[(imm8 >> 4) & 1] : a_.m128i_private[(imm8 >> 4) & 1])
3793 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103031"></a>

## simde_mm256_permute4x64_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3805 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permute4x64_epi64(simde__m256i a,const int imm8)
```

Границы Ctags · строки 3805–3817

```
3807 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
3811 Записывает в r_.i64[0] значение (imm8 & 0x02) ? a_.i64[((imm8 ) & 1)+2] : a_.i64[(imm8 ) & 1]
3812 Записывает в r_.i64[1] значение (imm8 & 0x08) ? a_.i64[((imm8 >> 2 ) & 1)+2] : a_.i64[(imm8 >> 2 ) & 1]
3813 Записывает в r_.i64[2] значение (imm8 & 0x20) ? a_.i64[((imm8 >> 4 ) & 1)+2] : a_.i64[(imm8 >> 4 ) & 1]
3814 Записывает в r_.i64[3] значение (imm8 & 0x80) ? a_.i64[((imm8 >> 6 ) & 1)+2] : a_.i64[(imm8 >> 6 ) & 1]
3816 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103032"></a>

## simde_mm256_permute4x64_pd

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3828 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_permute4x64_pd(simde__m256d a,const int imm8)
```

Границы Ctags · строки 3828–3840

```
3830 Объявляет — simde__m256d_private r_, a_ = simde__m256d_to_private(a);
3834 Записывает в r_.f64[0] значение (imm8 & 0x02) ? a_.f64[((imm8 ) & 1)+2] : a_.f64[(imm8 ) & 1]
3835 Записывает в r_.f64[1] значение (imm8 & 0x08) ? a_.f64[((imm8 >> 2 ) & 1)+2] : a_.f64[(imm8 >> 2 ) & 1]
3836 Записывает в r_.f64[2] значение (imm8 & 0x20) ? a_.f64[((imm8 >> 4 ) & 1)+2] : a_.f64[(imm8 >> 4 ) & 1]
3837 Записывает в r_.f64[3] значение (imm8 & 0x80) ? a_.f64[((imm8 >> 6 ) & 1)+2] : a_.f64[(imm8 >> 6 ) & 1]
3839 Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2103033"></a>

## simde_mm256_permutevar8x32_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3851 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutevar8x32_epi32(simde__m256i a,simde__m256i idx)
```

AST с фрагментами · строки 3851–3867

```
3852 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3853   Возвращает _mm256_permutevar8x32_epi32(a, idx)
3854   Ветка препроцессора — #else
3855     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), idx_ = simde__m256i_to_private(idx);
3860     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3861     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
3861     Фрагмент с неоднозначным синтаксисом — i++)
3862     Записывает в r_.i32[i] значение a_.i32[idx_.i32[i] & 7]
3865     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103034"></a>

## simde_mm256_permutevar8x32_ps

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3875 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_permutevar8x32_ps(simde__m256 a,simde__m256i idx)
```

AST с фрагментами · строки 3875–3896

```
3876 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3877   Ветка препроцессора — #if defined(__clang__) && !SIMDE_DETECT_CLANG_VERSION_CHECK(3,8,0)
3878     Возвращает _mm256_permutevar8x32_ps(a, HEDLEY_REINTERPRET_CAST(simde__m256, idx))
3879     Ветка препроцессора — #else
3880       Возвращает _mm256_permutevar8x32_ps(a, idx)
3882   Ветка препроцессора — #else
3883     Объявляет — simde__m256_private r_, a_ = simde__m256_to_private(a);
3886     Объявляет — simde__m256i_private idx_ = simde__m256i_to_private(idx);
3889     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3890     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
3890     Фрагмент с неоднозначным синтаксисом — i++)
3891     Записывает в r_.f32[i] значение a_.f32[idx_.i32[i] & 7]
3894     Возвращает simde__m256_from_private(r_)
```

<a id="sym-2103035"></a>

## simde_mm256_sad_epu8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3904 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sad_epu8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3904–3930

```
3905 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3906   Возвращает _mm256_sad_epu8(a, b)
3907   Ветка препроцессора — #else
3908     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3913     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3914       Записывает в r_.m128i[0] значение simde_mm_sad_epu8(a_.m128i[0], b_.m128i[0])
3915       Записывает в r_.m128i[1] значение simde_mm_sad_epu8(a_.m128i[1], b_.m128i[1])
3916       Ветка препроцессора — #else
3917         Цикл — for (size_t i = 0 ; i < (sizeof(r_.i64) / sizeof(r_.i64[0])) ; i++)
3918           Объявляет — uint16_t tmp = 0;
3919           Вызывает SIMDE_VECTORIZE_REDUCTION(+:tmp)
3920           Цикл — for (size_t j = 0 ; j < ((sizeof(r_.u8) / sizeof(r_.u8[0])) / 4) ; j++)
3921             Объявляет — const size_t e = j + (i * 8);
3922             Обновляет tmp операцией += с (a_.u8[e] > b_.u8[e]) ? (a_.u8[e] - b_.u8[e]) : (b_.u8[e] - a_.u8[e])
3924           Записывает в r_.i64[i] значение tmp
3928     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103036"></a>

## simde_mm256_shuffle_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3938 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_shuffle_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 3938–3960

```
3939 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
3940   Возвращает _mm256_shuffle_epi8(a, b)
3941   Ветка препроцессора — #else
3942     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
3947     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
3948       Записывает в r_.m128i[0] значение simde_mm_shuffle_epi8(a_.m128i[0], b_.m128i[0])
3949       Записывает в r_.m128i[1] значение simde_mm_shuffle_epi8(a_.m128i[1], b_.m128i[1])
3950       Ветка препроцессора — #else
3951         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3952         Операция — i < ((sizeof(r_.u8) / sizeof(r_.u8[0])) / 2)
3952         Фрагмент с неоднозначным синтаксисом — i++)
3953         Записывает в r_.u8[ i ] значение (b_.u8[ i ] & 0x80) ? 0 : a_.u8[(b_.u8[ i ] & 0x0f) ]
3954         Записывает в r_.u8[i + 16] значение (b_.u8[i + 16] & 0x80) ? 0 : a_.u8[(b_.u8[i + 16] & 0x0f) + 16]
3958     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103037"></a>

## simde_mm256_shuffle_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 3968 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_shuffle_epi32(simde__m256i a,const int imm8)
```

Границы Ctags · строки 3968–3982

```
3970 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
3974 Цикл — for (size_t i = 0 ; i < ((sizeof(r_.i32) / sizeof(r_.i32[0])) / 2) ; i++)
3975   Записывает в r_.i32[i] значение a_.i32[(imm8 >> (i * 2)) & 3]
3977 Цикл — for (size_t i = 0 ; i < ((sizeof(r_.i32) / sizeof(r_.i32[0])) / 2) ; i++)
3978   Записывает в r_.i32[i + 4] значение a_.i32[((imm8 >> (i * 2)) & 3) + 4]
3981 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103038"></a>

## simde_mm256_sign_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4084 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sign_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 4084–4100

```
4085 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4086   Возвращает _mm256_sign_epi8(a, b)
4087   Ветка препроцессора — #else
4088     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
4093     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4094     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
4094     Фрагмент с неоднозначным синтаксисом — i++)
4095     Записывает в r_.i8[i] значение (b_.i8[i] < INT32_C(0)) ? -a_.i8[i] : a_.i8[i]
4098     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103039"></a>

## simde_mm256_sign_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sign_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 4108–4124

```
4109 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4110   Возвращает _mm256_sign_epi16(a, b)
4111   Ветка препроцессора — #else
4112     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
4117     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4118     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
4118     Фрагмент с неоднозначным синтаксисом — i++)
4119     Записывает в r_.i16[i] значение (b_.i16[i] < INT32_C(0)) ? -a_.i16[i] : a_.i16[i]
4122     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103040"></a>

## simde_mm256_sign_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4132 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sign_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 4132–4148

```
4133 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4134   Возвращает _mm256_sign_epi32(a, b)
4135   Ветка препроцессора — #else
4136     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
4141     Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
4142     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4142     Фрагмент с неоднозначным синтаксисом — i++)
4143     Записывает в r_.i32[i] значение (b_.i32[i] < INT32_C(0)) ? -a_.i32[i] : a_.i32[i]
4146     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103041"></a>

## simde_mm256_sll_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4156 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sll_epi16(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4156–4187

```
4157 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4158   Возвращает _mm256_sll_epi16(a, count)
4159   Ветка препроцессора — #else
4160     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4164     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4165       Записывает в r_.m128i[0] значение simde_mm_sll_epi16(a_.m128i[0], count)
4166       Записывает в r_.m128i[1] значение simde_mm_sll_epi16(a_.m128i[1], count)
4167       Ветка препроцессора — #else
4168         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4171         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
4172         Если (shift > 15)
4173           Возвращает simde_mm256_setzero_si256()
4175         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4176           Записывает в r_.i16 значение a_.i16 << HEDLEY_STATIC_CAST(int16_t, shift)
4177           Ветка препроцессора — #else
4178             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4179             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
4179             Фрагмент с неоднозначным синтаксисом — i++)
4180             Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i16[i] << (shift))
4185     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103042"></a>

## simde_mm256_sll_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sll_epi32(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4195–4226

```
4196 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4197   Возвращает _mm256_sll_epi32(a, count)
4198   Ветка препроцессора — #else
4199     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4203     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4204       Записывает в r_.m128i[0] значение simde_mm_sll_epi32(a_.m128i[0], count)
4205       Записывает в r_.m128i[1] значение simde_mm_sll_epi32(a_.m128i[1], count)
4206       Ветка препроцессора — #else
4207         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4210         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
4211         Если (shift > 31)
4212           Возвращает simde_mm256_setzero_si256()
4214         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4215           Записывает в r_.i32 значение a_.i32 << HEDLEY_STATIC_CAST(int32_t, shift)
4216           Ветка препроцессора — #else
4217             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4218             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4218             Фрагмент с неоднозначным синтаксисом — i++)
4219             Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i32[i] << (shift))
4224     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103043"></a>

## simde_mm256_sll_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sll_epi64(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4234–4265

```
4235 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4236   Возвращает _mm256_sll_epi64(a, count)
4237   Ветка препроцессора — #else
4238     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4242     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4243       Записывает в r_.m128i[0] значение simde_mm_sll_epi64(a_.m128i[0], count)
4244       Записывает в r_.m128i[1] значение simde_mm_sll_epi64(a_.m128i[1], count)
4245       Ветка препроцессора — #else
4246         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4249         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
4250         Если (shift > 63)
4251           Возвращает simde_mm256_setzero_si256()
4253         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4254           Записывает в r_.i64 значение a_.i64 << HEDLEY_STATIC_CAST(int64_t, shift)
4255           Ветка препроцессора — #else
4256             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4257             Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
4257             Фрагмент с неоднозначным синтаксисом — i++)
4258             Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i64[i] << (shift))
4263     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103044"></a>

## simde_mm256_slli_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4273 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_slli_epi16(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4273–4298

```
4279 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4283 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
4284   Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
4284   Записывает в sv значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, imm8))
4285   Цикл — for (size_t i = 0 ; i < (sizeof(a_.altivec_i16) / sizeof(a_.altivec_i16[0])) ; i++)
4286     Записывает в r_.altivec_i16[i] значение vec_sl(a_.altivec_i16[i], sv)
4288   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4289     Записывает в r_.i16 значение a_.i16 << HEDLEY_STATIC_CAST(int16_t, imm8)
4290     Ветка препроцессора — #else
4291       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4292       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
4292       Фрагмент с неоднозначным синтаксисом — i++)
4293       Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i16[i] << (imm8 & 0xff))
4297 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103045"></a>

## simde_mm256_slli_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4314 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_slli_epi32(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4314–4335

```
4316 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4320 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
4321   Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
4321   Записывает в sv значение vec_splats(HEDLEY_STATIC_CAST(unsigned int, imm8))
4322   Цикл — for (size_t i = 0 ; i < (sizeof(a_.altivec_i32) / sizeof(a_.altivec_i32[0])) ; i++)
4323     Записывает в r_.altivec_i32[i] значение vec_sl(a_.altivec_i32[i], sv)
4325   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4326     Записывает в r_.i32 значение a_.i32 << HEDLEY_STATIC_CAST(int32_t, imm8)
4327     Ветка препроцессора — #else
4328       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4329       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4329       Фрагмент с неоднозначным синтаксисом — i++)
4330       Записывает в r_.i32[i] значение a_.i32[i] << (imm8 & 0xff)
4334 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103046"></a>

## simde_mm256_slli_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4351 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_slli_epi64(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4351–4367

```
4353 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4357 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4358   Записывает в r_.i64 значение a_.i64 << HEDLEY_STATIC_CAST(int64_t, imm8)
4359   Ветка препроцессора — #else
4360     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4361     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
4361     Фрагмент с неоднозначным синтаксисом — i++)
4362     Записывает в r_.i64[i] значение a_.i64[i] << (imm8 & 0xff)
4366 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103047"></a>

## simde_mm256_slli_si256

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4383 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_slli_si256(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4383–4398

```
4385 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4389 Цикл — for (size_t h = 0 ; h < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; h++)
4390   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4391   Операция — i < (sizeof(r_.m128i_private[h].i8) / sizeof(r_.m128i_private[h].i8[0]))
4391   Фрагмент с неоднозначным синтаксисом — i++)
4392   Объявляет — const int e = HEDLEY_STATIC_CAST(int, i) - imm8;
4393   Записывает в r_.m128i_private[h].i8[i] значение (e >= 0) ? a_.m128i_private[h].i8[e] : 0
4397 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103048"></a>

## simde_mm_sllv_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4419 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_sllv_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 4419–4438

```
4420 Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), r_;
4425 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
4426   Записывает в r_.neon_u32 значение vshlq_u32(a_.neon_u32, vreinterpretq_s32_u32(b_.neon_u32))
4427   Записывает в r_.neon_u32 значение vandq_u32(r_.neon_u32, vcltq_u32(b_.neon_u32, vdupq_n_u32(32)))
4428   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4429     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (b_.u32 < UINT32_C(32))) & (a_.u32 << b_.u32)
4430     Ветка препроцессора — #else
4431       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4432       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
4432       Фрагмент с неоднозначным синтаксисом — i++)
4433       Записывает в r_.u32[i] значение (b_.u32[i] < 32) ? (a_.u32[i] << b_.u32[i]) : 0
4437 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103049"></a>

## simde_mm256_sllv_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sllv_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 4449–4468

```
4450 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
4455 Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4456   Записывает в r_.m128i[0] значение simde_mm_sllv_epi32(a_.m128i[0], b_.m128i[0])
4457   Записывает в r_.m128i[1] значение simde_mm_sllv_epi32(a_.m128i[1], b_.m128i[1])
4458   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4459     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (b_.u32 < 32)) & (a_.u32 << b_.u32)
4460     Ветка препроцессора — #else
4461       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4462       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
4462       Фрагмент с неоднозначным синтаксисом — i++)
4463       Записывает в r_.u32[i] значение (b_.u32[i] < 32) ? (a_.u32[i] << b_.u32[i]) : 0
4467 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103050"></a>

## simde_mm_sllv_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4479 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_sllv_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 4479–4498

```
4480 Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), r_;
4485 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
4486   Записывает в r_.neon_u64 значение vshlq_u64(a_.neon_u64, vreinterpretq_s64_u64(b_.neon_u64))
4487   Записывает в r_.neon_u64 значение vandq_u64(r_.neon_u64, vcltq_u64(b_.neon_u64, vdupq_n_u64(64)))
4488   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4489     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (b_.u64 < 64)) & (a_.u64 << b_.u64)
4490     Ветка препроцессора — #else
4491       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4492       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
4492       Фрагмент с неоднозначным синтаксисом — i++)
4493       Записывает в r_.u64[i] значение (b_.u64[i] < 64) ? (a_.u64[i] << b_.u64[i]) : 0
4497 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103051"></a>

## simde_mm256_sllv_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4509 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sllv_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 4509–4528

```
4510 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
4515 Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4516   Записывает в r_.m128i[0] значение simde_mm_sllv_epi64(a_.m128i[0], b_.m128i[0])
4517   Записывает в r_.m128i[1] значение simde_mm_sllv_epi64(a_.m128i[1], b_.m128i[1])
4518   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4519     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (b_.u64 < 64)) & (a_.u64 << b_.u64)
4520     Ветка препроцессора — #else
4521       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4522       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
4522       Фрагмент с неоднозначным синтаксисом — i++)
4523       Записывает в r_.u64[i] значение (b_.u64[i] < 64) ? (a_.u64[i] << b_.u64[i]) : 0
4527 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103052"></a>

## simde_mm256_sra_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4539 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sra_epi16(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4539–4570

```
4540 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4541   Возвращает _mm256_sra_epi16(a, count)
4542   Ветка препроцессора — #else
4543     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4547     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4548       Записывает в r_.m128i[0] значение simde_mm_sra_epi16(a_.m128i[0], count)
4549       Записывает в r_.m128i[1] значение simde_mm_sra_epi16(a_.m128i[1], count)
4550       Ветка препроцессора — #else
4551         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4554         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
4556         Если (shift > 15)
4556           Записывает в shift значение 15
4558         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4559           Записывает в r_.i16 значение a_.i16 >> HEDLEY_STATIC_CAST(int16_t, shift)
4560           Ветка препроцессора — #else
4561             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4562             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
4562             Фрагмент с неоднозначным синтаксисом — i++)
4563             Записывает в r_.i16[i] значение a_.i16[i] >> shift
4568     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103053"></a>

## simde_mm256_sra_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4578 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sra_epi32(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4578–4608

```
4579 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4580   Возвращает _mm256_sra_epi32(a, count)
4581   Ветка препроцессора — #else
4582     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4586     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4587       Записывает в r_.m128i[0] значение simde_mm_sra_epi32(a_.m128i[0], count)
4588       Записывает в r_.m128i[1] значение simde_mm_sra_epi32(a_.m128i[1], count)
4589       Ветка препроцессора — #else
4590         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4592         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
4594         Если (shift > 31)
4594           Записывает в shift значение 31
4596         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4597           Записывает в r_.i32 значение a_.i32 >> HEDLEY_STATIC_CAST(int16_t, shift)
4598           Ветка препроцессора — #else
4599             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4600             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4600             Фрагмент с неоднозначным синтаксисом — i++)
4601             Записывает в r_.i32[i] значение a_.i32[i] >> shift
4606     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103054"></a>

## simde_mm256_srai_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4616 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srai_epi16(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4616–4635

```
4618 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4621 Объявляет — unsigned int shift = HEDLEY_STATIC_CAST(unsigned int, imm8);
4623 Если (shift > 15)
4623   Записывает в shift значение 15
4625 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4626   Записывает в r_.i16 значение a_.i16 >> HEDLEY_STATIC_CAST(int16_t, shift)
4627   Ветка препроцессора — #else
4628     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4629     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
4629     Фрагмент с неоднозначным синтаксисом — i++)
4630     Записывает в r_.i16[i] значение a_.i16[i] >> shift
4634 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103055"></a>

## simde_mm256_srai_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4651 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srai_epi32(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4651–4670

```
4653 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4656 Объявляет — unsigned int shift = HEDLEY_STATIC_CAST(unsigned int, imm8);
4658 Если (shift > 31)
4658   Записывает в shift значение 31
4660 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4661   Записывает в r_.i32 значение a_.i32 >> HEDLEY_STATIC_CAST(int16_t, shift)
4662   Ветка препроцессора — #else
4663     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4664     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4664     Фрагмент с неоднозначным синтаксисом — i++)
4665     Записывает в r_.i32[i] значение a_.i32[i] >> shift
4669 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103056"></a>

## simde_mm_srav_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4686 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_srav_epi32(simde__m128i a,simde__m128i count)
```

AST с фрагментами · строки 4686–4708

```
4687 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4688   Возвращает _mm_srav_epi32(a, count)
4689   Ветка препроцессора — #else
4690     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), count_ = simde__m128i_to_private(count);
4695     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
4696       Объявляет — int32x4_t cnt = vreinterpretq_s32_u32(vminq_u32(count_.neon_u32, vdupq_n_u32(31)));
4697       Записывает в r_.neon_i32 значение vshlq_s32(a_.neon_i32, vnegq_s32(cnt))
4698       Ветка препроцессора — #else
4699         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4700         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4700         Фрагмент с неоднозначным синтаксисом — i++)
4701         Объявляет — uint32_t shift = HEDLEY_STATIC_CAST(uint32_t, count_.i32[i]);
4702         Записывает в r_.i32[i] значение a_.i32[i] >> HEDLEY_STATIC_CAST(int, shift > 31 ? 31 : shift)
4706     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103057"></a>

## simde_mm256_srav_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4716 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srav_epi32(simde__m256i a,simde__m256i count)
```

AST с фрагментами · строки 4716–4739

```
4717 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4718   Возвращает _mm256_srav_epi32(a, count)
4719   Ветка препроцессора — #else
4720     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), count_ = simde__m256i_to_private(count);
4725     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4726       Записывает в r_.m128i[0] значение simde_mm_srav_epi32(a_.m128i[0], count_.m128i[0])
4727       Записывает в r_.m128i[1] значение simde_mm_srav_epi32(a_.m128i[1], count_.m128i[1])
4728       Ветка препроцессора — #else
4729         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4730         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4730         Фрагмент с неоднозначным синтаксисом — i++)
4731         Объявляет — uint32_t shift = HEDLEY_STATIC_CAST(uint32_t, count_.i32[i]);
4732         Если (shift > 31)
4732           Записывает в shift значение 31
4733         Записывает в r_.i32[i] значение a_.i32[i] >> shift
4737     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103058"></a>

## simde_mm256_srl_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4747 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srl_epi16(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4747–4776

```
4748 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4749   Возвращает _mm256_srl_epi16(a, count)
4750   Ветка препроцессора — #else
4751     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4755     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4756       Записывает в r_.m128i[0] значение simde_mm_srl_epi16(a_.m128i[0], count)
4757       Записывает в r_.m128i[1] значение simde_mm_srl_epi16(a_.m128i[1], count)
4758       Ветка препроцессора — #else
4759         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4762         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t , (count_.i64[0] > 16 ? 16 : count_.i64[0]));
4764         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4765           Записывает в r_.u16 значение a_.u16 >> SIMDE_CAST_VECTOR_SHIFT_COUNT(16, shift)
4766           Ветка препроцессора — #else
4767             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4768             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
4768             Фрагмент с неоднозначным синтаксисом — i++)
4769             Записывает в r_.u16[i] значение a_.u16[i] >> (shift)
4774     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103059"></a>

## simde_mm256_srl_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4784 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srl_epi32(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4784–4813

```
4785 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4786   Возвращает _mm256_srl_epi32(a, count)
4787   Ветка препроцессора — #else
4788     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4792     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4793       Записывает в r_.m128i[0] значение simde_mm_srl_epi32(a_.m128i[0], count)
4794       Записывает в r_.m128i[1] значение simde_mm_srl_epi32(a_.m128i[1], count)
4795       Ветка препроцессора — #else
4796         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4799         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t , (count_.i64[0] > 32 ? 32 : count_.i64[0]));
4801         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4802           Записывает в r_.u32 значение a_.u32 >> SIMDE_CAST_VECTOR_SHIFT_COUNT(32, shift)
4803           Ветка препроцессора — #else
4804             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4805             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
4805             Фрагмент с неоднозначным синтаксисом — i++)
4806             Записывает в r_.u32[i] значение a_.u32[i] >> (shift)
4811     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103060"></a>

## simde_mm256_srl_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4821 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srl_epi64(simde__m256i a,simde__m128i count)
```

AST с фрагментами · строки 4821–4850

```
4822 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
4823   Возвращает _mm256_srl_epi64(a, count)
4824   Ветка препроцессора — #else
4825     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4829     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
4830       Записывает в r_.m128i[0] значение simde_mm_srl_epi64(a_.m128i[0], count)
4831       Записывает в r_.m128i[1] значение simde_mm_srl_epi64(a_.m128i[1], count)
4832       Ветка препроцессора — #else
4833         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
4836         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t , (count_.i64[0] > 64 ? 64 : count_.i64[0]));
4838         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4839           Записывает в r_.u64 значение a_.u64 >> SIMDE_CAST_VECTOR_SHIFT_COUNT(64, shift)
4840           Ветка препроцессора — #else
4841             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4842             Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
4842             Фрагмент с неоднозначным синтаксисом — i++)
4843             Записывает в r_.u64[i] значение a_.u64[i] >> (shift)
4848     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103061"></a>

## simde_mm256_srli_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4858 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srli_epi16(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4858–4888

```
4860 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4864 Если (imm8 > 15)
4865   Возвращает simde_mm256_setzero_si256()
4867 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
4868   Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
4868   Записывает в sv значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, imm8))
4869   Цикл — for (size_t i = 0 ; i < (sizeof(a_.altivec_u16) / sizeof(a_.altivec_u16[0])) ; i++)
4870     Записывает в r_.altivec_u16[i] значение vec_sr(a_.altivec_u16[i], sv)
4872   Ветка препроцессора — #else
4873     Если (HEDLEY_STATIC_CAST(unsigned int, imm8) > 15)
4874       Вызывает simde_memset(&r_, 0, sizeof(r_))
4875     Иначе
4876       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4877         Записывает в r_.u16 значение a_.u16 >> SIMDE_CAST_VECTOR_SHIFT_COUNT(16, imm8)
4878         Ветка препроцессора — #else
4879           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4880           Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
4880           Фрагмент с неоднозначным синтаксисом — i++)
4881           Записывает в r_.u16[i] значение a_.u16[i] >> imm8
4887 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103062"></a>

## simde_mm256_srli_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4904 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srli_epi32(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4904–4925

```
4906 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4910 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
4911   Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
4911   Записывает в sv значение vec_splats(HEDLEY_STATIC_CAST(unsigned int, imm8))
4912   Цикл — for (size_t i = 0 ; i < (sizeof(a_.altivec_u32) / sizeof(a_.altivec_u32[0])) ; i++)
4913     Записывает в r_.altivec_u32[i] значение vec_sr(a_.altivec_u32[i], sv)
4915   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4916     Записывает в r_.u32 значение a_.u32 >> SIMDE_CAST_VECTOR_SHIFT_COUNT(16, imm8)
4917     Ветка препроцессора — #else
4918       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4919       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
4919       Фрагмент с неоднозначным синтаксисом — i++)
4920       Записывает в r_.u32[i] значение a_.u32[i] >> imm8
4924 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103063"></a>

## simde_mm256_srli_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4941 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srli_epi64(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4941–4957

```
4943 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4947 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
4948   Записывает в r_.u64 значение a_.u64 >> SIMDE_CAST_VECTOR_SHIFT_COUNT(32, imm8)
4949   Ветка препроцессора — #else
4950     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4951     Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
4951     Фрагмент с неоднозначным синтаксисом — i++)
4952     Записывает в r_.u64[i] значение a_.u64[i] >> imm8
4956 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103064"></a>

## simde_mm256_srli_si256

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 4973 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srli_si256(simde__m256i a,const int imm8)
```

Границы Ctags с фрагментами · строки 4973–4988

```
4975 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
4979 Цикл — for (size_t h = 0 ; h < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; h++)
4980   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
4981   Операция — i < (sizeof(r_.m128i_private[h].i8) / sizeof(r_.m128i_private[h].i8[0]))
4981   Фрагмент с неоднозначным синтаксисом — i++)
4982   Объявляет — const int e = imm8 + HEDLEY_STATIC_CAST(int, i);
4983   Записывает в r_.m128i_private[h].i8[i] значение (e < 16) ? a_.m128i_private[h].i8[e] : 0
4987 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103065"></a>

## simde_mm_srlv_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5009 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_srlv_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 5009–5025

```
5010 Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), r_;
5015 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
5016   Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (b_.u32 < 32)) & (a_.u32 >> b_.u32)
5017   Ветка препроцессора — #else
5018     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5019     Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
5019     Фрагмент с неоднозначным синтаксисом — i++)
5020     Записывает в r_.u32[i] значение (b_.u32[i] < 32) ? (a_.u32[i] >> b_.u32[i]) : 0
5024 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103066"></a>

## simde_mm256_srlv_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5036 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srlv_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5036–5052

```
5037 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
5042 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
5043   Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (b_.u32 < 32)) & (a_.u32 >> b_.u32)
5044   Ветка препроцессора — #else
5045     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5046     Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
5046     Фрагмент с неоднозначным синтаксисом — i++)
5047     Записывает в r_.u32[i] значение (b_.u32[i] < 32) ? (a_.u32[i] >> b_.u32[i]) : 0
5051 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103067"></a>

## simde_mm_srlv_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5063 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_srlv_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 5063–5079

```
5064 Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), r_;
5069 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
5070   Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (b_.u64 < 64)) & (a_.u64 >> b_.u64)
5071   Ветка препроцессора — #else
5072     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5073     Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
5073     Фрагмент с неоднозначным синтаксисом — i++)
5074     Записывает в r_.u64[i] значение (b_.u64[i] < 64) ? (a_.u64[i] >> b_.u64[i]) : 0
5078 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103068"></a>

## simde_mm256_srlv_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5090 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srlv_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5090–5106

```
5091 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
5096 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
5097   Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (b_.u64 < 64)) & (a_.u64 >> b_.u64)
5098   Ветка препроцессора — #else
5099     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5100     Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
5100     Фрагмент с неоднозначным синтаксисом — i++)
5101     Записывает в r_.u64[i] значение (b_.u64[i] < 64) ? (a_.u64[i] >> b_.u64[i]) : 0
5105 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103069"></a>

## simde_mm256_stream_load_si256

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_stream_load_si256(const simde__m256i * mem_addr)
```

AST с фрагментами · строки 5117–5125

```
5118 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5119   Возвращает _mm256_stream_load_si256(HEDLEY_CONST_CAST(simde__m256i*, mem_addr))
5120   Ветка препроцессора — #else
5121     Объявляет — simde__m256i r;
5122     Вызывает simde_memcpy(&r, SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m256i), sizeof(r))
5123     Возвращает r
```

<a id="sym-2103070"></a>

## simde_mm256_sub_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5132 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sub_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5132–5155

```
5133 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5134   Возвращает _mm256_sub_epi8(a, b)
5135   Ветка препроцессора — #else
5136     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5141     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5142       Записывает в r_.m128i[0] значение simde_mm_sub_epi8(a_.m128i[0], b_.m128i[0])
5143       Записывает в r_.m128i[1] значение simde_mm_sub_epi8(a_.m128i[1], b_.m128i[1])
5144       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
5145         Записывает в r_.i8 значение a_.i8 - b_.i8
5146         Ветка препроцессора — #else
5147           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5148           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
5148           Фрагмент с неоднозначным синтаксисом — i++)
5149           Записывает в r_.i8[i] значение a_.i8[i] - b_.i8[i]
5153     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103071"></a>

## simde_mm256_sub_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5163 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sub_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5163–5186

```
5164 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5165   Возвращает _mm256_sub_epi16(a, b)
5166   Ветка препроцессора — #else
5167     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5172     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5173       Записывает в r_.m128i[0] значение simde_mm_sub_epi16(a_.m128i[0], b_.m128i[0])
5174       Записывает в r_.m128i[1] значение simde_mm_sub_epi16(a_.m128i[1], b_.m128i[1])
5175       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
5176         Записывает в r_.i16 значение a_.i16 - b_.i16
5177         Ветка препроцессора — #else
5178           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5179           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
5179           Фрагмент с неоднозначным синтаксисом — i++)
5180           Записывает в r_.i16[i] значение a_.i16[i] - b_.i16[i]
5184     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103072"></a>

## simde_mm256_hsub_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5194 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_hsub_epi16(simde__m256i a,simde__m256i b)
```

AST · строки 5194–5200

```
5195 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5196   Возвращает _mm256_hsub_epi16(a, b)
5197   Ветка препроцессора — #else
5198     Возвращает simde_mm256_sub_epi16(simde_x_mm256_deinterleaveeven_epi16(a, b), simde_x_mm256_deinterleaveodd_epi16(a, b))
```

<a id="sym-2103073"></a>

## simde_mm256_sub_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5208 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sub_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5208–5231

```
5209 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5210   Возвращает _mm256_sub_epi32(a, b)
5211   Ветка препроцессора — #else
5212     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5217     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5218       Записывает в r_.m128i[0] значение simde_mm_sub_epi32(a_.m128i[0], b_.m128i[0])
5219       Записывает в r_.m128i[1] значение simde_mm_sub_epi32(a_.m128i[1], b_.m128i[1])
5220       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
5221         Записывает в r_.i32 значение a_.i32 - b_.i32
5222         Ветка препроцессора — #else
5223           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5224           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
5224           Фрагмент с неоднозначным синтаксисом — i++)
5225           Записывает в r_.i32[i] значение a_.i32[i] - b_.i32[i]
5229     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103074"></a>

## simde_mm256_hsub_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5239 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_hsub_epi32(simde__m256i a,simde__m256i b)
```

AST · строки 5239–5245

```
5240 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5241   Возвращает _mm256_hsub_epi32(a, b)
5242   Ветка препроцессора — #else
5243     Возвращает simde_mm256_sub_epi32(simde_x_mm256_deinterleaveeven_epi32(a, b), simde_x_mm256_deinterleaveodd_epi32(a, b))
```

<a id="sym-2103075"></a>

## simde_mm256_sub_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_sub_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5253–5276

```
5254 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5255   Возвращает _mm256_sub_epi64(a, b)
5256   Ветка препроцессора — #else
5257     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5262     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5263       Записывает в r_.m128i[0] значение simde_mm_sub_epi64(a_.m128i[0], b_.m128i[0])
5264       Записывает в r_.m128i[1] значение simde_mm_sub_epi64(a_.m128i[1], b_.m128i[1])
5265       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
5266         Записывает в r_.i64 значение a_.i64 - b_.i64
5267         Ветка препроцессора — #else
5268           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5269           Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
5269           Фрагмент с неоднозначным синтаксисом — i++)
5270           Записывает в r_.i64[i] значение a_.i64[i] - b_.i64[i]
5274     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103076"></a>

## simde_x_mm256_sub_epu32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_sub_epu32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5284–5303

```
5285 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5290 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
5291   Записывает в r_.u32 значение a_.u32 - b_.u32
5292   Ветка препроцессора — #elif SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5293     Записывает в r_.m128i[0] значение simde_x_mm_sub_epu32(a_.m128i[0], b_.m128i[0])
5294     Записывает в r_.m128i[1] значение simde_x_mm_sub_epu32(a_.m128i[1], b_.m128i[1])
5295     Ветка препроцессора — #else
5296       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5297       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
5297       Фрагмент с неоднозначным синтаксисом — i++)
5298       Записывает в r_.u32[i] значение a_.u32[i] - b_.u32[i]
5302 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103077"></a>

## simde_mm256_subs_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_subs_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5307–5328

```
5308 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5309   Возвращает _mm256_subs_epi8(a, b)
5310   Ветка препроцессора — #else
5311     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5316     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5317       Записывает в r_.m128i[0] значение simde_mm_subs_epi8(a_.m128i[0], b_.m128i[0])
5318       Записывает в r_.m128i[1] значение simde_mm_subs_epi8(a_.m128i[1], b_.m128i[1])
5319       Ветка препроцессора — #else
5320         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5321         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
5321         Фрагмент с неоднозначным синтаксисом — i++)
5322         Записывает в r_.i8[i] значение simde_math_subs_i8(a_.i8[i], b_.i8[i])
5326     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103078"></a>

## simde_mm256_subs_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_subs_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5336–5357

```
5337 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5338   Возвращает _mm256_subs_epi16(a, b)
5339   Ветка препроцессора — #else
5340     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5345     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5346       Записывает в r_.m128i[0] значение simde_mm_subs_epi16(a_.m128i[0], b_.m128i[0])
5347       Записывает в r_.m128i[1] значение simde_mm_subs_epi16(a_.m128i[1], b_.m128i[1])
5348       Ветка препроцессора — #else
5349         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5350         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
5350         Фрагмент с неоднозначным синтаксисом — i++)
5351         Записывает в r_.i16[i] значение simde_math_subs_i16(a_.i16[i], b_.i16[i])
5355     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103079"></a>

## simde_mm256_hsubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5365 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_hsubs_epi16(simde__m256i a,simde__m256i b)
```

AST · строки 5365–5371

```
5366 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5367   Возвращает _mm256_hsubs_epi16(a, b)
5368   Ветка препроцессора — #else
5369     Возвращает simde_mm256_subs_epi16(simde_x_mm256_deinterleaveeven_epi16(a, b), simde_x_mm256_deinterleaveodd_epi16(a, b))
```

<a id="sym-2103080"></a>

## simde_mm256_subs_epu8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5379 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_subs_epu8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5379–5400

```
5380 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5381   Возвращает _mm256_subs_epu8(a, b)
5382   Ветка препроцессора — #else
5383     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5388     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5389       Записывает в r_.m128i[0] значение simde_mm_subs_epu8(a_.m128i[0], b_.m128i[0])
5390       Записывает в r_.m128i[1] значение simde_mm_subs_epu8(a_.m128i[1], b_.m128i[1])
5391       Ветка препроцессора — #else
5392         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5393         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
5393         Фрагмент с неоднозначным синтаксисом — i++)
5394         Записывает в r_.u8[i] значение simde_math_subs_u8(a_.u8[i], b_.u8[i])
5398     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103081"></a>

## simde_mm256_subs_epu16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5408 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_subs_epu16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5408–5429

```
5409 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5410   Возвращает _mm256_subs_epu16(a, b)
5411   Ветка препроцессора — #else
5412     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5417     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5418       Записывает в r_.m128i[0] значение simde_mm_subs_epu16(a_.m128i[0], b_.m128i[0])
5419       Записывает в r_.m128i[1] значение simde_mm_subs_epu16(a_.m128i[1], b_.m128i[1])
5420       Ветка препроцессора — #else
5421         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5422         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
5422         Фрагмент с неоднозначным синтаксисом — i++)
5423         Записывает в r_.u16[i] значение simde_math_subs_u16(a_.u16[i], b_.u16[i])
5427     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103082"></a>

## simde_x_mm256_test_all_ones

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5437 · function

```
SIMDE_FUNCTION_ATTRIBUTES int simde_x_mm256_test_all_ones(simde__m256i a)
```

AST с фрагментами · строки 5437–5450

```
5438 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
5439 Объявляет — int r;
5440 Объявляет — int_fast32_t r_ = ~HEDLEY_STATIC_CAST(int_fast32_t, 0);
5442 Вызывает SIMDE_VECTORIZE_REDUCTION(&:r_)
5443 Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32f) / sizeof(a_.i32f[0])) ; i++)
5444   Обновляет r_ операцией &= с a_.i32f[i]
5447 Записывает в r значение (r_ == ~HEDLEY_STATIC_CAST(int_fast32_t, 0))
5449 Возвращает r
```

<a id="sym-2103083"></a>

## simde_mm256_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpacklo_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5454–5482

```
5455 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5456   Возвращает _mm256_unpacklo_epi8(a, b)
5457   Ветка препроцессора — #else
5458     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5463     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5464       Записывает в r_.m128i[0] значение simde_mm_unpacklo_epi8(a_.m128i[0], b_.m128i[0])
5465       Записывает в r_.m128i[1] значение simde_mm_unpacklo_epi8(a_.m128i[1], b_.m128i[1])
5466       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5467         Записывает в r_.i8 значение SIMDE_SHUFFLE_VECTOR_(8, 32, a_.i8, b_.i8, 0, 32, 1, 33, 2, 34, 3, 35, 4, 36, 5, 37, 6, 38, 7, 39, 16, 48, 17, 49, 18, 50, 19, 51, 20, 52, 21, 53, 22, 54, 23, 55)
5472         Ветка препроцессора — #else
5473           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5474           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]) / 2)
5474           Фрагмент с неоднозначным синтаксисом — i++)
5475           Записывает в r_.i8[2 * i] значение a_.i8[i + ~(~i | 7)]
5476           Записывает в r_.i8[2 * i + 1] значение b_.i8[i + ~(~i | 7)]
5480     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103084"></a>

## simde_mm256_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5490 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpacklo_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5490–5515

```
5491 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5492   Возвращает _mm256_unpacklo_epi16(a, b)
5493   Ветка препроцессора — #else
5494     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5499     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5500       Записывает в r_.m128i[0] значение simde_mm_unpacklo_epi16(a_.m128i[0], b_.m128i[0])
5501       Записывает в r_.m128i[1] значение simde_mm_unpacklo_epi16(a_.m128i[1], b_.m128i[1])
5502       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5503         Записывает в r_.i16 значение SIMDE_SHUFFLE_VECTOR_(16, 32, a_.i16, b_.i16, 0, 16, 1, 17, 2, 18, 3, 19, 8, 24, 9, 25, 10, 26, 11, 27)
5505         Ветка препроцессора — #else
5506           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5507           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]) / 2)
5507           Фрагмент с неоднозначным синтаксисом — i++)
5508           Записывает в r_.i16[2 * i] значение a_.i16[i + ~(~i | 3)]
5509           Записывает в r_.i16[2 * i + 1] значение b_.i16[i + ~(~i | 3)]
5513     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103085"></a>

## simde_mm256_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5523 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpacklo_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5523–5548

```
5524 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5525   Возвращает _mm256_unpacklo_epi32(a, b)
5526   Ветка препроцессора — #else
5527     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5532     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5533       Записывает в r_.m128i[0] значение simde_mm_unpacklo_epi32(a_.m128i[0], b_.m128i[0])
5534       Записывает в r_.m128i[1] значение simde_mm_unpacklo_epi32(a_.m128i[1], b_.m128i[1])
5535       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5536         Записывает в r_.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 32, a_.i32, b_.i32, 0, 8, 1, 9, 4, 12, 5, 13)
5538         Ветка препроцессора — #else
5539           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5540           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]) / 2)
5540           Фрагмент с неоднозначным синтаксисом — i++)
5541           Записывает в r_.i32[2 * i] значение a_.i32[i + ~(~i | 1)]
5542           Записывает в r_.i32[2 * i + 1] значение b_.i32[i + ~(~i | 1)]
5546     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103086"></a>

## simde_mm256_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5556 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpacklo_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5556–5580

```
5557 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5558   Возвращает _mm256_unpacklo_epi64(a, b)
5559   Ветка препроцессора — #else
5560     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5565     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5566       Записывает в r_.m128i[0] значение simde_mm_unpacklo_epi64(a_.m128i[0], b_.m128i[0])
5567       Записывает в r_.m128i[1] значение simde_mm_unpacklo_epi64(a_.m128i[1], b_.m128i[1])
5568       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5569         Записывает в r_.i64 значение SIMDE_SHUFFLE_VECTOR_(64, 32, a_.i64, b_.i64, 0, 4, 2, 6)
5570         Ветка препроцессора — #else
5571           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5572           Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]) / 2)
5572           Фрагмент с неоднозначным синтаксисом — i++)
5573           Записывает в r_.i64[2 * i] значение a_.i64[2 * i]
5574           Записывает в r_.i64[2 * i + 1] значение b_.i64[2 * i]
5578     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103087"></a>

## simde_mm256_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5588 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpackhi_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5588–5616

```
5589 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5590   Возвращает _mm256_unpackhi_epi8(a, b)
5591   Ветка препроцессора — #else
5592     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5597     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5598       Записывает в r_.m128i[0] значение simde_mm_unpackhi_epi8(a_.m128i[0], b_.m128i[0])
5599       Записывает в r_.m128i[1] значение simde_mm_unpackhi_epi8(a_.m128i[1], b_.m128i[1])
5600       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5601         Записывает в r_.i8 значение SIMDE_SHUFFLE_VECTOR_(8, 32, a_.i8, b_.i8, 8, 40, 9, 41, 10, 42, 11, 43, 12, 44, 13, 45, 14, 46, 15, 47, 24, 56, 25, 57, 26, 58, 27, 59, 28, 60, 29, 61, 30, 62, 31, 63)
5606         Ветка препроцессора — #else
5607           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5608           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]) / 2)
5608           Фрагмент с неоднозначным синтаксисом — i++)
5609           Записывает в r_.i8[2 * i] значение a_.i8[i + 8 + ~(~i | 7)]
5610           Записывает в r_.i8[2 * i + 1] значение b_.i8[i + 8 + ~(~i | 7)]
5614     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103088"></a>

## simde_mm256_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5624 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpackhi_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5624–5650

```
5625 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5626   Возвращает _mm256_unpackhi_epi16(a, b)
5627   Ветка препроцессора — #else
5628     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5633     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5634       Записывает в r_.m128i[0] значение simde_mm_unpackhi_epi16(a_.m128i[0], b_.m128i[0])
5635       Записывает в r_.m128i[1] значение simde_mm_unpackhi_epi16(a_.m128i[1], b_.m128i[1])
5636       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5637         Записывает в r_.i16 значение SIMDE_SHUFFLE_VECTOR_(16, 32, a_.i16, b_.i16, 4, 20, 5, 21, 6, 22, 7, 23, 12, 28, 13, 29, 14, 30, 15, 31)
5640         Ветка препроцессора — #else
5641           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5642           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]) / 2)
5642           Фрагмент с неоднозначным синтаксисом — i++)
5643           Записывает в r_.i16[2 * i] значение a_.i16[i + 4 + ~(~i | 3)]
5644           Записывает в r_.i16[2 * i + 1] значение b_.i16[i + 4 + ~(~i | 3)]
5648     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103089"></a>

## simde_mm256_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5658 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpackhi_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5658–5683

```
5659 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5660   Возвращает _mm256_unpackhi_epi32(a, b)
5661   Ветка препроцессора — #else
5662     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5667     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5668       Записывает в r_.m128i[0] значение simde_mm_unpackhi_epi32(a_.m128i[0], b_.m128i[0])
5669       Записывает в r_.m128i[1] значение simde_mm_unpackhi_epi32(a_.m128i[1], b_.m128i[1])
5670       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5671         Записывает в r_.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 32, a_.i32, b_.i32, 2, 10, 3, 11, 6, 14, 7, 15)
5673         Ветка препроцессора — #else
5674           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5675           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]) / 2)
5675           Фрагмент с неоднозначным синтаксисом — i++)
5676           Записывает в r_.i32[2 * i] значение a_.i32[i + 2 + ~(~i | 1)]
5677           Записывает в r_.i32[2 * i + 1] значение b_.i32[i + 2 + ~(~i | 1)]
5681     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103090"></a>

## simde_mm256_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5691 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_unpackhi_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5691–5715

```
5692 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5693   Возвращает _mm256_unpackhi_epi64(a, b)
5694   Ветка препроцессора — #else
5695     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5700     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5701       Записывает в r_.m128i[0] значение simde_mm_unpackhi_epi64(a_.m128i[0], b_.m128i[0])
5702       Записывает в r_.m128i[1] значение simde_mm_unpackhi_epi64(a_.m128i[1], b_.m128i[1])
5703       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
5704         Записывает в r_.i64 значение SIMDE_SHUFFLE_VECTOR_(64, 32, a_.i64, b_.i64, 1, 5, 3, 7)
5705         Ветка препроцессора — #else
5706           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5707           Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]) / 2)
5707           Фрагмент с неоднозначным синтаксисом — i++)
5708           Записывает в r_.i64[2 * i] значение a_.i64[2 * i + 1]
5709           Записывает в r_.i64[2 * i + 1] значение b_.i64[2 * i + 1]
5713     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103091"></a>

## simde_mm256_xor_si256

Source/ThirdParty/simde/include/simde/x86/avx2.h, строка 5723 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_xor_si256(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 5723–5746

```
5724 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
5725   Возвращает _mm256_xor_si256(a, b)
5726   Ветка препроцессора — #else
5727     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
5732     Ветка препроцессора — #if SIMDE_NATURAL_INT_VECTOR_SIZE_LE(128)
5733       Записывает в r_.m128i[0] значение simde_mm_xor_si128(a_.m128i[0], b_.m128i[0])
5734       Записывает в r_.m128i[1] значение simde_mm_xor_si128(a_.m128i[1], b_.m128i[1])
5735       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
5736         Записывает в r_.i32f значение a_.i32f ^ b_.i32f
5737         Ветка препроцессора — #else
5738           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
5739           Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
5739           Фрагмент с неоднозначным синтаксисом — i++)
5740           Записывает в r_.i64[i] значение a_.i64[i] ^ b_.i64[i]
5744     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103092"></a>

## simde_mm_2intersect_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/2intersect.h, строка 39 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_mm_2intersect_epi32(simde__m128i a,simde__m128i b,simde__mmask8 * k1,simde__mmask8 * k2)
```

AST с фрагментами · строки 39–66

```
40 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VP2INTERSECT_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
41   Вызывает _mm_2intersect_epi32(a, b, k1, k2)
42   Ветка препроцессора — #else
43     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
46     Объявляет — simde__mmask8 k1_ = 0, k2_ = 0;
50     Цикл — for (size_t i = 0 ; i < sizeof(a_.i32) / sizeof(a_.i32[0]) ; i++)
51       Ветка препроцессора — #if defined(SIMDE_ENABLE_OPENMP)
52         Операция — #pragma omp simd reduction(|:k1_) reduction(|:k2_)
53         Ветка препроцессора — #else
54           Операция — SIMDE_VECTORIZE
56       Цикл — for (size_t j = 0 ; j < sizeof(b_.i32) / sizeof(b_.i32[0]) ; j++)
57         Объявляет — const int32_t m = a_.i32[i] == b_.i32[j];
58         Обновляет k1_ операцией |= с m << i
59         Обновляет k2_ операцией |= с m << j
63     Записывает в *k1 значение k1_
64     Записывает в *k2 значение k2_
```

<a id="sym-2103093"></a>

## simde_mm_2intersect_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/2intersect.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm_2intersect_epi64(simde__m128i a,simde__m128i b,simde__mmask8 * k1,simde__mmask8 * k2)
```

AST с фрагментами · строки 74–101

```
75 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VP2INTERSECT_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
76   Вызывает _mm_2intersect_epi64(a, b, k1, k2)
77   Ветка препроцессора — #else
78     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
81     Объявляет — simde__mmask8 k1_ = 0, k2_ = 0;
85     Цикл — for (size_t i = 0 ; i < sizeof(a_.i64) / sizeof(a_.i64[0]) ; i++)
86       Ветка препроцессора — #if defined(SIMDE_ENABLE_OPENMP)
87         Операция — #pragma omp simd reduction(|:k1_) reduction(|:k2_)
88         Ветка препроцессора — #else
89           Операция — SIMDE_VECTORIZE
91       Цикл — for (size_t j = 0 ; j < sizeof(b_.i64) / sizeof(b_.i64[0]) ; j++)
92         Объявляет — const int32_t m = a_.i64[i] == b_.i64[j];
93         Обновляет k1_ операцией |= с m << i
94         Обновляет k2_ операцией |= с m << j
98     Записывает в *k1 значение k1_
99     Записывает в *k2 значение k2_
```

<a id="sym-2103094"></a>

## simde_mm256_2intersect_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/2intersect.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_2intersect_epi32(simde__m256i a,simde__m256i b,simde__mmask8 * k1,simde__mmask8 * k2)
```

AST с фрагментами · строки 109–136

```
110 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VP2INTERSECT_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
111   Вызывает _mm256_2intersect_epi32(a, b, k1, k2)
112   Ветка препроцессора — #else
113     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
116     Объявляет — simde__mmask8 k1_ = 0, k2_ = 0;
120     Цикл — for (size_t i = 0 ; i < sizeof(a_.i32) / sizeof(a_.i32[0]) ; i++)
121       Ветка препроцессора — #if defined(SIMDE_ENABLE_OPENMP)
122         Операция — #pragma omp simd reduction(|:k1_) reduction(|:k2_)
123         Ветка препроцессора — #else
124           Операция — SIMDE_VECTORIZE
126       Цикл — for (size_t j = 0 ; j < sizeof(b_.i32) / sizeof(b_.i32[0]) ; j++)
127         Объявляет — const int32_t m = a_.i32[i] == b_.i32[j];
128         Обновляет k1_ операцией |= с m << i
129         Обновляет k2_ операцией |= с m << j
133     Записывает в *k1 значение k1_
134     Записывает в *k2 значение k2_
```

<a id="sym-2103095"></a>

## simde_mm256_2intersect_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/2intersect.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_2intersect_epi64(simde__m256i a,simde__m256i b,simde__mmask8 * k1,simde__mmask8 * k2)
```

AST с фрагментами · строки 144–171

```
145 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VP2INTERSECT_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
146   Вызывает _mm256_2intersect_epi64(a, b, k1, k2)
147   Ветка препроцессора — #else
148     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
151     Объявляет — simde__mmask8 k1_ = 0, k2_ = 0;
155     Цикл — for (size_t i = 0 ; i < sizeof(a_.i64) / sizeof(a_.i64[0]) ; i++)
156       Ветка препроцессора — #if defined(SIMDE_ENABLE_OPENMP)
157         Операция — #pragma omp simd reduction(|:k1_) reduction(|:k2_)
158         Ветка препроцессора — #else
159           Операция — SIMDE_VECTORIZE
161       Цикл — for (size_t j = 0 ; j < sizeof(b_.i64) / sizeof(b_.i64[0]) ; j++)
162         Объявляет — const int32_t m = a_.i64[i] == b_.i64[j];
163         Обновляет k1_ операцией |= с m << i
164         Обновляет k2_ операцией |= с m << j
168     Записывает в *k1 значение k1_
169     Записывает в *k2 значение k2_
```

<a id="sym-2103096"></a>

## simde_mm512_2intersect_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/2intersect.h, строка 179 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_2intersect_epi32(simde__m512i a,simde__m512i b,simde__mmask16 * k1,simde__mmask16 * k2)
```

AST с фрагментами · строки 179–206

```
180 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VP2INTERSECT_NATIVE)
181   Вызывает _mm512_2intersect_epi32(a, b, k1, k2)
182   Ветка препроцессора — #else
183     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
186     Объявляет — simde__mmask16 k1_ = 0, k2_ = 0;
190     Цикл — for (size_t i = 0 ; i < sizeof(a_.i32) / sizeof(a_.i32[0]) ; i++)
191       Ветка препроцессора — #if defined(SIMDE_ENABLE_OPENMP)
192         Операция — #pragma omp simd reduction(|:k1_) reduction(|:k2_)
193         Ветка препроцессора — #else
194           Операция — SIMDE_VECTORIZE
196       Цикл — for (size_t j = 0 ; j < sizeof(b_.i32) / sizeof(b_.i32[0]) ; j++)
197         Объявляет — const int32_t m = a_.i32[i] == b_.i32[j];
198         Обновляет k1_ операцией |= с m << i
199         Обновляет k2_ операцией |= с m << j
203     Записывает в *k1 значение k1_
204     Записывает в *k2 значение k2_
```

<a id="sym-2103097"></a>

## simde_mm512_2intersect_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/2intersect.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_2intersect_epi64(simde__m512i a,simde__m512i b,simde__mmask8 * k1,simde__mmask8 * k2)
```

AST с фрагментами · строки 214–241

```
215 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VP2INTERSECT_NATIVE)
216   Вызывает _mm512_2intersect_epi64(a, b, k1, k2)
217   Ветка препроцессора — #else
218     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
221     Объявляет — simde__mmask8 k1_ = 0, k2_ = 0;
225     Цикл — for (size_t i = 0 ; i < sizeof(a_.i64) / sizeof(a_.i64[0]) ; i++)
226       Ветка препроцессора — #if defined(SIMDE_ENABLE_OPENMP)
227         Операция — #pragma omp simd reduction(|:k1_) reduction(|:k2_)
228         Ветка препроцессора — #else
229           Операция — SIMDE_VECTORIZE
231       Цикл — for (size_t j = 0 ; j < sizeof(b_.i64) / sizeof(b_.i64[0]) ; j++)
232         Объявляет — const int32_t m = a_.i64[i] == b_.i64[j];
233         Обновляет k1_ операцией |= с m << i
234         Обновляет k2_ операцией |= с m << j
238     Записывает в *k1 значение k1_
239     Записывает в *k2 значение k2_
```

<a id="sym-2103098"></a>

## simde_mm512_4dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/4dpwssd.h, строка 16 · function

```
simde_mm512_4dpwssd_epi32(simde__m512i src,simde__m512i a0,simde__m512i a1,simde__m512i a2,simde__m512i a3,simde__m128i * b)
```

AST · строки 16–30

```
17 Ветка препроцессора — #if defined(SIMDE_X86_AVX5124VNNIW_NATIVE)
18   Возвращает _mm512_4dpwssd_epi32(src, a0, a1, a2, a3, b)
19   Ветка препроцессора — #else
20     Объявляет — simde__m128i_private bv = simde__m128i_to_private(simde_mm_loadu_epi32(b));
21     Объявляет — simde__m512i r;
23     Записывает в r значение simde_mm512_dpwssd_epi32(src, a0, simde_mm512_set1_epi32(bv.i32[0]))
24     Записывает в r значение simde_mm512_add_epi32(simde_mm512_dpwssd_epi32(src, a1, simde_mm512_set1_epi32(bv.i32[1])), r)
25     Записывает в r значение simde_mm512_add_epi32(simde_mm512_dpwssd_epi32(src, a2, simde_mm512_set1_epi32(bv.i32[2])), r)
26     Записывает в r значение simde_mm512_add_epi32(simde_mm512_dpwssd_epi32(src, a3, simde_mm512_set1_epi32(bv.i32[3])), r)
28     Возвращает r
```

<a id="sym-2103099"></a>

## simde_mm512_mask_4dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/4dpwssd.h, строка 38 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_4dpwssd_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a0,simde__m512i a1,simde__m512i a2,simde__m512i a3,simde__m128i * b)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX5124VNNIW_NATIVE)
40   Возвращает _mm512_mask_4dpwssd_epi32(src, k, a0, a1, a2, a3, b)
41   Ветка препроцессора — #else
42     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_4dpwssd_epi32(src, a0, a1, a2, a3, b))
```

<a id="sym-2103100"></a>

## simde_mm512_maskz_4dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/4dpwssd.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_4dpwssd_epi32(simde__mmask16 k,simde__m512i src,simde__m512i a0,simde__m512i a1,simde__m512i a2,simde__m512i a3,simde__m128i * b)
```

AST · строки 52–58

```
53 Ветка препроцессора — #if defined(SIMDE_X86_AVX5124VNNIW_NATIVE)
54   Возвращает _mm512_mask_4dpwssd_epi32(k, src, a0, a1, a2, a3, b)
55   Ветка препроцессора — #else
56     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_4dpwssd_epi32(src, a0, a1, a2, a3, b))
```

<a id="sym-2103101"></a>

## simde_mm512_4dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/4dpwssds.h, строка 16 · function

```
simde_mm512_4dpwssds_epi32(simde__m512i src,simde__m512i a0,simde__m512i a1,simde__m512i a2,simde__m512i a3,simde__m128i * b)
```

AST · строки 16–30

```
17 Ветка препроцессора — #if defined(SIMDE_X86_AVX5124VNNIW_NATIVE)
18   Возвращает _mm512_4dpwssds_epi32(src, a0, a1, a2, a3, b)
19   Ветка препроцессора — #else
20     Объявляет — simde__m128i_private bv = simde__m128i_to_private(simde_mm_loadu_epi32(b));
21     Объявляет — simde__m512i r;
23     Записывает в r значение simde_mm512_dpwssds_epi32(src, a0, simde_mm512_set1_epi32(bv.i32[0]))
24     Записывает в r значение simde_x_mm512_adds_epi32(simde_mm512_dpwssds_epi32(src, a1, simde_mm512_set1_epi32(bv.i32[1])), r)
25     Записывает в r значение simde_x_mm512_adds_epi32(simde_mm512_dpwssds_epi32(src, a2, simde_mm512_set1_epi32(bv.i32[2])), r)
26     Записывает в r значение simde_x_mm512_adds_epi32(simde_mm512_dpwssds_epi32(src, a3, simde_mm512_set1_epi32(bv.i32[3])), r)
28     Возвращает r
```

<a id="sym-2103102"></a>

## simde_mm512_mask_4dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/4dpwssds.h, строка 38 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_4dpwssds_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a0,simde__m512i a1,simde__m512i a2,simde__m512i a3,simde__m128i * b)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX5124VNNIW_NATIVE)
40   Возвращает _mm512_mask_4dpwssds_epi32(src, k, a0, a1, a2, a3, b)
41   Ветка препроцессора — #else
42     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_4dpwssds_epi32(src, a0, a1, a2, a3, b))
```

<a id="sym-2103103"></a>

## simde_mm512_maskz_4dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/4dpwssds.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_4dpwssds_epi32(simde__mmask16 k,simde__m512i src,simde__m512i a0,simde__m512i a1,simde__m512i a2,simde__m512i a3,simde__m128i * b)
```

AST · строки 52–58

```
53 Ветка препроцессора — #if defined(SIMDE_X86_AVX5124VNNIW_NATIVE)
54   Возвращает _mm512_mask_4dpwssds_epi32(k, src, a0, a1, a2, a3, b)
55   Ветка препроцессора — #else
56     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_4dpwssds_epi32(src, a0, a1, a2, a3, b))
```

<a id="sym-2103104"></a>

## simde_mm_mask_abs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 41 · function

```
simde_mm_mask_abs_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm_mask_abs_epi8(src, k, a)
44   Ветка препроцессора — #else
45     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_abs_epi8(a))
```

<a id="sym-2103105"></a>

## simde_mm_maskz_abs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_abs_epi8(simde__mmask16 k,simde__m128i a)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
57   Возвращает _mm_maskz_abs_epi8(k, a)
58   Ветка препроцессора — #else
59     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_abs_epi8(a))
```

<a id="sym-2103106"></a>

## simde_mm_mask_abs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_abs_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
71   Возвращает _mm_mask_abs_epi16(src, k, a)
72   Ветка препроцессора — #else
73     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_abs_epi16(a))
```

<a id="sym-2103107"></a>

## simde_mm_maskz_abs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_abs_epi16(simde__mmask8 k,simde__m128i a)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
85   Возвращает _mm_maskz_abs_epi16(k, a)
86   Ветка препроцессора — #else
87     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_abs_epi16(a))
```

<a id="sym-2103108"></a>

## simde_mm_mask_abs_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_abs_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
99   Возвращает _mm_mask_abs_epi32(src, k, a)
100   Ветка препроцессора — #else
101     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_abs_epi32(a))
```

<a id="sym-2103109"></a>

## simde_mm_maskz_abs_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_abs_epi32(simde__mmask8 k,simde__m128i a)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
113   Возвращает _mm_maskz_abs_epi32(k, a)
114   Ветка препроцессора — #else
115     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_abs_epi32(a))
```

<a id="sym-2103110"></a>

## simde_mm_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_abs_epi64(simde__m128i a)
```

AST с фрагментами · строки 125–158

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
127   Возвращает _mm_abs_epi64(a)
128   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
129     Объявляет — const __m128i m = _mm_srai_epi32(_mm_shuffle_epi32(a, 0xF5), 31);
130     Возвращает _mm_sub_epi64(_mm_xor_si128(a, m), m)
131     Ветка препроцессора — #else
132       Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
136       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
137         Записывает в r_.neon_i64 значение vabsq_s64(a_.neon_i64)
138         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
139           Объявляет — const int64x2_t m = vshrq_n_s64(a_.neon_i64, 63);
140           Записывает в r_.neon_i64 значение vsubq_s64(veorq_s64(a_.neon_i64, m), m)
141           Ветка препроцессора — #elif (defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && !defined(HEDLEY_IBM_VERSION)) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
142             Записывает в r_.altivec_i64 значение vec_abs(a_.altivec_i64)
143             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
144               Записывает в r_.wasm_v128 значение wasm_i64x2_abs(a_.wasm_v128)
145               Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
146                 Обновляет __typeof__(r_.i64) операцией z = с { 0, }
147                 Обновляет __typeof__(r_.i64) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), a_.i64 < z)
148                 Записывает в r_.i64 значение (-a_.i64 & m) | (a_.i64 & ~m)
149                 Ветка препроцессора — #else
150                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
151                   Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
151                   Фрагмент с неоднозначным синтаксисом — i++)
152                   Записывает в r_.i64[i] значение (a_.i64[i] < INT64_C(0)) ? -a_.i64[i] : a_.i64[i]
156       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103111"></a>

## simde_mm_mask_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 166 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_abs_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 166–172

```
167 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
168   Возвращает _mm_mask_abs_epi64(src, k, a)
169   Ветка препроцессора — #else
170     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_abs_epi64(a))
```

<a id="sym-2103112"></a>

## simde_mm_maskz_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 180 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_abs_epi64(simde__mmask8 k,simde__m128i a)
```

AST · строки 180–186

```
181 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
182   Возвращает _mm_maskz_abs_epi64(k, a)
183   Ветка препроцессора — #else
184     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_abs_epi64(a))
```

<a id="sym-2103113"></a>

## simde_mm256_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 194 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_abs_epi64(simde__m256i a)
```

AST с фрагментами · строки 194–215

```
195 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
196   Возвращает _mm256_abs_epi64(a)
197   Ветка препроцессора — #else
198     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
202     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
203       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
204         Записывает в r_.m128i[i] значение simde_mm_abs_epi64(a_.m128i[i])
206       Ветка препроцессора — #else
207         Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
208         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
208         Фрагмент с неоднозначным синтаксисом — i++)
209         Записывает в r_.i64[i] значение (a_.i64[i] < INT64_C(0)) ? -a_.i64[i] : a_.i64[i]
213     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103114"></a>

## simde_mm256_mask_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_abs_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST · строки 223–229

```
224 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
225   Возвращает _mm256_mask_abs_epi64(src, k, a)
226   Ветка препроцессора — #else
227     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_abs_epi64(a))
```

<a id="sym-2103115"></a>

## simde_mm256_maskz_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_abs_epi64(simde__mmask8 k,simde__m256i a)
```

AST · строки 237–243

```
238 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
239   Возвращает _mm256_maskz_abs_epi64(k, a)
240   Ветка препроцессора — #else
241     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_abs_epi64(a))
```

<a id="sym-2103116"></a>

## simde_mm512_abs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_abs_epi8(simde__m512i a)
```

AST с фрагментами · строки 251–272

```
252 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
253   Возвращает _mm512_abs_epi8(a)
254   Ветка препроцессора — #else
255     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
259     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
260       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
261         Записывает в r_.m256i[i] значение simde_mm256_abs_epi8(a_.m256i[i])
263       Ветка препроцессора — #else
264         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
265         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
265         Фрагмент с неоднозначным синтаксисом — i++)
266         Записывает в r_.i8[i] значение (a_.i8[i] < INT32_C(0)) ? -a_.i8[i] : a_.i8[i]
270     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103117"></a>

## simde_mm512_mask_abs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_abs_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a)
```

AST · строки 280–286

```
281 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
282   Возвращает _mm512_mask_abs_epi8(src, k, a)
283   Ветка препроцессора — #else
284     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_abs_epi8(a))
```

<a id="sym-2103118"></a>

## simde_mm512_maskz_abs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 294 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_abs_epi8(simde__mmask64 k,simde__m512i a)
```

AST · строки 294–300

```
295 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
296   Возвращает _mm512_maskz_abs_epi8(k, a)
297   Ветка препроцессора — #else
298     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_abs_epi8(a))
```

<a id="sym-2103119"></a>

## simde_mm512_abs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 308 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_abs_epi16(simde__m512i a)
```

AST с фрагментами · строки 308–329

```
309 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
310   Возвращает _mm512_abs_epi16(a)
311   Ветка препроцессора — #else
312     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
316     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
317       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
318         Записывает в r_.m256i[i] значение simde_mm256_abs_epi16(a_.m256i[i])
320       Ветка препроцессора — #else
321         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
322         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
322         Фрагмент с неоднозначным синтаксисом — i++)
323         Записывает в r_.i16[i] значение (a_.i16[i] < INT32_C(0)) ? -a_.i16[i] : a_.i16[i]
327     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103120"></a>

## simde_mm512_mask_abs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 337 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_abs_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a)
```

AST · строки 337–343

```
338 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
339   Возвращает _mm512_mask_abs_epi16(src, k, a)
340   Ветка препроцессора — #else
341     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_abs_epi16(a))
```

<a id="sym-2103121"></a>

## simde_mm512_maskz_abs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 351 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_abs_epi16(simde__mmask32 k,simde__m512i a)
```

AST · строки 351–357

```
352 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
353   Возвращает _mm512_maskz_abs_epi16(k, a)
354   Ветка препроцессора — #else
355     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_abs_epi16(a))
```

<a id="sym-2103122"></a>

## simde_mm512_abs_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 365 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_abs_epi32(simde__m512i a)
```

AST с фрагментами · строки 365–386

```
366 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
367   Возвращает _mm512_abs_epi32(a)
368   Ветка препроцессора — #else
369     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
373     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
374       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
375         Записывает в r_.m256i[i] значение simde_mm256_abs_epi32(a_.m256i[i])
377       Ветка препроцессора — #else
378         Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
379         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
379         Фрагмент с неоднозначным синтаксисом — i++)
380         Записывает в r_.i32[i] значение (a_.i32[i] < INT64_C(0)) ? -a_.i32[i] : a_.i32[i]
384     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103123"></a>

## simde_mm512_mask_abs_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 394 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_abs_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a)
```

AST · строки 394–400

```
395 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
396   Возвращает _mm512_mask_abs_epi32(src, k, a)
397   Ветка препроцессора — #else
398     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_abs_epi32(a))
```

<a id="sym-2103124"></a>

## simde_mm512_maskz_abs_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 408 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_abs_epi32(simde__mmask16 k,simde__m512i a)
```

AST · строки 408–414

```
409 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
410   Возвращает _mm512_maskz_abs_epi32(k, a)
411   Ветка препроцессора — #else
412     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_abs_epi32(a))
```

<a id="sym-2103125"></a>

## simde_mm512_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 422 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_abs_epi64(simde__m512i a)
```

AST с фрагментами · строки 422–443

```
423 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
424   Возвращает _mm512_abs_epi64(a)
425   Ветка препроцессора — #else
426     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
430     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
431       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
432         Записывает в r_.m256i[i] значение simde_mm256_abs_epi64(a_.m256i[i])
434       Ветка препроцессора — #else
435         Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
436         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
436         Фрагмент с неоднозначным синтаксисом — i++)
437         Записывает в r_.i64[i] значение (a_.i64[i] < INT64_C(0)) ? -a_.i64[i] : a_.i64[i]
441     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103126"></a>

## simde_mm512_mask_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 451 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_abs_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a)
```

AST · строки 451–457

```
452 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
453   Возвращает _mm512_mask_abs_epi64(src, k, a)
454   Ветка препроцессора — #else
455     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_abs_epi64(a))
```

<a id="sym-2103127"></a>

## simde_mm512_maskz_abs_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 465 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_abs_epi64(simde__mmask8 k,simde__m512i a)
```

AST · строки 465–471

```
466 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
467   Возвращает _mm512_maskz_abs_epi64(k, a)
468   Ветка препроцессора — #else
469     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_abs_epi64(a))
```

<a id="sym-2103128"></a>

## simde_mm512_abs_ps

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 479 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_abs_ps(simde__m512 v2)
```

AST с фрагментами · строки 479–504

```
480 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(7,0,0))
481   Возвращает _mm512_abs_ps(v2)
482   Ветка препроцессора — #else
483     Объявляет — simde__m512_private r_, v2_ = simde__m512_to_private(v2);
487     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
488       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128_private) / sizeof(r_.m128_private[0])) ; i++)
489         Записывает в r_.m128_private[i].neon_f32 значение vabsq_f32(v2_.m128_private[i].neon_f32)
491       Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
492         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128_private) / sizeof(r_.m128_private[0])) ; i++)
493           Записывает в r_.m128_private[i].altivec_f32 значение vec_abs(v2_.m128_private[i].altivec_f32)
495         Ветка препроцессора — #else
496           Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
497           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
497           Фрагмент с неоднозначным синтаксисом — i++)
498           Записывает в r_.f32[i] значение (v2_.f32[i] < INT64_C(0)) ? -v2_.f32[i] : v2_.f32[i]
502     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103129"></a>

## simde_mm512_mask_abs_ps

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 512 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_abs_ps(simde__m512 src,simde__mmask16 k,simde__m512 v2)
```

AST · строки 512–518

```
513 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(7,0,0))
514   Возвращает _mm512_mask_abs_ps(src, k, v2)
515   Ветка препроцессора — #else
516     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_abs_ps(v2))
```

<a id="sym-2103130"></a>

## simde_mm512_abs_pd

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 526 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_abs_pd(simde__m512d v2)
```

AST с фрагментами · строки 526–554

```
527 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,3,0))
528   Возвращает _mm512_abs_pd(v2)
529   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(7,0,0))
531     Возвращает _mm512_abs_pd(_mm512_castpd_ps(v2))
532     Ветка препроцессора — #else
533       Объявляет — simde__m512d_private r_, v2_ = simde__m512d_to_private(v2);
537       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
538         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128d_private) / sizeof(r_.m128d_private[0])) ; i++)
539           Записывает в r_.m128d_private[i].neon_f64 значение vabsq_f64(v2_.m128d_private[i].neon_f64)
541         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
542           Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128d_private) / sizeof(r_.m128d_private[0])) ; i++)
543             Записывает в r_.m128d_private[i].altivec_f64 значение vec_abs(v2_.m128d_private[i].altivec_f64)
545           Ветка препроцессора — #else
546             Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
547             Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
547             Фрагмент с неоднозначным синтаксисом — i++)
548             Записывает в r_.f64[i] значение (v2_.f64[i] < INT64_C(0)) ? -v2_.f64[i] : v2_.f64[i]
552       Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103131"></a>

## simde_mm512_mask_abs_pd

Source/ThirdParty/simde/include/simde/x86/avx512/abs.h, строка 562 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_abs_pd(simde__m512d src,simde__mmask8 k,simde__m512d v2)
```

AST · строки 562–571

```
563 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,3,0))
564   Возвращает _mm512_mask_abs_pd(src, k, v2)
565   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(7,0,0))
567     Возвращает _mm512_mask_abs_pd(src, k, _mm512_castpd_ps(v2))
568     Ветка препроцессора — #else
569       Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_abs_pd(v2))
```

<a id="sym-2103132"></a>

## simde_mm_mask_add_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 41 · function

```
simde_mm_mask_add_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm_mask_add_epi8(src, k, a, b)
44   Ветка препроцессора — #else
45     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_add_epi8(a, b))
```

<a id="sym-2103133"></a>

## simde_mm_maskz_add_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_add_epi8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
57   Возвращает _mm_maskz_add_epi8(k, a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_add_epi8(a, b))
```

<a id="sym-2103134"></a>

## simde_mm_mask_add_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_add_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
71   Возвращает _mm_mask_add_epi16(src, k, a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_add_epi16(a, b))
```

<a id="sym-2103135"></a>

## simde_mm_maskz_add_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_add_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
85   Возвращает _mm_maskz_add_epi16(k, a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_add_epi16(a, b))
```

<a id="sym-2103136"></a>

## simde_mm_mask_add_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_add_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
99   Возвращает _mm_mask_add_epi32(src, k, a, b)
100   Ветка препроцессора — #else
101     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_add_epi32(a, b))
```

<a id="sym-2103137"></a>

## simde_mm_maskz_add_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_add_epi32(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
113   Возвращает _mm_maskz_add_epi32(k, a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_add_epi32(a, b))
```

<a id="sym-2103138"></a>

## simde_mm_mask_add_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_add_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
127   Возвращает _mm_mask_add_epi64(src, k, a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_add_epi64(a, b))
```

<a id="sym-2103139"></a>

## simde_mm_maskz_add_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_add_epi64(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
141   Возвращает _mm_maskz_add_epi64(k, a, b)
142   Ветка препроцессора — #else
143     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_add_epi64(a, b))
```

<a id="sym-2103140"></a>

## simde_mm_mask_add_ss

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_add_ss(simde__m128 src,simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 153–169

```
154 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
155   Возвращает _mm_mask_add_ss(src, k, a, b)
156   Ветка препроцессора — #elif 1
157     Объявляет — simde__m128_private src_ = simde__m128_to_private(src), a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), r_ = simde__m128_to_private(a);
163     Записывает в r_.f32[0] значение (k & 1) ? (a_.f32[0] + b_.f32[0]) : src_.f32[0]
165     Возвращает simde__m128_from_private(r_)
166     Ветка препроцессора — #else
167       Возвращает simde_mm_move_ss(a, simde_mm_mask_mov_ps(src, k, simde_mm_add_ps(a, b)))
```

<a id="sym-2103141"></a>

## simde_mm_maskz_add_ss

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 177 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_add_ss(simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 177–192

```
178 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,1,0))
179   Возвращает _mm_maskz_add_ss(k, a, b)
180   Ветка препроцессора — #elif 1
181     Объявляет — simde__m128_private a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), r_ = simde__m128_to_private(a);
186     Записывает в r_.f32[0] значение (k & 1) ? (a_.f32[0] + b_.f32[0]) : 0.0f
188     Возвращает simde__m128_from_private(r_)
189     Ветка препроцессора — #else
190       Возвращает simde_mm_move_ss(a, simde_mm_maskz_mov_ps(k, simde_mm_add_ps(a, b)))
```

<a id="sym-2103142"></a>

## simde_mm256_mask_add_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 200 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_add_epi16(simde__m256i src,simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 200–206

```
201 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
202   Возвращает _mm256_mask_add_epi16(src, k, a, b)
203   Ветка препроцессора — #else
204     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_add_epi16(a, b))
```

<a id="sym-2103143"></a>

## simde_mm256_maskz_add_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_add_epi16(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 214–220

```
215 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
216   Возвращает _mm256_maskz_add_epi16(k, a, b)
217   Ветка препроцессора — #else
218     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_add_epi16(a, b))
```

<a id="sym-2103144"></a>

## simde_mm256_mask_add_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 228 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_add_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 228–234

```
229 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
230   Возвращает _mm256_mask_add_epi32(src, k, a, b)
231   Ветка препроцессора — #else
232     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_add_epi32(a, b))
```

<a id="sym-2103145"></a>

## simde_mm256_maskz_add_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 242 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_add_epi32(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 242–248

```
243 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
244   Возвращает _mm256_maskz_add_epi32(k, a, b)
245   Ветка препроцессора — #else
246     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_add_epi32(a, b))
```

<a id="sym-2103146"></a>

## simde_mm256_mask_add_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 256 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_add_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 256–262

```
257 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
258   Возвращает _mm256_mask_add_epi64(src, k, a, b)
259   Ветка препроцессора — #else
260     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_add_epi64(a, b))
```

<a id="sym-2103147"></a>

## simde_mm256_maskz_add_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_add_epi64(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 270–276

```
271 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
272   Возвращает _mm256_maskz_add_epi64(k, a, b)
273   Ветка препроцессора — #else
274     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_add_epi64(a, b))
```

<a id="sym-2103148"></a>

## simde_mm512_add_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_add_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 284–304

```
285 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
286   Возвращает _mm512_add_epi8(a, b)
287   Ветка препроцессора — #else
288     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
293     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
294       Записывает в r_.i8 значение a_.i8 + b_.i8
295       Ветка препроцессора — #else
296         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
297         Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
297         Фрагмент с неоднозначным синтаксисом — i++)
298         Записывает в r_.m256i[i] значение simde_mm256_add_epi8(a_.m256i[i], b_.m256i[i])
302     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103149"></a>

## simde_mm512_mask_add_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 312 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_add_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 312–318

```
313 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
314   Возвращает _mm512_mask_add_epi8(src, k, a, b)
315   Ветка препроцессора — #else
316     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_add_epi8(a, b))
```

<a id="sym-2103150"></a>

## simde_mm512_maskz_add_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 326 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_add_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 326–332

```
327 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
328   Возвращает _mm512_maskz_add_epi8(k, a, b)
329   Ветка препроцессора — #else
330     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_add_epi8(a, b))
```

<a id="sym-2103151"></a>

## simde_mm512_add_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 340 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_add_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 340–360

```
341 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
342   Возвращает _mm512_add_epi16(a, b)
343   Ветка препроцессора — #else
344     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
349     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
350       Записывает в r_.i16 значение a_.i16 + b_.i16
351       Ветка препроцессора — #else
352         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
353         Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
353         Фрагмент с неоднозначным синтаксисом — i++)
354         Записывает в r_.m256i[i] значение simde_mm256_add_epi16(a_.m256i[i], b_.m256i[i])
358     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103152"></a>

## simde_mm512_mask_add_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 368 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_add_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 368–374

```
369 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
370   Возвращает _mm512_mask_add_epi16(src, k, a, b)
371   Ветка препроцессора — #else
372     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_add_epi16(a, b))
```

<a id="sym-2103153"></a>

## simde_mm512_maskz_add_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 382 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_add_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 382–388

```
383 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
384   Возвращает _mm512_maskz_add_epi16(k, a, b)
385   Ветка препроцессора — #else
386     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_add_epi16(a, b))
```

<a id="sym-2103154"></a>

## simde_mm512_add_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 396 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_add_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 396–432

```
397 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
398   Возвращает _mm512_add_epi32(a, b)
399   Ветка препроцессора — #else
400     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
405     Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
406       Объявляет — const size_t n = sizeof(a_.i32) / sizeof(a_.i32[0]);
407       Объявляет — size_t i = 0;
408       Объявляет — svbool_t pg = svwhilelt_b32(i, n);
409       Тело цикла — do
410         Объявляет — svint32_t va = svld1_s32(pg, &(a_.i32[i])), vb = svld1_s32(pg, &(b_.i32[i]));
413         Вызывает svst1_s32(pg, &(r_.i32[i]), svadd_s32_x(pg, va, vb))
414         Обновляет i операцией += с svcntw()
415         Записывает в pg значение svwhilelt_b32(i, n)
409       Условие продолжения — (svptest_any(svptrue_b32(), pg))
417       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
418         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
419           Записывает в r_.m256i[i] значение simde_mm256_add_epi32(a_.m256i[i], b_.m256i[i])
421         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
422           Записывает в r_.i32 значение a_.i32 + b_.i32
423           Ветка препроцессора — #else
424             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
425             Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
425             Фрагмент с неоднозначным синтаксисом — i++)
426             Записывает в r_.m256i[i] значение simde_mm256_add_epi32(a_.m256i[i], b_.m256i[i])
430     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103155"></a>

## simde_mm512_mask_add_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 440 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_add_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 440–446

```
441 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
442   Возвращает _mm512_mask_add_epi32(src, k, a, b)
443   Ветка препроцессора — #else
444     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_add_epi32(a, b))
```

<a id="sym-2103156"></a>

## simde_mm512_maskz_add_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_add_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 454–460

```
455 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
456   Возвращает _mm512_maskz_add_epi32(k, a, b)
457   Ветка препроцессора — #else
458     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_add_epi32(a, b))
```

<a id="sym-2103157"></a>

## simde_mm512_add_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 468 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_add_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 468–492

```
469 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
470   Возвращает _mm512_add_epi64(a, b)
471   Ветка препроцессора — #else
472     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
477     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
478       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
479         Записывает в r_.m256i[i] значение simde_mm256_add_epi64(a_.m256i[i], b_.m256i[i])
481       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
482         Записывает в r_.i64 значение a_.i64 + b_.i64
483         Ветка препроцессора — #else
484           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
485           Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
485           Фрагмент с неоднозначным синтаксисом — i++)
486           Записывает в r_.m256i[i] значение simde_mm256_add_epi64(a_.m256i[i], b_.m256i[i])
490     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103158"></a>

## simde_mm512_mask_add_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 500 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_add_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 500–506

```
501 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
502   Возвращает _mm512_mask_add_epi64(src, k, a, b)
503   Ветка препроцессора — #else
504     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_add_epi64(a, b))
```

<a id="sym-2103159"></a>

## simde_mm512_maskz_add_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 514 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_add_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 514–520

```
515 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
516   Возвращает _mm512_maskz_add_epi64(k, a, b)
517   Ветка препроцессора — #else
518     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_add_epi64(a, b))
```

<a id="sym-2103160"></a>

## simde_mm512_add_ps

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 528 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_add_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 528–548

```
529 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
530   Возвращает _mm512_add_ps(a, b)
531   Ветка препроцессора — #else
532     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
537     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
538       Записывает в r_.f32 значение a_.f32 + b_.f32
539       Ветка препроцессора — #else
540         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
541         Операция — i < (sizeof(r_.m256) / sizeof(r_.m256[0]))
541         Фрагмент с неоднозначным синтаксисом — i++)
542         Записывает в r_.m256[i] значение simde_mm256_add_ps(a_.m256[i], b_.m256[i])
546     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103161"></a>

## simde_mm512_mask_add_ps

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 556 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_add_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 556–562

```
557 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
558   Возвращает _mm512_mask_add_ps(src, k, a, b)
559   Ветка препроцессора — #else
560     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_add_ps(a, b))
```

<a id="sym-2103162"></a>

## simde_mm512_maskz_add_ps

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 570 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_add_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 570–576

```
571 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
572   Возвращает _mm512_maskz_add_ps(k, a, b)
573   Ветка препроцессора — #else
574     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_add_ps(a, b))
```

<a id="sym-2103163"></a>

## simde_mm512_add_pd

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 584 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_add_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 584–604

```
585 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
586   Возвращает _mm512_add_pd(a, b)
587   Ветка препроцессора — #else
588     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
593     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
594       Записывает в r_.f64 значение a_.f64 + b_.f64
595       Ветка препроцессора — #else
596         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
597         Операция — i < (sizeof(r_.m256d) / sizeof(r_.m256d[0]))
597         Фрагмент с неоднозначным синтаксисом — i++)
598         Записывает в r_.m256d[i] значение simde_mm256_add_pd(a_.m256d[i], b_.m256d[i])
602     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103164"></a>

## simde_mm512_mask_add_pd

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 612 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_add_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 612–618

```
613 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
614   Возвращает _mm512_mask_add_pd(src, k, a, b)
615   Ветка препроцессора — #else
616     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_add_pd(a, b))
```

<a id="sym-2103165"></a>

## simde_mm512_maskz_add_pd

Source/ThirdParty/simde/include/simde/x86/avx512/add.h, строка 626 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_add_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 626–632

```
627 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
628   Возвращает _mm512_maskz_add_pd(k, a, b)
629   Ветка препроцессора — #else
630     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_add_pd(a, b))
```

<a id="sym-2103166"></a>

## simde_mm_mask_adds_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 41 · function

```
simde_mm_mask_adds_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm_mask_adds_epi8(src, k, a, b)
44   Ветка препроцессора — #else
45     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_adds_epi8(a, b))
```

<a id="sym-2103167"></a>

## simde_mm_maskz_adds_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_adds_epi8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
57   Возвращает _mm_maskz_adds_epi8(k, a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_adds_epi8(a, b))
```

<a id="sym-2103168"></a>

## simde_mm_mask_adds_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_adds_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
71   Возвращает _mm_mask_adds_epi16(src, k, a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_adds_epi16(a, b))
```

<a id="sym-2103169"></a>

## simde_mm_maskz_adds_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_adds_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
85   Возвращает _mm_maskz_adds_epi16(k, a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_adds_epi16(a, b))
```

<a id="sym-2103170"></a>

## simde_mm256_mask_adds_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_adds_epi8(simde__m256i src,simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
99   Возвращает _mm256_mask_adds_epi8(src, k, a, b)
100   Ветка препроцессора — #else
101     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_adds_epi8(a, b))
```

<a id="sym-2103171"></a>

## simde_mm256_maskz_adds_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_adds_epi8(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
113   Возвращает _mm256_maskz_adds_epi8(k, a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_adds_epi8(a, b))
```

<a id="sym-2103172"></a>

## simde_mm256_mask_adds_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_adds_epi16(simde__m256i src,simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
127   Возвращает _mm256_mask_adds_epi16(src, k, a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_adds_epi16(a, b))
```

<a id="sym-2103173"></a>

## simde_mm256_maskz_adds_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_adds_epi16(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
141   Возвращает _mm256_maskz_adds_epi16(k, a, b)
142   Ветка препроцессора — #else
143     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_adds_epi16(a, b))
```

<a id="sym-2103174"></a>

## simde_mm512_adds_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_adds_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 153–176

```
154 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
155   Возвращает _mm512_adds_epi8(a, b)
156   Ветка препроцессора — #else
157     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
162     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
163       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
164       Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
164       Фрагмент с неоднозначным синтаксисом — i++)
165       Записывает в r_.m256i[i] значение simde_mm256_adds_epi8(a_.m256i[i], b_.m256i[i])
167       Ветка препроцессора — #else
168         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
169         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
169         Фрагмент с неоднозначным синтаксисом — i++)
170         Записывает в r_.i8[i] значение simde_math_adds_i8(a_.i8[i], b_.i8[i])
174     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103175"></a>

## simde_mm512_mask_adds_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_adds_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 184–190

```
185 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
186   Возвращает _mm512_mask_adds_epi8(src, k, a, b)
187   Ветка препроцессора — #else
188     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_adds_epi8(a, b))
```

<a id="sym-2103176"></a>

## simde_mm512_maskz_adds_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_adds_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 198–204

```
199 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
200   Возвращает _mm512_maskz_adds_epi8(k, a, b)
201   Ветка препроцессора — #else
202     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_adds_epi8(a, b))
```

<a id="sym-2103177"></a>

## simde_mm512_adds_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_adds_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 212–235

```
213 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
214   Возвращает _mm512_adds_epi16(a, b)
215   Ветка препроцессора — #else
216     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
221     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
222       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
223       Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
223       Фрагмент с неоднозначным синтаксисом — i++)
224       Записывает в r_.m256i[i] значение simde_mm256_adds_epi16(a_.m256i[i], b_.m256i[i])
226       Ветка препроцессора — #else
227         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
228         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
228         Фрагмент с неоднозначным синтаксисом — i++)
229         Записывает в r_.i16[i] значение simde_math_adds_i16(a_.i16[i], b_.i16[i])
233     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103178"></a>

## simde_mm512_mask_adds_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_adds_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 243–249

```
244 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
245   Возвращает _mm512_mask_adds_epi16(src, k, a, b)
246   Ветка препроцессора — #else
247     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_adds_epi16(a, b))
```

<a id="sym-2103179"></a>

## simde_mm512_maskz_adds_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 257 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_adds_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 257–263

```
258 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
259   Возвращает _mm512_maskz_adds_epi16(k, a, b)
260   Ветка препроцессора — #else
261     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_adds_epi16(a, b))
```

<a id="sym-2103180"></a>

## simde_mm512_adds_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_adds_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 271–294

```
272 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
273   Возвращает _mm512_adds_epu8(a, b)
274   Ветка препроцессора — #else
275     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
280     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
281       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
282       Операция — i < (sizeof(r_.m128i) / sizeof(r_.m128i[0]))
282       Фрагмент с неоднозначным синтаксисом — i++)
283       Записывает в r_.m128i[i] значение simde_mm_adds_epu8(a_.m128i[i], b_.m128i[i])
285       Ветка препроцессора — #else
286         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
287         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
287         Фрагмент с неоднозначным синтаксисом — i++)
288         Записывает в r_.u8[i] значение simde_math_adds_u8(a_.u8[i], b_.u8[i])
292     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103181"></a>

## simde_mm512_mask_adds_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_adds_epu8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 302–308

```
303 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
304   Возвращает _mm512_mask_adds_epu8(src, k, a, b)
305   Ветка препроцессора — #else
306     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_adds_epu8(a, b))
```

<a id="sym-2103182"></a>

## simde_mm512_maskz_adds_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 316 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_adds_epu8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 316–322

```
317 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
318   Возвращает _mm512_maskz_adds_epu8(k, a, b)
319   Ветка препроцессора — #else
320     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_adds_epu8(a, b))
```

<a id="sym-2103183"></a>

## simde_mm512_adds_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_adds_epu16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 330–353

```
331 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
332   Возвращает _mm512_adds_epu16(a, b)
333   Ветка препроцессора — #else
334     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
339     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
340       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
341       Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
341       Фрагмент с неоднозначным синтаксисом — i++)
342       Записывает в r_.m256i[i] значение simde_mm256_adds_epu16(a_.m256i[i], b_.m256i[i])
344       Ветка препроцессора — #else
345         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
346         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
346         Фрагмент с неоднозначным синтаксисом — i++)
347         Записывает в r_.u16[i] значение simde_math_adds_u16(a_.u16[i], b_.u16[i])
351     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103184"></a>

## simde_mm512_mask_adds_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 361 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_adds_epu16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 361–367

```
362 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
363   Возвращает _mm512_mask_adds_epu16(src, k, a, b)
364   Ветка препроцессора — #else
365     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_adds_epu16(a, b))
```

<a id="sym-2103185"></a>

## simde_mm512_maskz_adds_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 375 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_adds_epu16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 375–381

```
376 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
377   Возвращает _mm512_maskz_adds_epu16(k, a, b)
378   Ветка препроцессора — #else
379     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_adds_epu16(a, b))
```

<a id="sym-2103186"></a>

## simde_x_mm_adds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 389 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_adds_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 389–458

```
390 Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
395 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
396   Записывает в r_.neon_i32 значение vqaddq_s32(a_.neon_i32, b_.neon_i32)
397   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6)
398     Записывает в r_.altivec_i32 значение vec_adds(a_.altivec_i32, b_.altivec_i32)
399     Ветка препроцессора — #else
400       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
402         Объявляет — const __m128i int_max = _mm_set1_epi32(INT32_MAX);
405         Объявляет — const __m128i sum = _mm_add_epi32(a_.n, b_.n);
408         Объявляет — const __m128i sign_bit = _mm_srli_epi32(a_.n, 31);
410         Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
411           Объявляет — const __m128i overflow = _mm_ternarylogic_epi32(a_.n, b_.n, sum, 0x42);
412           Ветка препроцессора — #else
413             Объявляет — const __m128i sign_xor = _mm_xor_si128(a_.n, b_.n);
414             Объявляет — const __m128i overflow = _mm_andnot_si128(sign_xor, _mm_xor_si128(a_.n, sum));
417         Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
418           Записывает в r_.n значение _mm_mask_add_epi32(sum, _mm_movepi32_mask(overflow), int_max, sign_bit)
419           Ветка препроцессора — #else
420             Объявляет — const __m128i saturated = _mm_add_epi32(int_max, sign_bit);
422             Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
423               Записывает в r_.n значение _mm_castps_si128( _mm_blendv_ps( _mm_castsi128_ps(sum), _mm_castsi128_ps(saturated), _mm_castsi128_ps(overflow) ) )
431               Ветка препроцессора — #else
432                 Объявляет — const __m128i overflow_mask = _mm_srai_epi32(overflow, 31);
433                 Записывает в r_.n значение _mm_or_si128( _mm_and_si128(overflow_mask, saturated), _mm_andnot_si128(overflow_mask, sum) )
440         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR)
441           Объявляет — uint32_t au SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.i32);
442           Объявляет — uint32_t bu SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.i32);
443           Объявляет — uint32_t ru SIMDE_VECTOR(16) = au + bu;
445           Записывает в au значение (au >> 31) + INT32_MAX
447           Объявляет — uint32_t m SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
448           Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (au & ~m) | (ru & m))
449           Ветка препроцессора — #else
450             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
451             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
451             Фрагмент с неоднозначным синтаксисом — i++)
452             Записывает в r_.i32[i] значение simde_math_adds_i32(a_.i32[i], b_.i32[i])
457 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103187"></a>

## simde_x_mm256_adds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 462 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_adds_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 462–489

```
463 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
468 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
469   Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
470     Записывает в r_.m128i[i] значение simde_x_mm_adds_epi32(a_.m128i[i], b_.m128i[i])
472   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR)
473     Объявляет — uint32_t au SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.i32);
474     Объявляет — uint32_t bu SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.i32);
475     Объявляет — uint32_t ru SIMDE_VECTOR(32) = au + bu;
477     Записывает в au значение (au >> 31) + INT32_MAX
479     Объявляет — uint32_t m SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
480     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (au & ~m) | (ru & m))
481     Ветка препроцессора — #else
482       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
483       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
483       Фрагмент с неоднозначным синтаксисом — i++)
484       Записывает в r_.i32[i] значение simde_math_adds_i32(a_.i32[i], b_.i32[i])
488 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103188"></a>

## simde_x_mm512_adds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/adds.h, строка 493 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_adds_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 493–524

```
494 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
499 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
500   Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
501     Записывает в r_.m128i[i] значение simde_x_mm_adds_epi32(a_.m128i[i], b_.m128i[i])
503   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
504     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
505       Записывает в r_.m256i[i] значение simde_x_mm256_adds_epi32(a_.m256i[i], b_.m256i[i])
507     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SCALAR)
508       Объявляет — uint32_t au SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(au), a_.i32);
509       Объявляет — uint32_t bu SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), b_.i32);
510       Объявляет — uint32_t ru SIMDE_VECTOR(64) = au + bu;
512       Записывает в au значение (au >> 31) + INT32_MAX
514       Объявляет — uint32_t m SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
515       Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (au & ~m) | (ru & m))
516       Ветка препроцессора — #else
517         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
518         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
518         Фрагмент с неоднозначным синтаксисом — i++)
519         Записывает в r_.i32[i] значение simde_math_adds_i32(a_.i32[i], b_.i32[i])
523 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103189"></a>

## simde_mm512_and_pd

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 43 · function

```
simde_mm512_and_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 43–66

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
45   Возвращает _mm512_and_pd(a, b)
46   Ветка препроцессора — #else
47     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
52     Ветка препроцессора — #if defined(SIMDE_X86_AVX_NATIVE)
53       Записывает в r_.m256d[0] значение simde_mm256_and_pd(a_.m256d[0], b_.m256d[0])
54       Записывает в r_.m256d[1] значение simde_mm256_and_pd(a_.m256d[1], b_.m256d[1])
55       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
56         Записывает в r_.i32f значение a_.i32f & b_.i32f
57         Ветка препроцессора — #else
58           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
59           Фрагмент с неоднозначным синтаксисом — i++)
60           Записывает в r_.i32f[i] значение a_.i32f[i] & b_.i32f[i]
64     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103190"></a>

## simde_mm512_and_ps

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_and_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 74–97

```
75 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
76   Возвращает _mm512_and_ps(a, b)
77   Ветка препроцессора — #else
78     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
83     Ветка препроцессора — #if defined(SIMDE_X86_AVX_NATIVE)
84       Записывает в r_.m256[0] значение simde_mm256_and_ps(a_.m256[0], b_.m256[0])
85       Записывает в r_.m256[1] значение simde_mm256_and_ps(a_.m256[1], b_.m256[1])
86       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
87         Записывает в r_.i32f значение a_.i32f & b_.i32f
88         Ветка препроцессора — #else
89           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
90           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
90           Фрагмент с неоднозначным синтаксисом — i++)
91           Записывает в r_.i32f[i] значение a_.i32f[i] & b_.i32f[i]
95     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103191"></a>

## simde_mm512_mask_and_ps

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 105 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_and_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 105–111

```
106 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
107   Возвращает _mm512_mask_and_ps(src, k, a, b)
108   Ветка препроцессора — #else
109     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_and_ps(a, b))
```

<a id="sym-2103192"></a>

## simde_mm512_maskz_and_ps

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 119 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_and_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 119–125

```
120 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
121   Возвращает _mm512_maskz_and_ps(k, a, b)
122   Ветка препроцессора — #else
123     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_and_ps(a, b))
```

<a id="sym-2103193"></a>

## simde_mm512_mask_and_pd

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_and_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 133–139

```
134 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
135   Возвращает _mm512_mask_and_pd(src, k, a, b)
136   Ветка препроцессора — #else
137     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_and_pd(a, b))
```

<a id="sym-2103194"></a>

## simde_mm512_maskz_and_pd

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 147 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_and_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 147–153

```
148 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
149   Возвращает _mm512_maskz_and_pd(k, a, b)
150   Ветка препроцессора — #else
151     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_and_pd(a, b))
```

<a id="sym-2103195"></a>

## simde_mm512_and_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_and_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 161–181

```
162 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
163   Возвращает _mm512_and_epi32(a, b)
164   Ветка препроцессора — #else
165     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
170     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
171       Записывает в r_.i32 значение a_.i32 & b_.i32
172       Ветка препроцессора — #else
173         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
174         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
174         Фрагмент с неоднозначным синтаксисом — i++)
175         Записывает в r_.i32[i] значение a_.i32[i] & b_.i32[i]
179     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103196"></a>

## simde_mm512_mask_and_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_and_epi32(simde__m512i src,simde__mmask16 k,simde__m512i v2,simde__m512i v3)
```

AST · строки 189–195

```
190 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
191   Возвращает _mm512_mask_and_epi32(src, k, v2, v3)
192   Ветка препроцессора — #else
193     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_and_epi32(v2, v3))
```

<a id="sym-2103197"></a>

## simde_mm512_maskz_and_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_and_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 203–209

```
204 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
205   Возвращает _mm512_maskz_and_epi32(k, a, b)
206   Ветка препроцессора — #else
207     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_and_epi32(a, b))
```

<a id="sym-2103198"></a>

## simde_mm512_and_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_and_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 217–237

```
218 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
219   Возвращает _mm512_and_epi64(a, b)
220   Ветка препроцессора — #else
221     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
226     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
227       Записывает в r_.i64 значение a_.i64 & b_.i64
228       Ветка препроцессора — #else
229         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
230         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
230         Фрагмент с неоднозначным синтаксисом — i++)
231         Записывает в r_.i64[i] значение a_.i64[i] & b_.i64[i]
235     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103199"></a>

## simde_mm512_mask_and_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_and_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 245–251

```
246 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
247   Возвращает _mm512_mask_and_epi64(src, k, a, b)
248   Ветка препроцессора — #else
249     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_and_epi64(a, b))
```

<a id="sym-2103200"></a>

## simde_mm512_maskz_and_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_and_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 259–265

```
260 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
261   Возвращает _mm512_maskz_and_epi64(k, a, b)
262   Ветка препроцессора — #else
263     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_and_epi64(a, b))
```

<a id="sym-2103201"></a>

## simde_mm512_and_si512

Source/ThirdParty/simde/include/simde/x86/avx512/and.h, строка 273 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_and_si512(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 273–296

```
274 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
275   Возвращает _mm512_and_si512(a, b)
276   Ветка препроцессора — #else
277     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
282     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
283       Записывает в r_.m256i[0] значение simde_mm256_and_si256(a_.m256i[0], b_.m256i[0])
284       Записывает в r_.m256i[1] значение simde_mm256_and_si256(a_.m256i[1], b_.m256i[1])
285       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
286         Записывает в r_.i32f значение a_.i32f & b_.i32f
287         Ветка препроцессора — #else
288           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
289           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
289           Фрагмент с неоднозначным синтаксисом — i++)
290           Записывает в r_.i32[i] значение a_.i32[i] & b_.i32[i]
294     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103202"></a>

## simde_mm512_andnot_si512

Source/ThirdParty/simde/include/simde/x86/avx512/andnot.h, строка 101 · function

```
simde_mm512_andnot_si512(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 101–122

```
102 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
103   Возвращает _mm512_andnot_si512(a, b)
104   Ветка препроцессора — #else
105     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
110     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
111       Записывает в r_.m256i[0] значение simde_mm256_andnot_si256(a_.m256i[0], b_.m256i[0])
112       Записывает в r_.m256i[1] значение simde_mm256_andnot_si256(a_.m256i[1], b_.m256i[1])
113       Ветка препроцессора — #else
114         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
115         Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
115         Фрагмент с неоднозначным синтаксисом — i++)
116         Записывает в r_.i32f[i] значение ~(a_.i32f[i]) & b_.i32f[i]
120     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103203"></a>

## simde_mm512_mask_andnot_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/andnot.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_andnot_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 136–142

```
137 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
138   Возвращает _mm512_mask_andnot_epi32(src, k, a, b)
139   Ветка препроцессора — #else
140     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_andnot_epi32(a, b))
```

<a id="sym-2103204"></a>

## simde_mm512_maskz_andnot_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/andnot.h, строка 150 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_andnot_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 150–156

```
151 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
152   Возвращает _mm512_maskz_andnot_epi32(k, a, b)
153   Ветка препроцессора — #else
154     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_andnot_epi32(a, b))
```

<a id="sym-2103205"></a>

## simde_mm512_mask_andnot_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/andnot.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_andnot_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 164–170

```
165 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
166   Возвращает _mm512_mask_andnot_epi64(src, k, a, b)
167   Ветка препроцессора — #else
168     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_andnot_epi64(a, b))
```

<a id="sym-2103206"></a>

## simde_mm512_maskz_andnot_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/andnot.h, строка 178 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_andnot_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 178–184

```
179 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
180   Возвращает _mm512_maskz_andnot_epi64(k, a, b)
181   Ветка препроцессора — #else
182     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_andnot_epi64(a, b))
```

<a id="sym-2103207"></a>

## simde_mm_mask_avg_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 41 · function

```
simde_mm_mask_avg_epu8(simde__m128i src,simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm_mask_avg_epu8(src, k, a, b)
44   Ветка препроцессора — #else
45     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_avg_epu8(a, b))
```

<a id="sym-2103208"></a>

## simde_mm_maskz_avg_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_avg_epu8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
57   Возвращает _mm_maskz_avg_epu8(k, a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_avg_epu8(a, b))
```

<a id="sym-2103209"></a>

## simde_mm_mask_avg_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_avg_epu16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
71   Возвращает _mm_mask_avg_epu16(src, k, a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_avg_epu16(a, b))
```

<a id="sym-2103210"></a>

## simde_mm_maskz_avg_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_avg_epu16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
85   Возвращает _mm_maskz_avg_epu16(k, a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_avg_epu16(a, b))
```

<a id="sym-2103211"></a>

## simde_mm256_mask_avg_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_avg_epu8(simde__m256i src,simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
99   Возвращает _mm256_mask_avg_epu8(src, k, a, b)
100   Ветка препроцессора — #else
101     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_avg_epu8(a, b))
```

<a id="sym-2103212"></a>

## simde_mm256_maskz_avg_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_avg_epu8(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
113   Возвращает _mm256_maskz_avg_epu8(k, a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_avg_epu8(a, b))
```

<a id="sym-2103213"></a>

## simde_mm256_mask_avg_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_avg_epu16(simde__m256i src,simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
127   Возвращает _mm256_mask_avg_epu16(src, k, a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_avg_epu16(a, b))
```

<a id="sym-2103214"></a>

## simde_mm256_maskz_avg_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_avg_epu16(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
141   Возвращает _mm256_maskz_avg_epu16(k, a, b)
142   Ветка препроцессора — #else
143     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_avg_epu16(a, b))
```

<a id="sym-2103215"></a>

## simde_mm512_avg_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_avg_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 153–169

```
154 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
155   Возвращает _mm512_avg_epu8(a, b)
156   Ветка препроцессора — #else
157     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
162     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
163     Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
163     Фрагмент с неоднозначным синтаксисом — i++)
164     Записывает в r_.u8[i] значение (a_.u8[i] + b_.u8[i] + 1) >> 1
167     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103216"></a>

## simde_mm512_mask_avg_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 177 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_avg_epu8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 177–183

```
178 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
179   Возвращает _mm512_mask_avg_epu8(src, k, a, b)
180   Ветка препроцессора — #else
181     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_avg_epu8(a, b))
```

<a id="sym-2103217"></a>

## simde_mm512_maskz_avg_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_avg_epu8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 191–197

```
192 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
193   Возвращает _mm512_maskz_avg_epu8(k, a, b)
194   Ветка препроцессора — #else
195     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_avg_epu8(a, b))
```

<a id="sym-2103218"></a>

## simde_mm512_avg_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 205 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_avg_epu16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 205–221

```
206 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
207   Возвращает _mm512_avg_epu16(a, b)
208   Ветка препроцессора — #else
209     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
214     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
215     Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
215     Фрагмент с неоднозначным синтаксисом — i++)
216     Записывает в r_.u16[i] значение (a_.u16[i] + b_.u16[i] + 1) >> 1
219     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103219"></a>

## simde_mm512_mask_avg_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_avg_epu16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 229–235

```
230 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
231   Возвращает _mm512_mask_avg_epu16(src, k, a, b)
232   Ветка препроцессора — #else
233     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_avg_epu16(a, b))
```

<a id="sym-2103220"></a>

## simde_mm512_maskz_avg_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/avg.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_avg_epu16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 243–249

```
244 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
245   Возвращает _mm512_maskz_avg_epu16(k, a, b)
246   Ветка препроцессора — #else
247     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_avg_epu16(a, b))
```

<a id="sym-2103221"></a>

## simde_mm_bitshuffle_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/bitshuffle.h, строка 12 · function

```
simde_mm_bitshuffle_epi64_mask(simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 12–45

```
13 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
14   Возвращает _mm_bitshuffle_epi64_mask(b, c)
15   Ветка препроцессора — #else
16     Объявляет — simde__m128i_private b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
19     Объявляет — simde__mmask16 r = 0;
21     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
22       Обновляет __typeof__(b_.u64) операцией rv = с { 0, 0 }
23       Обновляет __typeof__(b_.u64) операцией lshift = с { 0, 8 }
25       Цикл — for (int8_t i = 0 ; i < 8 ; i++)
26         Обновляет __typeof__(b_.u64) операцией ct = с (HEDLEY_REINTERPRET_CAST(__typeof__(ct), c_.u8) >> (i * 8)) & 63
27         Обновляет rv операцией |= с ((b_.u64 >> ct) & 1) << lshift
28         Обновляет lshift операцией += с 1
31       Записывает в r значение HEDLEY_STATIC_CAST(simde__mmask16, rv[0]) | HEDLEY_STATIC_CAST(simde__mmask16, rv[1])
34       Ветка препроцессора — #else
35         Цикл — for (size_t i = 0 ; i < (sizeof(c_.m64_private) / sizeof(c_.m64_private[0])) ; i++)
36           Фрагмент с неоднозначным синтаксисом — SIMDE_VECTORIZE_REDUCTION(|:r)
37           Цикл — for (size_t j = 0 ; j < (sizeof(c_.m64_private[i].u8) / sizeof(c_.m64_private[i].u8[0])) ; j++)
38             Обновляет r операцией |= с (((b_.u64[i] >> (c_.m64_private[i].u8[j]) & 63) & 1) << ((i * 8) + j))
43     Возвращает r
```

<a id="sym-2103222"></a>

## simde_mm_mask_bitshuffle_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/bitshuffle.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_mask_bitshuffle_epi64_mask(simde__mmask16 k,simde__m128i b,simde__m128i c)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
55   Возвращает _mm_mask_bitshuffle_epi64_mask(k, b, c)
56   Ветка препроцессора — #else
57     Возвращает (k & simde_mm_bitshuffle_epi64_mask(b, c))
```

<a id="sym-2103223"></a>

## simde_mm256_bitshuffle_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/bitshuffle.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_bitshuffle_epi64_mask(simde__m256i b,simde__m256i c)
```

AST с фрагментами · строки 67–108

```
68 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
69   Возвращает _mm256_bitshuffle_epi64_mask(b, c)
70   Ветка препроцессора — #else
71     Объявляет — simde__m256i_private b_ = simde__m256i_to_private(b), c_ = simde__m256i_to_private(c);
74     Объявляет — simde__mmask32 r = 0;
76     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
77       Цикл — for (size_t i = 0 ; i < sizeof(b_.m128i) / sizeof(b_.m128i[0]) ; i++)
78         Обновляет r операцией |= с (HEDLEY_STATIC_CAST(simde__mmask32, simde_mm_bitshuffle_epi64_mask(b_.m128i[i], c_.m128i[i])) << (i * 16))
80       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
81         Обновляет __typeof__(b_.u64) операцией rv = с { 0, 0, 0, 0 }
82         Обновляет __typeof__(b_.u64) операцией lshift = с { 0, 8, 16, 24 }
84         Цикл — for (int8_t i = 0 ; i < 8 ; i++)
85           Обновляет __typeof__(b_.u64) операцией ct = с (HEDLEY_REINTERPRET_CAST(__typeof__(ct), c_.u8) >> (i * 8)) & 63
86           Обновляет rv операцией |= с ((b_.u64 >> ct) & 1) << lshift
87           Обновляет lshift операцией += с 1
90         Записывает в r значение HEDLEY_STATIC_CAST(simde__mmask32, rv[0]) | HEDLEY_STATIC_CAST(simde__mmask32, rv[1]) | HEDLEY_STATIC_CAST(simde__mmask32, rv[2]) | HEDLEY_STATIC_CAST(simde__mmask32, rv[3])
95         Ветка препроцессора — #else
96           Цикл — for (size_t i = 0 ; i < (sizeof(c_.m128i_private) / sizeof(c_.m128i_private[0])) ; i++)
97             Цикл — for (size_t j = 0 ; j < (sizeof(c_.m128i_private[i].m64_private) / sizeof(c_.m128i_private[i].m64_private[0])) ; j++)
98               Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
99               Цикл — for (size_t k = 0 ; k < (sizeof(c_.m128i_private[i].m64_private[j].u8) / sizeof(c_.m128i_private[i].m64_private[j].u8[0])) ; k++)
100                 Обновляет r операцией |= с (((b_.m128i_private[i].u64[j] >> (c_.m128i_private[i].m64_private[j].u8[k]) & 63) & 1) << ((i * 16) + (j * 8) + k))
106     Возвращает r
```

<a id="sym-2103224"></a>

## simde_mm256_mask_bitshuffle_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/bitshuffle.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_mask_bitshuffle_epi64_mask(simde__mmask32 k,simde__m256i b,simde__m256i c)
```

AST · строки 116–122

```
117 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
118   Возвращает _mm256_mask_bitshuffle_epi64_mask(k, b, c)
119   Ветка препроцессора — #else
120     Возвращает (k & simde_mm256_bitshuffle_epi64_mask(b, c))
```

<a id="sym-2103225"></a>

## simde_mm512_bitshuffle_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/bitshuffle.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_bitshuffle_epi64_mask(simde__m512i b,simde__m512i c)
```

AST с фрагментами · строки 130–179

```
131 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
132   Возвращает _mm512_bitshuffle_epi64_mask(b, c)
133   Ветка препроцессора — #else
134     Объявляет — simde__m512i_private b_ = simde__m512i_to_private(b), c_ = simde__m512i_to_private(c);
137     Объявляет — simde__mmask64 r = 0;
139     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
140       Цикл — for (size_t i = 0 ; i < (sizeof(b_.m128i) / sizeof(b_.m128i[0])) ; i++)
141         Обновляет r операцией |= с (HEDLEY_STATIC_CAST(simde__mmask64, simde_mm_bitshuffle_epi64_mask(b_.m128i[i], c_.m128i[i])) << (i * 16))
143       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
144         Цикл — for (size_t i = 0 ; i < (sizeof(b_.m256i) / sizeof(b_.m256i[0])) ; i++)
145           Обновляет r операцией |= с (HEDLEY_STATIC_CAST(simde__mmask64, simde_mm256_bitshuffle_epi64_mask(b_.m256i[i], c_.m256i[i])) << (i * 32))
147         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
148           Обновляет __typeof__(b_.u64) операцией rv = с { 0, 0, 0, 0, 0, 0, 0, 0 }
149           Обновляет __typeof__(b_.u64) операцией lshift = с { 0, 8, 16, 24, 32, 40, 48, 56 }
151           Цикл — for (int8_t i = 0 ; i < 8 ; i++)
152             Обновляет __typeof__(b_.u64) операцией ct = с (HEDLEY_REINTERPRET_CAST(__typeof__(ct), c_.u8) >> (i * 8)) & 63
153             Обновляет rv операцией |= с ((b_.u64 >> ct) & 1) << lshift
154             Обновляет lshift операцией += с 1
157           Записывает в r значение HEDLEY_STATIC_CAST(simde__mmask64, rv[0]) | HEDLEY_STATIC_CAST(simde__mmask64, rv[1]) | HEDLEY_STATIC_CAST(simde__mmask64, rv[2]) | HEDLEY_STATIC_CAST(simde__mmask64, rv[3]) | HEDLEY_STATIC_CAST(simde__mmask64, rv[4]) | HEDLEY_STATIC_CAST(simde__mmask64, rv[5]) | HEDLEY_STATIC_CAST(simde__mmask64, rv[6]) | HEDLEY_STATIC_CAST(simde__mmask64, rv[7])
166           Ветка препроцессора — #else
167             Цикл — for (size_t i = 0 ; i < (sizeof(c_.m128i_private) / sizeof(c_.m128i_private[0])) ; i++)
168               Цикл — for (size_t j = 0 ; j < (sizeof(c_.m128i_private[i].m64_private) / sizeof(c_.m128i_private[i].m64_private[0])) ; j++)
169                 Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
170                 Цикл — for (size_t k = 0 ; k < (sizeof(c_.m128i_private[i].m64_private[j].u8) / sizeof(c_.m128i_private[i].m64_private[j].u8[0])) ; k++)
171                   Обновляет r операцией |= с (((b_.m128i_private[i].u64[j] >> (c_.m128i_private[i].m64_private[j].u8[k]) & 63) & 1) << ((i * 16) + (j * 8) + k))
177     Возвращает r
```

<a id="sym-2103226"></a>

## simde_mm512_mask_bitshuffle_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/bitshuffle.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_mask_bitshuffle_epi64_mask(simde__mmask64 k,simde__m512i b,simde__m512i c)
```

AST · строки 187–193

```
188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
189   Возвращает _mm512_mask_bitshuffle_epi64_mask(k, b, c)
190   Ветка препроцессора — #else
191     Возвращает (k & simde_mm512_bitshuffle_epi64_mask(b, c))
```

<a id="sym-2103227"></a>

## simde_mm_mask_blend_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 40 · function

```
simde_mm_mask_blend_epi8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
42   Возвращает _mm_mask_blend_epi8(k, a, b)
43   Ветка препроцессора — #else
44     Возвращает simde_mm_mask_mov_epi8(a, k, b)
```

<a id="sym-2103228"></a>

## simde_mm_mask_blend_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_blend_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
56   Возвращает _mm_mask_blend_epi16(k, a, b)
57   Ветка препроцессора — #else
58     Возвращает simde_mm_mask_mov_epi16(a, k, b)
```

<a id="sym-2103229"></a>

## simde_mm_mask_blend_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_blend_epi32(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
70   Возвращает _mm_mask_blend_epi32(k, a, b)
71   Ветка препроцессора — #else
72     Возвращает simde_mm_mask_mov_epi32(a, k, b)
```

<a id="sym-2103230"></a>

## simde_mm_mask_blend_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_blend_epi64(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
84   Возвращает _mm_mask_blend_epi64(k, a, b)
85   Ветка препроцессора — #else
86     Возвращает simde_mm_mask_mov_epi64(a, k, b)
```

<a id="sym-2103231"></a>

## simde_mm_mask_blend_ps

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_blend_ps(simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 96–102

```
97 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
98   Возвращает _mm_mask_blend_ps(k, a, b)
99   Ветка препроцессора — #else
100     Возвращает simde_mm_mask_mov_ps(a, k, b)
```

<a id="sym-2103232"></a>

## simde_mm_mask_blend_pd

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_blend_pd(simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 110–116

```
111 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
112   Возвращает _mm_mask_blend_pd(k, a, b)
113   Ветка препроцессора — #else
114     Возвращает simde_mm_mask_mov_pd(a, k, b)
```

<a id="sym-2103233"></a>

## simde_mm256_mask_blend_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_blend_epi8(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 124–130

```
125 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
126   Возвращает _mm256_mask_blend_epi8(k, a, b)
127   Ветка препроцессора — #else
128     Возвращает simde_mm256_mask_mov_epi8(a, k, b)
```

<a id="sym-2103234"></a>

## simde_mm256_mask_blend_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_blend_epi16(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 138–144

```
139 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
140   Возвращает _mm256_mask_blend_epi16(k, a, b)
141   Ветка препроцессора — #else
142     Возвращает simde_mm256_mask_mov_epi16(a, k, b)
```

<a id="sym-2103235"></a>

## simde_mm256_mask_blend_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_blend_epi32(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 152–158

```
153 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
154   Возвращает _mm256_mask_blend_epi32(k, a, b)
155   Ветка препроцессора — #else
156     Возвращает simde_mm256_mask_mov_epi32(a, k, b)
```

<a id="sym-2103236"></a>

## simde_mm256_mask_blend_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 166 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_blend_epi64(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 166–172

```
167 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
168   Возвращает _mm256_mask_blend_epi64(k, a, b)
169   Ветка препроцессора — #else
170     Возвращает simde_mm256_mask_mov_epi64(a, k, b)
```

<a id="sym-2103237"></a>

## simde_mm256_mask_blend_ps

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 180 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_blend_ps(simde__mmask8 k,simde__m256 a,simde__m256 b)
```

AST · строки 180–186

```
181 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
182   Возвращает _mm256_mask_blend_ps(k, a, b)
183   Ветка препроцессора — #else
184     Возвращает simde_mm256_mask_mov_ps(a, k, b)
```

<a id="sym-2103238"></a>

## simde_mm256_mask_blend_pd

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 194 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_blend_pd(simde__mmask8 k,simde__m256d a,simde__m256d b)
```

AST · строки 194–200

```
195 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
196   Возвращает _mm256_mask_blend_pd(k, a, b)
197   Ветка препроцессора — #else
198     Возвращает simde_mm256_mask_mov_pd(a, k, b)
```

<a id="sym-2103239"></a>

## simde_mm512_mask_blend_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 208 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_blend_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 208–214

```
209 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
210   Возвращает _mm512_mask_blend_epi8(k, a, b)
211   Ветка препроцессора — #else
212     Возвращает simde_mm512_mask_mov_epi8(a, k, b)
```

<a id="sym-2103240"></a>

## simde_mm512_mask_blend_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_blend_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 222–228

```
223 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
224   Возвращает _mm512_mask_blend_epi16(k, a, b)
225   Ветка препроцессора — #else
226     Возвращает simde_mm512_mask_mov_epi16(a, k, b)
```

<a id="sym-2103241"></a>

## simde_mm512_mask_blend_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_blend_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 236–242

```
237 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
238   Возвращает _mm512_mask_blend_epi32(k, a, b)
239   Ветка препроцессора — #else
240     Возвращает simde_mm512_mask_mov_epi32(a, k, b)
```

<a id="sym-2103242"></a>

## simde_mm512_mask_blend_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_blend_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 250–256

```
251 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
252   Возвращает _mm512_mask_blend_epi64(k, a, b)
253   Ветка препроцессора — #else
254     Возвращает simde_mm512_mask_mov_epi64(a, k, b)
```

<a id="sym-2103243"></a>

## simde_mm512_mask_blend_ps

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 264 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_blend_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 264–270

```
265 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
266   Возвращает _mm512_mask_blend_ps(k, a, b)
267   Ветка препроцессора — #else
268     Возвращает simde_mm512_mask_mov_ps(a, k, b)
```

<a id="sym-2103244"></a>

## simde_mm512_mask_blend_pd

Source/ThirdParty/simde/include/simde/x86/avx512/blend.h, строка 278 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_blend_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 278–284

```
279 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
280   Возвращает _mm512_mask_blend_pd(k, a, b)
281   Ветка препроцессора — #else
282     Возвращает simde_mm512_mask_mov_pd(a, k, b)
```

<a id="sym-2103245"></a>

## simde_mm256_broadcast_f32x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 45 · function

```
simde_mm256_broadcast_f32x2(simde__m128 a)
```

AST с фрагментами · строки 45–64

```
46 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
47   Возвращает _mm256_broadcast_f32x2(a)
48   Ветка препроцессора — #else
49     Объявляет — simde__m256_private r_;
50     Объявляет — simde__m128_private a_ = simde__m128_to_private(a);
52     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
53       Записывает в r_.f32 значение __builtin_shufflevector(a_.f32, a_.f32, 0, 1, 0, 1, 0, 1, 0, 1)
54       Ветка препроцессора — #else
55         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
56         Фрагмент с неоднозначным синтаксисом — i += 2)
57         Записывает в r_.f32[ i ] значение a_.f32[0]
58         Записывает в r_.f32[i + 1] значение a_.f32[1]
62     Возвращает simde__m256_from_private(r_)
```

<a id="sym-2103246"></a>

## simde_mm256_mask_broadcast_f32x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_broadcast_f32x2(simde__m256 src,simde__mmask8 k,simde__m128 a)
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
74   Возвращает _mm256_mask_broadcast_f32x2(src, k, a)
75   Ветка препроцессора — #else
76     Возвращает simde_mm256_mask_mov_ps(src, k, simde_mm256_broadcast_f32x2(a))
```

<a id="sym-2103247"></a>

## simde_mm256_maskz_broadcast_f32x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_broadcast_f32x2(simde__mmask8 k,simde__m128 a)
```

AST · строки 86–92

```
87 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
88   Возвращает _mm256_maskz_broadcast_f32x2(k, a)
89   Ветка препроцессора — #else
90     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_broadcast_f32x2(a))
```

<a id="sym-2103248"></a>

## simde_mm512_broadcast_f32x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_broadcast_f32x2(simde__m128 a)
```

AST с фрагментами · строки 100–119

```
101 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
102   Возвращает _mm512_broadcast_f32x2(a)
103   Ветка препроцессора — #else
104     Объявляет — simde__m512_private r_;
105     Объявляет — simde__m128_private a_ = simde__m128_to_private(a);
107     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
108       Записывает в r_.f32 значение __builtin_shufflevector(a_.f32, a_.f32, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1)
109       Ветка препроцессора — #else
110         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
111         Фрагмент с неоднозначным синтаксисом — i+=2)
112         Записывает в r_.f32[ i ] значение a_.f32[0]
113         Записывает в r_.f32[i + 1] значение a_.f32[1]
117     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103249"></a>

## simde_mm512_mask_broadcast_f32x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_broadcast_f32x2(simde__m512 src,simde__mmask16 k,simde__m128 a)
```

AST · строки 127–133

```
128 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
129   Возвращает _mm512_mask_broadcast_f32x2(src, k, a)
130   Ветка препроцессора — #else
131     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_broadcast_f32x2(a))
```

<a id="sym-2103250"></a>

## simde_mm512_maskz_broadcast_f32x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_broadcast_f32x2(simde__mmask16 k,simde__m128 a)
```

AST · строки 141–147

```
142 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
143   Возвращает _mm512_maskz_broadcast_f32x2(k, a)
144   Ветка препроцессора — #else
145     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_broadcast_f32x2(a))
```

<a id="sym-2103251"></a>

## simde_mm512_broadcast_f32x8

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_broadcast_f32x8(simde__m256 a)
```

AST с фрагментами · строки 155–180

```
156 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
157   Возвращает _mm512_broadcast_f32x8(a)
158   Ветка препроцессора — #else
159     Объявляет — simde__m512_private r_;
160     Объявляет — simde__m256_private a_ = simde__m256_to_private(a);
162     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
163       Записывает в r_.f32 значение __builtin_shufflevector(a_.f32, a_.f32, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7)
164       Ветка препроцессора — #else
165         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
166         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
166         Фрагмент с неоднозначным синтаксисом — i+=8)
167         Записывает в r_.f32[ i ] значение a_.f32[0]
168         Записывает в r_.f32[i + 1] значение a_.f32[1]
169         Записывает в r_.f32[i + 2] значение a_.f32[2]
170         Записывает в r_.f32[i + 3] значение a_.f32[3]
171         Записывает в r_.f32[i + 4] значение a_.f32[4]
172         Записывает в r_.f32[i + 5] значение a_.f32[5]
173         Записывает в r_.f32[i + 6] значение a_.f32[6]
174         Записывает в r_.f32[i + 7] значение a_.f32[7]
178     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103252"></a>

## simde_mm512_mask_broadcast_f32x8

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_broadcast_f32x8(simde__m512 src,simde__mmask16 k,simde__m256 a)
```

AST · строки 188–194

```
189 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
190   Возвращает _mm512_mask_broadcast_f32x8(src, k, a)
191   Ветка препроцессора — #else
192     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_broadcast_f32x8(a))
```

<a id="sym-2103253"></a>

## simde_mm512_maskz_broadcast_f32x8

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_broadcast_f32x8(simde__mmask16 k,simde__m256 a)
```

AST · строки 202–208

```
203 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
204   Возвращает _mm512_maskz_broadcast_f32x8(k, a)
205   Ветка препроцессора — #else
206     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_broadcast_f32x8(a))
```

<a id="sym-2103254"></a>

## simde_mm512_broadcast_f64x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_broadcast_f64x2(simde__m128d a)
```

AST с фрагментами · строки 216–235

```
217 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
218   Возвращает _mm512_broadcast_f64x2(a)
219   Ветка препроцессора — #else
220     Объявляет — simde__m512d_private r_;
221     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a);
223     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
224       Записывает в r_.f64 значение __builtin_shufflevector(a_.f64, a_.f64, 0, 1, 0, 1, 0, 1, 0, 1)
225       Ветка препроцессора — #else
226         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
227         Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
227         Фрагмент с неоднозначным синтаксисом — i += 2)
228         Записывает в r_.f64[ i ] значение a_.f64[0]
229         Записывает в r_.f64[i + 1] значение a_.f64[1]
233     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103255"></a>

## simde_mm512_mask_broadcast_f64x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_broadcast_f64x2(simde__m512d src,simde__mmask8 k,simde__m128d a)
```

AST · строки 243–249

```
244 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
245   Возвращает _mm512_mask_broadcast_f64x2(src, k, a)
246   Ветка препроцессора — #else
247     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_broadcast_f64x2(a))
```

<a id="sym-2103256"></a>

## simde_mm512_maskz_broadcast_f64x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 257 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_broadcast_f64x2(simde__mmask8 k,simde__m128d a)
```

AST · строки 257–263

```
258 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
259   Возвращает _mm512_maskz_broadcast_f64x2(k, a)
260   Ветка препроцессора — #else
261     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_broadcast_f64x2(a))
```

<a id="sym-2103257"></a>

## simde_mm256_broadcast_f32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_broadcast_f32x4(simde__m128 a)
```

AST с фрагментами · строки 271–295

```
272 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
273   Возвращает _mm256_broadcast_f32x4(a)
274   Ветка препроцессора — #else
275     Объявляет — simde__m256_private r_;
276     Объявляет — simde__m128_private a_ = simde__m128_to_private(a);
278     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
279       Записывает в r_.m128_private[0] значение a_
280       Записывает в r_.m128_private[1] значение a_
281       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
282         Записывает в r_.f32 значение __builtin_shufflevector(a_.f32, a_.f32, 0, 1, 2, 3, 0, 1, 2, 3)
283         Ветка препроцессора — #else
284           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
285           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
285           Фрагмент с неоднозначным синтаксисом — i += 4)
286           Записывает в r_.f32[ i ] значение a_.f32[0]
287           Записывает в r_.f32[i + 1] значение a_.f32[1]
288           Записывает в r_.f32[i + 2] значение a_.f32[2]
289           Записывает в r_.f32[i + 3] значение a_.f32[3]
293     Возвращает simde__m256_from_private(r_)
```

<a id="sym-2103258"></a>

## simde_mm256_mask_broadcast_f32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_broadcast_f32x4(simde__m256 src,simde__mmask8 k,simde__m128 a)
```

AST · строки 303–309

```
304 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
305   Возвращает _mm256_mask_broadcast_f32x4(src, k, a)
306   Ветка препроцессора — #else
307     Возвращает simde_mm256_mask_mov_ps(src, k, simde_mm256_broadcast_f32x4(a))
```

<a id="sym-2103259"></a>

## simde_mm256_maskz_broadcast_f32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_broadcast_f32x4(simde__mmask8 k,simde__m128 a)
```

AST · строки 317–323

```
318 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
319   Возвращает _mm256_maskz_broadcast_f32x4(k, a)
320   Ветка препроцессора — #else
321     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_broadcast_f32x4(a))
```

<a id="sym-2103260"></a>

## simde_mm256_broadcast_f64x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_broadcast_f64x2(simde__m128d a)
```

AST с фрагментами · строки 331–353

```
332 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
333   Возвращает _mm256_broadcast_f64x2(a)
334   Ветка препроцессора — #else
335     Объявляет — simde__m256d_private r_;
336     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a);
340     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && \
342       Записывает в r_.f64 значение __builtin_shufflevector(a_.f64, a_.f64, 0, 1, 0, 1)
343       Ветка препроцессора — #else
344         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
345         Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
345         Фрагмент с неоднозначным синтаксисом — i += 2)
346         Записывает в r_.f64[ i ] значение a_.f64[0]
347         Записывает в r_.f64[i + 1] значение a_.f64[1]
351     Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2103261"></a>

## simde_mm256_mask_broadcast_f64x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 361 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_broadcast_f64x2(simde__m256d src,simde__mmask8 k,simde__m128d a)
```

AST · строки 361–367

```
362 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
363   Возвращает _mm256_mask_broadcast_f64x2(src, k, a)
364   Ветка препроцессора — #else
365     Возвращает simde_mm256_mask_mov_pd(src, k, simde_mm256_broadcast_f64x2(a))
```

<a id="sym-2103262"></a>

## simde_mm256_maskz_broadcast_f64x2

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 375 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_broadcast_f64x2(simde__mmask8 k,simde__m128d a)
```

AST · строки 375–381

```
376 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
377   Возвращает _mm256_maskz_broadcast_f64x2(k, a)
378   Ветка препроцессора — #else
379     Возвращает simde_mm256_maskz_mov_pd(k, simde_mm256_broadcast_f64x2(a))
```

<a id="sym-2103263"></a>

## simde_mm512_broadcast_f32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 389 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_broadcast_f32x4(simde__m128 a)
```

AST с фрагментами · строки 389–406

```
390 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
391   Возвращает _mm512_broadcast_f32x4(a)
392   Ветка препроцессора — #else
393     Объявляет — simde__m512_private r_;
395     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
396       Записывает в r_.m256[1] значение r_.m256[0] = simde_mm256_castsi256_ps(simde_mm256_broadcastsi128_si256(simde_mm_castps_si128(a)))
397       Ветка препроцессора — #else
398         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
399         Операция — i < (sizeof(r_.m128) / sizeof(r_.m128[0]))
399         Фрагмент с неоднозначным синтаксисом — i++)
400         Записывает в r_.m128[i] значение a
404     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103264"></a>

## simde_mm512_mask_broadcast_f32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 414 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_broadcast_f32x4(simde__m512 src,simde__mmask16 k,simde__m128 a)
```

AST · строки 414–420

```
415 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
416   Возвращает _mm512_mask_broadcast_f32x4(src, k, a)
417   Ветка препроцессора — #else
418     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_broadcast_f32x4(a))
```

<a id="sym-2103265"></a>

## simde_mm512_maskz_broadcast_f32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 428 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_broadcast_f32x4(simde__mmask16 k,simde__m128 a)
```

AST · строки 428–434

```
429 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
430   Возвращает _mm512_maskz_broadcast_f32x4(k, a)
431   Ветка препроцессора — #else
432     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_broadcast_f32x4(a))
```

<a id="sym-2103266"></a>

## simde_mm512_broadcast_f64x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 442 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_broadcast_f64x4(simde__m256d a)
```

AST с фрагментами · строки 442–455

```
443 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
444   Возвращает _mm512_broadcast_f64x4(a)
445   Ветка препроцессора — #else
446     Объявляет — simde__m512d_private r_;
448     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
449     Операция — i < (sizeof(r_.m256d) / sizeof(r_.m256d[0]))
449     Фрагмент с неоднозначным синтаксисом — i++)
450     Записывает в r_.m256d[i] значение a
453     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103267"></a>

## simde_mm512_mask_broadcast_f64x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 463 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_broadcast_f64x4(simde__m512d src,simde__mmask8 k,simde__m256d a)
```

AST · строки 463–469

```
464 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
465   Возвращает _mm512_mask_broadcast_f64x4(src, k, a)
466   Ветка препроцессора — #else
467     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_broadcast_f64x4(a))
```

<a id="sym-2103268"></a>

## simde_mm512_maskz_broadcast_f64x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 477 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_broadcast_f64x4(simde__mmask8 k,simde__m256d a)
```

AST · строки 477–483

```
478 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
479   Возвращает _mm512_maskz_broadcast_f64x4(k, a)
480   Ветка препроцессора — #else
481     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_broadcast_f64x4(a))
```

<a id="sym-2103269"></a>

## simde_mm512_broadcast_i32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 491 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_broadcast_i32x4(simde__m128i a)
```

AST с фрагментами · строки 491–510

```
492 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
493   Возвращает _mm512_broadcast_i32x4(a)
494   Ветка препроцессора — #else
495     Объявляет — simde__m512i_private r_;
497     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
498       Записывает в r_.m256i[1] значение r_.m256i[0] = simde_mm256_broadcastsi128_si256(a)
499       Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
500         Записывает в r_.m128i[3] значение r_.m128i[2] = r_.m128i[1] = r_.m128i[0] = a
501         Ветка препроцессора — #else
502           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
503           Операция — i < (sizeof(r_.m128i) / sizeof(r_.m128i[0]))
503           Фрагмент с неоднозначным синтаксисом — i++)
504           Записывает в r_.m128i[i] значение a
508     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103270"></a>

## simde_mm512_mask_broadcast_i32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 518 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_broadcast_i32x4(simde__m512i src,simde__mmask16 k,simde__m128i a)
```

AST · строки 518–524

```
519 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
520   Возвращает _mm512_mask_broadcast_i32x4(src, k, a)
521   Ветка препроцессора — #else
522     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_broadcast_i32x4(a))
```

<a id="sym-2103271"></a>

## simde_mm512_maskz_broadcast_i32x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 532 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_broadcast_i32x4(simde__mmask16 k,simde__m128i a)
```

AST · строки 532–538

```
533 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
534   Возвращает _mm512_maskz_broadcast_i32x4(k, a)
535   Ветка препроцессора — #else
536     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_broadcast_i32x4(a))
```

<a id="sym-2103272"></a>

## simde_mm512_broadcast_i64x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 546 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_broadcast_i64x4(simde__m256i a)
```

AST с фрагментами · строки 546–559

```
547 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
548   Возвращает _mm512_broadcast_i64x4(a)
549   Ветка препроцессора — #else
550     Объявляет — simde__m512i_private r_;
552     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
553     Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
553     Фрагмент с неоднозначным синтаксисом — i++)
554     Записывает в r_.m256i[i] значение a
557     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103273"></a>

## simde_mm512_mask_broadcast_i64x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 567 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_broadcast_i64x4(simde__m512i src,simde__mmask8 k,simde__m256i a)
```

AST · строки 567–573

```
568 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
569   Возвращает _mm512_mask_broadcast_i64x4(src, k, a)
570   Ветка препроцессора — #else
571     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_broadcast_i64x4(a))
```

<a id="sym-2103274"></a>

## simde_mm512_maskz_broadcast_i64x4

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 581 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_broadcast_i64x4(simde__mmask8 k,simde__m256i a)
```

AST · строки 581–587

```
582 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
583   Возвращает _mm512_maskz_broadcast_i64x4(k, a)
584   Ветка препроцессора — #else
585     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_broadcast_i64x4(a))
```

<a id="sym-2103275"></a>

## simde_mm512_broadcastd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 595 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_broadcastd_epi32(simde__m128i a)
```

AST с фрагментами · строки 595–609

```
596 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
597   Возвращает _mm512_broadcastd_epi32(a)
598   Ветка препроцессора — #else
599     Объявляет — simde__m512i_private r_;
600     Объявляет — simde__m128i_private a_= simde__m128i_to_private(a);
602     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
603     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
603     Фрагмент с неоднозначным синтаксисом — i++)
604     Записывает в r_.i32[i] значение a_.i32[0]
607     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103276"></a>

## simde_mm512_mask_broadcastd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 617 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_broadcastd_epi32(simde__m512i src,simde__mmask16 k,simde__m128i a)
```

AST · строки 617–623

```
618 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
619   Возвращает _mm512_mask_broadcastd_epi32(src, k, a)
620   Ветка препроцессора — #else
621     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_broadcastd_epi32(a))
```

<a id="sym-2103277"></a>

## simde_mm512_maskz_broadcastd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 631 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_broadcastd_epi32(simde__mmask16 k,simde__m128i a)
```

AST · строки 631–637

```
632 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
633   Возвращает _mm512_maskz_broadcastd_epi32(k, a)
634   Ветка препроцессора — #else
635     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_broadcastd_epi32(a))
```

<a id="sym-2103278"></a>

## simde_mm512_broadcastq_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 645 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_broadcastq_epi64(simde__m128i a)
```

AST с фрагментами · строки 645–659

```
646 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
647   Возвращает _mm512_broadcastq_epi64(a)
648   Ветка препроцессора — #else
649     Объявляет — simde__m512i_private r_;
650     Объявляет — simde__m128i_private a_= simde__m128i_to_private(a);
652     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
653     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
653     Фрагмент с неоднозначным синтаксисом — i++)
654     Записывает в r_.i64[i] значение a_.i64[0]
657     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103279"></a>

## simde_mm512_mask_broadcastq_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 667 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_broadcastq_epi64(simde__m512i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 667–673

```
668 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
669   Возвращает _mm512_mask_broadcastq_epi64(src, k, a)
670   Ветка препроцессора — #else
671     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_broadcastq_epi64(a))
```

<a id="sym-2103280"></a>

## simde_mm512_maskz_broadcastq_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 681 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_broadcastq_epi64(simde__mmask8 k,simde__m128i a)
```

AST · строки 681–687

```
682 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
683   Возвращает _mm512_maskz_broadcastq_epi64(k, a)
684   Ветка препроцессора — #else
685     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_broadcastq_epi64(a))
```

<a id="sym-2103281"></a>

## simde_mm512_broadcastss_ps

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 695 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_broadcastss_ps(simde__m128 a)
```

AST с фрагментами · строки 695–709

```
696 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
697   Возвращает _mm512_broadcastss_ps(a)
698   Ветка препроцессора — #else
699     Объявляет — simde__m512_private r_;
700     Объявляет — simde__m128_private a_= simde__m128_to_private(a);
702     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
703     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
703     Фрагмент с неоднозначным синтаксисом — i++)
704     Записывает в r_.f32[i] значение a_.f32[0]
707     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103282"></a>

## simde_mm512_mask_broadcastss_ps

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 717 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_broadcastss_ps(simde__m512 src,simde__mmask16 k,simde__m128 a)
```

AST с фрагментами · строки 717–735

```
718 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
719   Возвращает _mm512_mask_broadcastss_ps(src, k, a)
720   Ветка препроцессора — #else
721     Объявляет — simde__m512_private src_ = simde__m512_to_private(src), r_;
724     Объявляет — simde__m128_private a_ = simde__m128_to_private(a);
728     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
729     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
729     Фрагмент с неоднозначным синтаксисом — i++)
730     Записывает в r_.f32[i] значение ((k >> i) & 1) ? a_.f32[0] : src_.f32[i]
733     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103283"></a>

## simde_mm512_maskz_broadcastss_ps

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 743 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_broadcastss_ps(simde__mmask16 k,simde__m128 a)
```

AST с фрагментами · строки 743–759

```
744 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
745   Возвращает _mm512_maskz_broadcastss_ps(k, a)
746   Ветка препроцессора — #else
747     Объявляет — simde__m512_private r_;
749     Объявляет — simde__m128_private a_ = simde__m128_to_private(a);
752     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
753     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
753     Фрагмент с неоднозначным синтаксисом — i++)
754     Записывает в r_.f32[i] значение ((k >> i) & 1) ? a_.f32[0] : INT32_C(0)
757     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103284"></a>

## simde_mm512_broadcastsd_pd

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 767 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_broadcastsd_pd(simde__m128d a)
```

AST с фрагментами · строки 767–781

```
768 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
769   Возвращает _mm512_broadcastsd_pd(a)
770   Ветка препроцессора — #else
771     Объявляет — simde__m512d_private r_;
772     Объявляет — simde__m128d_private a_= simde__m128d_to_private(a);
774     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
775     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
775     Фрагмент с неоднозначным синтаксисом — i++)
776     Записывает в r_.f64[i] значение a_.f64[0]
779     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103285"></a>

## simde_mm512_mask_broadcastsd_pd

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 789 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_broadcastsd_pd(simde__m512d src,simde__mmask8 k,simde__m128d a)
```

AST с фрагментами · строки 789–806

```
790 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
791   Возвращает _mm512_mask_broadcastsd_pd(src, k, a)
792   Ветка препроцессора — #else
793     Объявляет — simde__m512d_private src_ = simde__m512d_to_private(src), r_;
796     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a);
799     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
800     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
800     Фрагмент с неоднозначным синтаксисом — i++)
801     Записывает в r_.f64[i] значение ((k >> i) & 1) ? a_.f64[0] : src_.f64[i]
804     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103286"></a>

## simde_mm512_maskz_broadcastsd_pd

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 814 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_broadcastsd_pd(simde__mmask8 k,simde__m128d a)
```

AST с фрагментами · строки 814–830

```
815 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
816   Возвращает _mm512_maskz_broadcastsd_pd(k, a)
817   Ветка препроцессора — #else
818     Объявляет — simde__m512d_private r_;
820     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a);
823     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
824     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
824     Фрагмент с неоднозначным синтаксисом — i++)
825     Записывает в r_.f64[i] значение ((k >> i) & 1) ? a_.f64[0] : INT64_C(0)
828     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103287"></a>

## simde_mm512_broadcastb_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 838 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_broadcastb_epi8(simde__m128i a)
```

AST · строки 838–845

```
839 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
840   Возвращает _mm512_broadcastb_epi8(a)
841   Ветка препроцессора — #else
842     Объявляет — simde__m128i_private a_= simde__m128i_to_private(a);
843     Возвращает simde_mm512_set1_epi8(a_.i8[0])
```

<a id="sym-2103288"></a>

## simde_mm512_mask_broadcastb_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 853 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_broadcastb_epi8(simde__m512i src,simde__mmask64 k,simde__m128i a)
```

AST · строки 853–859

```
854 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
855   Возвращает _mm512_mask_broadcastb_epi8(src, k, a)
856   Ветка препроцессора — #else
857     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_broadcastb_epi8(a))
```

<a id="sym-2103289"></a>

## simde_mm512_maskz_broadcastb_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 867 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_broadcastb_epi8(simde__mmask64 k,simde__m128i a)
```

AST · строки 867–873

```
868 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
869   Возвращает _mm512_maskz_broadcastb_epi8(k, a)
870   Ветка препроцессора — #else
871     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_broadcastb_epi8(a))
```

<a id="sym-2103290"></a>

## simde_mm512_broadcastw_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/broadcast.h, строка 881 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_broadcastw_epi16(simde__m128i a)
```

AST · строки 881–888

```
882 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
883   Возвращает _mm512_broadcastw_epi16(a)
884   Ветка препроцессора — #else
885     Объявляет — simde__m128i_private a_= simde__m128i_to_private(a);
886     Возвращает simde_mm512_set1_epi16(a_.i16[0])
```

<a id="sym-2103291"></a>

## simde_mm512_castpd_ps

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 41 · function

```
simde_mm512_castpd_ps(simde__m512d a)
```

AST · строки 41–49

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Возвращает _mm512_castpd_ps(a)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512 r;
46     Вызывает simde_memcpy(&r, &a, sizeof(r))
47     Возвращает r
```

<a id="sym-2103292"></a>

## simde_mm512_castpd_si512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_castpd_si512(simde__m512d a)
```

AST · строки 57–65

```
58 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
59   Возвращает _mm512_castpd_si512(a)
60   Ветка препроцессора — #else
61     Объявляет — simde__m512i r;
62     Вызывает simde_memcpy(&r, &a, sizeof(r))
63     Возвращает r
```

<a id="sym-2103293"></a>

## simde_mm512_castps_pd

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_castps_pd(simde__m512 a)
```

AST · строки 73–81

```
74 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
75   Возвращает _mm512_castps_pd(a)
76   Ветка препроцессора — #else
77     Объявляет — simde__m512d r;
78     Вызывает simde_memcpy(&r, &a, sizeof(r))
79     Возвращает r
```

<a id="sym-2103294"></a>

## simde_mm512_castps_si512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_castps_si512(simde__m512 a)
```

AST · строки 89–97

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
91   Возвращает _mm512_castps_si512(a)
92   Ветка препроцессора — #else
93     Объявляет — simde__m512i r;
94     Вызывает simde_memcpy(&r, &a, sizeof(r))
95     Возвращает r
```

<a id="sym-2103295"></a>

## simde_mm512_castph_si512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 105 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_castph_si512(simde__m512h a)
```

AST · строки 105–113

```
106 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
107   Возвращает _mm512_castph_si512(a)
108   Ветка препроцессора — #else
109     Объявляет — simde__m512i r;
110     Вызывает simde_memcpy(&r, &a, sizeof(r))
111     Возвращает r
```

<a id="sym-2103296"></a>

## simde_mm512_castsi512_ph

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 122 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_castsi512_ph(simde__m512i a)
```

AST · строки 122–130

```
123 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
124   Возвращает _mm512_castsi512_ph(a)
125   Ветка препроцессора — #else
126     Объявляет — simde__m512h r;
127     Вызывает simde_memcpy(&r, &a, sizeof(r))
128     Возвращает r
```

<a id="sym-2103297"></a>

## simde_mm512_castsi512_ps

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_castsi512_ps(simde__m512i a)
```

AST · строки 138–146

```
139 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
140   Возвращает _mm512_castsi512_ps(a)
141   Ветка препроцессора — #else
142     Объявляет — simde__m512 r;
143     Вызывает simde_memcpy(&r, &a, sizeof(r))
144     Возвращает r
```

<a id="sym-2103298"></a>

## simde_mm512_castsi512_pd

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_castsi512_pd(simde__m512i a)
```

AST · строки 154–162

```
155 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
156   Возвращает _mm512_castsi512_pd(a)
157   Ветка препроцессора — #else
158     Объявляет — simde__m512d r;
159     Вызывает simde_memcpy(&r, &a, sizeof(r))
160     Возвращает r
```

<a id="sym-2103299"></a>

## simde_mm512_castpd128_pd512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 170 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_castpd128_pd512(simde__m128d a)
```

AST · строки 170–178

```
171 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
172   Возвращает _mm512_castpd128_pd512(a)
173   Ветка препроцессора — #else
174     Объявляет — simde__m512d_private r_;
175     Записывает в r_.m128d[0] значение a
176     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103300"></a>

## simde_mm512_castpd256_pd512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 186 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_castpd256_pd512(simde__m256d a)
```

AST · строки 186–194

```
187 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
188   Возвращает _mm512_castpd256_pd512(a)
189   Ветка препроцессора — #else
190     Объявляет — simde__m512d_private r_;
191     Записывает в r_.m256d[0] значение a
192     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103301"></a>

## simde_mm512_castpd512_pd128

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm512_castpd512_pd128(simde__m512d a)
```

AST · строки 202–209

```
203 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
204   Возвращает _mm512_castpd512_pd128(a)
205   Ветка препроцессора — #else
206     Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
207     Возвращает a_.m128d[0]
```

<a id="sym-2103302"></a>

## simde_mm512_castpd512_pd256

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm512_castpd512_pd256(simde__m512d a)
```

AST · строки 217–224

```
218 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
219   Возвращает _mm512_castpd512_pd256(a)
220   Ветка препроцессора — #else
221     Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
222     Возвращает a_.m256d[0]
```

<a id="sym-2103303"></a>

## simde_mm512_castps128_ps512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_castps128_ps512(simde__m128 a)
```

AST · строки 232–240

```
233 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
234   Возвращает _mm512_castps128_ps512(a)
235   Ветка препроцессора — #else
236     Объявляет — simde__m512_private r_;
237     Записывает в r_.m128[0] значение a
238     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103304"></a>

## simde_mm512_castps256_ps512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 248 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_castps256_ps512(simde__m256 a)
```

AST · строки 248–256

```
249 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
250   Возвращает _mm512_castps256_ps512(a)
251   Ветка препроцессора — #else
252     Объявляет — simde__m512_private r_;
253     Записывает в r_.m256[0] значение a
254     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103305"></a>

## simde_mm512_castps512_ps128

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 264 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm512_castps512_ps128(simde__m512 a)
```

AST · строки 264–271

```
265 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
266   Возвращает _mm512_castps512_ps128(a)
267   Ветка препроцессора — #else
268     Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
269     Возвращает a_.m128[0]
```

<a id="sym-2103306"></a>

## simde_mm512_castps512_ps256

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm512_castps512_ps256(simde__m512 a)
```

AST · строки 279–286

```
280 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
281   Возвращает _mm512_castps512_ps256(a)
282   Ветка препроцессора — #else
283     Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
284     Возвращает a_.m256[0]
```

<a id="sym-2103307"></a>

## simde_mm512_castsi128_si512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 294 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_castsi128_si512(simde__m128i a)
```

AST · строки 294–302

```
295 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
296   Возвращает _mm512_castsi128_si512(a)
297   Ветка препроцессора — #else
298     Объявляет — simde__m512i_private r_;
299     Записывает в r_.m128i[0] значение a
300     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103308"></a>

## simde_mm512_castsi256_si512

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_castsi256_si512(simde__m256i a)
```

AST · строки 310–318

```
311 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
312   Возвращает _mm512_castsi256_si512(a)
313   Ветка препроцессора — #else
314     Объявляет — simde__m512i_private r_;
315     Записывает в r_.m256i[0] значение a
316     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103309"></a>

## simde_mm512_castsi512_si128

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 326 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_castsi512_si128(simde__m512i a)
```

AST · строки 326–333

```
327 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
328   Возвращает _mm512_castsi512_si128(a)
329   Ветка препроцессора — #else
330     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
331     Возвращает a_.m128i[0]
```

<a id="sym-2103310"></a>

## simde_mm512_castsi512_si256

Source/ThirdParty/simde/include/simde/x86/avx512/cast.h, строка 341 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_castsi512_si256(simde__m512i a)
```

AST · строки 341–348

```
342 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
343   Возвращает _mm512_castsi512_si256(a)
344   Ветка препроцессора — #else
345     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
346     Возвращает a_.m256i[0]
```

<a id="sym-2103311"></a>

## simde_mm512_cmp_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 43 · function

```
simde_mm512_cmp_epi8_mask(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 43–131

```
45 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50 Выбор ветви — switch (imm8)
51   Ветка SIMDE_MM_CMPINT_EQ
52   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
53     Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), (a_.i8 == b_.i8))
54     Ветка препроцессора — #else
55       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56       Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
56       Фрагмент с неоднозначным синтаксисом — i++)
57       Записывает в r_.i8[i] значение (a_.i8[i] == b_.i8[i]) ? ~UINT32_C(0) : UINT32_C(0)
60   Выходит из ближайшего цикла или switch — break;
62   Ветка SIMDE_MM_CMPINT_LT
63   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
64     Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), (a_.i8 < b_.i8))
65     Ветка препроцессора — #else
66       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
67       Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
67       Фрагмент с неоднозначным синтаксисом — i++)
68       Записывает в r_.i8[i] значение (a_.i8[i] < b_.i8[i]) ? ~UINT32_C(0) : UINT32_C(0)
71   Выходит из ближайшего цикла или switch — break;
73   Ветка SIMDE_MM_CMPINT_LE
74   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
75     Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), (a_.i8 <= b_.i8))
76     Ветка препроцессора — #else
77       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
78       Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
78       Фрагмент с неоднозначным синтаксисом — i++)
79       Записывает в r_.i8[i] значение (a_.i8[i] <= b_.i8[i]) ? ~UINT32_C(0) : UINT32_C(0)
82   Выходит из ближайшего цикла или switch — break;
84   Ветка SIMDE_MM_CMPINT_FALSE
85     Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
86     Выходит из ближайшего цикла или switch — break;
89   Ветка SIMDE_MM_CMPINT_NE
90   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
91     Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), (a_.i8 != b_.i8))
92     Ветка препроцессора — #else
93       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
94       Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
94       Фрагмент с неоднозначным синтаксисом — i++)
95       Записывает в r_.i8[i] значение (a_.i8[i] != b_.i8[i]) ? ~UINT32_C(0) : UINT32_C(0)
98   Выходит из ближайшего цикла или switch — break;
100   Ветка SIMDE_MM_CMPINT_NLT
101   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
102     Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), ~(a_.i8 < b_.i8))
103     Ветка препроцессора — #else
104       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
105       Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
105       Фрагмент с неоднозначным синтаксисом — i++)
106       Записывает в r_.i8[i] значение !(a_.i8[i] < b_.i8[i]) ? ~UINT32_C(0) : UINT32_C(0)
109   Выходит из ближайшего цикла или switch — break;
111   Ветка SIMDE_MM_CMPINT_NLE
112   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
113     Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), ~(a_.i8 <= b_.i8))
114     Ветка препроцессора — #else
115       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
116       Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
116       Фрагмент с неоднозначным синтаксисом — i++)
117       Записывает в r_.i8[i] значение !(a_.i8[i] <= b_.i8[i]) ? ~UINT32_C(0) : UINT32_C(0)
120   Выходит из ближайшего цикла или switch — break;
122   Ветка SIMDE_MM_CMPINT_TRUE
123     Записывает в r_ значение simde__m512i_to_private(simde_x_mm512_setone_si512())
124     Выходит из ближайшего цикла или switch — break;
126   Ветка default
127     Вызывает HEDLEY_UNREACHABLE()
130 Возвращает simde_mm512_movepi8_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103312"></a>

## simde_mm256_cmp_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 142 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmp_epi32_mask(simde__m256i a,simde__m256i b,const int imm8)
```

Границы Ctags с фрагментами · строки 142–230

```
144 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
149 Выбор ветви — switch (imm8)
150   Ветка SIMDE_MM_CMPINT_EQ
151   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
152     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 == b_.i32))
153     Ветка препроцессора — #else
154       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
155       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
155       Фрагмент с неоднозначным синтаксисом — i++)
156       Записывает в r_.i32[i] значение (a_.i32[i] == b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
159   Выходит из ближайшего цикла или switch — break;
161   Ветка SIMDE_MM_CMPINT_LT
162   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
163     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 < b_.i32))
164     Ветка препроцессора — #else
165       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
166       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
166       Фрагмент с неоднозначным синтаксисом — i++)
167       Записывает в r_.i32[i] значение (a_.i32[i] < b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
170   Выходит из ближайшего цикла или switch — break;
172   Ветка SIMDE_MM_CMPINT_LE
173   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
174     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 <= b_.i32))
175     Ветка препроцессора — #else
176       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
177       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
177       Фрагмент с неоднозначным синтаксисом — i++)
178       Записывает в r_.i32[i] значение (a_.i32[i] <= b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
181   Выходит из ближайшего цикла или switch — break;
183   Ветка SIMDE_MM_CMPINT_FALSE
184     Записывает в r_ значение simde__m256i_to_private(simde_mm256_setzero_si256())
185     Выходит из ближайшего цикла или switch — break;
188   Ветка SIMDE_MM_CMPINT_NE
189   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
190     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 != b_.i32))
191     Ветка препроцессора — #else
192       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
193       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
193       Фрагмент с неоднозначным синтаксисом — i++)
194       Записывает в r_.i32[i] значение (a_.i32[i] != b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
197   Выходит из ближайшего цикла или switch — break;
199   Ветка SIMDE_MM_CMPINT_NLT
200   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
201     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.i32 < b_.i32))
202     Ветка препроцессора — #else
203       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
204       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
204       Фрагмент с неоднозначным синтаксисом — i++)
205       Записывает в r_.i32[i] значение !(a_.i32[i] < b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
208   Выходит из ближайшего цикла или switch — break;
210   Ветка SIMDE_MM_CMPINT_NLE
211   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
212     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.i32 <= b_.i32))
213     Ветка препроцессора — #else
214       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
215       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
215       Фрагмент с неоднозначным синтаксисом — i++)
216       Записывает в r_.i32[i] значение !(a_.i32[i] <= b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
219   Выходит из ближайшего цикла или switch — break;
221   Ветка SIMDE_MM_CMPINT_TRUE
222     Записывает в r_ значение simde__m256i_to_private(simde_x_mm256_setone_si256())
223     Выходит из ближайшего цикла или switch — break;
225   Ветка default
226     Вызывает HEDLEY_UNREACHABLE()
229 Возвращает simde_mm256_movepi32_mask(simde__m256i_from_private(r_))
```

<a id="sym-2103313"></a>

## simde_mm512_cmp_ps_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 241 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmp_ps_mask(simde__m512 a,simde__m512 b,const int imm8)
```

Границы Ctags с фрагментами · строки 241–432

```
243 Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
248 Выбор ветви — switch (imm8)
249   Ветка SIMDE_CMP_EQ_OQ
250   Ветка SIMDE_CMP_EQ_OS
251   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
252     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 == b_.f32))
253     Ветка препроцессора — #else
254       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
255       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
255       Фрагмент с неоднозначным синтаксисом — i++)
256       Записывает в r_.i32[i] значение (a_.f32[i] == b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
259   Выходит из ближайшего цикла или switch — break;
261   Ветка SIMDE_CMP_LT_OQ
262   Ветка SIMDE_CMP_LT_OS
263   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
264     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 < b_.f32))
265     Ветка препроцессора — #else
266       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
267       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
267       Фрагмент с неоднозначным синтаксисом — i++)
268       Записывает в r_.i32[i] значение (a_.f32[i] < b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
271   Выходит из ближайшего цикла или switch — break;
273   Ветка SIMDE_CMP_LE_OQ
274   Ветка SIMDE_CMP_LE_OS
275   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
276     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 <= b_.f32))
277     Ветка препроцессора — #else
278       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
279       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
279       Фрагмент с неоднозначным синтаксисом — i++)
280       Записывает в r_.i32[i] значение (a_.f32[i] <= b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
283   Выходит из ближайшего цикла или switch — break;
285   Ветка SIMDE_CMP_UNORD_Q
286   Ветка SIMDE_CMP_UNORD_S
287   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
288     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 != a_.f32) | (b_.f32 != b_.f32))
289     Ветка препроцессора — #else
290       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
291       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
291       Фрагмент с неоднозначным синтаксисом — i++)
292       Записывает в r_.i32[i] значение ((a_.f32[i] != a_.f32[i]) || (b_.f32[i] != b_.f32[i])) ? ~INT32_C(0) : INT32_C(0)
295   Выходит из ближайшего цикла или switch — break;
297   Ветка SIMDE_CMP_NEQ_UQ
298   Ветка SIMDE_CMP_NEQ_US
299   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
300     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 != b_.f32))
301     Ветка препроцессора — #else
302       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
303       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
303       Фрагмент с неоднозначным синтаксисом — i++)
304       Записывает в r_.i32[i] значение (a_.f32[i] != b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
307   Выходит из ближайшего цикла или switch — break;
309   Ветка SIMDE_CMP_NEQ_OQ
310   Ветка SIMDE_CMP_NEQ_OS
311   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
312     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 == a_.f32) & (b_.f32 == b_.f32) & (a_.f32 != b_.f32))
313     Ветка препроцессора — #else
314       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
315       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
315       Фрагмент с неоднозначным синтаксисом — i++)
316       Записывает в r_.i32[i] значение ((a_.f32[i] == a_.f32[i]) & (b_.f32[i] == b_.f32[i]) & (a_.f32[i] != b_.f32[i])) ? ~INT32_C(0) : INT32_C(0)
319   Выходит из ближайшего цикла или switch — break;
321   Ветка SIMDE_CMP_NLT_UQ
322   Ветка SIMDE_CMP_NLT_US
323   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
324     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.f32 < b_.f32))
325     Ветка препроцессора — #else
326       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
327       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
327       Фрагмент с неоднозначным синтаксисом — i++)
328       Записывает в r_.i32[i] значение !(a_.f32[i] < b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
331   Выходит из ближайшего цикла или switch — break;
333   Ветка SIMDE_CMP_NLE_UQ
334   Ветка SIMDE_CMP_NLE_US
335   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
336     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.f32 <= b_.f32))
337     Ветка препроцессора — #else
338       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
339       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
339       Фрагмент с неоднозначным синтаксисом — i++)
340       Записывает в r_.i32[i] значение !(a_.f32[i] <= b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
343   Выходит из ближайшего цикла или switch — break;
345   Ветка SIMDE_CMP_ORD_Q
346   Ветка SIMDE_CMP_ORD_S
347   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
348     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ((a_.f32 == a_.f32) & (b_.f32 == b_.f32)))
349     Ветка препроцессора — #else
350       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
351       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
351       Фрагмент с неоднозначным синтаксисом — i++)
352       Записывает в r_.i32[i] значение ((a_.f32[i] == a_.f32[i]) & (b_.f32[i] == b_.f32[i])) ? ~INT32_C(0) : INT32_C(0)
355   Выходит из ближайшего цикла или switch — break;
357   Ветка SIMDE_CMP_EQ_UQ
358   Ветка SIMDE_CMP_EQ_US
359   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
360     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 != a_.f32) | (b_.f32 != b_.f32) | (a_.f32 == b_.f32))
361     Ветка препроцессора — #else
362       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
363       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
363       Фрагмент с неоднозначным синтаксисом — i++)
364       Записывает в r_.i32[i] значение ((a_.f32[i] != a_.f32[i]) | (b_.f32[i] != b_.f32[i]) | (a_.f32[i] == b_.f32[i])) ? ~INT32_C(0) : INT32_C(0)
367   Выходит из ближайшего цикла или switch — break;
369   Ветка SIMDE_CMP_NGE_UQ
370   Ветка SIMDE_CMP_NGE_US
371   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
372     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.f32 >= b_.f32))
373     Ветка препроцессора — #else
374       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
375       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
375       Фрагмент с неоднозначным синтаксисом — i++)
376       Записывает в r_.i32[i] значение !(a_.f32[i] >= b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
379   Выходит из ближайшего цикла или switch — break;
381   Ветка SIMDE_CMP_NGT_UQ
382   Ветка SIMDE_CMP_NGT_US
383   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
384     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.f32 > b_.f32))
385     Ветка препроцессора — #else
386       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
387       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
387       Фрагмент с неоднозначным синтаксисом — i++)
388       Записывает в r_.i32[i] значение !(a_.f32[i] > b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
391   Выходит из ближайшего цикла или switch — break;
393   Ветка SIMDE_CMP_FALSE_OQ
394   Ветка SIMDE_CMP_FALSE_OS
395     Записывает в r_ значение simde__m512_to_private(simde_mm512_setzero_ps())
396     Выходит из ближайшего цикла или switch — break;
398   Ветка SIMDE_CMP_GE_OQ
399   Ветка SIMDE_CMP_GE_OS
400   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
401     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 >= b_.f32))
402     Ветка препроцессора — #else
403       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
404       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
404       Фрагмент с неоднозначным синтаксисом — i++)
405       Записывает в r_.i32[i] значение (a_.f32[i] >= b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
408   Выходит из ближайшего цикла или switch — break;
410   Ветка SIMDE_CMP_GT_OQ
411   Ветка SIMDE_CMP_GT_OS
412   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
413     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.f32 > b_.f32))
414     Ветка препроцессора — #else
415       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
416       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
416       Фрагмент с неоднозначным синтаксисом — i++)
417       Записывает в r_.i32[i] значение (a_.f32[i] > b_.f32[i]) ? ~INT32_C(0) : INT32_C(0)
420   Выходит из ближайшего цикла или switch — break;
422   Ветка SIMDE_CMP_TRUE_UQ
423   Ветка SIMDE_CMP_TRUE_US
424     Записывает в r_ значение simde__m512_to_private(simde_x_mm512_setone_ps())
425     Выходит из ближайшего цикла или switch — break;
427   Ветка default
428     Вызывает HEDLEY_UNREACHABLE()
431 Возвращает simde_mm512_movepi32_mask(simde_mm512_castps_si512(simde__m512_from_private(r_)))
```

<a id="sym-2103314"></a>

## simde_mm512_cmp_pd_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 489 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmp_pd_mask(simde__m512d a,simde__m512d b,const int imm8)
```

Границы Ctags с фрагментами · строки 489–680

```
491 Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
496 Выбор ветви — switch (imm8)
497   Ветка SIMDE_CMP_EQ_OQ
498   Ветка SIMDE_CMP_EQ_OS
499   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
500     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 == b_.f64))
501     Ветка препроцессора — #else
502       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
503       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
503       Фрагмент с неоднозначным синтаксисом — i++)
504       Записывает в r_.i64[i] значение (a_.f64[i] == b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
507   Выходит из ближайшего цикла или switch — break;
509   Ветка SIMDE_CMP_LT_OQ
510   Ветка SIMDE_CMP_LT_OS
511   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
512     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 < b_.f64))
513     Ветка препроцессора — #else
514       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
515       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
515       Фрагмент с неоднозначным синтаксисом — i++)
516       Записывает в r_.i64[i] значение (a_.f64[i] < b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
519   Выходит из ближайшего цикла или switch — break;
521   Ветка SIMDE_CMP_LE_OQ
522   Ветка SIMDE_CMP_LE_OS
523   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
524     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 <= b_.f64))
525     Ветка препроцессора — #else
526       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
527       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
527       Фрагмент с неоднозначным синтаксисом — i++)
528       Записывает в r_.i64[i] значение (a_.f64[i] <= b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
531   Выходит из ближайшего цикла или switch — break;
533   Ветка SIMDE_CMP_UNORD_Q
534   Ветка SIMDE_CMP_UNORD_S
535   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
536     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 != a_.f64) | (b_.f64 != b_.f64))
537     Ветка препроцессора — #else
538       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
539       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
539       Фрагмент с неоднозначным синтаксисом — i++)
540       Записывает в r_.i64[i] значение ((a_.f64[i] != a_.f64[i]) || (b_.f64[i] != b_.f64[i])) ? ~INT64_C(0) : INT64_C(0)
543   Выходит из ближайшего цикла или switch — break;
545   Ветка SIMDE_CMP_NEQ_UQ
546   Ветка SIMDE_CMP_NEQ_US
547   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
548     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 != b_.f64))
549     Ветка препроцессора — #else
550       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
551       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
551       Фрагмент с неоднозначным синтаксисом — i++)
552       Записывает в r_.i64[i] значение (a_.f64[i] != b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
555   Выходит из ближайшего цикла или switch — break;
557   Ветка SIMDE_CMP_NEQ_OQ
558   Ветка SIMDE_CMP_NEQ_OS
559   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
560     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 == a_.f64) & (b_.f64 == b_.f64) & (a_.f64 != b_.f64))
561     Ветка препроцессора — #else
562       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
563       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
563       Фрагмент с неоднозначным синтаксисом — i++)
564       Записывает в r_.i64[i] значение ((a_.f64[i] == a_.f64[i]) & (b_.f64[i] == b_.f64[i]) & (a_.f64[i] != b_.f64[i])) ? ~INT64_C(0) : INT64_C(0)
567   Выходит из ближайшего цикла или switch — break;
569   Ветка SIMDE_CMP_NLT_UQ
570   Ветка SIMDE_CMP_NLT_US
571   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
572     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), ~(a_.f64 < b_.f64))
573     Ветка препроцессора — #else
574       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
575       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
575       Фрагмент с неоднозначным синтаксисом — i++)
576       Записывает в r_.i64[i] значение !(a_.f64[i] < b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
579   Выходит из ближайшего цикла или switch — break;
581   Ветка SIMDE_CMP_NLE_UQ
582   Ветка SIMDE_CMP_NLE_US
583   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
584     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), ~(a_.f64 <= b_.f64))
585     Ветка препроцессора — #else
586       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
587       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
587       Фрагмент с неоднозначным синтаксисом — i++)
588       Записывает в r_.i64[i] значение !(a_.f64[i] <= b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
591   Выходит из ближайшего цикла или switch — break;
593   Ветка SIMDE_CMP_ORD_Q
594   Ветка SIMDE_CMP_ORD_S
595   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
596     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), ((a_.f64 == a_.f64) & (b_.f64 == b_.f64)))
597     Ветка препроцессора — #else
598       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
599       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
599       Фрагмент с неоднозначным синтаксисом — i++)
600       Записывает в r_.i64[i] значение ((a_.f64[i] == a_.f64[i]) & (b_.f64[i] == b_.f64[i])) ? ~INT64_C(0) : INT64_C(0)
603   Выходит из ближайшего цикла или switch — break;
605   Ветка SIMDE_CMP_EQ_UQ
606   Ветка SIMDE_CMP_EQ_US
607   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
608     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 != a_.f64) | (b_.f64 != b_.f64) | (a_.f64 == b_.f64))
609     Ветка препроцессора — #else
610       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
611       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
611       Фрагмент с неоднозначным синтаксисом — i++)
612       Записывает в r_.i64[i] значение ((a_.f64[i] != a_.f64[i]) | (b_.f64[i] != b_.f64[i]) | (a_.f64[i] == b_.f64[i])) ? ~INT64_C(0) : INT64_C(0)
615   Выходит из ближайшего цикла или switch — break;
617   Ветка SIMDE_CMP_NGE_UQ
618   Ветка SIMDE_CMP_NGE_US
619   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
620     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), ~(a_.f64 >= b_.f64))
621     Ветка препроцессора — #else
622       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
623       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
623       Фрагмент с неоднозначным синтаксисом — i++)
624       Записывает в r_.i64[i] значение !(a_.f64[i] >= b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
627   Выходит из ближайшего цикла или switch — break;
629   Ветка SIMDE_CMP_NGT_UQ
630   Ветка SIMDE_CMP_NGT_US
631   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
632     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), ~(a_.f64 > b_.f64))
633     Ветка препроцессора — #else
634       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
635       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
635       Фрагмент с неоднозначным синтаксисом — i++)
636       Записывает в r_.i64[i] значение !(a_.f64[i] > b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
639   Выходит из ближайшего цикла или switch — break;
641   Ветка SIMDE_CMP_FALSE_OQ
642   Ветка SIMDE_CMP_FALSE_OS
643     Записывает в r_ значение simde__m512d_to_private(simde_mm512_setzero_pd())
644     Выходит из ближайшего цикла или switch — break;
646   Ветка SIMDE_CMP_GE_OQ
647   Ветка SIMDE_CMP_GE_OS
648   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
649     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 >= b_.f64))
650     Ветка препроцессора — #else
651       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
652       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
652       Фрагмент с неоднозначным синтаксисом — i++)
653       Записывает в r_.i64[i] значение (a_.f64[i] >= b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
656   Выходит из ближайшего цикла или switch — break;
658   Ветка SIMDE_CMP_GT_OQ
659   Ветка SIMDE_CMP_GT_OS
660   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
661     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.f64 > b_.f64))
662     Ветка препроцессора — #else
663       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
664       Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
664       Фрагмент с неоднозначным синтаксисом — i++)
665       Записывает в r_.i64[i] значение (a_.f64[i] > b_.f64[i]) ? ~INT64_C(0) : INT64_C(0)
668   Выходит из ближайшего цикла или switch — break;
670   Ветка SIMDE_CMP_TRUE_UQ
671   Ветка SIMDE_CMP_TRUE_US
672     Записывает в r_ значение simde__m512d_to_private(simde_x_mm512_setone_pd())
673     Выходит из ближайшего цикла или switch — break;
675   Ветка default
676     Вызывает HEDLEY_UNREACHABLE()
679 Возвращает simde_mm512_movepi64_mask(simde_mm512_castpd_si512(simde__m512d_from_private(r_)))
```

<a id="sym-2103315"></a>

## simde_mm512_cmp_ph_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 737 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmp_ph_mask(simde__m512h a,simde__m512h b,const int imm8)
```

Границы Ctags с фрагментами · строки 737–955

```
739 Объявляет — simde__m512h_private r_, a_ = simde__m512h_to_private(a), b_ = simde__m512h_to_private(b);
744 Выбор ветви — switch (imm8)
745   Ветка SIMDE_CMP_EQ_OQ
746   Ветка SIMDE_CMP_EQ_OS
747   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
748     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 == b_.f16))
749     Ветка препроцессора — #else
750       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
751       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
751       Фрагмент с неоднозначным синтаксисом — i++)
752       Записывает в r_.i16[i] значение ( simde_float16_as_uint16(a_.f16[i]) == simde_float16_as_uint16(b_.f16[i]) && !simde_isnanhf(a_.f16[i]) && !simde_isnanhf(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
758   Выходит из ближайшего цикла или switch — break;
760   Ветка SIMDE_CMP_LT_OQ
761   Ветка SIMDE_CMP_LT_OS
762   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
763     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 < b_.f16))
764     Ветка препроцессора — #else
765       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
766       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
766       Фрагмент с неоднозначным синтаксисом — i++)
767       Записывает в r_.i16[i] значение (simde_float16_to_float32(a_.f16[i]) < simde_float16_to_float32(b_.f16[i])) ? ~INT16_C(0) : INT16_C(0)
770   Выходит из ближайшего цикла или switch — break;
772   Ветка SIMDE_CMP_LE_OQ
773   Ветка SIMDE_CMP_LE_OS
774   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
775     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 <= b_.f16))
776     Ветка препроцессора — #else
777       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
778       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
778       Фрагмент с неоднозначным синтаксисом — i++)
779       Записывает в r_.i16[i] значение (simde_float16_to_float32(a_.f16[i]) <= simde_float16_to_float32(b_.f16[i])) ? ~INT16_C(0) : INT16_C(0)
782   Выходит из ближайшего цикла или switch — break;
784   Ветка SIMDE_CMP_UNORD_Q
785   Ветка SIMDE_CMP_UNORD_S
786   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
787     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 != a_.f16) | (b_.f16 != b_.f16))
788     Ветка препроцессора — #else
789       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
790       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
790       Фрагмент с неоднозначным синтаксисом — i++)
791       Записывает в r_.i16[i] значение ( (simde_float16_to_float32(a_.f16[i]) != simde_float16_to_float32(a_.f16[i])) || (simde_float16_to_float32(b_.f16[i]) != simde_float16_to_float32(b_.f16[i])) ) ? ~INT16_C(0) : INT16_C(0)
797   Выходит из ближайшего цикла или switch — break;
799   Ветка SIMDE_CMP_NEQ_UQ
800   Ветка SIMDE_CMP_NEQ_US
801   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
802     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 != b_.f16))
803     Ветка препроцессора — #else
804       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
805       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
805       Фрагмент с неоднозначным синтаксисом — i++)
806       Записывает в r_.i16[i] значение ( (simde_float16_as_uint16(a_.f16[i]) != simde_float16_as_uint16(b_.f16[i])) || simde_isnanhf(a_.f16[i]) || simde_isnanhf(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
812   Выходит из ближайшего цикла или switch — break;
814   Ветка SIMDE_CMP_NEQ_OQ
815   Ветка SIMDE_CMP_NEQ_OS
816   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
817     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 == a_.f16) & (b_.f16 == b_.f16) & (a_.f16 != b_.f16))
818     Ветка препроцессора — #else
819       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
820       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
820       Фрагмент с неоднозначным синтаксисом — i++)
821       Записывает в r_.i16[i] значение ( !(simde_isnanhf(a_.f16[i]) || simde_isnanhf(b_.f16[i])) && (simde_float16_as_uint16(a_.f16[i]) != simde_float16_as_uint16(b_.f16[i])) ) ? ~INT16_C(0) : INT16_C(0)
827   Выходит из ближайшего цикла или switch — break;
829   Ветка SIMDE_CMP_NLT_UQ
830   Ветка SIMDE_CMP_NLT_US
831   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
832     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), ~(a_.f16 < b_.f16))
833     Ветка препроцессора — #else
834       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
835       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
835       Фрагмент с неоднозначным синтаксисом — i++)
836       Записывает в r_.i16[i] значение !( simde_float16_to_float32(a_.f16[i]) < simde_float16_to_float32(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
841   Выходит из ближайшего цикла или switch — break;
843   Ветка SIMDE_CMP_NLE_UQ
844   Ветка SIMDE_CMP_NLE_US
845   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
846     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), ~(a_.f16 <= b_.f16))
847     Ветка препроцессора — #else
848       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
849       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
849       Фрагмент с неоднозначным синтаксисом — i++)
850       Записывает в r_.i16[i] значение !( simde_float16_to_float32(a_.f16[i]) <= simde_float16_to_float32(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
855   Выходит из ближайшего цикла или switch — break;
857   Ветка SIMDE_CMP_ORD_Q
858   Ветка SIMDE_CMP_ORD_S
859   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
860     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), ((a_.f16 == a_.f16) & (b_.f16 == b_.f16)))
861     Ветка препроцессора — #else
862       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
863       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
863       Фрагмент с неоднозначным синтаксисом — i++)
864       Записывает в r_.i16[i] значение (simde_isnanhf(a_.f16[i]) || simde_isnanhf(b_.f16[i])) ? INT16_C(0) : ~INT16_C(0)
867   Выходит из ближайшего цикла или switch — break;
869   Ветка SIMDE_CMP_EQ_UQ
870   Ветка SIMDE_CMP_EQ_US
871   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
872     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 != a_.f16) | (b_.f16 != b_.f16) | (a_.f16 == b_.f16))
873     Ветка препроцессора — #else
874       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
875       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
875       Фрагмент с неоднозначным синтаксисом — i++)
876       Записывает в r_.i16[i] значение ( (simde_isnanhf(a_.f16[i]) || simde_isnanhf(b_.f16[i])) || (simde_float16_as_uint16(a_.f16[i]) == simde_float16_as_uint16(b_.f16[i])) ) ? ~INT16_C(0) : INT16_C(0)
882   Выходит из ближайшего цикла или switch — break;
884   Ветка SIMDE_CMP_NGE_UQ
885   Ветка SIMDE_CMP_NGE_US
886   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
887     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), ~(a_.f16 >= b_.f16))
888     Ветка препроцессора — #else
889       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
890       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
890       Фрагмент с неоднозначным синтаксисом — i++)
891       Записывает в r_.i16[i] значение !( simde_float16_to_float32(a_.f16[i]) >= simde_float16_to_float32(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
896   Выходит из ближайшего цикла или switch — break;
898   Ветка SIMDE_CMP_NGT_UQ
899   Ветка SIMDE_CMP_NGT_US
900   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
901     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), ~(a_.f16 > b_.f16))
902     Ветка препроцессора — #else
903       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
904       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
904       Фрагмент с неоднозначным синтаксисом — i++)
905       Записывает в r_.i16[i] значение !( simde_float16_to_float32(a_.f16[i]) > simde_float16_to_float32(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
910   Выходит из ближайшего цикла или switch — break;
912   Ветка SIMDE_CMP_FALSE_OQ
913   Ветка SIMDE_CMP_FALSE_OS
914     Записывает в r_ значение simde__m512h_to_private(simde_mm512_setzero_ph())
915     Выходит из ближайшего цикла или switch — break;
917   Ветка SIMDE_CMP_GE_OQ
918   Ветка SIMDE_CMP_GE_OS
919   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
920     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 >= b_.f16))
921     Ветка препроцессора — #else
922       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
923       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
923       Фрагмент с неоднозначным синтаксисом — i++)
924       Записывает в r_.i16[i] значение ( simde_float16_to_float32(a_.f16[i]) >= simde_float16_to_float32(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
929   Выходит из ближайшего цикла или switch — break;
931   Ветка SIMDE_CMP_GT_OQ
932   Ветка SIMDE_CMP_GT_OS
933   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_FLOAT16_VECTOR)
934     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.f16 > b_.f16))
935     Ветка препроцессора — #else
936       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
937       Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
937       Фрагмент с неоднозначным синтаксисом — i++)
938       Записывает в r_.i16[i] значение ( simde_float16_to_float32(a_.f16[i]) > simde_float16_to_float32(b_.f16[i]) ) ? ~INT16_C(0) : INT16_C(0)
943   Выходит из ближайшего цикла или switch — break;
945   Ветка SIMDE_CMP_TRUE_UQ
946   Ветка SIMDE_CMP_TRUE_US
947     Записывает в r_ значение simde__m512h_to_private(simde_x_mm512_setone_ph())
948     Выходит из ближайшего цикла или switch — break;
950   Ветка default
951     Вызывает HEDLEY_UNREACHABLE()
954 Возвращает simde_mm512_movepi16_mask(simde_mm512_castph_si512(simde__m512h_from_private(r_)))
```

<a id="sym-2103316"></a>

## simde_mm512_cmp_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 966 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmp_epi16_mask(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 966–1054

```
968 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
973 Выбор ветви — switch (imm8)
974   Ветка SIMDE_MM_CMPINT_EQ
975   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
976     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.i16 == b_.i16))
977     Ветка препроцессора — #else
978       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
979       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
979       Фрагмент с неоднозначным синтаксисом — i++)
980       Записывает в r_.i16[i] значение (a_.i16[i] == b_.i16[i]) ? ~UINT16_C(0) : UINT16_C(0)
983   Выходит из ближайшего цикла или switch — break;
985   Ветка SIMDE_MM_CMPINT_LT
986   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
987     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.i16 < b_.i16))
988     Ветка препроцессора — #else
989       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
990       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
990       Фрагмент с неоднозначным синтаксисом — i++)
991       Записывает в r_.i16[i] значение (a_.i16[i] < b_.i16[i]) ? ~UINT16_C(0) : UINT16_C(0)
994   Выходит из ближайшего цикла или switch — break;
996   Ветка SIMDE_MM_CMPINT_LE
997   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
998     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.i16 <= b_.i16))
999     Ветка препроцессора — #else
1000       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1001       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1001       Фрагмент с неоднозначным синтаксисом — i++)
1002       Записывает в r_.i16[i] значение (a_.i16[i] <= b_.i16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1005   Выходит из ближайшего цикла или switch — break;
1007   Ветка SIMDE_MM_CMPINT_FALSE
1008     Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
1009     Выходит из ближайшего цикла или switch — break;
1012   Ветка SIMDE_MM_CMPINT_NE
1013   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1014     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), (a_.i16 != b_.i16))
1015     Ветка препроцессора — #else
1016       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1017       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1017       Фрагмент с неоднозначным синтаксисом — i++)
1018       Записывает в r_.i16[i] значение (a_.i16[i] != b_.i16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1021   Выходит из ближайшего цикла или switch — break;
1023   Ветка SIMDE_MM_CMPINT_NLT
1024   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1025     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), ~(a_.i16 < b_.i16))
1026     Ветка препроцессора — #else
1027       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1028       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1028       Фрагмент с неоднозначным синтаксисом — i++)
1029       Записывает в r_.i16[i] значение !(a_.i16[i] < b_.i16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1032   Выходит из ближайшего цикла или switch — break;
1034   Ветка SIMDE_MM_CMPINT_NLE
1035   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1036     Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), ~(a_.i16 <= b_.i16))
1037     Ветка препроцессора — #else
1038       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1039       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1039       Фрагмент с неоднозначным синтаксисом — i++)
1040       Записывает в r_.i16[i] значение !(a_.i16[i] <= b_.i16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1043   Выходит из ближайшего цикла или switch — break;
1045   Ветка SIMDE_MM_CMPINT_TRUE
1046     Записывает в r_ значение simde__m512i_to_private(simde_x_mm512_setone_si512())
1047     Выходит из ближайшего цикла или switch — break;
1049   Ветка default
1050     Вызывает HEDLEY_UNREACHABLE()
1053 Возвращает simde_mm512_movepi16_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103317"></a>

## simde_mm512_cmp_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 1075 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmp_epi32_mask(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 1075–1163

```
1077 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1082 Выбор ветви — switch (imm8)
1083   Ветка SIMDE_MM_CMPINT_EQ
1084   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1085     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 == b_.i32))
1086     Ветка препроцессора — #else
1087       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1088       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1088       Фрагмент с неоднозначным синтаксисом — i++)
1089       Записывает в r_.i32[i] значение (a_.i32[i] == b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1092   Выходит из ближайшего цикла или switch — break;
1094   Ветка SIMDE_MM_CMPINT_LT
1095   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1096     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 < b_.i32))
1097     Ветка препроцессора — #else
1098       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1099       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1099       Фрагмент с неоднозначным синтаксисом — i++)
1100       Записывает в r_.i32[i] значение (a_.i32[i] < b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1103   Выходит из ближайшего цикла или switch — break;
1105   Ветка SIMDE_MM_CMPINT_LE
1106   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1107     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 <= b_.i32))
1108     Ветка препроцессора — #else
1109       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1110       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1110       Фрагмент с неоднозначным синтаксисом — i++)
1111       Записывает в r_.i32[i] значение (a_.i32[i] <= b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1114   Выходит из ближайшего цикла или switch — break;
1116   Ветка SIMDE_MM_CMPINT_FALSE
1117     Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
1118     Выходит из ближайшего цикла или switch — break;
1121   Ветка SIMDE_MM_CMPINT_NE
1122   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1123     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), (a_.i32 != b_.i32))
1124     Ветка препроцессора — #else
1125       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1126       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1126       Фрагмент с неоднозначным синтаксисом — i++)
1127       Записывает в r_.i32[i] значение (a_.i32[i] != b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1130   Выходит из ближайшего цикла или switch — break;
1132   Ветка SIMDE_MM_CMPINT_NLT
1133   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1134     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.i32 < b_.i32))
1135     Ветка препроцессора — #else
1136       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1137       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1137       Фрагмент с неоднозначным синтаксисом — i++)
1138       Записывает в r_.i32[i] значение !(a_.i32[i] < b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1141   Выходит из ближайшего цикла или switch — break;
1143   Ветка SIMDE_MM_CMPINT_NLE
1144   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1145     Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), ~(a_.i32 <= b_.i32))
1146     Ветка препроцессора — #else
1147       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1148       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1148       Фрагмент с неоднозначным синтаксисом — i++)
1149       Записывает в r_.i32[i] значение !(a_.i32[i] <= b_.i32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1152   Выходит из ближайшего цикла или switch — break;
1154   Ветка SIMDE_MM_CMPINT_TRUE
1155     Записывает в r_ значение simde__m512i_to_private(simde_x_mm512_setone_si512())
1156     Выходит из ближайшего цикла или switch — break;
1158   Ветка default
1159     Вызывает HEDLEY_UNREACHABLE()
1162 Возвращает simde_mm512_movepi32_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103318"></a>

## simde_mm512_cmp_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 1174 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmp_epi64_mask(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 1174–1262

```
1176 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1181 Выбор ветви — switch (imm8)
1182   Ветка SIMDE_MM_CMPINT_EQ
1183   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1184     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.i64 == b_.i64))
1185     Ветка препроцессора — #else
1186       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1187       Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
1187       Фрагмент с неоднозначным синтаксисом — i++)
1188       Записывает в r_.i64[i] значение (a_.i64[i] == b_.i64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1191   Выходит из ближайшего цикла или switch — break;
1193   Ветка SIMDE_MM_CMPINT_LT
1194   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1195     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.i64 < b_.i64))
1196     Ветка препроцессора — #else
1197       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1198       Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
1198       Фрагмент с неоднозначным синтаксисом — i++)
1199       Записывает в r_.i64[i] значение (a_.i64[i] < b_.i64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1202   Выходит из ближайшего цикла или switch — break;
1204   Ветка SIMDE_MM_CMPINT_LE
1205   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1206     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.i64 <= b_.i64))
1207     Ветка препроцессора — #else
1208       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1209       Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
1209       Фрагмент с неоднозначным синтаксисом — i++)
1210       Записывает в r_.i64[i] значение (a_.i64[i] <= b_.i64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1213   Выходит из ближайшего цикла или switch — break;
1215   Ветка SIMDE_MM_CMPINT_FALSE
1216     Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
1217     Выходит из ближайшего цикла или switch — break;
1220   Ветка SIMDE_MM_CMPINT_NE
1221   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1222     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), (a_.i64 != b_.i64))
1223     Ветка препроцессора — #else
1224       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1225       Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
1225       Фрагмент с неоднозначным синтаксисом — i++)
1226       Записывает в r_.i64[i] значение (a_.i64[i] != b_.i64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1229   Выходит из ближайшего цикла или switch — break;
1231   Ветка SIMDE_MM_CMPINT_NLT
1232   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1233     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), ~(a_.i64 < b_.i64))
1234     Ветка препроцессора — #else
1235       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1236       Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
1236       Фрагмент с неоднозначным синтаксисом — i++)
1237       Записывает в r_.i64[i] значение !(a_.i64[i] < b_.i64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1240   Выходит из ближайшего цикла или switch — break;
1242   Ветка SIMDE_MM_CMPINT_NLE
1243   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1244     Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), ~(a_.i64 <= b_.i64))
1245     Ветка препроцессора — #else
1246       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1247       Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
1247       Фрагмент с неоднозначным синтаксисом — i++)
1248       Записывает в r_.i64[i] значение !(a_.i64[i] <= b_.i64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1251   Выходит из ближайшего цикла или switch — break;
1253   Ветка SIMDE_MM_CMPINT_TRUE
1254     Записывает в r_ значение simde__m512i_to_private(simde_x_mm512_setone_si512())
1255     Выходит из ближайшего цикла или switch — break;
1257   Ветка default
1258     Вызывает HEDLEY_UNREACHABLE()
1261 Возвращает simde_mm512_movepi64_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103319"></a>

## simde_mm512_cmp_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 1273 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmp_epu16_mask(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 1273–1361

```
1275 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1280 Выбор ветви — switch (imm8)
1281   Ветка SIMDE_MM_CMPINT_EQ
1282   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1283     Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (a_.u16 == b_.u16))
1284     Ветка препроцессора — #else
1285       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1286       Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1286       Фрагмент с неоднозначным синтаксисом — i++)
1287       Записывает в r_.u16[i] значение (a_.u16[i] == b_.u16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1290   Выходит из ближайшего цикла или switch — break;
1292   Ветка SIMDE_MM_CMPINT_LT
1293   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1294     Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (a_.u16 < b_.u16))
1295     Ветка препроцессора — #else
1296       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1297       Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1297       Фрагмент с неоднозначным синтаксисом — i++)
1298       Записывает в r_.u16[i] значение (a_.u16[i] < b_.u16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1301   Выходит из ближайшего цикла или switch — break;
1303   Ветка SIMDE_MM_CMPINT_LE
1304   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1305     Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (a_.u16 <= b_.u16))
1306     Ветка препроцессора — #else
1307       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1308       Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1308       Фрагмент с неоднозначным синтаксисом — i++)
1309       Записывает в r_.u16[i] значение (a_.u16[i] <= b_.u16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1312   Выходит из ближайшего цикла или switch — break;
1314   Ветка SIMDE_MM_CMPINT_FALSE
1315     Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
1316     Выходит из ближайшего цикла или switch — break;
1319   Ветка SIMDE_MM_CMPINT_NE
1320   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1321     Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (a_.u16 != b_.u16))
1322     Ветка препроцессора — #else
1323       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1324       Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1324       Фрагмент с неоднозначным синтаксисом — i++)
1325       Записывает в r_.u16[i] значение (a_.u16[i] != b_.u16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1328   Выходит из ближайшего цикла или switch — break;
1330   Ветка SIMDE_MM_CMPINT_NLT
1331   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1332     Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), ~(a_.u16 < b_.u16))
1333     Ветка препроцессора — #else
1334       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1335       Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1335       Фрагмент с неоднозначным синтаксисом — i++)
1336       Записывает в r_.u16[i] значение !(a_.u16[i] < b_.u16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1339   Выходит из ближайшего цикла или switch — break;
1341   Ветка SIMDE_MM_CMPINT_NLE
1342   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1343     Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), ~(a_.u16 <= b_.u16))
1344     Ветка препроцессора — #else
1345       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1346       Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1346       Фрагмент с неоднозначным синтаксисом — i++)
1347       Записывает в r_.u16[i] значение !(a_.u16[i] <= b_.u16[i]) ? ~UINT16_C(0) : UINT16_C(0)
1350   Выходит из ближайшего цикла или switch — break;
1352   Ветка SIMDE_MM_CMPINT_TRUE
1353     Записывает в r_ значение simde__m512i_to_private(simde_x_mm512_setone_si512())
1354     Выходит из ближайшего цикла или switch — break;
1356   Ветка default
1357     Вызывает HEDLEY_UNREACHABLE()
1360 Возвращает simde_mm512_movepi16_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103320"></a>

## simde_mm256_cmp_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 1382 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmp_epu32_mask(simde__m256i a,simde__m256i b,const int imm8)
```

Границы Ctags с фрагментами · строки 1382–1470

```
1384 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
1389 Выбор ветви — switch (imm8)
1390   Ветка SIMDE_MM_CMPINT_EQ
1391   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1392     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 == b_.u32))
1393     Ветка препроцессора — #else
1394       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1395       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1395       Фрагмент с неоднозначным синтаксисом — i++)
1396       Записывает в r_.u32[i] значение (a_.u32[i] == b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1399   Выходит из ближайшего цикла или switch — break;
1401   Ветка SIMDE_MM_CMPINT_LT
1402   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1403     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 < b_.u32))
1404     Ветка препроцессора — #else
1405       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1406       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1406       Фрагмент с неоднозначным синтаксисом — i++)
1407       Записывает в r_.u32[i] значение (a_.u32[i] < b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1410   Выходит из ближайшего цикла или switch — break;
1412   Ветка SIMDE_MM_CMPINT_LE
1413   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1414     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 <= b_.u32))
1415     Ветка препроцессора — #else
1416       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1417       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1417       Фрагмент с неоднозначным синтаксисом — i++)
1418       Записывает в r_.u32[i] значение (a_.u32[i] <= b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1421   Выходит из ближайшего цикла или switch — break;
1423   Ветка SIMDE_MM_CMPINT_FALSE
1424     Записывает в r_ значение simde__m256i_to_private(simde_mm256_setzero_si256())
1425     Выходит из ближайшего цикла или switch — break;
1428   Ветка SIMDE_MM_CMPINT_NE
1429   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1430     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 != b_.u32))
1431     Ветка препроцессора — #else
1432       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1433       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1433       Фрагмент с неоднозначным синтаксисом — i++)
1434       Записывает в r_.u32[i] значение (a_.u32[i] != b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1437   Выходит из ближайшего цикла или switch — break;
1439   Ветка SIMDE_MM_CMPINT_NLT
1440   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1441     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), ~(a_.u32 < b_.u32))
1442     Ветка препроцессора — #else
1443       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1444       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1444       Фрагмент с неоднозначным синтаксисом — i++)
1445       Записывает в r_.u32[i] значение !(a_.u32[i] < b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1448   Выходит из ближайшего цикла или switch — break;
1450   Ветка SIMDE_MM_CMPINT_NLE
1451   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1452     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), ~(a_.u32 <= b_.u32))
1453     Ветка препроцессора — #else
1454       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1455       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1455       Фрагмент с неоднозначным синтаксисом — i++)
1456       Записывает в r_.u32[i] значение !(a_.u32[i] <= b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1459   Выходит из ближайшего цикла или switch — break;
1461   Ветка SIMDE_MM_CMPINT_TRUE
1462     Записывает в r_ значение simde__m256i_to_private(simde_x_mm256_setone_si256())
1463     Выходит из ближайшего цикла или switch — break;
1465   Ветка default
1466     Вызывает HEDLEY_UNREACHABLE()
1469 Возвращает simde_mm256_movepi32_mask(simde__m256i_from_private(r_))
```

<a id="sym-2103321"></a>

## simde_mm512_cmp_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 1491 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmp_epu32_mask(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 1491–1579

```
1493 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1498 Выбор ветви — switch (imm8)
1499   Ветка SIMDE_MM_CMPINT_EQ
1500   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1501     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 == b_.u32))
1502     Ветка препроцессора — #else
1503       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1504       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1504       Фрагмент с неоднозначным синтаксисом — i++)
1505       Записывает в r_.u32[i] значение (a_.u32[i] == b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1508   Выходит из ближайшего цикла или switch — break;
1510   Ветка SIMDE_MM_CMPINT_LT
1511   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1512     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 < b_.u32))
1513     Ветка препроцессора — #else
1514       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1515       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1515       Фрагмент с неоднозначным синтаксисом — i++)
1516       Записывает в r_.u32[i] значение (a_.u32[i] < b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1519   Выходит из ближайшего цикла или switch — break;
1521   Ветка SIMDE_MM_CMPINT_LE
1522   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1523     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 <= b_.u32))
1524     Ветка препроцессора — #else
1525       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1526       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1526       Фрагмент с неоднозначным синтаксисом — i++)
1527       Записывает в r_.u32[i] значение (a_.u32[i] <= b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1530   Выходит из ближайшего цикла или switch — break;
1532   Ветка SIMDE_MM_CMPINT_FALSE
1533     Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
1534     Выходит из ближайшего цикла или switch — break;
1537   Ветка SIMDE_MM_CMPINT_NE
1538   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1539     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (a_.u32 != b_.u32))
1540     Ветка препроцессора — #else
1541       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1542       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1542       Фрагмент с неоднозначным синтаксисом — i++)
1543       Записывает в r_.u32[i] значение (a_.u32[i] != b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1546   Выходит из ближайшего цикла или switch — break;
1548   Ветка SIMDE_MM_CMPINT_NLT
1549   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1550     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), ~(a_.u32 < b_.u32))
1551     Ветка препроцессора — #else
1552       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1553       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1553       Фрагмент с неоднозначным синтаксисом — i++)
1554       Записывает в r_.u32[i] значение !(a_.u32[i] < b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1557   Выходит из ближайшего цикла или switch — break;
1559   Ветка SIMDE_MM_CMPINT_NLE
1560   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1561     Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), ~(a_.u32 <= b_.u32))
1562     Ветка препроцессора — #else
1563       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1564       Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1564       Фрагмент с неоднозначным синтаксисом — i++)
1565       Записывает в r_.u32[i] значение !(a_.u32[i] <= b_.u32[i]) ? ~UINT32_C(0) : UINT32_C(0)
1568   Выходит из ближайшего цикла или switch — break;
1570   Ветка SIMDE_MM_CMPINT_TRUE
1571     Записывает в r_ значение simde__m512i_to_private(simde_x_mm512_setone_si512())
1572     Выходит из ближайшего цикла или switch — break;
1574   Ветка default
1575     Вызывает HEDLEY_UNREACHABLE()
1578 Возвращает simde_mm512_movepi32_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103322"></a>

## simde_mm512_cmp_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmp.h, строка 1600 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmp_epu64_mask(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 1600–1688

```
1602 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1607 Выбор ветви — switch (imm8)
1608   Ветка SIMDE_MM_CMPINT_EQ
1609   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1610     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (a_.u64 == b_.u64))
1611     Ветка препроцессора — #else
1612       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1613       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
1613       Фрагмент с неоднозначным синтаксисом — i++)
1614       Записывает в r_.u64[i] значение (a_.u64[i] == b_.u64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1617   Выходит из ближайшего цикла или switch — break;
1619   Ветка SIMDE_MM_CMPINT_LT
1620   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1621     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (a_.u64 < b_.u64))
1622     Ветка препроцессора — #else
1623       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1624       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
1624       Фрагмент с неоднозначным синтаксисом — i++)
1625       Записывает в r_.u64[i] значение (a_.u64[i] < b_.u64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1628   Выходит из ближайшего цикла или switch — break;
1630   Ветка SIMDE_MM_CMPINT_LE
1631   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1632     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (a_.u64 <= b_.u64))
1633     Ветка препроцессора — #else
1634       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1635       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
1635       Фрагмент с неоднозначным синтаксисом — i++)
1636       Записывает в r_.u64[i] значение (a_.u64[i] <= b_.u64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1639   Выходит из ближайшего цикла или switch — break;
1641   Ветка SIMDE_MM_CMPINT_FALSE
1642     Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
1643     Выходит из ближайшего цикла или switch — break;
1646   Ветка SIMDE_MM_CMPINT_NE
1647   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1648     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (a_.u64 != b_.u64))
1649     Ветка препроцессора — #else
1650       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1651       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
1651       Фрагмент с неоднозначным синтаксисом — i++)
1652       Записывает в r_.u64[i] значение (a_.u64[i] != b_.u64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1655   Выходит из ближайшего цикла или switch — break;
1657   Ветка SIMDE_MM_CMPINT_NLT
1658   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1659     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), ~(a_.u64 < b_.u64))
1660     Ветка препроцессора — #else
1661       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1662       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
1662       Фрагмент с неоднозначным синтаксисом — i++)
1663       Записывает в r_.u64[i] значение !(a_.u64[i] < b_.u64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1666   Выходит из ближайшего цикла или switch — break;
1668   Ветка SIMDE_MM_CMPINT_NLE
1669   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1670     Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), ~(a_.u64 <= b_.u64))
1671     Ветка препроцессора — #else
1672       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1673       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
1673       Фрагмент с неоднозначным синтаксисом — i++)
1674       Записывает в r_.u64[i] значение !(a_.u64[i] <= b_.u64[i]) ? ~UINT64_C(0) : UINT64_C(0)
1677   Выходит из ближайшего цикла или switch — break;
1679   Ветка SIMDE_MM_CMPINT_TRUE
1680     Записывает в r_ значение simde__m512i_to_private(simde_x_mm512_setone_si512())
1681     Выходит из ближайшего цикла или switch — break;
1683   Ветка default
1684     Вызывает HEDLEY_UNREACHABLE()
1687 Возвращает simde_mm512_movepi64_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103323"></a>

## simde_mm512_cmpeq_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 43 · function

```
simde_mm512_cmpeq_epi8_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 43–76

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
45   Возвращает _mm512_cmpeq_epi8_mask(a, b)
46   Ветка препроцессора — #else
47     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Объявляет — simde__mmask64 r;
52     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
53       Записывает в r значение 0
55       Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
56       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
57         Объявляет — const uint32_t t = HEDLEY_STATIC_CAST(uint32_t, simde_mm256_movemask_epi8(simde_mm256_cmpeq_epi8(a_.m256i[i], b_.m256i[i])));
58         Обновляет r операцией |= с HEDLEY_STATIC_CAST(uint64_t, t) << (i * 32)
60       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
61         Объявляет — simde__m512i_private tmp;
63         Записывает в tmp.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(tmp.i8), a_.i8 == b_.i8)
64         Записывает в r значение simde_mm512_movepi8_mask(simde__m512i_from_private(tmp))
65         Ветка препроцессора — #else
66           Записывает в r значение 0
68           Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
69           Цикл — for (size_t i = 0 ; i < (sizeof(a_.u8) / sizeof(a_.u8[0])) ; i++)
70             Обновляет r операцией |= с (a_.u8[i] == b_.u8[i]) ? (UINT64_C(1) << i) : 0
74     Возвращает r
```

<a id="sym-2103324"></a>

## simde_mm512_mask_cmpeq_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_mask_cmpeq_epi8_mask(simde__mmask64 k1,simde__m512i a,simde__m512i b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
86   Возвращает _mm512_mask_cmpeq_epi8_mask(k1, a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_mm512_cmpeq_epi8_mask(a, b) & k1
```

<a id="sym-2103325"></a>

## simde_mm512_cmpeq_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmpeq_epi32_mask(simde__m512i a,simde__m512i b)
```

AST · строки 98–113

```
99 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
100   Возвращает _mm512_cmpeq_epi32_mask(a, b)
101   Ветка препроцессора — #else
102     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
107     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
108       Записывает в r_.m256i[i] значение simde_mm256_cmpeq_epi32(a_.m256i[i], b_.m256i[i])
111     Возвращает simde_mm512_movepi32_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103326"></a>

## simde_mm512_mask_cmpeq_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_mask_cmpeq_epi32_mask(simde__mmask16 k1,simde__m512i a,simde__m512i b)
```

AST · строки 121–127

```
122 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
123   Возвращает _mm512_mask_cmpeq_epi32_mask(k1, a, b)
124   Ветка препроцессора — #else
125     Возвращает simde_mm512_cmpeq_epi32_mask(a, b) & k1
```

<a id="sym-2103327"></a>

## simde_mm512_cmpeq_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 135 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmpeq_epi64_mask(simde__m512i a,simde__m512i b)
```

AST · строки 135–150

```
136 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
137   Возвращает _mm512_cmpeq_epi64_mask(a, b)
138   Ветка препроцессора — #else
139     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
144     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
145       Записывает в r_.m256i[i] значение simde_mm256_cmpeq_epi64(a_.m256i[i], b_.m256i[i])
148     Возвращает simde_mm512_movepi64_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103328"></a>

## simde_mm512_mask_cmpeq_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_mask_cmpeq_epi64_mask(simde__mmask8 k1,simde__m512i a,simde__m512i b)
```

AST · строки 158–164

```
159 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
160   Возвращает _mm512_mask_cmpeq_epi64_mask(k1, a, b)
161   Ветка препроцессора — #else
162     Возвращает simde_mm512_cmpeq_epi64_mask(a, b) & k1
```

<a id="sym-2103329"></a>

## simde_mm512_cmpeq_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 172 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmpeq_epu16_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 172–197

```
173 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
174   Возвращает _mm512_cmpeq_epu16_mask(a, b)
175   Ветка препроцессора — #else
176     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
179     Объявляет — simde__mmask32 r;
181     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
182       Объявляет — simde__m512i_private tmp;
184       Записывает в tmp.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(tmp.u16), a_.u16 == b_.u16)
185       Записывает в r значение simde_mm512_movepi16_mask(simde__m512i_from_private(tmp))
186       Ветка препроцессора — #else
187         Записывает в r значение 0
189         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
190         Цикл — for (size_t i = 0 ; i < (sizeof(a_.u16) / sizeof(a_.u16[0])) ; i++)
191           Обновляет r операцией |= с (a_.u16[i] == b_.u16[i]) ? (UINT16_C(1) << i) : 0
195     Возвращает r
```

<a id="sym-2103330"></a>

## simde_mm512_mask_cmpeq_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_mask_cmpeq_epu16_mask(simde__mmask32 k1,simde__m512i a,simde__m512i b)
```

AST · строки 206–212

```
207 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
208   Возвращает _mm512_mask_cmpeq_epu16_mask(k1, a, b)
209   Ветка препроцессора — #else
210     Возвращает k1 & simde_mm512_cmpeq_epu16_mask(a, b)
```

<a id="sym-2103331"></a>

## simde_mm512_cmpeq_ps_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 220 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmpeq_ps_mask(simde__m512 a,simde__m512 b)
```

Возвращает результат simde_mm512_cmp_ps_mask с аргументами a, b, SIMDE_CMP_EQ_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает simde_mm512_cmp_ps_mask(a, b, SIMDE_CMP_EQ_OQ)
```

<a id="sym-2103332"></a>

## simde_mm512_cmpeq_pd_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpeq.h, строка 230 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmpeq_pd_mask(simde__m512d a,simde__m512d b)
```

Возвращает результат simde_mm512_cmp_pd_mask с аргументами a, b, SIMDE_CMP_EQ_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–232

```
231 Возвращает simde_mm512_cmp_pd_mask(a, b, SIMDE_CMP_EQ_OQ)
```

<a id="sym-2103333"></a>

## simde_x_mm_cmpge_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 43 · function

```
simde_x_mm_cmpge_epi8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 43–69

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
45   Возвращает _mm_movm_epi8(_mm_cmpge_epi8_mask(a, b))
46   Ветка препроцессора — #else
47     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
52     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
53       Записывает в r_.neon_u8 значение vcgeq_s8(a_.neon_i8, b_.neon_i8)
54       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
55         Записывает в r_.wasm_v128 значение wasm_i8x16_ge(a_.wasm_v128, b_.wasm_v128)
56         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
57           Записывает в r_.altivec_i8 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_cmpge(a_.altivec_i8, b_.altivec_i8))
58           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
59             Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), a_.i8 >= b_.i8)
60             Ветка препроцессора — #else
61               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
62               Операция — i < (sizeof(a_.i8) / sizeof(a_.i8[0]))
62               Фрагмент с неоднозначным синтаксисом — i++)
63               Записывает в r_.i8[i] значение (a_.i8[i] >= b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
67     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103334"></a>

## simde_mm_cmpge_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_cmpge_epi8_mask(simde__m128i a,simde__m128i b)
```

AST · строки 73–79

```
74 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
75   Возвращает _mm_cmpge_epi8_mask(a, b)
76   Ветка препроцессора — #else
77     Возвращает simde_mm_movepi8_mask(simde_x_mm_cmpge_epi8(a, b))
```

<a id="sym-2103335"></a>

## simde_mm_mask_cmpge_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_mask_cmpge_epi8_mask(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 87–93

```
88 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
89   Возвращает _mm_mask_cmpge_epi8_mask(k, a, b)
90   Ветка препроцессора — #else
91     Возвращает k & simde_mm_cmpge_epi8_mask(a, b)
```

<a id="sym-2103336"></a>

## simde_x_mm256_cmpge_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 101–125

```
102 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
103   Возвращает simde_mm256_movm_epi8(_mm256_cmpge_epi8_mask(a, b))
104   Ветка препроцессора — #else
105     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
110     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
111       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
112         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi8(a_.m128i[i], b_.m128i[i])
114       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
115         Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), a_.i8 >= b_.i8)
116         Ветка препроцессора — #else
117           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
118           Операция — i < (sizeof(a_.i8) / sizeof(a_.i8[0]))
118           Фрагмент с неоднозначным синтаксисом — i++)
119           Записывает в r_.i8[i] значение (a_.i8[i] >= b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
123     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103337"></a>

## simde_mm256_cmpge_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_cmpge_epi8_mask(simde__m256i a,simde__m256i b)
```

AST · строки 129–135

```
130 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
131   Возвращает _mm256_cmpge_epi8_mask(a, b)
132   Ветка препроцессора — #else
133     Возвращает simde_mm256_movepi8_mask(simde_x_mm256_cmpge_epi8(a, b))
```

<a id="sym-2103338"></a>

## simde_mm256_mask_cmpge_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_mask_cmpge_epi8_mask(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 143–149

```
144 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
145   Возвращает _mm256_mask_cmpge_epi8_mask(k, a, b)
146   Ветка препроцессора — #else
147     Возвращает k & simde_mm256_cmpge_epi8_mask(a, b)
```

<a id="sym-2103339"></a>

## simde_x_mm512_cmpge_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 157 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 157–185

```
158 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
159   Возвращает simde_mm512_movm_epi8(_mm512_cmpge_epi8_mask(a, b))
160   Ветка препроцессора — #else
161     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
166     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
167       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
168         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi8(a_.m128i[i], b_.m128i[i])
170       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
171         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
172           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epi8(a_.m256i[i], b_.m256i[i])
174         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
175           Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), a_.i8 >= b_.i8)
176           Ветка препроцессора — #else
177             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
178             Операция — i < (sizeof(a_.i8) / sizeof(a_.i8[0]))
178             Фрагмент с неоднозначным синтаксисом — i++)
179             Записывает в r_.i8[i] значение (a_.i8[i] >= b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
183     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103340"></a>

## simde_mm512_cmpge_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_cmpge_epi8_mask(simde__m512i a,simde__m512i b)
```

AST · строки 189–195

```
190 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
191   Возвращает _mm512_cmpge_epi8_mask(a, b)
192   Ветка препроцессора — #else
193     Возвращает simde_mm512_movepi8_mask(simde_x_mm512_cmpge_epi8(a, b))
```

<a id="sym-2103341"></a>

## simde_mm512_mask_cmpge_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_mask_cmpge_epi8_mask(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 203–209

```
204 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
205   Возвращает _mm512_mask_cmpge_epi8_mask(k, a, b)
206   Ветка препроцессора — #else
207     Возвращает k & simde_mm512_cmpge_epi8_mask(a, b)
```

<a id="sym-2103342"></a>

## simde_x_mm_cmpge_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmpge_epu8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 217–243

```
218 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
219   Возвращает _mm_movm_epi8(_mm_cmpge_epu8_mask(a, b))
220   Ветка препроцессора — #else
221     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
226     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
227       Записывает в r_.neon_u8 значение vcgeq_u8(a_.neon_u8, b_.neon_u8)
228       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
229         Записывает в r_.wasm_v128 значение wasm_u8x16_ge(a_.wasm_v128, b_.wasm_v128)
230         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
231           Записывает в r_.altivec_u8 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpge(a_.altivec_u8, b_.altivec_u8))
232           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
233             Записывает в r_.u8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u8), a_.u8 >= b_.u8)
234             Ветка препроцессора — #else
235               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
236               Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
236               Фрагмент с неоднозначным синтаксисом — i++)
237               Записывает в r_.u8[i] значение (a_.u8[i] >= b_.u8[i]) ? ~INT8_C(0) : INT8_C(0)
241     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103343"></a>

## simde_mm_cmpge_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_cmpge_epu8_mask(simde__m128i a,simde__m128i b)
```

AST · строки 247–253

```
248 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
249   Возвращает _mm_cmpge_epu8_mask(a, b)
250   Ветка препроцессора — #else
251     Возвращает simde_mm_movepi8_mask(simde_x_mm_cmpge_epu8(a, b))
```

<a id="sym-2103344"></a>

## simde_mm_mask_cmpge_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 261 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_mask_cmpge_epu8_mask(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 261–267

```
262 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
263   Возвращает _mm_mask_cmpge_epu8_mask(k, a, b)
264   Ветка препроцессора — #else
265     Возвращает k & simde_mm_cmpge_epu8_mask(a, b)
```

<a id="sym-2103345"></a>

## simde_x_mm256_cmpge_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 275 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epu8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 275–299

```
276 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
277   Возвращает simde_mm256_movm_epi8(_mm256_cmpge_epu8_mask(a, b))
278   Ветка препроцессора — #else
279     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
284     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
285       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
286         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu8(a_.m128i[i], b_.m128i[i])
288       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
289         Записывает в r_.u8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u8), a_.u8 >= b_.u8)
290         Ветка препроцессора — #else
291           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
292           Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
292           Фрагмент с неоднозначным синтаксисом — i++)
293           Записывает в r_.u8[i] значение (a_.u8[i] >= b_.u8[i]) ? ~INT8_C(0) : INT8_C(0)
297     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103346"></a>

## simde_mm256_cmpge_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_cmpge_epu8_mask(simde__m256i a,simde__m256i b)
```

AST · строки 303–309

```
304 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
305   Возвращает _mm256_cmpge_epu8_mask(a, b)
306   Ветка препроцессора — #else
307     Возвращает simde_mm256_movepi8_mask(simde_x_mm256_cmpge_epu8(a, b))
```

<a id="sym-2103347"></a>

## simde_mm256_mask_cmpge_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_mask_cmpge_epu8_mask(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 317–323

```
318 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
319   Возвращает _mm256_mask_cmpge_epu8_mask(k, a, b)
320   Ветка препроцессора — #else
321     Возвращает k & simde_mm256_cmpge_epu8_mask(a, b)
```

<a id="sym-2103348"></a>

## simde_x_mm512_cmpge_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 331–359

```
332 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
333   Возвращает simde_mm512_movm_epi8(_mm512_cmpge_epu8_mask(a, b))
334   Ветка препроцессора — #else
335     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
340     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
341       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
342         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu8(a_.m128i[i], b_.m128i[i])
344       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
345         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
346           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epu8(a_.m256i[i], b_.m256i[i])
348         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
349           Записывает в r_.u8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u8), a_.u8 >= b_.u8)
350           Ветка препроцессора — #else
351             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
352             Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
352             Фрагмент с неоднозначным синтаксисом — i++)
353             Записывает в r_.u8[i] значение (a_.u8[i] >= b_.u8[i]) ? ~INT8_C(0) : INT8_C(0)
357     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103349"></a>

## simde_mm512_cmpge_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_cmpge_epu8_mask(simde__m512i a,simde__m512i b)
```

AST · строки 363–369

```
364 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
365   Возвращает _mm512_cmpge_epu8_mask(a, b)
366   Ветка препроцессора — #else
367     Возвращает simde_mm512_movepi8_mask(simde_x_mm512_cmpge_epu8(a, b))
```

<a id="sym-2103350"></a>

## simde_mm512_mask_cmpge_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 377 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_mask_cmpge_epu8_mask(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 377–383

```
378 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
379   Возвращает _mm512_mask_cmpge_epu8_mask(k, a, b)
380   Ветка препроцессора — #else
381     Возвращает k & simde_mm512_cmpge_epu8_mask(a, b)
```

<a id="sym-2103351"></a>

## simde_x_mm_cmpge_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmpge_epi16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 391–417

```
392 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
393   Возвращает _mm_movm_epi16(_mm_cmpge_epi16_mask(a, b))
394   Ветка препроцессора — #else
395     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
400     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
401       Записывает в r_.neon_u16 значение vcgeq_s16(a_.neon_i16, b_.neon_i16)
402       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
403         Записывает в r_.wasm_v128 значение wasm_i16x8_ge(a_.wasm_v128, b_.wasm_v128)
404         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
405           Записывает в r_.altivec_i16 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed short), vec_cmpge(a_.altivec_i16, b_.altivec_i16))
406           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
407             Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), a_.i16 >= b_.i16)
408             Ветка препроцессора — #else
409               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
410               Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
410               Фрагмент с неоднозначным синтаксисом — i++)
411               Записывает в r_.i16[i] значение (a_.i16[i] >= b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
415     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103352"></a>

## simde_mm_cmpge_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 421 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpge_epi16_mask(simde__m128i a,simde__m128i b)
```

AST · строки 421–427

```
422 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
423   Возвращает _mm_cmpge_epi16_mask(a, b)
424   Ветка препроцессора — #else
425     Возвращает simde_mm_movepi16_mask(simde_x_mm_cmpge_epi16(a, b))
```

<a id="sym-2103353"></a>

## simde_mm_mask_cmpge_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 435 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpge_epi16_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 435–441

```
436 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
437   Возвращает _mm_mask_cmpge_epi16_mask(k, a, b)
438   Ветка препроцессора — #else
439     Возвращает k & simde_mm_cmpge_epi16_mask(a, b)
```

<a id="sym-2103354"></a>

## simde_x_mm256_cmpge_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 449–473

```
450 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
451   Возвращает simde_mm256_movm_epi16(_mm256_cmpge_epi16_mask(a, b))
452   Ветка препроцессора — #else
453     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
458     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
459       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
460         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi16(a_.m128i[i], b_.m128i[i])
462       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
463         Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), a_.i16 >= b_.i16)
464         Ветка препроцессора — #else
465           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
466           Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
466           Фрагмент с неоднозначным синтаксисом — i++)
467           Записывает в r_.i16[i] значение (a_.i16[i] >= b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
471     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103355"></a>

## simde_mm256_cmpge_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 477 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_cmpge_epi16_mask(simde__m256i a,simde__m256i b)
```

AST · строки 477–483

```
478 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
479   Возвращает _mm256_cmpge_epi16_mask(a, b)
480   Ветка препроцессора — #else
481     Возвращает simde_mm256_movepi16_mask(simde_x_mm256_cmpge_epi16(a, b))
```

<a id="sym-2103356"></a>

## simde_mm256_mask_cmpge_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 491 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_mask_cmpge_epi16_mask(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 491–497

```
492 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
493   Возвращает _mm256_mask_cmpge_epi16_mask(k, a, b)
494   Ветка препроцессора — #else
495     Возвращает k & simde_mm256_cmpge_epi16_mask(a, b)
```

<a id="sym-2103357"></a>

## simde_x_mm512_cmpge_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 505 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 505–533

```
506 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
507   Возвращает simde_mm512_movm_epi16(_mm512_cmpge_epi16_mask(a, b))
508   Ветка препроцессора — #else
509     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
514     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
515       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
516         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi16(a_.m128i[i], b_.m128i[i])
518       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
519         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
520           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epi16(a_.m256i[i], b_.m256i[i])
522         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
523           Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), a_.i16 >= b_.i16)
524           Ветка препроцессора — #else
525             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
526             Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
526             Фрагмент с неоднозначным синтаксисом — i++)
527             Записывает в r_.i16[i] значение (a_.i16[i] >= b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
531     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103358"></a>

## simde_mm512_cmpge_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 537 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmpge_epi16_mask(simde__m512i a,simde__m512i b)
```

AST · строки 537–543

```
538 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
539   Возвращает _mm512_cmpge_epi16_mask(a, b)
540   Ветка препроцессора — #else
541     Возвращает simde_mm512_movepi16_mask(simde_x_mm512_cmpge_epi16(a, b))
```

<a id="sym-2103359"></a>

## simde_mm512_mask_cmpge_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 551 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_mask_cmpge_epi16_mask(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 551–557

```
552 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
553   Возвращает _mm512_mask_cmpge_epi16_mask(k, a, b)
554   Ветка препроцессора — #else
555     Возвращает k & simde_mm512_cmpge_epi16_mask(a, b)
```

<a id="sym-2103360"></a>

## simde_x_mm_cmpge_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 565 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmpge_epu16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 565–591

```
566 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
567   Возвращает _mm_movm_epi16(_mm_cmpge_epu16_mask(a, b))
568   Ветка препроцессора — #else
569     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
574     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
575       Записывает в r_.neon_u16 значение vcgeq_u16(a_.neon_u16, b_.neon_u16)
576       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
577         Записывает в r_.wasm_v128 значение wasm_u16x8_ge(a_.wasm_v128, b_.wasm_v128)
578         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
579           Записывает в r_.altivec_u16 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmpge(a_.altivec_u16, b_.altivec_u16))
580           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
581             Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), a_.u16 >= b_.u16)
582             Ветка препроцессора — #else
583               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
584               Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
584               Фрагмент с неоднозначным синтаксисом — i++)
585               Записывает в r_.u16[i] значение (a_.u16[i] >= b_.u16[i]) ? ~INT16_C(0) : INT16_C(0)
589     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103361"></a>

## simde_mm_cmpge_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 595 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpge_epu16_mask(simde__m128i a,simde__m128i b)
```

AST · строки 595–601

```
596 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
597   Возвращает _mm_cmpge_epu16_mask(a, b)
598   Ветка препроцессора — #else
599     Возвращает simde_mm_movepi16_mask(simde_x_mm_cmpge_epu16(a, b))
```

<a id="sym-2103362"></a>

## simde_mm_mask_cmpge_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 609 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpge_epu16_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 609–615

```
610 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
611   Возвращает _mm_mask_cmpge_epu16_mask(k, a, b)
612   Ветка препроцессора — #else
613     Возвращает k & simde_mm_cmpge_epu16_mask(a, b)
```

<a id="sym-2103363"></a>

## simde_x_mm256_cmpge_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 623 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epu16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 623–647

```
624 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
625   Возвращает simde_mm256_movm_epi16(_mm256_cmpge_epu16_mask(a, b))
626   Ветка препроцессора — #else
627     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
632     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
633       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
634         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu16(a_.m128i[i], b_.m128i[i])
636       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
637         Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), a_.u16 >= b_.u16)
638         Ветка препроцессора — #else
639           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
640           Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
640           Фрагмент с неоднозначным синтаксисом — i++)
641           Записывает в r_.u16[i] значение (a_.u16[i] >= b_.u16[i]) ? ~INT16_C(0) : INT16_C(0)
645     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103364"></a>

## simde_mm256_cmpge_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 651 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_cmpge_epu16_mask(simde__m256i a,simde__m256i b)
```

AST · строки 651–657

```
652 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
653   Возвращает _mm256_cmpge_epu16_mask(a, b)
654   Ветка препроцессора — #else
655     Возвращает simde_mm256_movepi16_mask(simde_x_mm256_cmpge_epu16(a, b))
```

<a id="sym-2103365"></a>

## simde_mm256_mask_cmpge_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 665 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_mask_cmpge_epu16_mask(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 665–671

```
666 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
667   Возвращает _mm256_mask_cmpge_epu16_mask(k, a, b)
668   Ветка препроцессора — #else
669     Возвращает k & simde_mm256_cmpge_epu16_mask(a, b)
```

<a id="sym-2103366"></a>

## simde_x_mm512_cmpge_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 679 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epu16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 679–707

```
680 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
681   Возвращает simde_mm512_movm_epi16(_mm512_cmpge_epu16_mask(a, b))
682   Ветка препроцессора — #else
683     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
688     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
689       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
690         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu16(a_.m128i[i], b_.m128i[i])
692       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
693         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
694           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epu16(a_.m256i[i], b_.m256i[i])
696         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
697           Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), a_.u16 >= b_.u16)
698           Ветка препроцессора — #else
699             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
700             Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
700             Фрагмент с неоднозначным синтаксисом — i++)
701             Записывает в r_.u16[i] значение (a_.u16[i] >= b_.u16[i]) ? ~INT16_C(0) : INT16_C(0)
705     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103367"></a>

## simde_mm512_cmpge_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 711 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmpge_epu16_mask(simde__m512i a,simde__m512i b)
```

AST · строки 711–717

```
712 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
713   Возвращает _mm512_cmpge_epu16_mask(a, b)
714   Ветка препроцессора — #else
715     Возвращает simde_mm512_movepi16_mask(simde_x_mm512_cmpge_epu16(a, b))
```

<a id="sym-2103368"></a>

## simde_mm512_mask_cmpge_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 725 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_mask_cmpge_epu16_mask(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 725–731

```
726 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
727   Возвращает _mm512_mask_cmpge_epu16_mask(k, a, b)
728   Ветка препроцессора — #else
729     Возвращает k & simde_mm512_cmpge_epu16_mask(a, b)
```

<a id="sym-2103369"></a>

## simde_x_mm_cmpge_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 739 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmpge_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 739–765

```
740 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
741   Возвращает simde_mm_movm_epi32(_mm_cmpge_epi32_mask(a, b))
742   Ветка препроцессора — #else
743     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
748     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
749       Записывает в r_.neon_u32 значение vcgeq_s32(a_.neon_i32, b_.neon_i32)
750       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
751         Записывает в r_.wasm_v128 значение wasm_i32x4_ge(a_.wasm_v128, b_.wasm_v128)
752         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
753           Записывает в r_.altivec_i32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), vec_cmpge(a_.altivec_i32, b_.altivec_i32))
754           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
755             Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), a_.i32 >= b_.i32)
756             Ветка препроцессора — #else
757               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
758               Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
758               Фрагмент с неоднозначным синтаксисом — i++)
759               Записывает в r_.i32[i] значение (a_.i32[i] >= b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
763     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103370"></a>

## simde_mm_cmpge_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 769 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpge_epi32_mask(simde__m128i a,simde__m128i b)
```

AST · строки 769–775

```
770 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
771   Возвращает _mm_cmpge_epi32_mask(a, b)
772   Ветка препроцессора — #else
773     Возвращает simde_mm_movepi32_mask(simde_x_mm_cmpge_epi32(a, b))
```

<a id="sym-2103371"></a>

## simde_mm_mask_cmpge_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 783 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpge_epi32_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 783–789

```
784 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
785   Возвращает _mm_mask_cmpge_epi32_mask(k, a, b)
786   Ветка препроцессора — #else
787     Возвращает k & simde_mm_cmpge_epi32_mask(a, b)
```

<a id="sym-2103372"></a>

## simde_x_mm256_cmpge_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 797 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 797–821

```
798 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
799   Возвращает simde_mm256_movm_epi32(_mm256_cmpge_epi32_mask(a, b))
800   Ветка препроцессора — #else
801     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
806     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
807       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
808         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi32(a_.m128i[i], b_.m128i[i])
810       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
811         Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), a_.i32 >= b_.i32)
812         Ветка препроцессора — #else
813           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
814           Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
814           Фрагмент с неоднозначным синтаксисом — i++)
815           Записывает в r_.i32[i] значение (a_.i32[i] >= b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
819     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103373"></a>

## simde_mm256_cmpge_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 825 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpge_epi32_mask(simde__m256i a,simde__m256i b)
```

AST · строки 825–831

```
826 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
827   Возвращает _mm256_cmpge_epi32_mask(a, b)
828   Ветка препроцессора — #else
829     Возвращает simde_mm256_movepi32_mask(simde_x_mm256_cmpge_epi32(a, b))
```

<a id="sym-2103374"></a>

## simde_mm256_mask_cmpge_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 839 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpge_epi32_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 839–845

```
840 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
841   Возвращает _mm256_mask_cmpge_epi32_mask(k, a, b)
842   Ветка препроцессора — #else
843     Возвращает k & simde_mm256_cmpge_epi32_mask(a, b)
```

<a id="sym-2103375"></a>

## simde_x_mm512_cmpge_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 853 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 853–881

```
854 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
855   Возвращает simde_mm512_movm_epi32(_mm512_cmpge_epi32_mask(a, b))
856   Ветка препроцессора — #else
857     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
862     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
863       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
864         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi32(a_.m128i[i], b_.m128i[i])
866       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
867         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
868           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epi32(a_.m256i[i], b_.m256i[i])
870         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
871           Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), a_.i32 >= b_.i32)
872           Ветка препроцессора — #else
873             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
874             Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
874             Фрагмент с неоднозначным синтаксисом — i++)
875             Записывает в r_.i32[i] значение (a_.i32[i] >= b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
879     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103376"></a>

## simde_mm512_cmpge_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 885 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmpge_epi32_mask(simde__m512i a,simde__m512i b)
```

AST · строки 885–891

```
886 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
887   Возвращает _mm512_cmpge_epi32_mask(a, b)
888   Ветка препроцессора — #else
889     Возвращает simde_mm512_movepi32_mask(simde_x_mm512_cmpge_epi32(a, b))
```

<a id="sym-2103377"></a>

## simde_mm512_mask_cmpge_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 899 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_mask_cmpge_epi32_mask(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 899–905

```
900 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
901   Возвращает _mm512_mask_cmpge_epi32_mask(k, a, b)
902   Ветка препроцессора — #else
903     Возвращает k & simde_mm512_cmpge_epi32_mask(a, b)
```

<a id="sym-2103378"></a>

## simde_x_mm_cmpge_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 913 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmpge_epu32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 913–939

```
914 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
915   Возвращает simde_mm_movm_epi32(_mm_cmpge_epu32_mask(a, b))
916   Ветка препроцессора — #else
917     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
922     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
923       Записывает в r_.neon_u32 значение vcgeq_u32(a_.neon_u32, b_.neon_u32)
924       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
925         Записывает в r_.wasm_v128 значение wasm_u32x4_ge(a_.wasm_v128, b_.wasm_v128)
926         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
927           Записывает в r_.altivec_u32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpge(a_.altivec_u32, b_.altivec_u32))
928           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
929             Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), a_.u32 >= b_.u32)
930             Ветка препроцессора — #else
931               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
932               Операция — i < (sizeof(a_.u32) / sizeof(a_.u32[0]))
932               Фрагмент с неоднозначным синтаксисом — i++)
933               Записывает в r_.u32[i] значение (a_.u32[i] >= b_.u32[i]) ? ~INT32_C(0) : INT32_C(0)
937     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103379"></a>

## simde_mm_cmpge_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 943 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpge_epu32_mask(simde__m128i a,simde__m128i b)
```

AST · строки 943–949

```
944 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
945   Возвращает _mm_cmpge_epu32_mask(a, b)
946   Ветка препроцессора — #else
947     Возвращает simde_mm_movepi32_mask(simde_x_mm_cmpge_epu32(a, b))
```

<a id="sym-2103380"></a>

## simde_mm_mask_cmpge_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 957 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpge_epu32_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 957–963

```
958 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
959   Возвращает _mm_mask_cmpge_epu32_mask(k, a, b)
960   Ветка препроцессора — #else
961     Возвращает k & simde_mm_cmpge_epu32_mask(a, b)
```

<a id="sym-2103381"></a>

## simde_x_mm256_cmpge_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 971 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epu32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 971–995

```
972 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
973   Возвращает simde_mm256_movm_epi32(_mm256_cmpge_epu32_mask(a, b))
974   Ветка препроцессора — #else
975     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
980     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
981       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
982         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu32(a_.m128i[i], b_.m128i[i])
984       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
985         Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), a_.u32 >= b_.u32)
986         Ветка препроцессора — #else
987           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
988           Операция — i < (sizeof(a_.u32) / sizeof(a_.u32[0]))
988           Фрагмент с неоднозначным синтаксисом — i++)
989           Записывает в r_.u32[i] значение (a_.u32[i] >= b_.u32[i]) ? ~INT32_C(0) : INT32_C(0)
993     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103382"></a>

## simde_mm256_cmpge_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 999 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpge_epu32_mask(simde__m256i a,simde__m256i b)
```

AST · строки 999–1005

```
1000 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1001   Возвращает _mm256_cmpge_epu32_mask(a, b)
1002   Ветка препроцессора — #else
1003     Возвращает simde_mm256_movepi32_mask(simde_x_mm256_cmpge_epu32(a, b))
```

<a id="sym-2103383"></a>

## simde_mm256_mask_cmpge_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1013 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpge_epu32_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 1013–1019

```
1014 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1015   Возвращает _mm256_mask_cmpge_epu32_mask(k, a, b)
1016   Ветка препроцессора — #else
1017     Возвращает k & simde_mm256_cmpge_epu32_mask(a, b)
```

<a id="sym-2103384"></a>

## simde_x_mm512_cmpge_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1027 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epu32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 1027–1055

```
1028 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1029   Возвращает simde_mm512_movm_epi32(_mm512_cmpge_epu32_mask(a, b))
1030   Ветка препроцессора — #else
1031     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1036     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1037       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1038         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu32(a_.m128i[i], b_.m128i[i])
1040       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1041         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1042           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epu32(a_.m256i[i], b_.m256i[i])
1044         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1045           Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), a_.u32 >= b_.u32)
1046           Ветка препроцессора — #else
1047             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1048             Операция — i < (sizeof(a_.u32) / sizeof(a_.u32[0]))
1048             Фрагмент с неоднозначным синтаксисом — i++)
1049             Записывает в r_.u32[i] значение (a_.u32[i] >= b_.u32[i]) ? ~INT32_C(0) : INT32_C(0)
1053     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103385"></a>

## simde_mm512_cmpge_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1059 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmpge_epu32_mask(simde__m512i a,simde__m512i b)
```

AST · строки 1059–1065

```
1060 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1061   Возвращает _mm512_cmpge_epu32_mask(a, b)
1062   Ветка препроцессора — #else
1063     Возвращает simde_mm512_movepi32_mask(simde_x_mm512_cmpge_epu32(a, b))
```

<a id="sym-2103386"></a>

## simde_mm512_mask_cmpge_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1073 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_mask_cmpge_epu32_mask(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 1073–1079

```
1074 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1075   Возвращает _mm512_mask_cmpge_epu32_mask(k, a, b)
1076   Ветка препроцессора — #else
1077     Возвращает k & simde_mm512_cmpge_epu32_mask(a, b)
```

<a id="sym-2103387"></a>

## simde_x_mm_cmpge_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1087 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmpge_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 1087–1113

```
1088 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1089   Возвращает simde_mm_movm_epi64(_mm_cmpge_epi64_mask(a, b))
1090   Ветка препроцессора — #else
1091     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
1096     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1097       Записывает в r_.neon_u64 значение vcgeq_s64(a_.neon_i64, b_.neon_i64)
1098       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1099         Записывает в r_.wasm_v128 значение wasm_i64x2_ge(a_.wasm_v128, b_.wasm_v128)
1100         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
1101           Записывает в r_.altivec_i64 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), vec_cmpge(a_.altivec_i64, b_.altivec_i64))
1102           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1103             Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), a_.i64 >= b_.i64)
1104             Ветка препроцессора — #else
1105               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1106               Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
1106               Фрагмент с неоднозначным синтаксисом — i++)
1107               Записывает в r_.i64[i] значение (a_.i64[i] >= b_.i64[i]) ? ~INT64_C(0) : INT64_C(0)
1111     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103388"></a>

## simde_mm_cmpge_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpge_epi64_mask(simde__m128i a,simde__m128i b)
```

AST · строки 1117–1123

```
1118 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1119   Возвращает _mm_cmpge_epi64_mask(a, b)
1120   Ветка препроцессора — #else
1121     Возвращает simde_mm_movepi64_mask(simde_x_mm_cmpge_epi64(a, b))
```

<a id="sym-2103389"></a>

## simde_mm_mask_cmpge_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpge_epi64_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 1131–1137

```
1132 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1133   Возвращает _mm_mask_cmpge_epi64_mask(k, a, b)
1134   Ветка препроцессора — #else
1135     Возвращает k & simde_mm_cmpge_epi64_mask(a, b)
```

<a id="sym-2103390"></a>

## simde_x_mm256_cmpge_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 1145–1169

```
1146 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1147   Возвращает simde_mm256_movm_epi64(_mm256_cmpge_epi64_mask(a, b))
1148   Ветка препроцессора — #else
1149     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
1154     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1155       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1156         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi64(a_.m128i[i], b_.m128i[i])
1158       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1159         Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), a_.i64 >= b_.i64)
1160         Ветка препроцессора — #else
1161           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1162           Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
1162           Фрагмент с неоднозначным синтаксисом — i++)
1163           Записывает в r_.i64[i] значение (a_.i64[i] >= b_.i64[i]) ? ~INT64_C(0) : INT64_C(0)
1167     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103391"></a>

## simde_mm256_cmpge_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpge_epi64_mask(simde__m256i a,simde__m256i b)
```

AST · строки 1173–1179

```
1174 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1175   Возвращает _mm256_cmpge_epi64_mask(a, b)
1176   Ветка препроцессора — #else
1177     Возвращает simde_mm256_movepi64_mask(simde_x_mm256_cmpge_epi64(a, b))
```

<a id="sym-2103392"></a>

## simde_mm256_mask_cmpge_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpge_epi64_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 1187–1193

```
1188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1189   Возвращает _mm256_mask_cmpge_epi64_mask(k, a, b)
1190   Ветка препроцессора — #else
1191     Возвращает k & simde_mm256_cmpge_epi64_mask(a, b)
```

<a id="sym-2103393"></a>

## simde_x_mm512_cmpge_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 1201–1229

```
1202 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1203   Возвращает simde_mm512_movm_epi64(_mm512_cmpge_epi64_mask(a, b))
1204   Ветка препроцессора — #else
1205     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1210     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1211       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1212         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epi64(a_.m128i[i], b_.m128i[i])
1214       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1215         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1216           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epi64(a_.m256i[i], b_.m256i[i])
1218         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1219           Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), a_.i64 >= b_.i64)
1220           Ветка препроцессора — #else
1221             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1222             Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
1222             Фрагмент с неоднозначным синтаксисом — i++)
1223             Записывает в r_.i64[i] значение (a_.i64[i] >= b_.i64[i]) ? ~INT64_C(0) : INT64_C(0)
1227     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103394"></a>

## simde_mm512_cmpge_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmpge_epi64_mask(simde__m512i a,simde__m512i b)
```

AST · строки 1233–1239

```
1234 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1235   Возвращает _mm512_cmpge_epi64_mask(a, b)
1236   Ветка препроцессора — #else
1237     Возвращает simde_mm512_movepi64_mask(simde_x_mm512_cmpge_epi64(a, b))
```

<a id="sym-2103395"></a>

## simde_mm512_mask_cmpge_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_mask_cmpge_epi64_mask(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 1247–1253

```
1248 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1249   Возвращает _mm512_mask_cmpge_epi64_mask(k, a, b)
1250   Ветка препроцессора — #else
1251     Возвращает k & simde_mm512_cmpge_epi64_mask(a, b)
```

<a id="sym-2103396"></a>

## simde_x_mm_cmpge_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1261 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmpge_epu64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 1261–1285

```
1262 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1263   Возвращает simde_mm_movm_epi64(_mm_cmpge_epu64_mask(a, b))
1264   Ветка препроцессора — #else
1265     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
1270     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1271       Записывает в r_.neon_u64 значение vcgeq_u64(a_.neon_u64, b_.neon_u64)
1272       Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
1273         Записывает в r_.altivec_u64 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpge(a_.altivec_u64, b_.altivec_u64))
1274         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1275           Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), a_.u64 >= b_.u64)
1276           Ветка препроцессора — #else
1277             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1278             Операция — i < (sizeof(a_.u64) / sizeof(a_.u64[0]))
1278             Фрагмент с неоднозначным синтаксисом — i++)
1279             Записывает в r_.u64[i] значение (a_.u64[i] >= b_.u64[i]) ? ~INT64_C(0) : INT64_C(0)
1283     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103397"></a>

## simde_mm_cmpge_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1289 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpge_epu64_mask(simde__m128i a,simde__m128i b)
```

AST · строки 1289–1295

```
1290 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1291   Возвращает _mm_cmpge_epu64_mask(a, b)
1292   Ветка препроцессора — #else
1293     Возвращает simde_mm_movepi64_mask(simde_x_mm_cmpge_epu64(a, b))
```

<a id="sym-2103398"></a>

## simde_mm_mask_cmpge_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1303 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpge_epu64_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 1303–1309

```
1304 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1305   Возвращает _mm_mask_cmpge_epu64_mask(k, a, b)
1306   Ветка препроцессора — #else
1307     Возвращает k & simde_mm_cmpge_epu64_mask(a, b)
```

<a id="sym-2103399"></a>

## simde_x_mm256_cmpge_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmpge_epu64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 1317–1341

```
1318 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1319   Возвращает simde_mm256_movm_epi64(_mm256_cmpge_epu64_mask(a, b))
1320   Ветка препроцессора — #else
1321     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
1326     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1327       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1328         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu64(a_.m128i[i], b_.m128i[i])
1330       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1331         Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), a_.u64 >= b_.u64)
1332         Ветка препроцессора — #else
1333           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1334           Операция — i < (sizeof(a_.u64) / sizeof(a_.u64[0]))
1334           Фрагмент с неоднозначным синтаксисом — i++)
1335           Записывает в r_.u64[i] значение (a_.u64[i] >= b_.u64[i]) ? ~INT64_C(0) : INT64_C(0)
1339     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103400"></a>

## simde_mm256_cmpge_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpge_epu64_mask(simde__m256i a,simde__m256i b)
```

AST · строки 1345–1351

```
1346 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1347   Возвращает _mm256_cmpge_epu64_mask(a, b)
1348   Ветка препроцессора — #else
1349     Возвращает simde_mm256_movepi64_mask(simde_x_mm256_cmpge_epu64(a, b))
```

<a id="sym-2103401"></a>

## simde_mm256_mask_cmpge_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1359 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpge_epu64_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 1359–1365

```
1360 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1361   Возвращает _mm256_mask_cmpge_epu64_mask(k, a, b)
1362   Ветка препроцессора — #else
1363     Возвращает k & simde_mm256_cmpge_epu64_mask(a, b)
```

<a id="sym-2103402"></a>

## simde_x_mm512_cmpge_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmpge_epu64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 1373–1401

```
1374 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1375   Возвращает simde_mm512_movm_epi64(_mm512_cmpge_epu64_mask(a, b))
1376   Ветка препроцессора — #else
1377     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1382     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1383       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1384         Записывает в r_.m128i[i] значение simde_x_mm_cmpge_epu64(a_.m128i[i], b_.m128i[i])
1386       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1387         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1388           Записывает в r_.m256i[i] значение simde_x_mm256_cmpge_epu64(a_.m256i[i], b_.m256i[i])
1390         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1391           Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), a_.u64 >= b_.u64)
1392           Ветка препроцессора — #else
1393             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1394             Операция — i < (sizeof(a_.u64) / sizeof(a_.u64[0]))
1394             Фрагмент с неоднозначным синтаксисом — i++)
1395             Записывает в r_.u64[i] значение (a_.u64[i] >= b_.u64[i]) ? ~INT64_C(0) : INT64_C(0)
1399     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103403"></a>

## simde_mm512_cmpge_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1405 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmpge_epu64_mask(simde__m512i a,simde__m512i b)
```

AST · строки 1405–1411

```
1406 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1407   Возвращает _mm512_cmpge_epu64_mask(a, b)
1408   Ветка препроцессора — #else
1409     Возвращает simde_mm512_movepi64_mask(simde_x_mm512_cmpge_epu64(a, b))
```

<a id="sym-2103404"></a>

## simde_mm512_mask_cmpge_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpge.h, строка 1419 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_mask_cmpge_epu64_mask(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 1419–1425

```
1420 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1421   Возвращает _mm512_mask_cmpge_epu64_mask(k, a, b)
1422   Ветка препроцессора — #else
1423     Возвращает k & simde_mm512_cmpge_epu64_mask(a, b)
```

<a id="sym-2103405"></a>

## simde_mm512_cmpgt_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpgt.h, строка 42 · function

```
simde_mm512_cmpgt_epi8_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 42–75

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
44   Возвращает _mm512_cmpgt_epi8_mask(a, b)
45   Ветка препроцессора — #else
46     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
49     Объявляет — simde__mmask64 r;
51     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256) && !defined(HEDLEY_INTEL_VERSION)
52       Записывает в r значение 0
54       Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
55       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
56         Объявляет — const uint32_t t = HEDLEY_STATIC_CAST(uint32_t, simde_mm256_movemask_epi8(simde_mm256_cmpgt_epi8(a_.m256i[i], b_.m256i[i])));
57         Обновляет r операцией |= с HEDLEY_STATIC_CAST(uint64_t, t) << HEDLEY_STATIC_CAST(uint64_t, i * 32)
59       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
60         Объявляет — simde__m512i_private tmp;
62         Записывает в tmp.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(tmp.i8), a_.i8 > b_.i8)
63         Записывает в r значение simde_mm512_movepi8_mask(simde__m512i_from_private(tmp))
64         Ветка препроцессора — #else
65           Записывает в r значение 0
67           Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
68           Цикл — for (size_t i = 0 ; i < (sizeof(a_.i8) / sizeof(a_.i8[0])) ; i++)
69             Обновляет r операцией |= с (a_.i8[i] > b_.i8[i]) ? (UINT64_C(1) << i) : 0
73     Возвращает r
```

<a id="sym-2103406"></a>

## simde_mm512_cmpgt_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpgt.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_cmpgt_epu8_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 83–106

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
85   Возвращает _mm512_cmpgt_epu8_mask(a, b)
86   Ветка препроцессора — #else
87     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
90     Объявляет — simde__mmask64 r = 0;
92     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
93       Объявляет — simde__m512i_private tmp;
95       Записывает в tmp.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(tmp.i8), a_.u8 > b_.u8)
96       Записывает в r значение simde_mm512_movepi8_mask(simde__m512i_from_private(tmp))
97       Ветка препроцессора — #else
98         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
99         Цикл — for (size_t i = 0 ; i < (sizeof(a_.u8) / sizeof(a_.u8[0])) ; i++)
100           Обновляет r операцией |= с (a_.u8[i] > b_.u8[i]) ? (UINT64_C(1) << i) : 0
104     Возвращает r
```

<a id="sym-2103407"></a>

## simde_mm512_cmpgt_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpgt.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmpgt_epi16_mask(simde__m512i a,simde__m512i b)
```

AST · строки 114–129

```
115 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
116   Возвращает _mm512_cmpgt_epi16_mask(a, b)
117   Ветка препроцессора — #else
118     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
123     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
124       Записывает в r_.m256i[i] значение simde_mm256_cmpgt_epi16(a_.m256i[i], b_.m256i[i])
127     Возвращает simde_mm512_movepi16_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103408"></a>

## simde_mm512_cmpgt_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpgt.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmpgt_epi32_mask(simde__m512i a,simde__m512i b)
```

AST · строки 137–152

```
138 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
139   Возвращает _mm512_cmpgt_epi32_mask(a, b)
140   Ветка препроцессора — #else
141     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
146     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
147       Записывает в r_.m256i[i] значение simde_mm256_cmpgt_epi32(a_.m256i[i], b_.m256i[i])
150     Возвращает simde_mm512_movepi32_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103409"></a>

## simde_mm512_mask_cmpgt_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpgt.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_mask_cmpgt_epi32_mask(simde__mmask16 k1,simde__m512i a,simde__m512i b)
```

AST · строки 160–166

```
161 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
162   Возвращает _mm512_mask_cmpgt_epi32_mask(k1, a, b)
163   Ветка препроцессора — #else
164     Возвращает simde_mm512_cmpgt_epi32_mask(a, b) & k1
```

<a id="sym-2103410"></a>

## simde_mm512_cmpgt_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpgt.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmpgt_epi64_mask(simde__m512i a,simde__m512i b)
```

AST · строки 174–189

```
175 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
176   Возвращает _mm512_cmpgt_epi64_mask(a, b)
177   Ветка препроцессора — #else
178     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
183     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
184       Записывает в r_.m256i[i] значение simde_mm256_cmpgt_epi64(a_.m256i[i], b_.m256i[i])
187     Возвращает simde_mm512_movepi64_mask(simde__m512i_from_private(r_))
```

<a id="sym-2103411"></a>

## simde_mm512_mask_cmpgt_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpgt.h, строка 197 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_mask_cmpgt_epi64_mask(simde__mmask8 k1,simde__m512i a,simde__m512i b)
```

AST · строки 197–203

```
198 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
199   Возвращает _mm512_mask_cmpgt_epi64_mask(k1, a, b)
200   Ветка препроцессора — #else
201     Возвращает simde_mm512_cmpgt_epi64_mask(a, b) & k1
```

<a id="sym-2103412"></a>

## simde_x_mm_cmple_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 41 · function

```
simde_x_mm_cmple_epi8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 41–67

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm_movm_epi8(_mm_cmple_epi8_mask(a, b))
44   Ветка препроцессора — #else
45     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
50     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
51       Записывает в r_.neon_u8 значение vcleq_s8(a_.neon_i8, b_.neon_i8)
52       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
53         Записывает в r_.wasm_v128 значение wasm_i8x16_le(a_.wasm_v128, b_.wasm_v128)
54         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
55           Записывает в r_.altivec_i8 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_cmple(a_.altivec_i8, b_.altivec_i8))
56           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
57             Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), a_.i8 <= b_.i8)
58             Ветка препроцессора — #else
59               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
60               Операция — i < (sizeof(a_.i8) / sizeof(a_.i8[0]))
60               Фрагмент с неоднозначным синтаксисом — i++)
61               Записывает в r_.i8[i] значение (a_.i8[i] <= b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
65     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103413"></a>

## simde_mm_cmple_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_cmple_epi8_mask(simde__m128i a,simde__m128i b)
```

AST · строки 71–77

```
72 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
73   Возвращает _mm_cmple_epi8_mask(a, b)
74   Ветка препроцессора — #else
75     Возвращает simde_mm_movepi8_mask(simde_x_mm_cmple_epi8(a, b))
```

<a id="sym-2103414"></a>

## simde_mm_mask_cmple_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_mask_cmple_epi8_mask(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 85–91

```
86 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
87   Возвращает _mm_mask_cmple_epi8_mask(k, a, b)
88   Ветка препроцессора — #else
89     Возвращает k & simde_mm_cmple_epi8_mask(a, b)
```

<a id="sym-2103415"></a>

## simde_x_mm256_cmple_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 99–123

```
100 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
101   Возвращает simde_mm256_movm_epi8(_mm256_cmple_epi8_mask(a, b))
102   Ветка препроцессора — #else
103     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
108     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
109       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
110         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi8(a_.m128i[i], b_.m128i[i])
112       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
113         Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), a_.i8 <= b_.i8)
114         Ветка препроцессора — #else
115           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
116           Операция — i < (sizeof(a_.i8) / sizeof(a_.i8[0]))
116           Фрагмент с неоднозначным синтаксисом — i++)
117           Записывает в r_.i8[i] значение (a_.i8[i] <= b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
121     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103416"></a>

## simde_mm256_cmple_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_cmple_epi8_mask(simde__m256i a,simde__m256i b)
```

AST · строки 127–133

```
128 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
129   Возвращает _mm256_cmple_epi8_mask(a, b)
130   Ветка препроцессора — #else
131     Возвращает simde_mm256_movepi8_mask(simde_x_mm256_cmple_epi8(a, b))
```

<a id="sym-2103417"></a>

## simde_mm256_mask_cmple_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_mask_cmple_epi8_mask(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 141–147

```
142 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
143   Возвращает _mm256_mask_cmple_epi8_mask(k, a, b)
144   Ветка препроцессора — #else
145     Возвращает k & simde_mm256_cmple_epi8_mask(a, b)
```

<a id="sym-2103418"></a>

## simde_x_mm512_cmple_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 155–183

```
156 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
157   Возвращает simde_mm512_movm_epi8(_mm512_cmple_epi8_mask(a, b))
158   Ветка препроцессора — #else
159     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
164     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
165       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
166         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi8(a_.m128i[i], b_.m128i[i])
168       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
169         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
170           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epi8(a_.m256i[i], b_.m256i[i])
172         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
173           Записывает в r_.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i8), a_.i8 <= b_.i8)
174           Ветка препроцессора — #else
175             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
176             Операция — i < (sizeof(a_.i8) / sizeof(a_.i8[0]))
176             Фрагмент с неоднозначным синтаксисом — i++)
177             Записывает в r_.i8[i] значение (a_.i8[i] <= b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
181     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103419"></a>

## simde_mm512_cmple_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_cmple_epi8_mask(simde__m512i a,simde__m512i b)
```

AST · строки 187–193

```
188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
189   Возвращает _mm512_cmple_epi8_mask(a, b)
190   Ветка препроцессора — #else
191     Возвращает simde_mm512_movepi8_mask(simde_x_mm512_cmple_epi8(a, b))
```

<a id="sym-2103420"></a>

## simde_mm512_mask_cmple_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_mask_cmple_epi8_mask(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 201–207

```
202 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
203   Возвращает _mm512_mask_cmple_epi8_mask(k, a, b)
204   Ветка препроцессора — #else
205     Возвращает k & simde_mm512_cmple_epi8_mask(a, b)
```

<a id="sym-2103421"></a>

## simde_x_mm_cmple_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 215 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmple_epu8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 215–241

```
216 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
217   Возвращает _mm_movm_epi8(_mm_cmple_epu8_mask(a, b))
218   Ветка препроцессора — #else
219     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
224     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
225       Записывает в r_.neon_u8 значение vcleq_u8(a_.neon_u8, b_.neon_u8)
226       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
227         Записывает в r_.wasm_v128 значение wasm_u8x16_le(a_.wasm_v128, b_.wasm_v128)
228         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
229           Записывает в r_.altivec_u8 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmple(a_.altivec_u8, b_.altivec_u8))
230           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
231             Записывает в r_.u8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u8), a_.u8 <= b_.u8)
232             Ветка препроцессора — #else
233               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
234               Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
234               Фрагмент с неоднозначным синтаксисом — i++)
235               Записывает в r_.u8[i] значение (a_.u8[i] <= b_.u8[i]) ? ~INT8_C(0) : INT8_C(0)
239     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103422"></a>

## simde_mm_cmple_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_cmple_epu8_mask(simde__m128i a,simde__m128i b)
```

AST · строки 245–251

```
246 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
247   Возвращает _mm_cmple_epu8_mask(a, b)
248   Ветка препроцессора — #else
249     Возвращает simde_mm_movepi8_mask(simde_x_mm_cmple_epu8(a, b))
```

<a id="sym-2103423"></a>

## simde_mm_mask_cmple_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_mask_cmple_epu8_mask(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 259–265

```
260 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
261   Возвращает _mm_mask_cmple_epu8_mask(k, a, b)
262   Ветка препроцессора — #else
263     Возвращает k & simde_mm_cmple_epu8_mask(a, b)
```

<a id="sym-2103424"></a>

## simde_x_mm256_cmple_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 273 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epu8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 273–297

```
274 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
275   Возвращает simde_mm256_movm_epi8(_mm256_cmple_epu8_mask(a, b))
276   Ветка препроцессора — #else
277     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
282     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
283       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
284         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu8(a_.m128i[i], b_.m128i[i])
286       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
287         Записывает в r_.u8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u8), a_.u8 <= b_.u8)
288         Ветка препроцессора — #else
289           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
290           Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
290           Фрагмент с неоднозначным синтаксисом — i++)
291           Записывает в r_.u8[i] значение (a_.u8[i] <= b_.u8[i]) ? ~INT8_C(0) : INT8_C(0)
295     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103425"></a>

## simde_mm256_cmple_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_cmple_epu8_mask(simde__m256i a,simde__m256i b)
```

AST · строки 301–307

```
302 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
303   Возвращает _mm256_cmple_epu8_mask(a, b)
304   Ветка препроцессора — #else
305     Возвращает simde_mm256_movepi8_mask(simde_x_mm256_cmple_epu8(a, b))
```

<a id="sym-2103426"></a>

## simde_mm256_mask_cmple_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_mask_cmple_epu8_mask(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 315–321

```
316 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
317   Возвращает _mm256_mask_cmple_epu8_mask(k, a, b)
318   Ветка препроцессора — #else
319     Возвращает k & simde_mm256_cmple_epu8_mask(a, b)
```

<a id="sym-2103427"></a>

## simde_x_mm512_cmple_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 329–357

```
330 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
331   Возвращает simde_mm512_movm_epi8(_mm512_cmple_epu8_mask(a, b))
332   Ветка препроцессора — #else
333     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
338     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
339       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
340         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu8(a_.m128i[i], b_.m128i[i])
342       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
343         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
344           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epu8(a_.m256i[i], b_.m256i[i])
346         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
347           Записывает в r_.u8 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u8), a_.u8 <= b_.u8)
348           Ветка препроцессора — #else
349             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
350             Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
350             Фрагмент с неоднозначным синтаксисом — i++)
351             Записывает в r_.u8[i] значение (a_.u8[i] <= b_.u8[i]) ? ~INT8_C(0) : INT8_C(0)
355     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103428"></a>

## simde_mm512_cmple_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 361 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_cmple_epu8_mask(simde__m512i a,simde__m512i b)
```

AST · строки 361–367

```
362 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
363   Возвращает _mm512_cmple_epu8_mask(a, b)
364   Ветка препроцессора — #else
365     Возвращает simde_mm512_movepi8_mask(simde_x_mm512_cmple_epu8(a, b))
```

<a id="sym-2103429"></a>

## simde_mm512_mask_cmple_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 375 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_mask_cmple_epu8_mask(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 375–381

```
376 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
377   Возвращает _mm512_mask_cmple_epu8_mask(k, a, b)
378   Ветка препроцессора — #else
379     Возвращает k & simde_mm512_cmple_epu8_mask(a, b)
```

<a id="sym-2103430"></a>

## simde_x_mm_cmple_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 389 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmple_epi16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 389–415

```
390 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
391   Возвращает _mm_movm_epi16(_mm_cmple_epi16_mask(a, b))
392   Ветка препроцессора — #else
393     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
398     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
399       Записывает в r_.neon_u16 значение vcleq_s16(a_.neon_i16, b_.neon_i16)
400       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
401         Записывает в r_.wasm_v128 значение wasm_i16x8_le(a_.wasm_v128, b_.wasm_v128)
402         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
403           Записывает в r_.altivec_i16 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed short), vec_cmple(a_.altivec_i16, b_.altivec_i16))
404           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
405             Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), a_.i16 <= b_.i16)
406             Ветка препроцессора — #else
407               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
408               Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
408               Фрагмент с неоднозначным синтаксисом — i++)
409               Записывает в r_.i16[i] значение (a_.i16[i] <= b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
413     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103431"></a>

## simde_mm_cmple_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 419 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmple_epi16_mask(simde__m128i a,simde__m128i b)
```

AST · строки 419–425

```
420 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
421   Возвращает _mm_cmple_epi16_mask(a, b)
422   Ветка препроцессора — #else
423     Возвращает simde_mm_movepi16_mask(simde_x_mm_cmple_epi16(a, b))
```

<a id="sym-2103432"></a>

## simde_mm_mask_cmple_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 433 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmple_epi16_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 433–439

```
434 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
435   Возвращает _mm_mask_cmple_epi16_mask(k, a, b)
436   Ветка препроцессора — #else
437     Возвращает k & simde_mm_cmple_epi16_mask(a, b)
```

<a id="sym-2103433"></a>

## simde_x_mm256_cmple_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 447–471

```
448 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
449   Возвращает simde_mm256_movm_epi16(_mm256_cmple_epi16_mask(a, b))
450   Ветка препроцессора — #else
451     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
456     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
457       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
458         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi16(a_.m128i[i], b_.m128i[i])
460       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
461         Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), a_.i16 <= b_.i16)
462         Ветка препроцессора — #else
463           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
464           Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
464           Фрагмент с неоднозначным синтаксисом — i++)
465           Записывает в r_.i16[i] значение (a_.i16[i] <= b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
469     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103434"></a>

## simde_mm256_cmple_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 475 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_cmple_epi16_mask(simde__m256i a,simde__m256i b)
```

AST · строки 475–481

```
476 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
477   Возвращает _mm256_cmple_epi16_mask(a, b)
478   Ветка препроцессора — #else
479     Возвращает simde_mm256_movepi16_mask(simde_x_mm256_cmple_epi16(a, b))
```

<a id="sym-2103435"></a>

## simde_mm256_mask_cmple_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 489 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_mask_cmple_epi16_mask(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 489–495

```
490 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
491   Возвращает _mm256_mask_cmple_epi16_mask(k, a, b)
492   Ветка препроцессора — #else
493     Возвращает k & simde_mm256_cmple_epi16_mask(a, b)
```

<a id="sym-2103436"></a>

## simde_x_mm512_cmple_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 503 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 503–531

```
504 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
505   Возвращает simde_mm512_movm_epi16(_mm512_cmple_epi16_mask(a, b))
506   Ветка препроцессора — #else
507     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
512     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
513       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
514         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi16(a_.m128i[i], b_.m128i[i])
516       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
517         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
518           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epi16(a_.m256i[i], b_.m256i[i])
520         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
521           Записывает в r_.i16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i16), a_.i16 <= b_.i16)
522           Ветка препроцессора — #else
523             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
524             Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
524             Фрагмент с неоднозначным синтаксисом — i++)
525             Записывает в r_.i16[i] значение (a_.i16[i] <= b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
529     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103437"></a>

## simde_mm512_cmple_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 535 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmple_epi16_mask(simde__m512i a,simde__m512i b)
```

AST · строки 535–541

```
536 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
537   Возвращает _mm512_cmple_epi16_mask(a, b)
538   Ветка препроцессора — #else
539     Возвращает simde_mm512_movepi16_mask(simde_x_mm512_cmple_epi16(a, b))
```

<a id="sym-2103438"></a>

## simde_mm512_mask_cmple_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 549 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_mask_cmple_epi16_mask(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 549–555

```
550 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
551   Возвращает _mm512_mask_cmple_epi16_mask(k, a, b)
552   Ветка препроцессора — #else
553     Возвращает k & simde_mm512_cmple_epi16_mask(a, b)
```

<a id="sym-2103439"></a>

## simde_x_mm_cmple_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 563 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmple_epu16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 563–589

```
564 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
565   Возвращает _mm_movm_epi16(_mm_cmple_epu16_mask(a, b))
566   Ветка препроцессора — #else
567     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
572     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
573       Записывает в r_.neon_u16 значение vcleq_u16(a_.neon_u16, b_.neon_u16)
574       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
575         Записывает в r_.wasm_v128 значение wasm_u16x8_le(a_.wasm_v128, b_.wasm_v128)
576         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
577           Записывает в r_.altivec_u16 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmple(a_.altivec_u16, b_.altivec_u16))
578           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
579             Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), a_.u16 <= b_.u16)
580             Ветка препроцессора — #else
581               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
582               Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
582               Фрагмент с неоднозначным синтаксисом — i++)
583               Записывает в r_.u16[i] значение (a_.u16[i] <= b_.u16[i]) ? ~INT16_C(0) : INT16_C(0)
587     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103440"></a>

## simde_mm_cmple_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 593 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmple_epu16_mask(simde__m128i a,simde__m128i b)
```

AST · строки 593–599

```
594 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
595   Возвращает _mm_cmple_epu16_mask(a, b)
596   Ветка препроцессора — #else
597     Возвращает simde_mm_movepi16_mask(simde_x_mm_cmple_epu16(a, b))
```

<a id="sym-2103441"></a>

## simde_mm_mask_cmple_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 607 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmple_epu16_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 607–613

```
608 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
609   Возвращает _mm_mask_cmple_epu16_mask(k, a, b)
610   Ветка препроцессора — #else
611     Возвращает k & simde_mm_cmple_epu16_mask(a, b)
```

<a id="sym-2103442"></a>

## simde_x_mm256_cmple_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 621 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epu16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 621–645

```
622 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
623   Возвращает simde_mm256_movm_epi16(_mm256_cmple_epu16_mask(a, b))
624   Ветка препроцессора — #else
625     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
630     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
631       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
632         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu16(a_.m128i[i], b_.m128i[i])
634       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
635         Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), a_.u16 <= b_.u16)
636         Ветка препроцессора — #else
637           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
638           Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
638           Фрагмент с неоднозначным синтаксисом — i++)
639           Записывает в r_.u16[i] значение (a_.u16[i] <= b_.u16[i]) ? ~INT16_C(0) : INT16_C(0)
643     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103443"></a>

## simde_mm256_cmple_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 649 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_cmple_epu16_mask(simde__m256i a,simde__m256i b)
```

AST · строки 649–655

```
650 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
651   Возвращает _mm256_cmple_epu16_mask(a, b)
652   Ветка препроцессора — #else
653     Возвращает simde_mm256_movepi16_mask(simde_x_mm256_cmple_epu16(a, b))
```

<a id="sym-2103444"></a>

## simde_mm256_mask_cmple_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 663 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_mask_cmple_epu16_mask(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 663–669

```
664 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
665   Возвращает _mm256_mask_cmple_epu16_mask(k, a, b)
666   Ветка препроцессора — #else
667     Возвращает k & simde_mm256_cmple_epu16_mask(a, b)
```

<a id="sym-2103445"></a>

## simde_x_mm512_cmple_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 677 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epu16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 677–705

```
678 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
679   Возвращает simde_mm512_movm_epi16(_mm512_cmple_epu16_mask(a, b))
680   Ветка препроцессора — #else
681     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
686     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
687       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
688         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu16(a_.m128i[i], b_.m128i[i])
690       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
691         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
692           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epu16(a_.m256i[i], b_.m256i[i])
694         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
695           Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), a_.u16 <= b_.u16)
696           Ветка препроцессора — #else
697             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
698             Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
698             Фрагмент с неоднозначным синтаксисом — i++)
699             Записывает в r_.u16[i] значение (a_.u16[i] <= b_.u16[i]) ? ~INT16_C(0) : INT16_C(0)
703     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103446"></a>

## simde_mm512_cmple_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 709 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_cmple_epu16_mask(simde__m512i a,simde__m512i b)
```

AST · строки 709–715

```
710 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
711   Возвращает _mm512_cmple_epu16_mask(a, b)
712   Ветка препроцессора — #else
713     Возвращает simde_mm512_movepi16_mask(simde_x_mm512_cmple_epu16(a, b))
```

<a id="sym-2103447"></a>

## simde_mm512_mask_cmple_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 723 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_mask_cmple_epu16_mask(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 723–729

```
724 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
725   Возвращает _mm512_mask_cmple_epu16_mask(k, a, b)
726   Ветка препроцессора — #else
727     Возвращает k & simde_mm512_cmple_epu16_mask(a, b)
```

<a id="sym-2103448"></a>

## simde_x_mm_cmple_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 737 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmple_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 737–763

```
738 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
739   Возвращает simde_mm_movm_epi32(_mm_cmple_epi32_mask(a, b))
740   Ветка препроцессора — #else
741     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
746     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
747       Записывает в r_.neon_u32 значение vcleq_s32(a_.neon_i32, b_.neon_i32)
748       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
749         Записывает в r_.wasm_v128 значение wasm_i32x4_le(a_.wasm_v128, b_.wasm_v128)
750         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
751           Записывает в r_.altivec_i32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), vec_cmple(a_.altivec_i32, b_.altivec_i32))
752           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
753             Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), a_.i32 <= b_.i32)
754             Ветка препроцессора — #else
755               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
756               Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
756               Фрагмент с неоднозначным синтаксисом — i++)
757               Записывает в r_.i32[i] значение (a_.i32[i] <= b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
761     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103449"></a>

## simde_mm_cmple_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 767 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmple_epi32_mask(simde__m128i a,simde__m128i b)
```

AST · строки 767–773

```
768 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
769   Возвращает _mm_cmple_epi32_mask(a, b)
770   Ветка препроцессора — #else
771     Возвращает simde_mm_movepi32_mask(simde_x_mm_cmple_epi32(a, b))
```

<a id="sym-2103450"></a>

## simde_mm_mask_cmple_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 781 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmple_epi32_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 781–787

```
782 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
783   Возвращает _mm_mask_cmple_epi32_mask(k, a, b)
784   Ветка препроцессора — #else
785     Возвращает k & simde_mm_cmple_epi32_mask(a, b)
```

<a id="sym-2103451"></a>

## simde_x_mm256_cmple_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 795 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 795–819

```
796 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
797   Возвращает simde_mm256_movm_epi32(_mm256_cmple_epi32_mask(a, b))
798   Ветка препроцессора — #else
799     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
804     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
805       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
806         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi32(a_.m128i[i], b_.m128i[i])
808       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
809         Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), a_.i32 <= b_.i32)
810         Ветка препроцессора — #else
811           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
812           Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
812           Фрагмент с неоднозначным синтаксисом — i++)
813           Записывает в r_.i32[i] значение (a_.i32[i] <= b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
817     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103452"></a>

## simde_mm256_cmple_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 823 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmple_epi32_mask(simde__m256i a,simde__m256i b)
```

AST · строки 823–829

```
824 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
825   Возвращает _mm256_cmple_epi32_mask(a, b)
826   Ветка препроцессора — #else
827     Возвращает simde_mm256_movepi32_mask(simde_x_mm256_cmple_epi32(a, b))
```

<a id="sym-2103453"></a>

## simde_mm256_mask_cmple_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 837 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmple_epi32_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 837–843

```
838 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
839   Возвращает _mm256_mask_cmple_epi32_mask(k, a, b)
840   Ветка препроцессора — #else
841     Возвращает k & simde_mm256_cmple_epi32_mask(a, b)
```

<a id="sym-2103454"></a>

## simde_x_mm512_cmple_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 851 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 851–879

```
852 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
853   Возвращает simde_mm512_movm_epi32(_mm512_cmple_epi32_mask(a, b))
854   Ветка препроцессора — #else
855     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
860     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
861       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
862         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi32(a_.m128i[i], b_.m128i[i])
864       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
865         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
866           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epi32(a_.m256i[i], b_.m256i[i])
868         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
869           Записывает в r_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i32), a_.i32 <= b_.i32)
870           Ветка препроцессора — #else
871             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
872             Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
872             Фрагмент с неоднозначным синтаксисом — i++)
873             Записывает в r_.i32[i] значение (a_.i32[i] <= b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
877     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103455"></a>

## simde_mm512_cmple_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 883 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmple_epi32_mask(simde__m512i a,simde__m512i b)
```

AST · строки 883–889

```
884 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
885   Возвращает _mm512_cmple_epi32_mask(a, b)
886   Ветка препроцессора — #else
887     Возвращает simde_mm512_movepi32_mask(simde_x_mm512_cmple_epi32(a, b))
```

<a id="sym-2103456"></a>

## simde_mm512_mask_cmple_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 897 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_mask_cmple_epi32_mask(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 897–903

```
898 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
899   Возвращает _mm512_mask_cmple_epi32_mask(k, a, b)
900   Ветка препроцессора — #else
901     Возвращает k & simde_mm512_cmple_epi32_mask(a, b)
```

<a id="sym-2103457"></a>

## simde_x_mm_cmple_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 911 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmple_epu32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 911–937

```
912 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
913   Возвращает simde_mm_movm_epi32(_mm_cmple_epu32_mask(a, b))
914   Ветка препроцессора — #else
915     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
920     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
921       Записывает в r_.neon_u32 значение vcleq_u32(a_.neon_u32, b_.neon_u32)
922       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
923         Записывает в r_.wasm_v128 значение wasm_u32x4_le(a_.wasm_v128, b_.wasm_v128)
924         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
925           Записывает в r_.altivec_u32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmple(a_.altivec_u32, b_.altivec_u32))
926           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
927             Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), a_.u32 <= b_.u32)
928             Ветка препроцессора — #else
929               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
930               Операция — i < (sizeof(a_.u32) / sizeof(a_.u32[0]))
930               Фрагмент с неоднозначным синтаксисом — i++)
931               Записывает в r_.u32[i] значение (a_.u32[i] <= b_.u32[i]) ? ~INT32_C(0) : INT32_C(0)
935     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103458"></a>

## simde_mm_cmple_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 941 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmple_epu32_mask(simde__m128i a,simde__m128i b)
```

AST · строки 941–947

```
942 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
943   Возвращает _mm_cmple_epu32_mask(a, b)
944   Ветка препроцессора — #else
945     Возвращает simde_mm_movepi32_mask(simde_x_mm_cmple_epu32(a, b))
```

<a id="sym-2103459"></a>

## simde_mm_mask_cmple_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 955 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmple_epu32_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 955–961

```
956 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
957   Возвращает _mm_mask_cmple_epu32_mask(k, a, b)
958   Ветка препроцессора — #else
959     Возвращает k & simde_mm_cmple_epu32_mask(a, b)
```

<a id="sym-2103460"></a>

## simde_x_mm256_cmple_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 969 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epu32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 969–993

```
970 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
971   Возвращает simde_mm256_movm_epi32(_mm256_cmple_epu32_mask(a, b))
972   Ветка препроцессора — #else
973     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
978     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
979       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
980         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu32(a_.m128i[i], b_.m128i[i])
982       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
983         Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), a_.u32 <= b_.u32)
984         Ветка препроцессора — #else
985           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
986           Операция — i < (sizeof(a_.u32) / sizeof(a_.u32[0]))
986           Фрагмент с неоднозначным синтаксисом — i++)
987           Записывает в r_.u32[i] значение (a_.u32[i] <= b_.u32[i]) ? ~INT32_C(0) : INT32_C(0)
991     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103461"></a>

## simde_mm256_cmple_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 997 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmple_epu32_mask(simde__m256i a,simde__m256i b)
```

AST · строки 997–1003

```
998 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
999   Возвращает _mm256_cmple_epu32_mask(a, b)
1000   Ветка препроцессора — #else
1001     Возвращает simde_mm256_movepi32_mask(simde_x_mm256_cmple_epu32(a, b))
```

<a id="sym-2103462"></a>

## simde_mm256_mask_cmple_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1011 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmple_epu32_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 1011–1017

```
1012 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1013   Возвращает _mm256_mask_cmple_epu32_mask(k, a, b)
1014   Ветка препроцессора — #else
1015     Возвращает k & simde_mm256_cmple_epu32_mask(a, b)
```

<a id="sym-2103463"></a>

## simde_x_mm512_cmple_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1025 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epu32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 1025–1053

```
1026 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1027   Возвращает simde_mm512_movm_epi32(_mm512_cmple_epu32_mask(a, b))
1028   Ветка препроцессора — #else
1029     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1034     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1035       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1036         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu32(a_.m128i[i], b_.m128i[i])
1038       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1039         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1040           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epu32(a_.m256i[i], b_.m256i[i])
1042         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1043           Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), a_.u32 <= b_.u32)
1044           Ветка препроцессора — #else
1045             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1046             Операция — i < (sizeof(a_.u32) / sizeof(a_.u32[0]))
1046             Фрагмент с неоднозначным синтаксисом — i++)
1047             Записывает в r_.u32[i] значение (a_.u32[i] <= b_.u32[i]) ? ~INT32_C(0) : INT32_C(0)
1051     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103464"></a>

## simde_mm512_cmple_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1057 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_cmple_epu32_mask(simde__m512i a,simde__m512i b)
```

AST · строки 1057–1063

```
1058 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1059   Возвращает _mm512_cmple_epu32_mask(a, b)
1060   Ветка препроцессора — #else
1061     Возвращает simde_mm512_movepi32_mask(simde_x_mm512_cmple_epu32(a, b))
```

<a id="sym-2103465"></a>

## simde_mm512_mask_cmple_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1071 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_mask_cmple_epu32_mask(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 1071–1077

```
1072 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1073   Возвращает _mm512_mask_cmple_epu32_mask(k, a, b)
1074   Ветка препроцессора — #else
1075     Возвращает k & simde_mm512_cmple_epu32_mask(a, b)
```

<a id="sym-2103466"></a>

## simde_x_mm_cmple_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1085 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmple_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 1085–1111

```
1086 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1087   Возвращает simde_mm_movm_epi64(_mm_cmple_epi64_mask(a, b))
1088   Ветка препроцессора — #else
1089     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
1094     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1095       Записывает в r_.neon_u64 значение vcleq_s64(a_.neon_i64, b_.neon_i64)
1096       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1097         Записывает в r_.wasm_v128 значение wasm_i64x2_le(a_.wasm_v128, b_.wasm_v128)
1098         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
1099           Записывает в r_.altivec_i64 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), vec_cmple(a_.altivec_i64, b_.altivec_i64))
1100           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1101             Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), a_.i64 <= b_.i64)
1102             Ветка препроцессора — #else
1103               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1104               Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
1104               Фрагмент с неоднозначным синтаксисом — i++)
1105               Записывает в r_.i64[i] значение (a_.i64[i] <= b_.i64[i]) ? ~INT64_C(0) : INT64_C(0)
1109     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103467"></a>

## simde_mm_cmple_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmple_epi64_mask(simde__m128i a,simde__m128i b)
```

AST · строки 1115–1121

```
1116 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1117   Возвращает _mm_cmple_epi64_mask(a, b)
1118   Ветка препроцессора — #else
1119     Возвращает simde_mm_movepi64_mask(simde_x_mm_cmple_epi64(a, b))
```

<a id="sym-2103468"></a>

## simde_mm_mask_cmple_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmple_epi64_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 1129–1135

```
1130 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1131   Возвращает _mm_mask_cmple_epi64_mask(k, a, b)
1132   Ветка препроцессора — #else
1133     Возвращает k & simde_mm_cmple_epi64_mask(a, b)
```

<a id="sym-2103469"></a>

## simde_x_mm256_cmple_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 1143–1167

```
1144 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1145   Возвращает simde_mm256_movm_epi64(_mm256_cmple_epi64_mask(a, b))
1146   Ветка препроцессора — #else
1147     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
1152     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1153       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1154         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi64(a_.m128i[i], b_.m128i[i])
1156       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1157         Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), a_.i64 <= b_.i64)
1158         Ветка препроцессора — #else
1159           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1160           Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
1160           Фрагмент с неоднозначным синтаксисом — i++)
1161           Записывает в r_.i64[i] значение (a_.i64[i] <= b_.i64[i]) ? ~INT64_C(0) : INT64_C(0)
1165     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103470"></a>

## simde_mm256_cmple_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmple_epi64_mask(simde__m256i a,simde__m256i b)
```

AST · строки 1171–1177

```
1172 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1173   Возвращает _mm256_cmple_epi64_mask(a, b)
1174   Ветка препроцессора — #else
1175     Возвращает simde_mm256_movepi64_mask(simde_x_mm256_cmple_epi64(a, b))
```

<a id="sym-2103471"></a>

## simde_mm256_mask_cmple_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmple_epi64_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 1185–1191

```
1186 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1187   Возвращает _mm256_mask_cmple_epi64_mask(k, a, b)
1188   Ветка препроцессора — #else
1189     Возвращает k & simde_mm256_cmple_epi64_mask(a, b)
```

<a id="sym-2103472"></a>

## simde_x_mm512_cmple_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 1199–1227

```
1200 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1201   Возвращает simde_mm512_movm_epi64(_mm512_cmple_epi64_mask(a, b))
1202   Ветка препроцессора — #else
1203     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1208     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1209       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1210         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epi64(a_.m128i[i], b_.m128i[i])
1212       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1213         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1214           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epi64(a_.m256i[i], b_.m256i[i])
1216         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1217           Записывает в r_.i64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.i64), a_.i64 <= b_.i64)
1218           Ветка препроцессора — #else
1219             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1220             Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
1220             Фрагмент с неоднозначным синтаксисом — i++)
1221             Записывает в r_.i64[i] значение (a_.i64[i] <= b_.i64[i]) ? ~INT64_C(0) : INT64_C(0)
1225     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103473"></a>

## simde_mm512_cmple_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmple_epi64_mask(simde__m512i a,simde__m512i b)
```

AST · строки 1231–1237

```
1232 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1233   Возвращает _mm512_cmple_epi64_mask(a, b)
1234   Ветка препроцессора — #else
1235     Возвращает simde_mm512_movepi64_mask(simde_x_mm512_cmple_epi64(a, b))
```

<a id="sym-2103474"></a>

## simde_mm512_mask_cmple_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_mask_cmple_epi64_mask(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 1245–1251

```
1246 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1247   Возвращает _mm512_mask_cmple_epi64_mask(k, a, b)
1248   Ветка препроцессора — #else
1249     Возвращает k & simde_mm512_cmple_epi64_mask(a, b)
```

<a id="sym-2103475"></a>

## simde_x_mm_cmple_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_cmple_epu64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 1259–1283

```
1260 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1261   Возвращает simde_mm_movm_epi64(_mm_cmple_epu64_mask(a, b))
1262   Ветка препроцессора — #else
1263     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
1268     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1269       Записывает в r_.neon_u64 значение vcleq_u64(a_.neon_u64, b_.neon_u64)
1270       Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
1271         Записывает в r_.altivec_u64 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmple(a_.altivec_u64, b_.altivec_u64))
1272         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1273           Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), a_.u64 <= b_.u64)
1274           Ветка препроцессора — #else
1275             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1276             Операция — i < (sizeof(a_.u64) / sizeof(a_.u64[0]))
1276             Фрагмент с неоднозначным синтаксисом — i++)
1277             Записывает в r_.u64[i] значение (a_.u64[i] <= b_.u64[i]) ? ~INT64_C(0) : INT64_C(0)
1281     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103476"></a>

## simde_mm_cmple_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1287 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmple_epu64_mask(simde__m128i a,simde__m128i b)
```

AST · строки 1287–1293

```
1288 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1289   Возвращает _mm_cmple_epu64_mask(a, b)
1290   Ветка препроцессора — #else
1291     Возвращает simde_mm_movepi64_mask(simde_x_mm_cmple_epu64(a, b))
```

<a id="sym-2103477"></a>

## simde_mm_mask_cmple_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmple_epu64_mask(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 1301–1307

```
1302 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1303   Возвращает _mm_mask_cmple_epu64_mask(k, a, b)
1304   Ветка препроцессора — #else
1305     Возвращает k & simde_mm_cmple_epu64_mask(a, b)
```

<a id="sym-2103478"></a>

## simde_x_mm256_cmple_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_cmple_epu64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 1315–1339

```
1316 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1317   Возвращает simde_mm256_movm_epi64(_mm256_cmple_epu64_mask(a, b))
1318   Ветка препроцессора — #else
1319     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
1324     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1325       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1326         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu64(a_.m128i[i], b_.m128i[i])
1328       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1329         Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), a_.u64 <= b_.u64)
1330         Ветка препроцессора — #else
1331           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1332           Операция — i < (sizeof(a_.u64) / sizeof(a_.u64[0]))
1332           Фрагмент с неоднозначным синтаксисом — i++)
1333           Записывает в r_.u64[i] значение (a_.u64[i] <= b_.u64[i]) ? ~INT64_C(0) : INT64_C(0)
1337     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103479"></a>

## simde_mm256_cmple_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1343 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmple_epu64_mask(simde__m256i a,simde__m256i b)
```

AST · строки 1343–1349

```
1344 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1345   Возвращает _mm256_cmple_epu64_mask(a, b)
1346   Ветка препроцессора — #else
1347     Возвращает simde_mm256_movepi64_mask(simde_x_mm256_cmple_epu64(a, b))
```

<a id="sym-2103480"></a>

## simde_mm256_mask_cmple_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1357 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmple_epu64_mask(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 1357–1363

```
1358 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1359   Возвращает _mm256_mask_cmple_epu64_mask(k, a, b)
1360   Ветка препроцессора — #else
1361     Возвращает k & simde_mm256_cmple_epu64_mask(a, b)
```

<a id="sym-2103481"></a>

## simde_x_mm512_cmple_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1371 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_cmple_epu64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 1371–1399

```
1372 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1373   Возвращает simde_mm512_movm_epi64(_mm512_cmple_epu64_mask(a, b))
1374   Ветка препроцессора — #else
1375     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1380     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1381       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1382         Записывает в r_.m128i[i] значение simde_x_mm_cmple_epu64(a_.m128i[i], b_.m128i[i])
1384       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1385         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1386           Записывает в r_.m256i[i] значение simde_x_mm256_cmple_epu64(a_.m256i[i], b_.m256i[i])
1388         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1389           Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), a_.u64 <= b_.u64)
1390           Ветка препроцессора — #else
1391             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1392             Операция — i < (sizeof(a_.u64) / sizeof(a_.u64[0]))
1392             Фрагмент с неоднозначным синтаксисом — i++)
1393             Записывает в r_.u64[i] значение (a_.u64[i] <= b_.u64[i]) ? ~INT64_C(0) : INT64_C(0)
1397     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103482"></a>

## simde_mm512_cmple_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1403 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmple_epu64_mask(simde__m512i a,simde__m512i b)
```

AST · строки 1403–1409

```
1404 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1405   Возвращает _mm512_cmple_epu64_mask(a, b)
1406   Ветка препроцессора — #else
1407     Возвращает simde_mm512_movepi64_mask(simde_x_mm512_cmple_epu64(a, b))
```

<a id="sym-2103483"></a>

## simde_mm512_mask_cmple_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmple.h, строка 1417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_mask_cmple_epu64_mask(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 1417–1423

```
1418 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1419   Возвращает _mm512_mask_cmple_epu64_mask(k, a, b)
1420   Ветка препроцессора — #else
1421     Возвращает k & simde_mm512_cmple_epu64_mask(a, b)
```

<a id="sym-2103484"></a>

## simde_mm512_cmplt_ps_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmplt.h, строка 40 · function

```
simde_mm512_cmplt_ps_mask(simde__m512 a,simde__m512 b)
```

Возвращает результат simde_mm512_cmp_ps_mask с аргументами a, b, SIMDE_CMP_LT_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает simde_mm512_cmp_ps_mask(a, b, SIMDE_CMP_LT_OQ)
```

<a id="sym-2103485"></a>

## simde_mm512_cmplt_pd_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmplt.h, строка 50 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_cmplt_pd_mask(simde__m512d a,simde__m512d b)
```

Возвращает результат simde_mm512_cmp_pd_mask с аргументами a, b, SIMDE_CMP_LT_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает simde_mm512_cmp_pd_mask(a, b, SIMDE_CMP_LT_OQ)
```

<a id="sym-2103486"></a>

## simde_mm512_cmplt_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmplt.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_cmplt_epi8_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 60–83

```
61 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
62   Возвращает _mm512_cmplt_epi8_mask(a, b)
63   Ветка препроцессора — #else
64     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
67     Объявляет — simde__mmask64 r = 0;
69     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
70       Объявляет — simde__m512i_private tmp;
72       Записывает в tmp.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(tmp.i8), a_.i8 < b_.i8)
73       Записывает в r значение simde_mm512_movepi8_mask(simde__m512i_from_private(tmp))
74       Ветка препроцессора — #else
75         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
76         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i8) / sizeof(a_.i8[0])) ; i++)
77           Обновляет r операцией |= с (a_.i8[i] < b_.i8[i]) ? (UINT64_C(1) << i) : 0
81     Возвращает r
```

<a id="sym-2103487"></a>

## simde_mm512_cmplt_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmplt.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_cmplt_epu8_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 91–114

```
92 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
93   Возвращает _mm512_cmplt_epu8_mask(a, b)
94   Ветка препроцессора — #else
95     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
98     Объявляет — simde__mmask64 r = 0;
100     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
101       Объявляет — simde__m512i_private tmp;
103       Записывает в tmp.i8 значение HEDLEY_REINTERPRET_CAST(__typeof__(tmp.i8), a_.u8 < b_.u8)
104       Записывает в r значение simde_mm512_movepi8_mask(simde__m512i_from_private(tmp))
105       Ветка препроцессора — #else
106         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
107         Цикл — for (size_t i = 0 ; i < (sizeof(a_.u8) / sizeof(a_.u8[0])) ; i++)
108           Обновляет r операцией |= с (a_.u8[i] < b_.u8[i]) ? (UINT64_C(1) << i) : 0
112     Возвращает r
```

<a id="sym-2103488"></a>

## simde_mm_cmpneq_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 41 · function

```
simde_mm_cmpneq_epi8_mask(simde__m128i a,simde__m128i b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm_cmpneq_epi8_mask(a, b)
44   Ветка препроцессора — #else
45     Возвращает ~simde_mm_movepi8_mask(simde_mm_cmpeq_epi8(a, b))
```

<a id="sym-2103489"></a>

## simde_mm_mask_cmpneq_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_mask_cmpneq_epi8_mask(simde__mmask16 k1,simde__m128i a,simde__m128i b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
57   Возвращает _mm_mask_cmpneq_epi8_mask(k1, a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_mm_cmpneq_epi8_mask(a, b) & k1
```

<a id="sym-2103490"></a>

## simde_mm_cmpneq_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_cmpneq_epu8_mask(simde__m128i a,simde__m128i b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
71   Возвращает _mm_cmpneq_epu8_mask(a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_mm_cmpneq_epi8_mask(a, b)
```

<a id="sym-2103491"></a>

## simde_mm_mask_cmpneq_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm_mask_cmpneq_epu8_mask(simde__mmask16 k1,simde__m128i a,simde__m128i b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
85   Возвращает _mm_mask_cmpneq_epu8_mask(k1, a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_mm_mask_cmpneq_epi8_mask(k1, a, b)
```

<a id="sym-2103492"></a>

## simde_mm_cmpneq_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpneq_epi16_mask(simde__m128i a,simde__m128i b)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
99   Возвращает _mm_cmpneq_epi16_mask(a, b)
100   Ветка препроцессора — #else
101     Возвращает ~simde_mm_movepi16_mask(simde_mm_cmpeq_epi16(a, b))
```

<a id="sym-2103493"></a>

## simde_mm_mask_cmpneq_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpneq_epi16_mask(simde__mmask8 k1,simde__m128i a,simde__m128i b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
113   Возвращает _mm_mask_cmpneq_epi16_mask(k1, a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_mm_cmpneq_epi16_mask(a, b) & k1
```

<a id="sym-2103494"></a>

## simde_mm_cmpneq_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpneq_epu16_mask(simde__m128i a,simde__m128i b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
127   Возвращает _mm_cmpneq_epu16_mask(a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_mm_cmpneq_epi16_mask(a, b)
```

<a id="sym-2103495"></a>

## simde_mm_mask_cmpneq_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpneq_epu16_mask(simde__mmask8 k1,simde__m128i a,simde__m128i b)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
141   Возвращает _mm_mask_cmpneq_epu16_mask(k1, a, b)
142   Ветка препроцессора — #else
143     Возвращает simde_mm_mask_cmpneq_epi16_mask(k1, a, b)
```

<a id="sym-2103496"></a>

## simde_mm_cmpneq_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpneq_epi32_mask(simde__m128i a,simde__m128i b)
```

AST · строки 153–159

```
154 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
155   Возвращает _mm_cmpneq_epi32_mask(a, b)
156   Ветка препроцессора — #else
157     Возвращает (~simde_mm_movepi32_mask(simde_mm_cmpeq_epi32(a, b))) & 15
```

<a id="sym-2103497"></a>

## simde_mm_mask_cmpneq_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpneq_epi32_mask(simde__mmask8 k1,simde__m128i a,simde__m128i b)
```

AST · строки 167–173

```
168 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
169   Возвращает _mm_mask_cmpneq_epi32_mask(k1, a, b)
170   Ветка препроцессора — #else
171     Возвращает simde_mm_cmpneq_epi32_mask(a, b) & k1
```

<a id="sym-2103498"></a>

## simde_mm_cmpneq_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpneq_epu32_mask(simde__m128i a,simde__m128i b)
```

AST · строки 181–187

```
182 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
183   Возвращает _mm_cmpneq_epu32_mask(a, b)
184   Ветка препроцессора — #else
185     Возвращает simde_mm_cmpneq_epi32_mask(a, b)
```

<a id="sym-2103499"></a>

## simde_mm_mask_cmpneq_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpneq_epu32_mask(simde__mmask8 k1,simde__m128i a,simde__m128i b)
```

AST · строки 195–201

```
196 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
197   Возвращает _mm_mask_cmpneq_epu32_mask(k1, a, b)
198   Ветка препроцессора — #else
199     Возвращает simde_mm_mask_cmpneq_epi32_mask(k1, a, b)
```

<a id="sym-2103500"></a>

## simde_mm_cmpneq_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpneq_epi64_mask(simde__m128i a,simde__m128i b)
```

AST · строки 209–215

```
210 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
211   Возвращает _mm_cmpneq_epi64_mask(a, b)
212   Ветка препроцессора — #else
213     Возвращает (~simde_mm_movepi64_mask(simde_mm_cmpeq_epi64(a, b))) & 3
```

<a id="sym-2103501"></a>

## simde_mm_mask_cmpneq_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpneq_epi64_mask(simde__mmask8 k1,simde__m128i a,simde__m128i b)
```

AST · строки 223–229

```
224 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
225   Возвращает _mm_mask_cmpneq_epi64_mask(k1, a, b)
226   Ветка препроцессора — #else
227     Возвращает simde_mm_cmpneq_epi64_mask(a, b) & k1
```

<a id="sym-2103502"></a>

## simde_mm_cmpneq_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_cmpneq_epu64_mask(simde__m128i a,simde__m128i b)
```

AST · строки 237–243

```
238 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
239   Возвращает _mm_cmpneq_epu64_mask(a, b)
240   Ветка препроцессора — #else
241     Возвращает simde_mm_cmpneq_epi64_mask(a, b)
```

<a id="sym-2103503"></a>

## simde_mm_mask_cmpneq_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_mask_cmpneq_epu64_mask(simde__mmask8 k1,simde__m128i a,simde__m128i b)
```

AST · строки 251–257

```
252 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
253   Возвращает _mm_mask_cmpneq_epu64_mask(k1, a, b)
254   Ветка препроцессора — #else
255     Возвращает simde_mm_mask_cmpneq_epi64_mask(k1, a, b)
```

<a id="sym-2103504"></a>

## simde_mm256_cmpneq_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 265 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_cmpneq_epi8_mask(simde__m256i a,simde__m256i b)
```

AST · строки 265–271

```
266 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
267   Возвращает _mm256_cmpneq_epi8_mask(a, b)
268   Ветка препроцессора — #else
269     Возвращает ~simde_mm256_movepi8_mask(simde_mm256_cmpeq_epi8(a, b))
```

<a id="sym-2103505"></a>

## simde_mm256_mask_cmpneq_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_mask_cmpneq_epi8_mask(simde__mmask32 k1,simde__m256i a,simde__m256i b)
```

AST · строки 279–285

```
280 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
281   Возвращает _mm256_mask_cmpneq_epi8_mask(k1, a, b)
282   Ветка препроцессора — #else
283     Возвращает simde_mm256_cmpneq_epi8_mask(a, b) & k1
```

<a id="sym-2103506"></a>

## simde_mm256_cmpneq_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 293 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_cmpneq_epu8_mask(simde__m256i a,simde__m256i b)
```

AST · строки 293–299

```
294 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
295   Возвращает _mm256_cmpneq_epu8_mask(a, b)
296   Ветка препроцессора — #else
297     Возвращает simde_mm256_cmpneq_epi8_mask(a, b)
```

<a id="sym-2103507"></a>

## simde_mm256_mask_cmpneq_epu8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_mask_cmpneq_epu8_mask(simde__mmask32 k1,simde__m256i a,simde__m256i b)
```

AST · строки 307–313

```
308 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
309   Возвращает _mm256_mask_cmpneq_epu8_mask(k1, a, b)
310   Ветка препроцессора — #else
311     Возвращает simde_mm256_mask_cmpneq_epi8_mask(k1, a, b)
```

<a id="sym-2103508"></a>

## simde_mm256_cmpneq_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 321 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_cmpneq_epi16_mask(simde__m256i a,simde__m256i b)
```

AST · строки 321–327

```
322 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
323   Возвращает _mm256_cmpneq_epi16_mask(a, b)
324   Ветка препроцессора — #else
325     Возвращает ~simde_mm256_movepi16_mask(simde_mm256_cmpeq_epi16(a, b))
```

<a id="sym-2103509"></a>

## simde_mm256_mask_cmpneq_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_mask_cmpneq_epi16_mask(simde__mmask16 k1,simde__m256i a,simde__m256i b)
```

AST · строки 335–341

```
336 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
337   Возвращает _mm256_mask_cmpneq_epi16_mask(k1, a, b)
338   Ветка препроцессора — #else
339     Возвращает simde_mm256_cmpneq_epi16_mask(a, b) & k1
```

<a id="sym-2103510"></a>

## simde_mm256_cmpneq_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 349 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_cmpneq_epu16_mask(simde__m256i a,simde__m256i b)
```

AST · строки 349–355

```
350 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
351   Возвращает _mm256_cmpneq_epu16_mask(a, b)
352   Ветка препроцессора — #else
353     Возвращает simde_mm256_cmpneq_epi16_mask(a, b)
```

<a id="sym-2103511"></a>

## simde_mm256_mask_cmpneq_epu16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_mask_cmpneq_epu16_mask(simde__mmask16 k1,simde__m256i a,simde__m256i b)
```

AST · строки 363–369

```
364 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
365   Возвращает _mm256_mask_cmpneq_epu16_mask(k1, a, b)
366   Ветка препроцессора — #else
367     Возвращает simde_mm256_mask_cmpneq_epi16_mask(k1, a, b)
```

<a id="sym-2103512"></a>

## simde_mm256_cmpneq_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 377 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpneq_epi32_mask(simde__m256i a,simde__m256i b)
```

AST · строки 377–383

```
378 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
379   Возвращает _mm256_cmpneq_epi32_mask(a, b)
380   Ветка препроцессора — #else
381     Возвращает (~simde_mm256_movepi32_mask(simde_mm256_cmpeq_epi32(a, b)))
```

<a id="sym-2103513"></a>

## simde_mm256_mask_cmpneq_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpneq_epi32_mask(simde__mmask8 k1,simde__m256i a,simde__m256i b)
```

AST · строки 391–397

```
392 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
393   Возвращает _mm256_mask_cmpneq_epi32_mask(k1, a, b)
394   Ветка препроцессора — #else
395     Возвращает simde_mm256_cmpneq_epi32_mask(a, b) & k1
```

<a id="sym-2103514"></a>

## simde_mm256_cmpneq_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 405 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpneq_epu32_mask(simde__m256i a,simde__m256i b)
```

AST · строки 405–411

```
406 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
407   Возвращает _mm256_cmpneq_epu32_mask(a, b)
408   Ветка препроцессора — #else
409     Возвращает simde_mm256_cmpneq_epi32_mask(a, b)
```

<a id="sym-2103515"></a>

## simde_mm256_mask_cmpneq_epu32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 419 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpneq_epu32_mask(simde__mmask8 k1,simde__m256i a,simde__m256i b)
```

AST · строки 419–425

```
420 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
421   Возвращает _mm256_mask_cmpneq_epu32_mask(k1, a, b)
422   Ветка препроцессора — #else
423     Возвращает simde_mm256_mask_cmpneq_epi32_mask(k1, a, b)
```

<a id="sym-2103516"></a>

## simde_mm256_cmpneq_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 433 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpneq_epi64_mask(simde__m256i a,simde__m256i b)
```

AST · строки 433–439

```
434 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
435   Возвращает _mm256_cmpneq_epi64_mask(a, b)
436   Ветка препроцессора — #else
437     Возвращает (~simde_mm256_movepi64_mask(simde_mm256_cmpeq_epi64(a, b))) & 15
```

<a id="sym-2103517"></a>

## simde_mm256_mask_cmpneq_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpneq_epi64_mask(simde__mmask8 k1,simde__m256i a,simde__m256i b)
```

AST · строки 447–453

```
448 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
449   Возвращает _mm256_mask_cmpneq_epi64_mask(k1, a, b)
450   Ветка препроцессора — #else
451     Возвращает simde_mm256_cmpneq_epi64_mask(a, b) & k1
```

<a id="sym-2103518"></a>

## simde_mm256_cmpneq_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 461 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_cmpneq_epu64_mask(simde__m256i a,simde__m256i b)
```

AST · строки 461–467

```
462 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
463   Возвращает _mm256_cmpneq_epu64_mask(a, b)
464   Ветка препроцессора — #else
465     Возвращает simde_mm256_cmpneq_epi64_mask(a, b)
```

<a id="sym-2103519"></a>

## simde_mm256_mask_cmpneq_epu64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/cmpneq.h, строка 475 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_cmpneq_epu64_mask(simde__mmask8 k1,simde__m256i a,simde__m256i b)
```

AST · строки 475–481

```
476 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
477   Возвращает _mm256_mask_cmpneq_epu64_mask(k1, a, b)
478   Ветка препроцессора — #else
479     Возвращает simde_mm256_mask_cmpneq_epi64_mask(k1, a, b)
```

<a id="sym-2103520"></a>

## simde_mm256_mask_compress_pd

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 12 · function

```
simde_mm256_mask_compress_pd(simde__m256d src,simde__mmask8 k,simde__m256d a)
```

AST с фрагментами · строки 12–34

```
13 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
14   Возвращает _mm256_mask_compress_pd(src, k, a)
15   Ветка препроцессора — #else
16     Объявляет — simde__m256d_private a_ = simde__m256d_to_private(a), src_ = simde__m256d_to_private(src);
19     Объявляет — size_t ri = 0;
21     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
22     Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
22     Фрагмент с неоднозначным синтаксисом — i++)
23     Если ((k >> i) & 1)
24       Записывает в a_.f64[ri++] значение a_.f64[i]
28     Цикл — for ( ; ri < (sizeof(a_.f64) / sizeof(a_.f64[0])) ; ri++)
29       Записывает в a_.f64[ri] значение src_.f64[ri]
32     Возвращает simde__m256d_from_private(a_)
```

<a id="sym-2103521"></a>

## simde_mm256_mask_compressstoreu_pd

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 42 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_mask_compressstoreu_pd(void * base_addr,simde__mmask8 k,simde__m256d a)
```

AST с фрагментами · строки 42–64

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
44   Вызывает _mm256_mask_compressstoreu_pd(base_addr, k, a)
45   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
46     Объявляет — simde__mmask8 store_mask = _pext_u32(-1, k);
47     Вызывает _mm256_mask_storeu_pd(base_addr, store_mask, _mm256_maskz_compress_pd(k, a))
48     Ветка препроцессора — #else
49       Объявляет — simde__m256d_private a_ = simde__m256d_to_private(a);
51       Объявляет — size_t ri = 0;
53       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54       Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
54       Фрагмент с неоднозначным синтаксисом — i++)
55       Если ((k >> i) & 1)
56         Записывает в a_.f64[ri++] значение a_.f64[i]
60       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.f64[0]))
62       Завершает вызов без значения
```

<a id="sym-2103522"></a>

## simde_mm256_maskz_compress_pd

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_compress_pd(simde__mmask8 k,simde__m256d a)
```

AST с фрагментами · строки 72–93

```
73 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
74   Возвращает _mm256_maskz_compress_pd(k, a)
75   Ветка препроцессора — #else
76     Объявляет — simde__m256d_private a_ = simde__m256d_to_private(a);
78     Объявляет — size_t ri = 0;
80     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
81     Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
81     Фрагмент с неоднозначным синтаксисом — i++)
82     Если ((k >> i) & 1)
83       Записывает в a_.f64[ri++] значение a_.f64[i]
87     Цикл — for ( ; ri < (sizeof(a_.f64) / sizeof(a_.f64[0])); ri++)
88       Записывает в a_.f64[ri] значение SIMDE_FLOAT64_C(0.0)
91     Возвращает simde__m256d_from_private(a_)
```

<a id="sym-2103523"></a>

## simde_mm256_mask_compress_ps

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_compress_ps(simde__m256 src,simde__mmask8 k,simde__m256 a)
```

AST с фрагментами · строки 101–123

```
102 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
103   Возвращает _mm256_mask_compress_ps(src, k, a)
104   Ветка препроцессора — #else
105     Объявляет — simde__m256_private a_ = simde__m256_to_private(a), src_ = simde__m256_to_private(src);
108     Объявляет — size_t ri = 0;
110     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111     Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
111     Фрагмент с неоднозначным синтаксисом — i++)
112     Если ((k >> i) & 1)
113       Записывает в a_.f32[ri++] значение a_.f32[i]
117     Цикл — for ( ; ri < (sizeof(a_.f32) / sizeof(a_.f32[0])) ; ri++)
118       Записывает в a_.f32[ri] значение src_.f32[ri]
121     Возвращает simde__m256_from_private(a_)
```

<a id="sym-2103524"></a>

## simde_mm256_mask_compressstoreu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_mask_compressstoreu_ps(void * base_addr,simde__mmask8 k,simde__m256 a)
```

AST с фрагментами · строки 131–153

```
132 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
133   Вызывает _mm256_mask_compressstoreu_ps(base_addr, k, a)
134   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
135     Объявляет — simde__mmask8 store_mask = _pext_u32(-1, k);
136     Вызывает _mm256_mask_storeu_ps(base_addr, store_mask, _mm256_maskz_compress_ps(k, a))
137     Ветка препроцессора — #else
138       Объявляет — simde__m256_private a_ = simde__m256_to_private(a);
140       Объявляет — size_t ri = 0;
142       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
143       Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
143       Фрагмент с неоднозначным синтаксисом — i++)
144       Если ((k >> i) & 1)
145         Записывает в a_.f32[ri++] значение a_.f32[i]
149       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.f32[0]))
151       Завершает вызов без значения
```

<a id="sym-2103525"></a>

## simde_mm256_maskz_compress_ps

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_compress_ps(simde__mmask8 k,simde__m256 a)
```

AST с фрагментами · строки 161–182

```
162 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
163   Возвращает _mm256_maskz_compress_ps(k, a)
164   Ветка препроцессора — #else
165     Объявляет — simde__m256_private a_ = simde__m256_to_private(a);
167     Объявляет — size_t ri = 0;
169     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
170     Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
170     Фрагмент с неоднозначным синтаксисом — i++)
171     Если ((k >> i) & 1)
172       Записывает в a_.f32[ri++] значение a_.f32[i]
176     Цикл — for ( ; ri < (sizeof(a_.f32) / sizeof(a_.f32[0])); ri++)
177       Записывает в a_.f32[ri] значение SIMDE_FLOAT32_C(0.0)
180     Возвращает simde__m256_from_private(a_)
```

<a id="sym-2103526"></a>

## simde_mm256_mask_compress_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 190 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_compress_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 190–212

```
191 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
192   Возвращает _mm256_mask_compress_epi32(src, k, a)
193   Ветка препроцессора — #else
194     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), src_ = simde__m256i_to_private(src);
197     Объявляет — size_t ri = 0;
199     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
200     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
200     Фрагмент с неоднозначным синтаксисом — i++)
201     Если ((k >> i) & 1)
202       Записывает в a_.i32[ri++] значение a_.i32[i]
206     Цикл — for ( ; ri < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; ri++)
207       Записывает в a_.i32[ri] значение src_.i32[ri]
210     Возвращает simde__m256i_from_private(a_)
```

<a id="sym-2103527"></a>

## simde_mm256_mask_compressstoreu_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 220 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_mask_compressstoreu_epi32(void * base_addr,simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 220–242

```
221 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
222   Вызывает _mm256_mask_compressstoreu_epi32(base_addr, k, a)
223   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
224     Объявляет — simde__mmask8 store_mask = _pext_u32(-1, k);
225     Вызывает _mm256_mask_storeu_epi32(base_addr, store_mask, _mm256_maskz_compress_epi32(k, a))
226     Ветка препроцессора — #else
227       Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
229       Объявляет — size_t ri = 0;
231       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
232       Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
232       Фрагмент с неоднозначным синтаксисом — i++)
233       Если ((k >> i) & 1)
234         Записывает в a_.i32[ri++] значение a_.i32[i]
238       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.i32[0]))
240       Завершает вызов без значения
```

<a id="sym-2103528"></a>

## simde_mm256_maskz_compress_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_compress_epi32(simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 250–271

```
251 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
252   Возвращает _mm256_maskz_compress_epi32(k, a)
253   Ветка препроцессора — #else
254     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
256     Объявляет — size_t ri = 0;
258     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
259     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
259     Фрагмент с неоднозначным синтаксисом — i++)
260     Если ((k >> i) & 1)
261       Записывает в a_.i32[ri++] значение a_.i32[i]
265     Цикл — for ( ; ri < (sizeof(a_.i32) / sizeof(a_.i32[0])); ri++)
266       Записывает в a_.f32[ri] значение INT32_C(0)
269     Возвращает simde__m256i_from_private(a_)
```

<a id="sym-2103529"></a>

## simde_mm256_mask_compress_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_compress_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 279–301

```
280 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
281   Возвращает _mm256_mask_compress_epi64(src, k, a)
282   Ветка препроцессора — #else
283     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), src_ = simde__m256i_to_private(src);
286     Объявляет — size_t ri = 0;
288     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
289     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
289     Фрагмент с неоднозначным синтаксисом — i++)
290     Если ((k >> i) & 1)
291       Записывает в a_.i64[ri++] значение a_.i64[i]
295     Цикл — for ( ; ri < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; ri++)
296       Записывает в a_.i64[ri] значение src_.i64[ri]
299     Возвращает simde__m256i_from_private(a_)
```

<a id="sym-2103530"></a>

## simde_mm256_mask_compressstoreu_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_mask_compressstoreu_epi64(void * base_addr,simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 309–331

```
310 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
311   Вызывает _mm256_mask_compressstoreu_epi64(base_addr, k, a)
312   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
313     Объявляет — simde__mmask8 store_mask = _pext_u32(-1, k);
314     Вызывает _mm256_mask_storeu_epi64(base_addr, store_mask, _mm256_maskz_compress_epi64(k, a))
315     Ветка препроцессора — #else
316       Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
318       Объявляет — size_t ri = 0;
320       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
321       Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
321       Фрагмент с неоднозначным синтаксисом — i++)
322       Если ((k >> i) & 1)
323         Записывает в a_.i64[ri++] значение a_.i64[i]
327       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.i64[0]))
329       Завершает вызов без значения
```

<a id="sym-2103531"></a>

## simde_mm256_maskz_compress_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 339 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_compress_epi64(simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 339–360

```
340 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
341   Возвращает _mm256_maskz_compress_epi64(k, a)
342   Ветка препроцессора — #else
343     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
345     Объявляет — size_t ri = 0;
347     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
348     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
348     Фрагмент с неоднозначным синтаксисом — i++)
349     Если ((k >> i) & 1)
350       Записывает в a_.i64[ri++] значение a_.i64[i]
354     Цикл — for ( ; ri < (sizeof(a_.i64) / sizeof(a_.i64[0])); ri++)
355       Записывает в a_.i64[ri] значение INT64_C(0)
358     Возвращает simde__m256i_from_private(a_)
```

<a id="sym-2103532"></a>

## simde_mm512_mask_compress_pd

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 368 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_compress_pd(simde__m512d src,simde__mmask8 k,simde__m512d a)
```

AST с фрагментами · строки 368–390

```
369 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
370   Возвращает _mm512_mask_compress_pd(src, k, a)
371   Ветка препроцессора — #else
372     Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a), src_ = simde__m512d_to_private(src);
375     Объявляет — size_t ri = 0;
377     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
378     Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
378     Фрагмент с неоднозначным синтаксисом — i++)
379     Если ((k >> i) & 1)
380       Записывает в a_.f64[ri++] значение a_.f64[i]
384     Цикл — for ( ; ri < (sizeof(a_.f64) / sizeof(a_.f64[0])) ; ri++)
385       Записывает в a_.f64[ri] значение src_.f64[ri]
388     Возвращает simde__m512d_from_private(a_)
```

<a id="sym-2103533"></a>

## simde_mm512_mask_compressstoreu_pd

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 398 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_compressstoreu_pd(void * base_addr,simde__mmask8 k,simde__m512d a)
```

AST с фрагментами · строки 398–420

```
399 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
400   Вызывает _mm512_mask_compressstoreu_pd(base_addr, k, a)
401   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
402     Объявляет — simde__mmask8 store_mask = _pext_u32(-1, k);
403     Вызывает _mm512_mask_storeu_pd(base_addr, store_mask, _mm512_maskz_compress_pd(k, a))
404     Ветка препроцессора — #else
405       Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
407       Объявляет — size_t ri = 0;
409       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
410       Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
410       Фрагмент с неоднозначным синтаксисом — i++)
411       Если ((k >> i) & 1)
412         Записывает в a_.f64[ri++] значение a_.f64[i]
416       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.f64[0]))
418       Завершает вызов без значения
```

<a id="sym-2103534"></a>

## simde_mm512_maskz_compress_pd

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 428 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_compress_pd(simde__mmask8 k,simde__m512d a)
```

AST с фрагментами · строки 428–449

```
429 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
430   Возвращает _mm512_maskz_compress_pd(k, a)
431   Ветка препроцессора — #else
432     Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
434     Объявляет — size_t ri = 0;
436     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
437     Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
437     Фрагмент с неоднозначным синтаксисом — i++)
438     Если ((k >> i) & 1)
439       Записывает в a_.f64[ri++] значение a_.f64[i]
443     Цикл — for ( ; ri < (sizeof(a_.f64) / sizeof(a_.f64[0])); ri++)
444       Записывает в a_.f64[ri] значение SIMDE_FLOAT64_C(0.0)
447     Возвращает simde__m512d_from_private(a_)
```

<a id="sym-2103535"></a>

## simde_mm512_mask_compress_ps

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 457 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_compress_ps(simde__m512 src,simde__mmask16 k,simde__m512 a)
```

AST с фрагментами · строки 457–479

```
458 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
459   Возвращает _mm512_mask_compress_ps(src, k, a)
460   Ветка препроцессора — #else
461     Объявляет — simde__m512_private a_ = simde__m512_to_private(a), src_ = simde__m512_to_private(src);
464     Объявляет — size_t ri = 0;
466     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
467     Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
467     Фрагмент с неоднозначным синтаксисом — i++)
468     Если ((k >> i) & 1)
469       Записывает в a_.f32[ri++] значение a_.f32[i]
473     Цикл — for ( ; ri < (sizeof(a_.f32) / sizeof(a_.f32[0])) ; ri++)
474       Записывает в a_.f32[ri] значение src_.f32[ri]
477     Возвращает simde__m512_from_private(a_)
```

<a id="sym-2103536"></a>

## simde_mm512_mask_compressstoreu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 487 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_compressstoreu_ps(void * base_addr,simde__mmask16 k,simde__m512 a)
```

AST с фрагментами · строки 487–509

```
488 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
489   Вызывает _mm512_mask_compressstoreu_ps(base_addr, k, a)
490   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
491     Объявляет — simde__mmask16 store_mask = _pext_u32(-1, k);
492     Вызывает _mm512_mask_storeu_ps(base_addr, store_mask, _mm512_maskz_compress_ps(k, a))
493     Ветка препроцессора — #else
494       Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
496       Объявляет — size_t ri = 0;
498       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
499       Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
499       Фрагмент с неоднозначным синтаксисом — i++)
500       Если ((k >> i) & 1)
501         Записывает в a_.f32[ri++] значение a_.f32[i]
505       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.f32[0]))
507       Завершает вызов без значения
```

<a id="sym-2103537"></a>

## simde_mm512_maskz_compress_ps

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 517 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_compress_ps(simde__mmask16 k,simde__m512 a)
```

AST с фрагментами · строки 517–538

```
518 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
519   Возвращает _mm512_maskz_compress_ps(k, a)
520   Ветка препроцессора — #else
521     Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
523     Объявляет — size_t ri = 0;
525     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
526     Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
526     Фрагмент с неоднозначным синтаксисом — i++)
527     Если ((k >> i) & 1)
528       Записывает в a_.f32[ri++] значение a_.f32[i]
532     Цикл — for ( ; ri < (sizeof(a_.f32) / sizeof(a_.f32[0])); ri++)
533       Записывает в a_.f32[ri] значение SIMDE_FLOAT32_C(0.0)
536     Возвращает simde__m512_from_private(a_)
```

<a id="sym-2103538"></a>

## simde_mm512_mask_compress_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 546 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_compress_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 546–568

```
547 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
548   Возвращает _mm512_mask_compress_epi32(src, k, a)
549   Ветка препроцессора — #else
550     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), src_ = simde__m512i_to_private(src);
553     Объявляет — size_t ri = 0;
555     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
556     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
556     Фрагмент с неоднозначным синтаксисом — i++)
557     Если ((k >> i) & 1)
558       Записывает в a_.i32[ri++] значение a_.i32[i]
562     Цикл — for ( ; ri < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; ri++)
563       Записывает в a_.i32[ri] значение src_.i32[ri]
566     Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103539"></a>

## simde_mm512_mask_compressstoreu_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 576 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_compressstoreu_epi16(void * base_addr,simde__mmask32 k,simde__m512i a)
```

AST с фрагментами · строки 576–598

```
577 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI2_NATIVE) && !defined(__znver4__)
578   Вызывает _mm512_mask_compressstoreu_epi16(base_addr, k, a)
579   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VBMI2_NATIVE) && defined(__znver4__)
580     Объявляет — simde__mmask32 store_mask = _pext_u32(-1, k);
581     Вызывает _mm512_mask_storeu_epi16(base_addr, store_mask, _mm512_maskz_compress_epi16(k, a))
582     Ветка препроцессора — #else
583       Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
585       Объявляет — size_t ri = 0;
587       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
588       Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
588       Фрагмент с неоднозначным синтаксисом — i++)
589       Если ((k >> i) & 1)
590         Записывает в a_.i16[ri++] значение a_.i16[i]
594       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.i16[0]))
596       Завершает вызов без значения
```

<a id="sym-2103540"></a>

## simde_mm512_mask_compressstoreu_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 606 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_compressstoreu_epi32(void * base_addr,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 606–628

```
607 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
608   Вызывает _mm512_mask_compressstoreu_epi32(base_addr, k, a)
609   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
610     Объявляет — simde__mmask16 store_mask = _pext_u32(-1, k);
611     Вызывает _mm512_mask_storeu_epi32(base_addr, store_mask, _mm512_maskz_compress_epi32(k, a))
612     Ветка препроцессора — #else
613       Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
615       Объявляет — size_t ri = 0;
617       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
618       Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
618       Фрагмент с неоднозначным синтаксисом — i++)
619       Если ((k >> i) & 1)
620         Записывает в a_.i32[ri++] значение a_.i32[i]
624       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.i32[0]))
626       Завершает вызов без значения
```

<a id="sym-2103541"></a>

## simde_mm512_maskz_compress_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 636 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_compress_epi32(simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 636–657

```
637 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
638   Возвращает _mm512_maskz_compress_epi32(k, a)
639   Ветка препроцессора — #else
640     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
642     Объявляет — size_t ri = 0;
644     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
645     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
645     Фрагмент с неоднозначным синтаксисом — i++)
646     Если ((k >> i) & 1)
647       Записывает в a_.i32[ri++] значение a_.i32[i]
651     Цикл — for ( ; ri < (sizeof(a_.i32) / sizeof(a_.i32[0])); ri++)
652       Записывает в a_.f32[ri] значение INT32_C(0)
655     Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103542"></a>

## simde_mm512_mask_compress_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 665 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_compress_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 665–687

```
666 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
667   Возвращает _mm512_mask_compress_epi64(src, k, a)
668   Ветка препроцессора — #else
669     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), src_ = simde__m512i_to_private(src);
672     Объявляет — size_t ri = 0;
674     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
675     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
675     Фрагмент с неоднозначным синтаксисом — i++)
676     Если ((k >> i) & 1)
677       Записывает в a_.i64[ri++] значение a_.i64[i]
681     Цикл — for ( ; ri < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; ri++)
682       Записывает в a_.i64[ri] значение src_.i64[ri]
685     Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103543"></a>

## simde_mm512_mask_compressstoreu_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 695 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_compressstoreu_epi64(void * base_addr,simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 695–717

```
696 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && !defined(__znver4__)
697   Вызывает _mm512_mask_compressstoreu_epi64(base_addr, k, a)
698   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE) && defined(__znver4__)
699     Объявляет — simde__mmask8 store_mask = _pext_u32(-1, k);
700     Вызывает _mm512_mask_storeu_epi64(base_addr, store_mask, _mm512_maskz_compress_epi64(k, a))
701     Ветка препроцессора — #else
702       Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
704       Объявляет — size_t ri = 0;
706       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
707       Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
707       Фрагмент с неоднозначным синтаксисом — i++)
708       Если ((k >> i) & 1)
709         Записывает в a_.i64[ri++] значение a_.i64[i]
713       Вызывает simde_memcpy(base_addr, &a_, ri * sizeof(a_.i64[0]))
715       Завершает вызов без значения
```

<a id="sym-2103544"></a>

## simde_mm512_maskz_compress_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/compress.h, строка 725 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_compress_epi64(simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 725–746

```
726 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
727   Возвращает _mm512_maskz_compress_epi64(k, a)
728   Ветка препроцессора — #else
729     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
731     Объявляет — size_t ri = 0;
733     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
734     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
734     Фрагмент с неоднозначным синтаксисом — i++)
735     Если ((k >> i) & 1)
736       Записывает в a_.i64[ri++] значение a_.i64[i]
740     Цикл — for ( ; ri < (sizeof(a_.i64) / sizeof(a_.i64[0])); ri++)
741       Записывает в a_.i64[ri] значение INT64_C(0)
744     Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103545"></a>

## simde_mm_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 16 · function

```
simde_mm_conflict_epi32(simde__m128i a)
```

AST · строки 16–35

```
17 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
18   Возвращает _mm_conflict_epi32(a)
19   Ветка препроцессора — #else
20     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128()), a_ = simde__m128i_to_private(a);
24     Цикл — for (size_t i = 1 ; i < (sizeof(r_.i32) / sizeof(r_.i32[0])) ; i++)
25       Записывает в r_.i32[i] значение simde_mm_movemask_ps( simde_mm_castsi128_ps( simde_mm_cmpeq_epi32(simde_mm_set1_epi32(a_.i32[i]), a) ) ) & ((1 << i) - 1)
33     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103546"></a>

## simde_mm_mask_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 43 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_conflict_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 43–49

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
45   Возвращает _mm_mask_conflict_epi32(src, k, a)
46   Ветка препроцессора — #else
47     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_conflict_epi32(a))
```

<a id="sym-2103547"></a>

## simde_mm_maskz_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_conflict_epi32(simde__mmask8 k,simde__m128i a)
```

AST · строки 57–63

```
58 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
59   Возвращает _mm_maskz_conflict_epi32(k, a)
60   Ветка препроцессора — #else
61     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_conflict_epi32(a))
```

<a id="sym-2103548"></a>

## simde_mm256_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_conflict_epi32(simde__m256i a)
```

AST · строки 71–90

```
72 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
73   Возвращает _mm256_conflict_epi32(a)
74   Ветка препроцессора — #else
75     Объявляет — simde__m256i_private r_ = simde__m256i_to_private(simde_mm256_setzero_si256()), a_ = simde__m256i_to_private(a);
79     Цикл — for (size_t i = 1 ; i < (sizeof(r_.i32) / sizeof(r_.i32[0])) ; i++)
80       Записывает в r_.i32[i] значение simde_mm256_movemask_ps( simde_mm256_castsi256_ps( simde_mm256_cmpeq_epi32(simde_mm256_set1_epi32(a_.i32[i]), a) ) ) & ((1 << i) - 1)
88     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103549"></a>

## simde_mm256_mask_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_conflict_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
100   Возвращает _mm256_mask_conflict_epi32(src, k, a)
101   Ветка препроцессора — #else
102     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_conflict_epi32(a))
```

<a id="sym-2103550"></a>

## simde_mm256_maskz_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_conflict_epi32(simde__mmask8 k,simde__m256i a)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
114   Возвращает _mm256_maskz_conflict_epi32(k, a)
115   Ветка препроцессора — #else
116     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_conflict_epi32(a))
```

<a id="sym-2103551"></a>

## simde_mm512_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_conflict_epi32(simde__m512i a)
```

AST с фрагментами · строки 126–144

```
127 Ветка препроцессора — #if defined(SIMDE_X86_AVX512CD_NATIVE)
128   Возвращает _mm512_conflict_epi32(a)
129   Ветка препроцессора — #else
130     Объявляет — simde__m512i_private r_ = simde__m512i_to_private(simde_mm512_setzero_si512()), a_ = simde__m512i_to_private(a);
134     Цикл — for (size_t i = 1 ; i < (sizeof(r_.i32) / sizeof(r_.i32[0])) ; i++)
135       Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST( int32_t, simde_mm512_cmpeq_epi32_mask(simde_mm512_set1_epi32(a_.i32[i]), a) ) & ((1 << i) - 1)
142     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103552"></a>

## simde_mm512_mask_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_conflict_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a)
```

AST · строки 152–158

```
153 Ветка препроцессора — #if defined(SIMDE_X86_AVX512CD_NATIVE)
154   Возвращает _mm512_mask_conflict_epi32(src, k, a)
155   Ветка препроцессора — #else
156     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_conflict_epi32(a))
```

<a id="sym-2103553"></a>

## simde_mm512_maskz_conflict_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 166 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_conflict_epi32(simde__mmask16 k,simde__m512i a)
```

AST · строки 166–172

```
167 Ветка препроцессора — #if defined(SIMDE_X86_AVX512CD_NATIVE)
168   Возвращает _mm512_maskz_conflict_epi32(k, a)
169   Ветка препроцессора — #else
170     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_conflict_epi32(a))
```

<a id="sym-2103554"></a>

## simde_mm_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 180 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_conflict_epi64(simde__m128i a)
```

AST с фрагментами · строки 180–202

```
181 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
182   Возвращает _mm_conflict_epi64(a)
183   Ветка препроцессора — #else
184     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128()), a_ = simde__m128i_to_private(a);
188     Цикл — for (size_t i = 1 ; i < (sizeof(r_.i64) / sizeof(r_.i64[0])) ; i++)
189       Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST( int64_t, simde_mm_movemask_pd( simde_mm_castsi128_pd( simde_mm_cmpeq_epi64(simde_mm_set1_epi64x(a_.i64[i]), a) ) ) ) & ((1 << i) - 1)
200     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103555"></a>

## simde_mm_mask_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_conflict_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 210–216

```
211 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
212   Возвращает _mm_mask_conflict_epi64(src, k, a)
213   Ветка препроцессора — #else
214     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_conflict_epi64(a))
```

<a id="sym-2103556"></a>

## simde_mm_maskz_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_conflict_epi64(simde__mmask8 k,simde__m128i a)
```

AST · строки 224–230

```
225 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
226   Возвращает _mm_maskz_conflict_epi64(k, a)
227   Ветка препроцессора — #else
228     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_conflict_epi64(a))
```

<a id="sym-2103557"></a>

## simde_mm256_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 238 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_conflict_epi64(simde__m256i a)
```

AST с фрагментами · строки 238–260

```
239 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
240   Возвращает _mm256_conflict_epi64(a)
241   Ветка препроцессора — #else
242     Объявляет — simde__m256i_private r_ = simde__m256i_to_private(simde_mm256_setzero_si256()), a_ = simde__m256i_to_private(a);
246     Цикл — for (size_t i = 1 ; i < (sizeof(r_.i64) / sizeof(r_.i64[0])) ; i++)
247       Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST( int64_t, simde_mm256_movemask_pd( simde_mm256_castsi256_pd( simde_mm256_cmpeq_epi64(simde_mm256_set1_epi64x(a_.i64[i]), a) ) ) ) & ((1 << i) - 1)
258     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103558"></a>

## simde_mm256_mask_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 268 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_conflict_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST · строки 268–274

```
269 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
270   Возвращает _mm256_mask_conflict_epi64(src, k, a)
271   Ветка препроцессора — #else
272     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_conflict_epi64(a))
```

<a id="sym-2103559"></a>

## simde_mm256_maskz_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_conflict_epi64(simde__mmask8 k,simde__m256i a)
```

AST · строки 282–288

```
283 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
284   Возвращает _mm256_maskz_conflict_epi64(k, a)
285   Ветка препроцессора — #else
286     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_conflict_epi64(a))
```

<a id="sym-2103560"></a>

## simde_mm512_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_conflict_epi64(simde__m512i a)
```

AST с фрагментами · строки 296–314

```
297 Ветка препроцессора — #if defined(SIMDE_X86_AVX512CD_NATIVE)
298   Возвращает _mm512_conflict_epi64(a)
299   Ветка препроцессора — #else
300     Объявляет — simde__m512i_private r_ = simde__m512i_to_private(simde_mm512_setzero_si512()), a_ = simde__m512i_to_private(a);
304     Цикл — for (size_t i = 1 ; i < (sizeof(r_.i64) / sizeof(r_.i64[0])) ; i++)
305       Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST( int64_t, simde_mm512_cmpeq_epi64_mask(simde_mm512_set1_epi64(a_.i64[i]), a) ) & ((1 << i) - 1)
312     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103561"></a>

## simde_mm512_mask_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 322 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_conflict_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a)
```

AST · строки 322–328

```
323 Ветка препроцессора — #if defined(SIMDE_X86_AVX512CD_NATIVE)
324   Возвращает _mm512_mask_conflict_epi64(src, k, a)
325   Ветка препроцессора — #else
326     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_conflict_epi64(a))
```

<a id="sym-2103562"></a>

## simde_mm512_maskz_conflict_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/conflict.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_conflict_epi64(simde__mmask8 k,simde__m512i a)
```

AST · строки 336–342

```
337 Ветка препроцессора — #if defined(SIMDE_X86_AVX512CD_NATIVE)
338   Возвращает _mm512_maskz_conflict_epi64(k, a)
339   Ветка препроцессора — #else
340     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_conflict_epi64(a))
```

<a id="sym-2103563"></a>

## simde_x_mm512_copysign_ps

Source/ThirdParty/simde/include/simde/x86/avx512/copysign.h, строка 43 · function

```
simde_x_mm512_copysign_ps(simde__m512 dest,simde__m512 src)
```

AST с фрагментами · строки 43–60

```
44 Объявляет — simde__m512_private r_, dest_ = simde__m512_to_private(dest), src_ = simde__m512_to_private(src);
49 Ветка препроцессора — #if defined(simde_math_copysignf)
50   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
51   Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
51   Фрагмент с неоднозначным синтаксисом — i++)
52   Записывает в r_.f32[i] значение simde_math_copysignf(dest_.f32[i], src_.f32[i])
54   Ветка препроцессора — #else
55     Объявляет — simde__m512 sgnbit = simde_mm512_xor_ps(simde_mm512_set1_ps(SIMDE_FLOAT32_C(0.0)), simde_mm512_set1_ps(-SIMDE_FLOAT32_C(0.0)));
56     Возвращает simde_mm512_xor_ps(simde_mm512_and_ps(sgnbit, src), simde_mm512_andnot_ps(sgnbit, dest))
59 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103564"></a>

## simde_x_mm512_copysign_pd

Source/ThirdParty/simde/include/simde/x86/avx512/copysign.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_x_mm512_copysign_pd(simde__m512d dest,simde__m512d src)
```

AST с фрагментами · строки 64–81

```
65 Объявляет — simde__m512d_private r_, dest_ = simde__m512d_to_private(dest), src_ = simde__m512d_to_private(src);
70 Ветка препроцессора — #if defined(simde_math_copysign)
71   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
72   Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
72   Фрагмент с неоднозначным синтаксисом — i++)
73   Записывает в r_.f64[i] значение simde_math_copysign(dest_.f64[i], src_.f64[i])
75   Ветка препроцессора — #else
76     Объявляет — simde__m512d sgnbit = simde_mm512_xor_pd(simde_mm512_set1_pd(SIMDE_FLOAT64_C(0.0)), simde_mm512_set1_pd(-SIMDE_FLOAT64_C(0.0)));
77     Возвращает simde_mm512_xor_pd(simde_mm512_and_pd(sgnbit, src), simde_mm512_andnot_pd(sgnbit, dest))
80 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103565"></a>

## simde_mm_cvtepi64_pd

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 43 · function

```
simde_mm_cvtepi64_pd(simde__m128i a)
```

AST с фрагментами · строки 43–79

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
45   Возвращает _mm_cvtepi64_pd(a)
46   Ветка препроцессора — #else
47     Объявляет — simde__m128d_private r_;
48     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
50     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
52       Объявляет — __m128i xH = _mm_srai_epi32(a_.n, 16);
53       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
54         Записывает в xH значение _mm_blend_epi16(xH, _mm_setzero_si128(), 0x33)
55         Ветка препроцессора — #else
56           Записывает в xH значение _mm_and_si128(xH, _mm_set_epi16(~INT16_C(0), ~INT16_C(0), INT16_C(0), INT16_C(0), ~INT16_C(0), ~INT16_C(0), INT16_C(0), INT16_C(0)))
58       Записывает в xH значение _mm_add_epi64(xH, _mm_castpd_si128(_mm_set1_pd(442721857769029238784.0)))
59       Объявляет — const __m128i e = _mm_castpd_si128(_mm_set1_pd(0x0010000000000000));
60       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
61         Объявляет — __m128i xL = _mm_blend_epi16(a_.n, e, 0x88);
62         Ветка препроцессора — #else
63           Объявляет — __m128i m = _mm_set_epi16(INT16_C(0), ~INT16_C(0), ~INT16_C(0), ~INT16_C(0), INT16_C(0), ~INT16_C(0), ~INT16_C(0), ~INT16_C(0));
64           Объявляет — __m128i xL = _mm_or_si128(_mm_and_si128(m, a_.n), _mm_andnot_si128(m, e));
66       Объявляет — __m128d f = _mm_sub_pd(_mm_castsi128_pd(xH), _mm_set1_pd(442726361368656609280.0));
67       Возвращает _mm_add_pd(f, _mm_castsi128_pd(xL))
68       Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_)
69         Вызывает SIMDE_CONVERT_VECTOR_(r_.f64, a_.i64)
70         Ветка препроцессора — #else
71           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
72           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
72           Фрагмент с неоднозначным синтаксисом — i++)
73           Записывает в r_.f64[i] значение HEDLEY_STATIC_CAST(simde_float64, a_.i64[i])
77     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2103566"></a>

## simde_mm_mask_cvtepi64_pd

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_cvtepi64_pd(simde__m128d src,simde__mmask8 k,simde__m128i a)
```

AST · строки 87–93

```
88 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
89   Возвращает _mm_mask_cvtepi64_pd(src, k, a)
90   Ветка препроцессора — #else
91     Возвращает simde_mm_mask_mov_pd(src, k, simde_mm_cvtepi64_pd(a))
```

<a id="sym-2103567"></a>

## simde_mm_maskz_cvtepi64_pd

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_cvtepi64_pd(simde__mmask8 k,simde__m128i a)
```

AST · строки 101–107

```
102 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
103   Возвращает _mm_maskz_cvtepi64_pd(k, a)
104   Ветка препроцессора — #else
105     Возвращает simde_mm_maskz_mov_pd(k, simde_mm_cvtepi64_pd(a))
```

<a id="sym-2103568"></a>

## simde_mm512_cvtepi16_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_cvtepi16_epi32(simde__m256i a)
```

AST с фрагментами · строки 115–133

```
116 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
117   Возвращает _mm512_cvtepi16_epi32(a)
118   Ветка препроцессора — #else
119     Объявляет — simde__m512i_private r_;
120     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
122     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
123       Вызывает SIMDE_CONVERT_VECTOR_(r_.i32, a_.i16)
124       Ветка препроцессора — #else
125         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
126         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
126         Фрагмент с неоднозначным синтаксисом — i++)
127         Записывает в r_.i32[i] значение a_.i16[i]
131     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103569"></a>

## simde_mm512_cvtepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_cvtepi16_epi8(simde__m512i a)
```

AST с фрагментами · строки 142–160

```
143 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
144   Возвращает _mm512_cvtepi16_epi8(a)
145   Ветка препроцессора — #else
146     Объявляет — simde__m256i_private r_;
147     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
149     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
150       Вызывает SIMDE_CONVERT_VECTOR_(r_.i8, a_.i16)
151       Ветка препроцессора — #else
152         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
153         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
153         Фрагмент с неоднозначным синтаксисом — i++)
154         Записывает в r_.i8[i] значение HEDLEY_STATIC_CAST(int8_t, a_.i16[i])
158     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103570"></a>

## simde_mm512_mask_cvtepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_mask_cvtepi16_epi8(simde__m256i src,simde__mmask32 k,simde__m512i a)
```

AST · строки 168–174

```
169 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
170   Возвращает _mm512_mask_cvtepi16_epi8(src, k, a)
171   Ветка препроцессора — #else
172     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm512_cvtepi16_epi8(a))
```

<a id="sym-2103571"></a>

## simde_mm512_maskz_cvtepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_maskz_cvtepi16_epi8(simde__mmask32 k,simde__m512i a)
```

AST · строки 182–188

```
183 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
184   Возвращает _mm512_maskz_cvtepi16_epi8(k, a)
185   Ветка препроцессора — #else
186     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm512_cvtepi16_epi8(a))
```

<a id="sym-2103572"></a>

## simde_mm512_cvtepi8_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_cvtepi8_epi16(simde__m256i a)
```

AST с фрагментами · строки 196–217

```
197 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
198   Возвращает _mm512_cvtepi8_epi16(a)
199   Ветка препроцессора — #else
200     Объявляет — simde__m512i_private r_;
201     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
203     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
204       Записывает в r_.m256i[0] значение _mm256_cvtepi8_epi16(a_.m128i[0])
205       Записывает в r_.m256i[1] значение _mm256_cvtepi8_epi16(a_.m128i[1])
206       Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_)
207         Вызывает SIMDE_CONVERT_VECTOR_(r_.i16, a_.i8)
208         Ветка препроцессора — #else
209           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
210           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
210           Фрагмент с неоднозначным синтаксисом — i++)
211           Записывает в r_.i16[i] значение a_.i8[i]
215     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103573"></a>

## simde_mm512_cvtepi32_ps

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 225 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_cvtepi32_ps(simde__m512i a)
```

AST с фрагментами · строки 225–246

```
226 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
227   Возвращает _mm512_cvtepi32_ps(a)
228   Ветка препроцессора — #else
229     Объявляет — simde__m512_private r_;
230     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
232     Ветка препроцессора — #if defined(SIMDE_X86_AVX_NATIVE)
233       Записывает в r_.m256[0] значение _mm256_cvtepi32_ps(a_.m256i[0])
234       Записывает в r_.m256[1] значение _mm256_cvtepi32_ps(a_.m256i[1])
235       Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_)
236         Вызывает SIMDE_CONVERT_VECTOR_(r_.f32, a_.i32)
237         Ветка препроцессора — #else
238           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
239           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
239           Фрагмент с неоднозначным синтаксисом — i++)
240           Записывает в r_.f32[i] значение HEDLEY_STATIC_CAST(simde_float32, a_.i32[i])
244     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103574"></a>

## simde_mm512_cvtepi64_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 254 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_cvtepi64_epi32(simde__m512i a)
```

AST с фрагментами · строки 254–272

```
255 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
256   Возвращает _mm512_cvtepi64_epi32(a)
257   Ветка препроцессора — #else
258     Объявляет — simde__m256i_private r_;
259     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
261     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
262       Вызывает SIMDE_CONVERT_VECTOR_(r_.i32, a_.i64)
263       Ветка препроцессора — #else
264         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
265         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
265         Фрагмент с неоднозначным синтаксисом — i++)
266         Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i64[i])
270     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103575"></a>

## simde_mm512_cvtepu16_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_cvtepu16_epi32(simde__m256i a)
```

AST с фрагментами · строки 280–298

```
281 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
282   Возвращает _mm512_cvtepu16_epi32(a)
283   Ветка препроцессора — #else
284     Объявляет — simde__m512i_private r_;
285     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
287     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
288       Вызывает SIMDE_CONVERT_VECTOR_(r_.i32, a_.u16)
289       Ветка препроцессора — #else
290         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
291         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
291         Фрагмент с неоднозначным синтаксисом — i++)
292         Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.u16[i])
296     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103576"></a>

## simde_mm512_cvtepu32_ps

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 306 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_cvtepu32_ps(simde__m512i a)
```

AST с фрагментами · строки 306–334

```
307 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
308   Возвращает _mm512_cvtepu32_ps(a)
309   Ветка препроцессора — #else
310     Объявляет — simde__m512_private r_;
311     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
313     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
314       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128) / sizeof(r_.m128[0])) ; i++)
316         Объявляет — const __m128 tmp = _mm_cvtepi32_ps(_mm_srli_epi32(a_.m128i[i], 1));
317         Записывает в r_.m128[i] значение _mm_add_ps( _mm_add_ps(tmp, tmp), _mm_cvtepi32_ps(_mm_and_si128(a_.m128i[i], _mm_set1_epi32(1))) )
323       Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_)
324         Вызывает SIMDE_CONVERT_VECTOR_(r_.f32, a_.u32)
325         Ветка препроцессора — #else
326           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
327           Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
327           Фрагмент с неоднозначным синтаксисом — i++)
328           Записывает в r_.f32[i] значение HEDLEY_STATIC_CAST(float, a_.u32[i])
332     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103577"></a>

## simde_mm512_cvtph_ps

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 342 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_cvtph_ps(simde__m256i a)
```

AST с фрагментами · строки 342–365

```
343 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
344   Возвращает _mm512_cvtph_ps(a)
346 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
347 Объявляет — simde__m512_private r_;
349 Ветка препроцессора — #if defined(SIMDE_X86_F16C_NATIVE)
350   Записывает в r_.m256[0] значение _mm256_cvtph_ps(a_.m128i[0])
351   Записывает в r_.m256[1] значение _mm256_cvtph_ps(a_.m128i[1])
352   Ветка препроцессора — #elif defined(SIMDE_FLOAT16_VECTOR)
353     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
354     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
354     Фрагмент с неоднозначным синтаксисом — i++)
355     Записывает в r_.f32[i] значение simde_float16_to_float32(a_.f16[i])
357     Ветка препроцессора — #else
358       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
359       Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
359       Фрагмент с неоднозначным синтаксисом — i++)
360       Записывает в r_.f32[i] значение simde_float16_to_float32(simde_uint16_as_float16(a_.u16[i]))
364 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103578"></a>

## simde_mm512_cvtps_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvt.h, строка 373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_cvtps_epi32(simde__m512 a)
```

AST с фрагментами · строки 373–393

```
374 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
375   Возвращает _mm512_cvtps_epi32(a)
377 Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
378 Объявляет — simde__m512i_private r_;
380 Ветка препроцессора — #if defined(SIMDE_X86_AVX_NATIVE)
381   Записывает в r_.m256i[0] значение _mm256_cvtps_epi32(a_.m256[0])
382   Записывает в r_.m256i[1] значение _mm256_cvtps_epi32(a_.m256[1])
383   Ветка препроцессора — #elif defined(simde_math_nearbyintf)
384     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
385     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
385     Фрагмент с неоднозначным синтаксисом — i++)
386     Записывает в r_.i32[i] значение SIMDE_CONVERT_FTOI(int32_t, simde_math_nearbyintf(a_.f32[i]))
388     Ветка препроцессора — #else
389       Вызывает HEDLEY_UNREACHABLE()
392 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103579"></a>

## simde_mm_cvtsepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 43 · function

```
simde_mm_cvtsepi16_epi8(simde__m128i a)
```

AST с фрагментами · строки 43–62

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
45   Возвращает _mm_cvtsepi16_epi8(a)
46   Ветка препроцессора — #else
47     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
48     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
50     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
51     Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]))
51     Фрагмент с неоднозначным синтаксисом — i++)
52     Записывает в r_.i8[i] значение (a_.i16[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i16[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i16[i]))
60     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103580"></a>

## simde_mm256_cvtsepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm256_cvtsepi16_epi8(simde__m256i a)
```

AST с фрагментами · строки 70–89

```
71 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
72   Возвращает _mm256_cvtsepi16_epi8(a)
73   Ветка препроцессора — #else
74     Объявляет — simde__m128i_private r_;
75     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
77     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
78     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
78     Фрагмент с неоднозначным синтаксисом — i++)
79     Записывает в r_.i8[i] значение (a_.i16[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i16[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i16[i]))
87     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103581"></a>

## simde_mm_cvtsepi32_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_cvtsepi32_epi8(simde__m128i a)
```

AST с фрагментами · строки 97–116

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
99   Возвращает _mm_cvtsepi32_epi8(a)
100   Ветка препроцессора — #else
101     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
102     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
104     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
105     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
105     Фрагмент с неоднозначным синтаксисом — i++)
106     Записывает в r_.i8[i] значение (a_.i32[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i32[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i32[i]))
114     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103582"></a>

## simde_mm256_cvtsepi32_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm256_cvtsepi32_epi8(simde__m256i a)
```

AST с фрагментами · строки 124–143

```
125 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
126   Возвращает _mm256_cvtsepi32_epi8(a)
127   Ветка препроцессора — #else
128     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
129     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
131     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
132     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
132     Фрагмент с неоднозначным синтаксисом — i++)
133     Записывает в r_.i8[i] значение (a_.i32[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i32[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i32[i]))
141     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103583"></a>

## simde_mm_cvtsepi32_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_cvtsepi32_epi16(simde__m128i a)
```

AST с фрагментами · строки 151–170

```
152 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
153   Возвращает _mm_cvtsepi32_epi16(a)
154   Ветка препроцессора — #else
155     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
156     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
158     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
159     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
159     Фрагмент с неоднозначным синтаксисом — i++)
160     Записывает в r_.i16[i] значение (a_.i32[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i32[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i32[i]))
168     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103584"></a>

## simde_mm256_cvtsepi32_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 178 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm256_cvtsepi32_epi16(simde__m256i a)
```

AST с фрагментами · строки 178–197

```
179 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
180   Возвращает _mm256_cvtsepi32_epi16(a)
181   Ветка препроцессора — #else
182     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
183     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
185     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
186     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
186     Фрагмент с неоднозначным синтаксисом — i++)
187     Записывает в r_.i16[i] значение (a_.i32[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i32[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i32[i]))
195     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103585"></a>

## simde_mm_cvtsepi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 205 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_cvtsepi64_epi8(simde__m128i a)
```

AST с фрагментами · строки 205–224

```
206 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
207   Возвращает _mm_cvtsepi64_epi8(a)
208   Ветка препроцессора — #else
209     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
210     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
212     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
213     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
213     Фрагмент с неоднозначным синтаксисом — i++)
214     Записывает в r_.i8[i] значение (a_.i64[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i64[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i64[i]))
222     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103586"></a>

## simde_mm256_cvtsepi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm256_cvtsepi64_epi8(simde__m256i a)
```

AST с фрагментами · строки 232–251

```
233 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
234   Возвращает _mm256_cvtsepi64_epi8(a)
235   Ветка препроцессора — #else
236     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
237     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
239     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
240     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
240     Фрагмент с неоднозначным синтаксисом — i++)
241     Записывает в r_.i8[i] значение (a_.i64[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i64[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i64[i]))
249     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103587"></a>

## simde_mm512_cvtsepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_cvtsepi16_epi8(simde__m512i a)
```

AST с фрагментами · строки 259–278

```
260 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
261   Возвращает _mm512_cvtsepi16_epi8(a)
262   Ветка препроцессора — #else
263     Объявляет — simde__m256i_private r_;
264     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
266     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
267     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
267     Фрагмент с неоднозначным синтаксисом — i++)
268     Записывает в r_.i8[i] значение (a_.i16[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i16[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i16[i]))
276     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103588"></a>

## simde_mm512_mask_cvtsepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 286 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_mask_cvtsepi16_epi8(simde__m256i src,simde__mmask32 k,simde__m512i a)
```

AST · строки 286–292

```
287 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
288   Возвращает _mm512_mask_cvtsepi16_epi8(src, k, a)
289   Ветка препроцессора — #else
290     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm512_cvtsepi16_epi8(a))
```

<a id="sym-2103589"></a>

## simde_mm512_maskz_cvtsepi16_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 300 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_maskz_cvtsepi16_epi8(simde__mmask32 k,simde__m512i a)
```

AST · строки 300–306

```
301 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
302   Возвращает _mm512_maskz_cvtsepi16_epi8(k, a)
303   Ветка препроцессора — #else
304     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm512_cvtsepi16_epi8(a))
```

<a id="sym-2103590"></a>

## simde_mm512_cvtsepi32_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 314 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_cvtsepi32_epi8(simde__m512i a)
```

AST с фрагментами · строки 314–333

```
315 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
316   Возвращает _mm512_cvtsepi32_epi8(a)
317   Ветка препроцессора — #else
318     Объявляет — simde__m128i_private r_;
319     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
321     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
322     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
322     Фрагмент с неоднозначным синтаксисом — i++)
323     Записывает в r_.i8[i] значение (a_.i32[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i32[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i32[i]))
331     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103591"></a>

## simde_mm512_mask_cvtsepi32_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 341 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_mask_cvtsepi32_epi8(simde__m128i src,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 341–361

```
342 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
343   Возвращает _mm512_mask_cvtsepi32_epi8(src, k, a)
344   Ветка препроцессора — #else
345     Объявляет — simde__m128i_private r_;
346     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src);
347     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
349     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
350     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
350     Фрагмент с неоднозначным синтаксисом — i++)
351     Записывает в r_.i8[i] значение ((k>>i) &1 ) ? ((a_.i32[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i32[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i32[i]))) : src_.i8[i]
359     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103592"></a>

## simde_mm512_mask_cvtsepi32_storeu_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 369 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_cvtsepi32_storeu_epi8(void * base_addr,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 369–388

```
370 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
371   Вызывает _mm512_mask_cvtsepi32_storeu_epi8(base_addr, k, a)
372   Ветка препроцессора — #else
373     Объявляет — simde__m256i_private r_ = simde__m256i_to_private(simde_mm256_loadu_epi8(base_addr));
374     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
376     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
377     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
377     Фрагмент с неоднозначным синтаксисом — i++)
378     Записывает в r_.i8[i] значение ((k>>i) &1 ) ? ((a_.i32[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i32[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i32[i]))) : r_.i8[i]
386     Вызывает simde_mm256_storeu_epi8(base_addr, simde__m256i_from_private(r_))
```

<a id="sym-2103593"></a>

## simde_mm512_maskz_cvtsepi32_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 397 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_maskz_cvtsepi32_epi8(simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 397–416

```
398 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
399   Возвращает _mm512_maskz_cvtsepi32_epi8(k, a)
400   Ветка препроцессора — #else
401     Объявляет — simde__m128i_private r_;
402     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
404     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
405     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
405     Фрагмент с неоднозначным синтаксисом — i++)
406     Записывает в r_.i8[i] значение ((k>>i) &1 ) ? ((a_.i32[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i32[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i32[i]))) : INT8_C(0)
414     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103594"></a>

## simde_mm512_cvtsepi32_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 424 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_cvtsepi32_epi16(simde__m512i a)
```

AST с фрагментами · строки 424–443

```
425 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
426   Возвращает _mm512_cvtsepi32_epi16(a)
427   Ветка препроцессора — #else
428     Объявляет — simde__m256i_private r_;
429     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
431     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
432     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
432     Фрагмент с неоднозначным синтаксисом — i++)
433     Записывает в r_.i16[i] значение (a_.i32[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i32[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i32[i]))
441     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103595"></a>

## simde_mm512_mask_cvtsepi32_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 451 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_mask_cvtsepi32_epi16(simde__m256i src,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 451–471

```
452 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
453   Возвращает _mm512_mask_cvtsepi32_epi16(src, k, a)
454   Ветка препроцессора — #else
455     Объявляет — simde__m256i_private r_;
456     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src);
457     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
459     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
460     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
460     Фрагмент с неоднозначным синтаксисом — i++)
461     Записывает в r_.i16[i] значение ((k>>i) &1 ) ? ((a_.i32[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i32[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i32[i]))) : src_.i16[i]
469     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103596"></a>

## simde_mm512_mask_cvtsepi32_storeu_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 479 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_cvtsepi32_storeu_epi16(void * base_addr,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 479–499

```
480 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
481   Вызывает _mm512_mask_cvtsepi32_storeu_epi16(base_addr, k, a)
482   Ветка препроцессора — #else
483     Объявляет — simde__m256i_private r_;
484     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(simde_mm256_loadu_epi16(base_addr));
485     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
487     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
488     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
488     Фрагмент с неоднозначным синтаксисом — i++)
489     Записывает в r_.i16[i] значение ((k>>i) &1 ) ? ((a_.i32[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i32[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i32[i]))) : src_.i16[i]
497     Вызывает simde_mm256_storeu_epi16(base_addr, simde__m256i_from_private(r_))
```

<a id="sym-2103597"></a>

## simde_mm512_maskz_cvtsepi32_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 507 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_maskz_cvtsepi32_epi16(simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 507–526

```
508 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
509   Возвращает _mm512_maskz_cvtsepi32_epi16(k, a)
510   Ветка препроцессора — #else
511     Объявляет — simde__m256i_private r_;
512     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
514     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
515     Операция — i < (sizeof(a_.i32) / sizeof(a_.i32[0]))
515     Фрагмент с неоднозначным синтаксисом — i++)
516     Записывает в r_.i16[i] значение ((k>>i) &1 ) ? ((a_.i32[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i32[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i32[i]))) : INT16_C(0)
524     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103598"></a>

## simde_mm512_cvtsepi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 534 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_cvtsepi64_epi8(simde__m512i a)
```

AST с фрагментами · строки 534–553

```
535 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
536   Возвращает _mm512_cvtsepi64_epi8(a)
537   Ветка препроцессора — #else
538     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
539     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
541     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
542     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
542     Фрагмент с неоднозначным синтаксисом — i++)
543     Записывает в r_.i8[i] значение (a_.i64[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i64[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i64[i]))
551     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103599"></a>

## simde_mm512_mask_cvtsepi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 561 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_mask_cvtsepi64_epi8(simde__m128i src,simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 561–581

```
562 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
563   Возвращает _mm512_mask_cvtsepi64_epi8(src, k, a)
564   Ветка препроцессора — #else
565     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
566     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src);
567     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
569     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
570     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
570     Фрагмент с неоднозначным синтаксисом — i++)
571     Записывает в r_.i8[i] значение ((k>>i) &1 ) ? ((a_.i64[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i64[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i64[i]))) : src_.i8[i]
579     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103600"></a>

## simde_mm512_maskz_cvtsepi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 589 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_maskz_cvtsepi64_epi8(simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 589–608

```
590 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
591   Возвращает _mm512_maskz_cvtsepi64_epi8(k, a)
592   Ветка препроцессора — #else
593     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
594     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
596     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
597     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
597     Фрагмент с неоднозначным синтаксисом — i++)
598     Записывает в r_.i8[i] значение ((k>>i) &1 ) ? ((a_.i64[i] < INT8_MIN) ? (INT8_MIN) : ((a_.i64[i] > INT8_MAX) ? (INT8_MAX) : HEDLEY_STATIC_CAST(int8_t, a_.i64[i]))) : INT8_C(0)
606     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103601"></a>

## simde_mm512_cvtsepi64_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 616 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_cvtsepi64_epi16(simde__m512i a)
```

AST с фрагментами · строки 616–635

```
617 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
618   Возвращает _mm512_cvtsepi64_epi16(a)
619   Ветка препроцессора — #else
620     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
621     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
623     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
624     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
624     Фрагмент с неоднозначным синтаксисом — i++)
625     Записывает в r_.i16[i] значение (a_.i64[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i64[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i64[i]))
633     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103602"></a>

## simde_mm512_mask_cvtsepi64_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 643 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_mask_cvtsepi64_epi16(simde__m128i src,simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 643–663

```
644 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
645   Возвращает _mm512_mask_cvtsepi64_epi16(src, k, a)
646   Ветка препроцессора — #else
647     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
648     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src);
649     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
651     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
652     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
652     Фрагмент с неоднозначным синтаксисом — i++)
653     Записывает в r_.i16[i] значение ((k>>i) & 1) ? ((a_.i64[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i64[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i64[i]))) : src_.i16[i]
661     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103603"></a>

## simde_mm512_maskz_cvtsepi64_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 671 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_maskz_cvtsepi64_epi16(simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 671–690

```
672 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
673   Возвращает _mm512_maskz_cvtsepi64_epi16(k, a)
674   Ветка препроцессора — #else
675     Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
676     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
678     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
679     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
679     Фрагмент с неоднозначным синтаксисом — i++)
680     Записывает в r_.i16[i] значение ((k>>i) & 1) ? ((a_.i64[i] < INT16_MIN) ? (INT16_MIN) : ((a_.i64[i] > INT16_MAX) ? (INT16_MAX) : HEDLEY_STATIC_CAST(int16_t, a_.i64[i]))) : INT16_C(0)
688     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103604"></a>

## simde_mm512_cvtsepi64_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 698 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_cvtsepi64_epi32(simde__m512i a)
```

AST с фрагментами · строки 698–717

```
699 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
700   Возвращает _mm512_cvtsepi64_epi32(a)
701   Ветка препроцессора — #else
702     Объявляет — simde__m256i_private r_;
703     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
705     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
706     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
706     Фрагмент с неоднозначным синтаксисом — i++)
707     Записывает в r_.i32[i] значение (a_.i64[i] < INT32_MIN) ? (INT32_MIN) : ((a_.i64[i] > INT32_MAX) ? (INT32_MAX) : HEDLEY_STATIC_CAST(int32_t, a_.i64[i]))
715     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103605"></a>

## simde_mm512_mask_cvtsepi64_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 725 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_mask_cvtsepi64_epi32(simde__m256i src,simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 725–745

```
726 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
727   Возвращает _mm512_mask_cvtsepi64_epi32(src, k, a)
728   Ветка препроцессора — #else
729     Объявляет — simde__m256i_private r_;
730     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src);
731     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
733     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
734     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
734     Фрагмент с неоднозначным синтаксисом — i++)
735     Записывает в r_.i32[i] значение ((k>>i) & 1) ? ((a_.i64[i] < INT32_MIN) ? (INT32_MIN) : ((a_.i64[i] > INT32_MAX) ? (INT32_MAX) : HEDLEY_STATIC_CAST(int32_t, a_.i64[i]))) : src_.i32[i]
743     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103606"></a>

## simde_mm512_maskz_cvtsepi64_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvts.h, строка 753 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_maskz_cvtsepi64_epi32(simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 753–772

```
754 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
755   Возвращает _mm512_maskz_cvtsepi64_epi32(k, a)
756   Ветка препроцессора — #else
757     Объявляет — simde__m256i_private r_;
758     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
760     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
761     Операция — i < (sizeof(a_.i64) / sizeof(a_.i64[0]))
761     Фрагмент с неоднозначным синтаксисом — i++)
762     Записывает в r_.i32[i] значение ((k>>i) & 1) ? ((a_.i64[i] < INT32_MIN) ? (INT32_MIN) : ((a_.i64[i] > INT32_MAX) ? (INT32_MAX) : HEDLEY_STATIC_CAST(int32_t, a_.i64[i]))) : INT32_C(0)
770     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103607"></a>

## simde_mm_cvttpd_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cvtt.h, строка 39 · function

```
simde_mm_cvttpd_epi64(simde__m128d a)
```

AST с фрагментами · строки 39–67

```
40 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
41   Возвращает _mm_cvttpd_epi64(a)
42   Ветка препроцессора — #else
43     Объявляет — simde__m128i_private r_;
44     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a);
46     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_ARCH_AMD64)
47       Записывает в r_.n значение _mm_set_epi64x( _mm_cvttsd_si64(_mm_unpackhi_pd(a_.n, a_.n)), _mm_cvttsd_si64(a_.n) )
52       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
53         Записывает в r_.neon_i64 значение vcvtq_s64_f64(a_.neon_f64)
54         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
55           Записывает в r_.altivec_i64 значение vec_signed(a_.altivec_f64)
56           Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_)
57             Вызывает SIMDE_CONVERT_VECTOR_(r_.i64, a_.f64)
58             Ветка препроцессора — #else
59               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
60               Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
60               Фрагмент с неоднозначным синтаксисом — i++)
61               Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.f64[i])
65     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103608"></a>

## simde_mm_mask_cvttpd_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cvtt.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_cvttpd_epi64(simde__m128i src,simde__mmask8 k,simde__m128d a)
```

AST · строки 75–81

```
76 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
77   Возвращает _mm_mask_cvttpd_epi64(src, k, a)
78   Ветка препроцессора — #else
79     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_cvttpd_epi64(a))
```

<a id="sym-2103609"></a>

## simde_mm_maskz_cvttpd_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/cvtt.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_cvttpd_epi64(simde__mmask8 k,simde__m128d a)
```

AST · строки 89–95

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
91   Возвращает _mm_maskz_cvttpd_epi64(k, a)
92   Ветка препроцессора — #else
93     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_cvttpd_epi64(a))
```

<a id="sym-2103610"></a>

## simde_mm512_cvttps_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/cvtt.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_cvttps_epi32(simde__m512 a)
```

AST с фрагментами · строки 103–121

```
104 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
105   Возвращает _mm512_cvttps_epi32(a)
106   Ветка препроцессора — #else
107     Объявляет — simde__m512i_private r_;
108     Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
110     Ветка препроцессора — #if defined(simde_math_truncf)
111       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
112       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
112       Фрагмент с неоднозначным синтаксисом — i++)
113       Записывает в r_.i32[i] значение SIMDE_CONVERT_FTOI(int32_t, simde_math_truncf(a_.f32[i]))
115       Ветка препроцессора — #else
116         Вызывает HEDLEY_UNREACHABLE()
119     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103611"></a>

## simde_mm512_mask_cvtusepi32_storeu_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/cvtus.h, строка 41 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_cvtusepi32_storeu_epi8(void * base_addr,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 41–58

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Вызывает _mm512_mask_cvtusepi32_storeu_epi8(base_addr, k, a)
44   Ветка препроцессора — #else
45     Объявляет — simde__m256i_private r_ = simde__m256i_to_private(simde_mm256_loadu_epi8(base_addr));
46     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
48     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
49     Операция — i < (sizeof(a_.u32) / sizeof(a_.u32[0]))
49   Фрагмент с неоднозначным синтаксисом — i++) { r_.i8[i] = ((k>>i) &1 ) ? ((a_.u32[i] > UINT8_MAX) ? (HEDLEY_STATIC_CAST(int8_t, UINT8_MAX)) : HEDLEY_STATIC_CAST(int8_t, a_.u32[i])) : r_.i8[i]; } simde_mm256_storeu_epi8(base_addr, simde__m256i_from_private(r_));
```

<a id="sym-2103612"></a>

## simde_mm512_div_ps

Source/ThirdParty/simde/include/simde/x86/avx512/div.h, строка 41 · function

```
simde_mm512_div_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 41–65

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Возвращает _mm512_div_ps(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
50     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
51       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256) / sizeof(r_.m256[0])) ; i++)
52         Записывает в r_.m256[i] значение simde_mm256_div_ps(a_.m256[i], b_.m256[i])
54       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
55         Записывает в r_.f32 значение a_.f32 / b_.f32
56         Ветка препроцессора — #else
57           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
58           Операция — i < (sizeof(r_.m256) / sizeof(r_.m256[0]))
58           Фрагмент с неоднозначным синтаксисом — i++)
59           Записывает в r_.m256[i] значение simde_mm256_div_ps(a_.m256[i], b_.m256[i])
63     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103613"></a>

## simde_mm512_mask_div_ps

Source/ThirdParty/simde/include/simde/x86/avx512/div.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_div_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 73–79

```
74 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
75   Возвращает _mm512_mask_div_ps(src, k, a, b)
76   Ветка препроцессора — #else
77     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_div_ps(a, b))
```

<a id="sym-2103614"></a>

## simde_mm512_maskz_div_ps

Source/ThirdParty/simde/include/simde/x86/avx512/div.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_div_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 87–93

```
88 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
89   Возвращает _mm512_maskz_div_ps(k, a, b)
90   Ветка препроцессора — #else
91     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_div_ps(a, b))
```

<a id="sym-2103615"></a>

## simde_mm512_div_pd

Source/ThirdParty/simde/include/simde/x86/avx512/div.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_div_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 101–125

```
102 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
103   Возвращает _mm512_div_pd(a, b)
104   Ветка препроцессора — #else
105     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
110     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
111       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256d) / sizeof(r_.m256d[0])) ; i++)
112         Записывает в r_.m256d[i] значение simde_mm256_div_pd(a_.m256d[i], b_.m256d[i])
114       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
115         Записывает в r_.f64 значение a_.f64 / b_.f64
116         Ветка препроцессора — #else
117           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
118           Операция — i < (sizeof(r_.m256d) / sizeof(r_.m256d[0]))
118           Фрагмент с неоднозначным синтаксисом — i++)
119           Записывает в r_.m256d[i] значение simde_mm256_div_pd(a_.m256d[i], b_.m256d[i])
123     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103616"></a>

## simde_mm512_mask_div_pd

Source/ThirdParty/simde/include/simde/x86/avx512/div.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_div_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 133–139

```
134 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
135   Возвращает _mm512_mask_div_pd(src, k, a, b)
136   Ветка препроцессора — #else
137     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_div_pd(a, b))
```

<a id="sym-2103617"></a>

## simde_mm512_maskz_div_pd

Source/ThirdParty/simde/include/simde/x86/avx512/div.h, строка 147 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_div_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 147–153

```
148 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
149   Возвращает _mm512_maskz_div_pd(k, a, b)
150   Ветка препроцессора — #else
151     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_div_pd(a, b))
```

<a id="sym-2103618"></a>

## simde_mm_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 13 · function

```
simde_mm_dpbf16_ps(simde__m128 src,simde__m128bh a,simde__m128bh b)
```

AST с фрагментами · строки 13–66

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
15   Возвращает _mm_dpbf16_ps(src, a, b)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128_private src_ = simde__m128_to_private(src);
19     Объявляет — simde__m128bh_private a_ = simde__m128bh_to_private(a), b_ = simde__m128bh_to_private(b);
23     Ветка препроцессора — #if ! ( defined(SIMDE_ARCH_X86) && defined(HEDLEY_GCC_VERSION) ) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_SHUFFLE_VECTOR_)
24       Объявляет — uint32_t x1 SIMDE_VECTOR(32);
25       Объявляет — uint32_t x2 SIMDE_VECTOR(32);
26       Объявляет — simde__m128_private r1_[2], r2_[2];
30       Записывает в a_.u16 значение SIMDE_SHUFFLE_VECTOR_( 16, 16, a_.u16, a_.u16, 0, 2, 4, 6, 1, 3, 5, 7 )
37       Записывает в b_.u16 значение SIMDE_SHUFFLE_VECTOR_( 16, 16, b_.u16, b_.u16, 0, 2, 4, 6, 1, 3, 5, 7 )
45       Вызывает SIMDE_CONVERT_VECTOR_(x1, a_.u16)
46       Вызывает SIMDE_CONVERT_VECTOR_(x2, b_.u16)
48       Обновляет x1 операцией <<= с 16
49       Обновляет x2 операцией <<= с 16
51       Вызывает simde_memcpy(&r1_, &x1, sizeof(x1))
52       Вызывает simde_memcpy(&r2_, &x2, sizeof(x2))
54       Обновляет src_.f32 операцией += с HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r1_[0].u32) * HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r2_[0].u32) + HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r1_[1].u32) * HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r2_[1].u32)
57       Ветка препроцессора — #else
58         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59         Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
59         Фрагмент с неоднозначным синтаксисом — i++)
60         Обновляет src_.f32[i / 2] операцией += с (simde_uint32_as_float32(HEDLEY_STATIC_CAST(uint32_t, a_.u16[i]) << 16) * simde_uint32_as_float32(HEDLEY_STATIC_CAST(uint32_t, b_.u16[i]) << 16)
64     Возвращает simde__m128_from_private(src_)
```

<a id="sym-2103619"></a>

## simde_mm_mask_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_dpbf16_ps(simde__m128 src,simde__mmask8 k,simde__m128bh a,simde__m128bh b)
```

AST · строки 74–80

```
75 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
76   Возвращает _mm_mask_dpbf16_ps(src, k, a, b)
77   Ветка препроцессора — #else
78     Возвращает simde_mm_mask_mov_ps(src, k, simde_mm_dpbf16_ps(src, a, b))
```

<a id="sym-2103620"></a>

## simde_mm_maskz_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_dpbf16_ps(simde__mmask8 k,simde__m128 src,simde__m128bh a,simde__m128bh b)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
90   Возвращает _mm_maskz_dpbf16_ps(k, src, a, b)
91   Ветка препроцессора — #else
92     Возвращает simde_mm_maskz_mov_ps(k, simde_mm_dpbf16_ps(src, a, b))
```

<a id="sym-2103621"></a>

## simde_mm256_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_dpbf16_ps(simde__m256 src,simde__m256bh a,simde__m256bh b)
```

AST с фрагментами · строки 102–155

```
103 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
104   Возвращает _mm256_dpbf16_ps(src, a, b)
105   Ветка препроцессора — #else
106     Объявляет — simde__m256_private src_ = simde__m256_to_private(src);
108     Объявляет — simde__m256bh_private a_ = simde__m256bh_to_private(a), b_ = simde__m256bh_to_private(b);
112     Ветка препроцессора — #if ! ( defined(SIMDE_ARCH_X86) && defined(HEDLEY_GCC_VERSION) ) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_SHUFFLE_VECTOR_)
113       Объявляет — uint32_t x1 SIMDE_VECTOR(64);
114       Объявляет — uint32_t x2 SIMDE_VECTOR(64);
115       Объявляет — simde__m256_private r1_[2], r2_[2];
119       Записывает в a_.u16 значение SIMDE_SHUFFLE_VECTOR_( 16, 32, a_.u16, a_.u16, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15 )
126       Записывает в b_.u16 значение SIMDE_SHUFFLE_VECTOR_( 16, 32, b_.u16, b_.u16, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15 )
134       Вызывает SIMDE_CONVERT_VECTOR_(x1, a_.u16)
135       Вызывает SIMDE_CONVERT_VECTOR_(x2, b_.u16)
137       Обновляет x1 операцией <<= с 16
138       Обновляет x2 операцией <<= с 16
140       Вызывает simde_memcpy(&r1_, &x1, sizeof(x1))
141       Вызывает simde_memcpy(&r2_, &x2, sizeof(x2))
143       Обновляет src_.f32 операцией += с HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r1_[0].u32) * HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r2_[0].u32) + HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r1_[1].u32) * HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r2_[1].u32)
146       Ветка препроцессора — #else
147         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
148         Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
148         Фрагмент с неоднозначным синтаксисом — i++)
149         Обновляет src_.f32[i / 2] операцией += с (simde_uint32_as_float32(HEDLEY_STATIC_CAST(uint32_t, a_.u16[i]) << 16) * simde_uint32_as_float32(HEDLEY_STATIC_CAST(uint32_t, b_.u16[i]) << 16)
153     Возвращает simde__m256_from_private(src_)
```

<a id="sym-2103622"></a>

## simde_mm256_mask_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 163 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_dpbf16_ps(simde__m256 src,simde__mmask8 k,simde__m256bh a,simde__m256bh b)
```

AST · строки 163–169

```
164 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
165   Возвращает _mm256_mask_dpbf16_ps(src, k, a, b)
166   Ветка препроцессора — #else
167     Возвращает simde_mm256_mask_mov_ps(src, k, simde_mm256_dpbf16_ps(src, a, b))
```

<a id="sym-2103623"></a>

## simde_mm256_maskz_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 177 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_dpbf16_ps(simde__mmask8 k,simde__m256 src,simde__m256bh a,simde__m256bh b)
```

AST · строки 177–183

```
178 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
179   Возвращает _mm256_maskz_dpbf16_ps(k, src, a, b)
180   Ветка препроцессора — #else
181     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_dpbf16_ps(src, a, b))
```

<a id="sym-2103624"></a>

## simde_mm512_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_dpbf16_ps(simde__m512 src,simde__m512bh a,simde__m512bh b)
```

AST с фрагментами · строки 191–244

```
192 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE)
193   Возвращает _mm512_dpbf16_ps(src, a, b)
194   Ветка препроцессора — #else
195     Объявляет — simde__m512_private src_ = simde__m512_to_private(src);
197     Объявляет — simde__m512bh_private a_ = simde__m512bh_to_private(a), b_ = simde__m512bh_to_private(b);
201     Ветка препроцессора — #if ! ( defined(SIMDE_ARCH_X86) && defined(HEDLEY_GCC_VERSION) ) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_SHUFFLE_VECTOR_)
202       Объявляет — uint32_t x1 SIMDE_VECTOR(128);
203       Объявляет — uint32_t x2 SIMDE_VECTOR(128);
204       Объявляет — simde__m512_private r1_[2], r2_[2];
208       Записывает в a_.u16 значение SIMDE_SHUFFLE_VECTOR_( 16, 64, a_.u16, a_.u16, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31 )
215       Записывает в b_.u16 значение SIMDE_SHUFFLE_VECTOR_( 16, 64, b_.u16, b_.u16, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31 )
223       Вызывает SIMDE_CONVERT_VECTOR_(x1, a_.u16)
224       Вызывает SIMDE_CONVERT_VECTOR_(x2, b_.u16)
226       Обновляет x1 операцией <<= с 16
227       Обновляет x2 операцией <<= с 16
229       Вызывает simde_memcpy(&r1_, &x1, sizeof(x1))
230       Вызывает simde_memcpy(&r2_, &x2, sizeof(x2))
232       Обновляет src_.f32 операцией += с HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r1_[0].u32) * HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r2_[0].u32) + HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r1_[1].u32) * HEDLEY_REINTERPRET_CAST(__typeof__(a_.f32), r2_[1].u32)
235       Ветка препроцессора — #else
236         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
237         Операция — i < (sizeof(a_.u16) / sizeof(a_.u16[0]))
237         Фрагмент с неоднозначным синтаксисом — i++)
238         Обновляет src_.f32[i / 2] операцией += с (simde_uint32_as_float32(HEDLEY_STATIC_CAST(uint32_t, a_.u16[i]) << 16) * simde_uint32_as_float32(HEDLEY_STATIC_CAST(uint32_t, b_.u16[i]) << 16)
242     Возвращает simde__m512_from_private(src_)
```

<a id="sym-2103625"></a>

## simde_mm512_mask_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_dpbf16_ps(simde__m512 src,simde__mmask16 k,simde__m512bh a,simde__m512bh b)
```

AST · строки 252–258

```
253 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE)
254   Возвращает _mm512_mask_dpbf16_ps(src, k, a, b)
255   Ветка препроцессора — #else
256     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_dpbf16_ps(src, a, b))
```

<a id="sym-2103626"></a>

## simde_mm512_maskz_dpbf16_ps

Source/ThirdParty/simde/include/simde/x86/avx512/dpbf16.h, строка 266 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_dpbf16_ps(simde__mmask16 k,simde__m512 src,simde__m512bh a,simde__m512bh b)
```

AST · строки 266–272

```
267 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BF16_NATIVE)
268   Возвращает _mm512_maskz_dpbf16_ps(k, src, a, b)
269   Ветка препроцессора — #else
270     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_dpbf16_ps(src, a, b))
```

<a id="sym-2103627"></a>

## simde_mm_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 13 · function

```
simde_mm_dpbusd_epi32(simde__m128i src,simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 13–67

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
15   Возвращает _mm_dpbusd_epi32(src, a, b)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
21     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_)
22       Объявляет — uint32_t x1_ SIMDE_VECTOR(64);
23       Объявляет — int32_t x2_ SIMDE_VECTOR(64);
24       Объявляет — simde__m128i_private r1_[4], r2_[4];
28       Записывает в a_.u8 значение SIMDE_SHUFFLE_VECTOR_( 8, 16, a_.u8, a_.u8, 0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15 )
37       Записывает в b_.i8 значение SIMDE_SHUFFLE_VECTOR_( 8, 16, b_.i8, b_.i8, 0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15 )
47       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.u8)
48       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i8)
50       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
51       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
53       Обновляет src_.i32 операцией += с (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[0].u32) * r2_[0].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[1].u32) * r2_[1].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[2].u32) * r2_[2].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[3].u32) * r2_[3].i32)
58       Ветка препроцессора — #else
59         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
60         Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
60         Фрагмент с неоднозначным синтаксисом — i++)
61         Обновляет src_.i32[i / 4] операцией += с HEDLEY_STATIC_CAST(uint16_t, a_.u8[i]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[i])
65     Возвращает simde__m128i_from_private(src_)
```

<a id="sym-2103628"></a>

## simde_mm_mask_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_dpbusd_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 75–81

```
76 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
77   Возвращает _mm_mask_dpbusd_epi32(src, k, a, b)
78   Ветка препроцессора — #else
79     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_dpbusd_epi32(src, a, b))
```

<a id="sym-2103629"></a>

## simde_mm_maskz_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_dpbusd_epi32(simde__mmask8 k,simde__m128i src,simde__m128i a,simde__m128i b)
```

AST · строки 89–95

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
91   Возвращает _mm_maskz_dpbusd_epi32(k, src, a, b)
92   Ветка препроцессора — #else
93     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_dpbusd_epi32(src, a, b))
```

<a id="sym-2103630"></a>

## simde_mm256_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_dpbusd_epi32(simde__m256i src,simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 103–161

```
104 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
105   Возвращает _mm256_dpbusd_epi32(src, a, b)
106   Ветка препроцессора — #else
107     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
112     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
113       Записывает в src_.m128i[0] значение simde_mm_dpbusd_epi32(src_.m128i[0], a_.m128i[0], b_.m128i[0])
114       Записывает в src_.m128i[1] значение simde_mm_dpbusd_epi32(src_.m128i[1], a_.m128i[1], b_.m128i[1])
115       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_)
116         Объявляет — uint32_t x1_ SIMDE_VECTOR(128);
117         Объявляет — int32_t x2_ SIMDE_VECTOR(128);
118         Объявляет — simde__m256i_private r1_[4], r2_[4];
122         Записывает в a_.u8 значение SIMDE_SHUFFLE_VECTOR_( 8, 32, a_.u8, a_.u8, 0, 4, 8, 12, 16, 20, 24, 28, 1, 5, 9, 13, 17, 21, 25, 29, 2, 6, 10, 14, 18, 22, 26, 30, 3, 7, 11, 15, 19, 23, 27, 31 )
131         Записывает в b_.i8 значение SIMDE_SHUFFLE_VECTOR_( 8, 32, b_.i8, b_.i8, 0, 4, 8, 12, 16, 20, 24, 28, 1, 5, 9, 13, 17, 21, 25, 29, 2, 6, 10, 14, 18, 22, 26, 30, 3, 7, 11, 15, 19, 23, 27, 31 )
141         Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.u8)
142         Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i8)
144         Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
145         Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
147         Обновляет src_.i32 операцией += с (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[0].u32) * r2_[0].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[1].u32) * r2_[1].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[2].u32) * r2_[2].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[3].u32) * r2_[3].i32)
152         Ветка препроцессора — #else
153           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
154           Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
154           Фрагмент с неоднозначным синтаксисом — i++)
155           Обновляет src_.i32[i / 4] операцией += с HEDLEY_STATIC_CAST(uint16_t, a_.u8[i]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[i])
159     Возвращает simde__m256i_from_private(src_)
```

<a id="sym-2103631"></a>

## simde_mm256_mask_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 169 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_dpbusd_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 169–175

```
170 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
171   Возвращает _mm256_mask_dpbusd_epi32(src, k, a, b)
172   Ветка препроцессора — #else
173     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_dpbusd_epi32(src, a, b))
```

<a id="sym-2103632"></a>

## simde_mm256_maskz_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_dpbusd_epi32(simde__mmask8 k,simde__m256i src,simde__m256i a,simde__m256i b)
```

AST · строки 183–189

```
184 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
185   Возвращает _mm256_maskz_dpbusd_epi32(k, src, a, b)
186   Ветка препроцессора — #else
187     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_dpbusd_epi32(src, a, b))
```

<a id="sym-2103633"></a>

## simde_mm512_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 197 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_dpbusd_epi32(simde__m512i src,simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 197–255

```
198 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
199   Возвращает _mm512_dpbusd_epi32(src, a, b)
200   Ветка препроцессора — #else
201     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
206     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
207       Записывает в src_.m256i[0] значение simde_mm256_dpbusd_epi32(src_.m256i[0], a_.m256i[0], b_.m256i[0])
208       Записывает в src_.m256i[1] значение simde_mm256_dpbusd_epi32(src_.m256i[1], a_.m256i[1], b_.m256i[1])
209       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_)
210         Объявляет — uint32_t x1_ SIMDE_VECTOR(256);
211         Объявляет — int32_t x2_ SIMDE_VECTOR(256);
212         Объявляет — simde__m512i_private r1_[4], r2_[4];
216         Записывает в a_.u8 значение SIMDE_SHUFFLE_VECTOR_( 8, 64, a_.u8, a_.u8, 0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 1, 5, 9, 13, 17, 21, 25, 29, 33, 37, 41, 45, 49, 53, 57, 61, 2, 6, 10, 14, 18, 22, 26, 30, 34, 38, 42, 46, 50, 54, 58, 62, 3, 7, 11, 15, 19, 23, 27, 31, 35, 39, 43, 47, 51, 55, 59, 63 )
225         Записывает в b_.i8 значение SIMDE_SHUFFLE_VECTOR_( 8, 64, b_.i8, b_.i8, 0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 1, 5, 9, 13, 17, 21, 25, 29, 33, 37, 41, 45, 49, 53, 57, 61, 2, 6, 10, 14, 18, 22, 26, 30, 34, 38, 42, 46, 50, 54, 58, 62, 3, 7, 11, 15, 19, 23, 27, 31, 35, 39, 43, 47, 51, 55, 59, 63 )
235         Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.u8)
236         Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i8)
238         Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
239         Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
241         Обновляет src_.i32 операцией += с (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[0].u32) * r2_[0].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[1].u32) * r2_[1].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[2].u32) * r2_[2].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[3].u32) * r2_[3].i32)
246         Ветка препроцессора — #else
247           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
248           Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]))
248           Фрагмент с неоднозначным синтаксисом — i++)
249           Обновляет src_.i32[i / 4] операцией += с HEDLEY_STATIC_CAST(uint16_t, a_.u8[i]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[i])
253     Возвращает simde__m512i_from_private(src_)
```

<a id="sym-2103634"></a>

## simde_mm512_mask_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_dpbusd_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 263–269

```
264 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
265   Возвращает _mm512_mask_dpbusd_epi32(src, k, a, b)
266   Ветка препроцессора — #else
267     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_dpbusd_epi32(src, a, b))
```

<a id="sym-2103635"></a>

## simde_mm512_maskz_dpbusd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusd.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_dpbusd_epi32(simde__mmask16 k,simde__m512i src,simde__m512i a,simde__m512i b)
```

AST · строки 277–283

```
278 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
279   Возвращает _mm512_maskz_dpbusd_epi32(k, src, a, b)
280   Ветка препроцессора — #else
281     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_dpbusd_epi32(src, a, b))
```

<a id="sym-2103636"></a>

## simde_mm_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 13 · function

```
simde_mm_dpbusds_epi32(simde__m128i src,simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 13–85

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
15   Возвращает _mm_dpbusds_epi32(src, a, b)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
22     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
23       Объявляет — uint32_t x1_ SIMDE_VECTOR(64);
24       Объявляет — int32_t x2_ SIMDE_VECTOR(64);
25       Объявляет — simde__m128i_private r1_[4], r2_[4];
29       Записывает в a_.u8 значение SIMDE_SHUFFLE_VECTOR_( 8, 16, a_.u8, a_.u8, 0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15 )
38       Записывает в b_.i8 значение SIMDE_SHUFFLE_VECTOR_( 8, 16, b_.i8, b_.i8, 0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15 )
48       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.u8)
49       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i8)
51       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
52       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
54       Объявляет — uint32_t au SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST( __typeof__(au), (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[0].u32) * r2_[0].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[1].u32) * r2_[1].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[2].u32) * r2_[2].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[3].u32) * r2_[3].i32) );
62       Объявляет — uint32_t bu SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), src_.i32);
63       Объявляет — uint32_t ru SIMDE_VECTOR(16) = au + bu;
65       Записывает в au значение (au >> 31) + INT32_MAX
67       Объявляет — uint32_t m SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
68       Записывает в src_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au & ~m) | (ru & m))
69       Ветка препроцессора — #else
70         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
71         Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]) / 4)
71         Фрагмент с неоднозначным синтаксисом — i++)
72         Записывает в src_.i32[i] значение simde_math_adds_i32( src_.i32[i], HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) ]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) ]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 1]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 1]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 2]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 2]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 3]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 3]) )
83     Возвращает simde__m128i_from_private(src_)
```

<a id="sym-2103637"></a>

## simde_mm_mask_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_dpbusds_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 93–99

```
94 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
95   Возвращает _mm_mask_dpbusds_epi32(src, k, a, b)
96   Ветка препроцессора — #else
97     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_dpbusds_epi32(src, a, b))
```

<a id="sym-2103638"></a>

## simde_mm_maskz_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_dpbusds_epi32(simde__mmask8 k,simde__m128i src,simde__m128i a,simde__m128i b)
```

AST · строки 107–113

```
108 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
109   Возвращает _mm_maskz_dpbusds_epi32(k, src, a, b)
110   Ветка препроцессора — #else
111     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_dpbusds_epi32(src, a, b))
```

<a id="sym-2103639"></a>

## simde_mm256_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_dpbusds_epi32(simde__m256i src,simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 121–196

```
122 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
123   Возвращает _mm256_dpbusds_epi32(src, a, b)
124   Ветка препроцессора — #else
125     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
130     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
131       Записывает в src_.m128i[0] значение simde_mm_dpbusds_epi32(src_.m128i[0], a_.m128i[0], b_.m128i[0])
132       Записывает в src_.m128i[1] значение simde_mm_dpbusds_epi32(src_.m128i[1], a_.m128i[1], b_.m128i[1])
133       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
134         Объявляет — uint32_t x1_ SIMDE_VECTOR(128);
135         Объявляет — int32_t x2_ SIMDE_VECTOR(128);
136         Объявляет — simde__m256i_private r1_[4], r2_[4];
140         Записывает в a_.u8 значение SIMDE_SHUFFLE_VECTOR_( 8, 32, a_.u8, a_.u8, 0, 4, 8, 12, 16, 20, 24, 28, 1, 5, 9, 13, 17, 21, 25, 29, 2, 6, 10, 14, 18, 22, 26, 30, 3, 7, 11, 15, 19, 23, 27, 31 )
149         Записывает в b_.i8 значение SIMDE_SHUFFLE_VECTOR_( 8, 32, b_.i8, b_.i8, 0, 4, 8, 12, 16, 20, 24, 28, 1, 5, 9, 13, 17, 21, 25, 29, 2, 6, 10, 14, 18, 22, 26, 30, 3, 7, 11, 15, 19, 23, 27, 31 )
159         Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.u8)
160         Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i8)
162         Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
163         Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
165         Объявляет — uint32_t au SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST( __typeof__(au), (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[0].u32) * r2_[0].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[1].u32) * r2_[1].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[2].u32) * r2_[2].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[3].u32) * r2_[3].i32) );
173         Объявляет — uint32_t bu SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), src_.i32);
174         Объявляет — uint32_t ru SIMDE_VECTOR(32) = au + bu;
176         Записывает в au значение (au >> 31) + INT32_MAX
178         Объявляет — uint32_t m SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
179         Записывает в src_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au & ~m) | (ru & m))
180         Ветка препроцессора — #else
181           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
182           Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]) / 4)
182           Фрагмент с неоднозначным синтаксисом — i++)
183           Записывает в src_.i32[i] значение simde_math_adds_i32( src_.i32[i], HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) ]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) ]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 1]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 1]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 2]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 2]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 3]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 3]) )
194     Возвращает simde__m256i_from_private(src_)
```

<a id="sym-2103640"></a>

## simde_mm256_mask_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 204 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_dpbusds_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 204–210

```
205 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
206   Возвращает _mm256_mask_dpbusds_epi32(src, k, a, b)
207   Ветка препроцессора — #else
208     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_dpbusds_epi32(src, a, b))
```

<a id="sym-2103641"></a>

## simde_mm256_maskz_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 218 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_dpbusds_epi32(simde__mmask8 k,simde__m256i src,simde__m256i a,simde__m256i b)
```

AST · строки 218–224

```
219 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
220   Возвращает _mm256_maskz_dpbusds_epi32(k, src, a, b)
221   Ветка препроцессора — #else
222     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_dpbusds_epi32(src, a, b))
```

<a id="sym-2103642"></a>

## simde_mm512_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_dpbusds_epi32(simde__m512i src,simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 232–307

```
233 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
234   Возвращает _mm512_dpbusds_epi32(src, a, b)
235   Ветка препроцессора — #else
236     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
241     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
242       Записывает в src_.m256i[0] значение simde_mm256_dpbusds_epi32(src_.m256i[0], a_.m256i[0], b_.m256i[0])
243       Записывает в src_.m256i[1] значение simde_mm256_dpbusds_epi32(src_.m256i[1], a_.m256i[1], b_.m256i[1])
244       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
245         Объявляет — uint32_t x1_ SIMDE_VECTOR(256);
246         Объявляет — int32_t x2_ SIMDE_VECTOR(256);
247         Объявляет — simde__m512i_private r1_[4], r2_[4];
251         Записывает в a_.u8 значение SIMDE_SHUFFLE_VECTOR_( 8, 64, a_.u8, a_.u8, 0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 1, 5, 9, 13, 17, 21, 25, 29, 33, 37, 41, 45, 49, 53, 57, 61, 2, 6, 10, 14, 18, 22, 26, 30, 34, 38, 42, 46, 50, 54, 58, 62, 3, 7, 11, 15, 19, 23, 27, 31, 35, 39, 43, 47, 51, 55, 59, 63 )
260         Записывает в b_.i8 значение SIMDE_SHUFFLE_VECTOR_( 8, 64, b_.i8, b_.i8, 0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 1, 5, 9, 13, 17, 21, 25, 29, 33, 37, 41, 45, 49, 53, 57, 61, 2, 6, 10, 14, 18, 22, 26, 30, 34, 38, 42, 46, 50, 54, 58, 62, 3, 7, 11, 15, 19, 23, 27, 31, 35, 39, 43, 47, 51, 55, 59, 63 )
270         Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.u8)
271         Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i8)
273         Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
274         Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
276         Объявляет — uint32_t au SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST( __typeof__(au), (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[0].u32) * r2_[0].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[1].u32) * r2_[1].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[2].u32) * r2_[2].i32) + (HEDLEY_REINTERPRET_CAST(__typeof__(a_.i32), r1_[3].u32) * r2_[3].i32) );
284         Объявляет — uint32_t bu SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(bu), src_.i32);
285         Объявляет — uint32_t ru SIMDE_VECTOR(64) = au + bu;
287         Записывает в au значение (au >> 31) + INT32_MAX
289         Объявляет — uint32_t m SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
290         Записывает в src_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au & ~m) | (ru & m))
291         Ветка препроцессора — #else
292           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
293           Операция — i < (sizeof(a_.u8) / sizeof(a_.u8[0]) / 4)
293           Фрагмент с неоднозначным синтаксисом — i++)
294           Записывает в src_.i32[i] значение simde_math_adds_i32( src_.i32[i], HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) ]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) ]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 1]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 1]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 2]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 2]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(4 * i) + 3]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[(4 * i) + 3]) )
305     Возвращает simde__m512i_from_private(src_)
```

<a id="sym-2103643"></a>

## simde_mm512_mask_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_dpbusds_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 315–321

```
316 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
317   Возвращает _mm512_mask_dpbusds_epi32(src, k, a, b)
318   Ветка препроцессора — #else
319     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_dpbusds_epi32(src, a, b))
```

<a id="sym-2103644"></a>

## simde_mm512_maskz_dpbusds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpbusds.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_dpbusds_epi32(simde__mmask16 k,simde__m512i src,simde__m512i a,simde__m512i b)
```

AST · строки 329–335

```
330 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
331   Возвращает _mm512_maskz_dpbusds_epi32(k, src, a, b)
332   Ветка препроцессора — #else
333     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_dpbusds_epi32(src, a, b))
```

<a id="sym-2103645"></a>

## simde_mm_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 13 · function

```
simde_mm_dpwssd_epi32(simde__m128i src,simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 13–62

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
15   Возвращает _mm_dpwssd_epi32(src, a, b)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
22     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_)
23       Объявляет — int32_t x1_ SIMDE_VECTOR(32);
24       Объявляет — int32_t x2_ SIMDE_VECTOR(32);
25       Объявляет — simde__m128i_private r1_[2], r2_[2];
29       Записывает в a_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 16, a_.i16, a_.i16, 0, 2, 4, 6, 1, 3, 5, 7 )
36       Записывает в b_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 16, b_.i16, b_.i16, 0, 2, 4, 6, 1, 3, 5, 7 )
44       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.i16)
45       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i16)
47       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
48       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
50       Обновляет src_.i32 операцией += с (r1_[0].i32 * r2_[0].i32) + (r1_[1].i32 * r2_[1].i32)
53       Ветка препроцессора — #else
54         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55         Операция — i < (sizeof(a_.u16) / sizeof(a_.i16[0]))
55         Фрагмент с неоднозначным синтаксисом — i++)
56         Обновляет src_.i32[i / 2] операцией += с HEDLEY_STATIC_CAST(int32_t, a_.i16[i]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i])
60     Возвращает simde__m128i_from_private(src_)
```

<a id="sym-2103646"></a>

## simde_mm_mask_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_dpwssd_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
72   Возвращает _mm_mask_dpwssd_epi32(src, k, a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_dpwssd_epi32(src, a, b))
```

<a id="sym-2103647"></a>

## simde_mm_maskz_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_dpwssd_epi32(simde__mmask8 k,simde__m128i src,simde__m128i a,simde__m128i b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
86   Возвращает _mm_maskz_dpwssd_epi32(k, src, a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_dpwssd_epi32(src, a, b))
```

<a id="sym-2103648"></a>

## simde_mm256_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_dpwssd_epi32(simde__m256i src,simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 98–147

```
99 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
100   Возвращает _mm256_dpwssd_epi32(src, a, b)
101   Ветка препроцессора — #else
102     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
107     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_)
108       Объявляет — int32_t x1_ SIMDE_VECTOR(64);
109       Объявляет — int32_t x2_ SIMDE_VECTOR(64);
110       Объявляет — simde__m256i_private r1_[2], r2_[2];
114       Записывает в a_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 32, a_.i16, a_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15 )
121       Записывает в b_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 32, b_.i16, b_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15 )
129       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.i16)
130       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i16)
132       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
133       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
135       Обновляет src_.i32 операцией += с (r1_[0].i32 * r2_[0].i32) + (r1_[1].i32 * r2_[1].i32)
138       Ветка препроцессора — #else
139         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
140         Операция — i < (sizeof(a_.u16) / sizeof(a_.i16[0]))
140         Фрагмент с неоднозначным синтаксисом — i++)
141         Обновляет src_.i32[i / 2] операцией += с HEDLEY_STATIC_CAST(int32_t, a_.i16[i]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i])
145     Возвращает simde__m256i_from_private(src_)
```

<a id="sym-2103649"></a>

## simde_mm256_mask_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_dpwssd_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 155–161

```
156 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
157   Возвращает _mm256_mask_dpwssd_epi32(src, k, a, b)
158   Ветка препроцессора — #else
159     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_dpwssd_epi32(src, a, b))
```

<a id="sym-2103650"></a>

## simde_mm256_maskz_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 169 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_dpwssd_epi32(simde__mmask8 k,simde__m256i src,simde__m256i a,simde__m256i b)
```

AST · строки 169–175

```
170 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512VNNI_NATIVE)
171   Возвращает _mm256_maskz_dpwssd_epi32(k, src, a, b)
172   Ветка препроцессора — #else
173     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_dpwssd_epi32(src, a, b))
```

<a id="sym-2103651"></a>

## simde_mm512_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_dpwssd_epi32(simde__m512i src,simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 183–232

```
184 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
185   Возвращает _mm512_dpwssd_epi32(src, a, b)
186   Ветка препроцессора — #else
187     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
192     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_)
193       Объявляет — int32_t x1_ SIMDE_VECTOR(128);
194       Объявляет — int32_t x2_ SIMDE_VECTOR(128);
195       Объявляет — simde__m512i_private r1_[2], r2_[2];
199       Записывает в a_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 64, a_.i16, a_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31 )
206       Записывает в b_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 64, b_.i16, b_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31 )
214       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.i16)
215       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i16)
217       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
218       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
220       Обновляет src_.i32 операцией += с (r1_[0].i32 * r2_[0].i32) + (r1_[1].i32 * r2_[1].i32)
223       Ветка препроцессора — #else
224         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
225         Операция — i < (sizeof(a_.u16) / sizeof(a_.i16[0]))
225         Фрагмент с неоднозначным синтаксисом — i++)
226         Обновляет src_.i32[i / 2] операцией += с HEDLEY_STATIC_CAST(int32_t, a_.i16[i]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i])
230     Возвращает simde__m512i_from_private(src_)
```

<a id="sym-2103652"></a>

## simde_mm512_mask_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 240 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_dpwssd_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 240–246

```
241 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
242   Возвращает _mm512_mask_dpwssd_epi32(src, k, a, b)
243   Ветка препроцессора — #else
244     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_dpwssd_epi32(src, a, b))
```

<a id="sym-2103653"></a>

## simde_mm512_maskz_dpwssd_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssd.h, строка 254 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_dpwssd_epi32(simde__mmask16 k,simde__m512i src,simde__m512i a,simde__m512i b)
```

AST · строки 254–260

```
255 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
256   Возвращает _mm512_maskz_dpwssd_epi32(k, src, a, b)
257   Ветка препроцессора — #else
258     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_dpwssd_epi32(src, a, b))
```

<a id="sym-2103654"></a>

## simde_mm_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 13 · function

```
simde_mm_dpwssds_epi32(simde__m128i src,simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 13–72

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
15   Возвращает _mm_dpwssds_epi32(src, a, b)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
22     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
23       Объявляет — int32_t x1_ SIMDE_VECTOR(32);
24       Объявляет — int32_t x2_ SIMDE_VECTOR(32);
25       Объявляет — simde__m128i_private r1_[2], r2_[2];
29       Записывает в a_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 16, a_.i16, a_.i16, 0, 2, 4, 6, 1, 3, 5, 7 )
36       Записывает в b_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 16, b_.i16, b_.i16, 0, 2, 4, 6, 1, 3, 5, 7 )
44       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.i16)
45       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i16)
47       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
48       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
50       Объявляет — uint32_t au SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(src_.u32), ((r1_[0].i32 * r2_[0].i32) + (r1_[1].i32 * r2_[1].i32)));
51       Объявляет — uint32_t bu SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(src_.u32), src_.i32);
52       Объявляет — uint32_t ru SIMDE_VECTOR(16) = au + bu;
54       Записывает в au значение (au >> 31) + INT32_MAX
56       Объявляет — uint32_t m SIMDE_VECTOR(16) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
57       Записывает в src_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au & ~m) | (ru & m))
58       Ветка препроцессора — #else
59         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
60         Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]) / 2)
60         Фрагмент с неоднозначным синтаксисом — i++)
61         Записывает в src_.i32[i] значение simde_math_adds_i32( src_.i32[i], HEDLEY_STATIC_CAST(int32_t, a_.i16[(2 * i) ]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[(2 * i) ]) + HEDLEY_STATIC_CAST(int32_t, a_.i16[(2 * i) + 1]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[(2 * i) + 1]) )
70     Возвращает simde__m128i_from_private(src_)
```

<a id="sym-2103655"></a>

## simde_mm_mask_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 80 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_dpwssds_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 80–86

```
81 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
82   Возвращает _mm_mask_dpwssds_epi32(src, k, a, b)
83   Ветка препроцессора — #else
84     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_dpwssds_epi32(src, a, b))
```

<a id="sym-2103656"></a>

## simde_mm_maskz_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 94 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_dpwssds_epi32(simde__mmask8 k,simde__m128i src,simde__m128i a,simde__m128i b)
```

AST · строки 94–100

```
95 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
96   Возвращает _mm_maskz_dpwssds_epi32(k, src, a, b)
97   Ветка препроцессора — #else
98     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_dpwssds_epi32(src, a, b))
```

<a id="sym-2103657"></a>

## simde_mm256_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_dpwssds_epi32(simde__m256i src,simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 108–167

```
109 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
110   Возвращает _mm256_dpwssds_epi32(src, a, b)
111   Ветка препроцессора — #else
112     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
117     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
118       Объявляет — int32_t x1_ SIMDE_VECTOR(64);
119       Объявляет — int32_t x2_ SIMDE_VECTOR(64);
120       Объявляет — simde__m256i_private r1_[2], r2_[2];
124       Записывает в a_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 32, a_.i16, a_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15 )
131       Записывает в b_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 32, b_.i16, b_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15 )
139       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.i16)
140       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i16)
142       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
143       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
145       Объявляет — uint32_t au SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(src_.u32), ((r1_[0].i32 * r2_[0].i32) + (r1_[1].i32 * r2_[1].i32)));
146       Объявляет — uint32_t bu SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(src_.u32), src_.i32);
147       Объявляет — uint32_t ru SIMDE_VECTOR(32) = au + bu;
149       Записывает в au значение (au >> 31) + INT32_MAX
151       Объявляет — uint32_t m SIMDE_VECTOR(32) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
152       Записывает в src_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au & ~m) | (ru & m))
153       Ветка препроцессора — #else
154         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
155         Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]) / 2)
155         Фрагмент с неоднозначным синтаксисом — i++)
156         Записывает в src_.i32[i] значение simde_math_adds_i32( src_.i32[i], HEDLEY_STATIC_CAST(int32_t, a_.i16[(2 * i) ]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[(2 * i) ]) + HEDLEY_STATIC_CAST(int32_t, a_.i16[(2 * i) + 1]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[(2 * i) + 1]) )
165     Возвращает simde__m256i_from_private(src_)
```

<a id="sym-2103658"></a>

## simde_mm256_mask_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_dpwssds_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 175–181

```
176 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
177   Возвращает _mm256_mask_dpwssds_epi32(src, k, a, b)
178   Ветка препроцессора — #else
179     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_dpwssds_epi32(src, a, b))
```

<a id="sym-2103659"></a>

## simde_mm256_maskz_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_dpwssds_epi32(simde__mmask8 k,simde__m256i src,simde__m256i a,simde__m256i b)
```

AST · строки 189–195

```
190 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
191   Возвращает _mm256_maskz_dpwssds_epi32(k, src, a, b)
192   Ветка препроцессора — #else
193     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_dpwssds_epi32(src, a, b))
```

<a id="sym-2103660"></a>

## simde_mm512_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_dpwssds_epi32(simde__m512i src,simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 203–262

```
204 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
205   Возвращает _mm512_dpwssds_epi32(src, a, b)
206   Ветка препроцессора — #else
207     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
212     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
213       Объявляет — int32_t x1_ SIMDE_VECTOR(128);
214       Объявляет — int32_t x2_ SIMDE_VECTOR(128);
215       Объявляет — simde__m512i_private r1_[2], r2_[2];
219       Записывает в a_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 64, a_.i16, a_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31 )
226       Записывает в b_.i16 значение SIMDE_SHUFFLE_VECTOR_( 16, 64, b_.i16, b_.i16, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31 )
234       Вызывает SIMDE_CONVERT_VECTOR_(x1_, a_.i16)
235       Вызывает SIMDE_CONVERT_VECTOR_(x2_, b_.i16)
237       Вызывает simde_memcpy(&r1_, &x1_, sizeof(x1_))
238       Вызывает simde_memcpy(&r2_, &x2_, sizeof(x2_))
240       Объявляет — uint32_t au SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(src_.u32), ((r1_[0].i32 * r2_[0].i32) + (r1_[1].i32 * r2_[1].i32)));
241       Объявляет — uint32_t bu SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(src_.u32), src_.i32);
242       Объявляет — uint32_t ru SIMDE_VECTOR(64) = au + bu;
244       Записывает в au значение (au >> 31) + INT32_MAX
246       Объявляет — uint32_t m SIMDE_VECTOR(64) = HEDLEY_REINTERPRET_CAST(__typeof__(m), HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au ^ bu) | ~(bu ^ ru)) < 0);
247       Записывает в src_.i32 значение HEDLEY_REINTERPRET_CAST(__typeof__(src_.i32), (au & ~m) | (ru & m))
248       Ветка препроцессора — #else
249         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
250         Операция — i < (sizeof(a_.i16) / sizeof(a_.i16[0]) / 2)
250         Фрагмент с неоднозначным синтаксисом — i++)
251         Записывает в src_.i32[i] значение simde_math_adds_i32( src_.i32[i], HEDLEY_STATIC_CAST(int32_t, a_.i16[(2 * i) ]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[(2 * i) ]) + HEDLEY_STATIC_CAST(int32_t, a_.i16[(2 * i) + 1]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[(2 * i) + 1]) )
260     Возвращает simde__m512i_from_private(src_)
```

<a id="sym-2103661"></a>

## simde_mm512_mask_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_dpwssds_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 270–276

```
271 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
272   Возвращает _mm512_mask_dpwssds_epi32(src, k, a, b)
273   Ветка препроцессора — #else
274     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_dpwssds_epi32(src, a, b))
```

<a id="sym-2103662"></a>

## simde_mm512_maskz_dpwssds_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/dpwssds.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_dpwssds_epi32(simde__mmask16 k,simde__m512i src,simde__m512i a,simde__m512i b)
```

AST · строки 284–290

```
285 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VNNI_NATIVE)
286   Возвращает _mm512_maskz_dpwssds_epi32(k, src, a, b)
287   Ветка препроцессора — #else
288     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_dpwssds_epi32(src, a, b))
```

<a id="sym-2103663"></a>

## simde_mm256_mask_expand_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/expand.h, строка 41 · function

```
simde_mm256_mask_expand_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST · строки 41–61

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
43   Возвращает _mm256_mask_expand_epi32(src, k, a)
44   Ветка препроцессора — #else
45     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), src_ = simde__m256i_to_private(src);
48     Объявляет — simde__m256i_private r_;
50     Объявляет — size_t src_idx = 0;
51     Цикл — for (size_t i = 0; i < (sizeof(r_.i32) / sizeof(r_.i32[0])) ; i++)
52       Если (k & (UINT64_C(1) << i))
53         Записывает в r_.i32[i] значение a_.i32[src_idx++]
54       Иначе
55         Записывает в r_.i32[i] значение src_.i32[i]
59     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103664"></a>

## simde_mm256_maskz_expand_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/expand.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_expand_epi32(simde__mmask8 k,simde__m256i a)
```

AST · строки 69–88

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
71   Возвращает _mm256_maskz_expand_epi32(k, a)
72   Ветка препроцессора — #else
73     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), r_;
77     Объявляет — size_t src_idx = 0;
78     Цикл — for (size_t i = 0; i < (sizeof(r_.i32) / sizeof(r_.i32[0])) ; i++)
79       Если (k & (UINT64_C(1) << i))
80         Записывает в r_.i32[i] значение a_.i32[src_idx++]
81       Иначе
82         Записывает в r_.i32[i] значение INT32_C(0)
86     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103665"></a>

## simde_mm256_extractf32x4_ps

Source/ThirdParty/simde/include/simde/x86/avx512/extract.h, строка 40 · function

```
simde_mm256_extractf32x4_ps(simde__m256 a,int imm8)
```

Границы Ctags · строки 40–45

```
42 Объявляет — simde__m256_private a_ = simde__m256_to_private(a);
44 Возвращает a_.m128[imm8 & 1]
```

<a id="sym-2103666"></a>

## simde_mm512_extractf32x4_ps

Source/ThirdParty/simde/include/simde/x86/avx512/extract.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm512_extractf32x4_ps(simde__m512 a,int imm8)
```

Границы Ctags с фрагментами · строки 57–75

```
59 Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
62 Ветка препроцессора — #if defined(HEDLEY_GCC_VERSION) && !HEDLEY_GCC_VERSION_CHECK(7,0,0)
63   Возвращает a_.m128[imm8 & 3]
64   Ветка препроцессора — #else
65     Объявляет — simde__m128_private r_;
66     Объявляет — const size_t offset = HEDLEY_STATIC_CAST(size_t, imm8 & 3) * (sizeof(r_.f32) / sizeof(r_.f32[0]));
68     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
69     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
69     Фрагмент с неоднозначным синтаксисом — i++)
70     Записывает в r_.f32[i] значение a_.f32[i + offset]
73     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2103667"></a>

## simde_mm512_extractf32x8_ps

Source/ThirdParty/simde/include/simde/x86/avx512/extract.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm512_extractf32x8_ps(simde__m512 a,int imm8)
```

Границы Ctags · строки 106–111

```
108 Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
110 Возвращает a_.m256[imm8 & 1]
```

<a id="sym-2103668"></a>

## simde_mm512_extractf64x4_pd

Source/ThirdParty/simde/include/simde/x86/avx512/extract.h, строка 122 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm512_extractf64x4_pd(simde__m512d a,int imm8)
```

Границы Ctags · строки 122–127

```
124 Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
126 Возвращает a_.m256d[imm8 & 1]
```

<a id="sym-2103669"></a>

## simde_mm512_extracti32x4_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/extract.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm512_extracti32x4_epi32(simde__m512i a,int imm8)
```

Границы Ctags · строки 158–163

```
160 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
162 Возвращает a_.m128i[imm8 & 3]
```

<a id="sym-2103670"></a>

## simde_mm512_extracti32x8_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/extract.h, строка 194 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_extracti32x8_epi32(simde__m512i a,int imm8)
```

Границы Ctags · строки 194–199

```
196 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
198 Возвращает a_.m256i[imm8 & 1]
```

<a id="sym-2103671"></a>

## simde_mm512_extracti64x4_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/extract.h, строка 230 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_extracti64x4_epi64(simde__m512i a,int imm8)
```

Границы Ctags · строки 230–235

```
232 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
234 Возвращает a_.m256i[imm8 & 1]
```

<a id="sym-2103672"></a>

## simde_mm_fixupimm_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 14 · function

```
simde_mm_fixupimm_ps(simde__m128 a,simde__m128 b,simde__m128i c,int imm8)
```

Границы Ctags с фрагментами · строки 14–95

```
16 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
16 Операция — ;
17 Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), s_ = simde__m128_to_private(simde_x_mm_flushsubnormal_ps(b));
22 Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c);
24 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
25 Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
25 Фрагмент с неоднозначным синтаксисом — i++)
26 Объявляет — int32_t select = 1;
27 Выбор ветви — switch (simde_math_fpclassifyf(s_.f32[i]))
28   Ветка SIMDE_MATH_FP_NORMAL
29     Записывает в select значение (s_.f32[i] < SIMDE_FLOAT32_C(0.0)) ? 6 : (s_.f32[i] == SIMDE_FLOAT32_C(1.0)) ? 3 : 7
30     Выходит из ближайшего цикла или switch — break;
31   Ветка SIMDE_MATH_FP_ZERO
32     Записывает в select значение 2
33     Выходит из ближайшего цикла или switch — break;
34   Ветка SIMDE_MATH_FP_NAN
35     Записывает в select значение 0
36     Выходит из ближайшего цикла или switch — break;
37   Ветка SIMDE_MATH_FP_INFINITE
38     Записывает в select значение ((s_.f32[i] > SIMDE_FLOAT32_C(0.0)) ? 5 : 4)
39     Выходит из ближайшего цикла или switch — break;
42 Выбор ветви — switch (((c_.i32[i] >> (select << 2)) & 15))
43   Ветка 0
44     Записывает в r_.f32[i] значение a_.f32[i]
45     Выходит из ближайшего цикла или switch — break;
46   Ветка 1
47     Записывает в r_.f32[i] значение b_.f32[i]
48     Выходит из ближайшего цикла или switch — break;
49   Ветка 2
50     Записывает в r_.f32[i] значение SIMDE_MATH_NANF
51     Выходит из ближайшего цикла или switch — break;
52   Ветка 3
53     Записывает в r_.f32[i] значение -SIMDE_MATH_NANF
54     Выходит из ближайшего цикла или switch — break;
55   Ветка 4
56     Записывает в r_.f32[i] значение -SIMDE_MATH_INFINITYF
57     Выходит из ближайшего цикла или switch — break;
58   Ветка 5
59     Записывает в r_.f32[i] значение SIMDE_MATH_INFINITYF
60     Выходит из ближайшего цикла или switch — break;
61   Ветка 6
62     Записывает в r_.f32[i] значение s_.f32[i] < SIMDE_FLOAT32_C(0.0) ? -SIMDE_MATH_INFINITYF : SIMDE_MATH_INFINITYF
63     Выходит из ближайшего цикла или switch — break;
64   Ветка 7
65     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(-0.0)
66     Выходит из ближайшего цикла или switch — break;
67   Ветка 8
68     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(0.0)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка 9
71     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(-1.0)
72     Выходит из ближайшего цикла или switch — break;
73   Ветка 10
74     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(1.0)
75     Выходит из ближайшего цикла или switch — break;
76   Ветка 11
77     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(0.5)
78     Выходит из ближайшего цикла или switch — break;
79   Ветка 12
80     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(90.0)
81     Выходит из ближайшего цикла или switch — break;
82   Ветка 13
83     Записывает в r_.f32[i] значение SIMDE_MATH_PIF / 2
84     Выходит из ближайшего цикла или switch — break;
85   Ветка 14
86     Записывает в r_.f32[i] значение SIMDE_MATH_FLT_MAX
87     Выходит из ближайшего цикла или switch — break;
88   Ветка 15
89     Записывает в r_.f32[i] значение -SIMDE_MATH_FLT_MAX
90     Выходит из ближайшего цикла или switch — break;
94 Возвращает simde__m128_from_private(r_)
```

<a id="sym-2103673"></a>

## simde_mm256_fixupimm_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_fixupimm_ps(simde__m256 a,simde__m256 b,simde__m256i c,int imm8)
```

Границы Ctags с фрагментами · строки 126–207

```
128 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
128 Операция — ;
129 Объявляет — simde__m256_private r_, a_ = simde__m256_to_private(a), b_ = simde__m256_to_private(b), s_ = simde__m256_to_private(simde_x_mm256_flushsubnormal_ps(b));
134 Объявляет — simde__m256i_private c_ = simde__m256i_to_private(c);
136 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
137 Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
137 Фрагмент с неоднозначным синтаксисом — i++)
138 Объявляет — int32_t select = 1;
139 Выбор ветви — switch (simde_math_fpclassifyf(s_.f32[i]))
140   Ветка SIMDE_MATH_FP_NORMAL
141     Записывает в select значение (s_.f32[i] < SIMDE_FLOAT32_C(0.0)) ? 6 : (s_.f32[i] == SIMDE_FLOAT32_C(1.0)) ? 3 : 7
142     Выходит из ближайшего цикла или switch — break;
143   Ветка SIMDE_MATH_FP_ZERO
144     Записывает в select значение 2
145     Выходит из ближайшего цикла или switch — break;
146   Ветка SIMDE_MATH_FP_NAN
147     Записывает в select значение 0
148     Выходит из ближайшего цикла или switch — break;
149   Ветка SIMDE_MATH_FP_INFINITE
150     Записывает в select значение ((s_.f32[i] > SIMDE_FLOAT32_C(0.0)) ? 5 : 4)
151     Выходит из ближайшего цикла или switch — break;
154 Выбор ветви — switch (((c_.i32[i] >> (select << 2)) & 15))
155   Ветка 0
156     Записывает в r_.f32[i] значение a_.f32[i]
157     Выходит из ближайшего цикла или switch — break;
158   Ветка 1
159     Записывает в r_.f32[i] значение b_.f32[i]
160     Выходит из ближайшего цикла или switch — break;
161   Ветка 2
162     Записывает в r_.f32[i] значение SIMDE_MATH_NANF
163     Выходит из ближайшего цикла или switch — break;
164   Ветка 3
165     Записывает в r_.f32[i] значение -SIMDE_MATH_NANF
166     Выходит из ближайшего цикла или switch — break;
167   Ветка 4
168     Записывает в r_.f32[i] значение -SIMDE_MATH_INFINITYF
169     Выходит из ближайшего цикла или switch — break;
170   Ветка 5
171     Записывает в r_.f32[i] значение SIMDE_MATH_INFINITYF
172     Выходит из ближайшего цикла или switch — break;
173   Ветка 6
174     Записывает в r_.f32[i] значение s_.f32[i] < SIMDE_FLOAT32_C(0.0) ? -SIMDE_MATH_INFINITYF : SIMDE_MATH_INFINITYF
175     Выходит из ближайшего цикла или switch — break;
176   Ветка 7
177     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(-0.0)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка 8
180     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(0.0)
181     Выходит из ближайшего цикла или switch — break;
182   Ветка 9
183     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(-1.0)
184     Выходит из ближайшего цикла или switch — break;
185   Ветка 10
186     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(1.0)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка 11
189     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(0.5)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка 12
192     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(90.0)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка 13
195     Записывает в r_.f32[i] значение SIMDE_MATH_PIF / 2
196     Выходит из ближайшего цикла или switch — break;
197   Ветка 14
198     Записывает в r_.f32[i] значение SIMDE_MATH_FLT_MAX
199     Выходит из ближайшего цикла или switch — break;
200   Ветка 15
201     Записывает в r_.f32[i] значение -SIMDE_MATH_FLT_MAX
202     Выходит из ближайшего цикла или switch — break;
206 Возвращает simde__m256_from_private(r_)
```

<a id="sym-2103674"></a>

## simde_mm512_fixupimm_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 238 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_fixupimm_ps(simde__m512 a,simde__m512 b,simde__m512i c,int imm8)
```

Границы Ctags с фрагментами · строки 238–319

```
240 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
240 Операция — ;
241 Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b), s_ = simde__m512_to_private(simde_x_mm512_flushsubnormal_ps(b));
246 Объявляет — simde__m512i_private c_ = simde__m512i_to_private(c);
248 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
249 Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
249 Фрагмент с неоднозначным синтаксисом — i++)
250 Объявляет — int32_t select = 1;
251 Выбор ветви — switch (simde_math_fpclassifyf(s_.f32[i]))
252   Ветка SIMDE_MATH_FP_NORMAL
253     Записывает в select значение (s_.f32[i] < SIMDE_FLOAT32_C(0.0)) ? 6 : (s_.f32[i] == SIMDE_FLOAT32_C(1.0)) ? 3 : 7
254     Выходит из ближайшего цикла или switch — break;
255   Ветка SIMDE_MATH_FP_ZERO
256     Записывает в select значение 2
257     Выходит из ближайшего цикла или switch — break;
258   Ветка SIMDE_MATH_FP_NAN
259     Записывает в select значение 0
260     Выходит из ближайшего цикла или switch — break;
261   Ветка SIMDE_MATH_FP_INFINITE
262     Записывает в select значение ((s_.f32[i] > SIMDE_FLOAT32_C(0.0)) ? 5 : 4)
263     Выходит из ближайшего цикла или switch — break;
266 Выбор ветви — switch (((c_.i32[i] >> (select << 2)) & 15))
267   Ветка 0
268     Записывает в r_.f32[i] значение a_.f32[i]
269     Выходит из ближайшего цикла или switch — break;
270   Ветка 1
271     Записывает в r_.f32[i] значение b_.f32[i]
272     Выходит из ближайшего цикла или switch — break;
273   Ветка 2
274     Записывает в r_.f32[i] значение SIMDE_MATH_NANF
275     Выходит из ближайшего цикла или switch — break;
276   Ветка 3
277     Записывает в r_.f32[i] значение -SIMDE_MATH_NANF
278     Выходит из ближайшего цикла или switch — break;
279   Ветка 4
280     Записывает в r_.f32[i] значение -SIMDE_MATH_INFINITYF
281     Выходит из ближайшего цикла или switch — break;
282   Ветка 5
283     Записывает в r_.f32[i] значение SIMDE_MATH_INFINITYF
284     Выходит из ближайшего цикла или switch — break;
285   Ветка 6
286     Записывает в r_.f32[i] значение s_.f32[i] < SIMDE_FLOAT32_C(0.0) ? -SIMDE_MATH_INFINITYF : SIMDE_MATH_INFINITYF
287     Выходит из ближайшего цикла или switch — break;
288   Ветка 7
289     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(-0.0)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка 8
292     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(0.0)
293     Выходит из ближайшего цикла или switch — break;
294   Ветка 9
295     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(-1.0)
296     Выходит из ближайшего цикла или switch — break;
297   Ветка 10
298     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(1.0)
299     Выходит из ближайшего цикла или switch — break;
300   Ветка 11
301     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(0.5)
302     Выходит из ближайшего цикла или switch — break;
303   Ветка 12
304     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(90.0)
305     Выходит из ближайшего цикла или switch — break;
306   Ветка 13
307     Записывает в r_.f32[i] значение SIMDE_MATH_PIF / 2
308     Выходит из ближайшего цикла или switch — break;
309   Ветка 14
310     Записывает в r_.f32[i] значение SIMDE_MATH_FLT_MAX
311     Выходит из ближайшего цикла или switch — break;
312   Ветка 15
313     Записывает в r_.f32[i] значение -SIMDE_MATH_FLT_MAX
314     Выходит из ближайшего цикла или switch — break;
318 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103675"></a>

## simde_mm_fixupimm_ss

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 350 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fixupimm_ss(simde__m128 a,simde__m128 b,simde__m128i c,int imm8)
```

Границы Ctags с фрагментами · строки 350–424

```
352 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
352 Операция — ;
353 Объявляет — simde__m128_private a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), s_ = simde__m128_to_private(simde_x_mm_flushsubnormal_ps(b));
357 Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c);
359 Объявляет — int32_t select = 1;
360 Выбор ветви — switch (simde_math_fpclassifyf(s_.f32[0]))
361   Ветка SIMDE_MATH_FP_NORMAL
362     Записывает в select значение (s_.f32[0] < SIMDE_FLOAT32_C(0.0)) ? 6 : (s_.f32[0] == SIMDE_FLOAT32_C(1.0)) ? 3 : 7
363     Выходит из ближайшего цикла или switch — break;
364   Ветка SIMDE_MATH_FP_ZERO
365     Записывает в select значение 2
366     Выходит из ближайшего цикла или switch — break;
367   Ветка SIMDE_MATH_FP_NAN
368     Записывает в select значение 0
369     Выходит из ближайшего цикла или switch — break;
370   Ветка SIMDE_MATH_FP_INFINITE
371     Записывает в select значение ((s_.f32[0] > SIMDE_FLOAT32_C(0.0)) ? 5 : 4)
372     Выходит из ближайшего цикла или switch — break;
375 Выбор ветви — switch (((c_.i32[0] >> (select << 2)) & 15))
376   Ветка 0
377     Записывает в b_.f32[0] значение a_.f32[0]
378     Выходит из ближайшего цикла или switch — break;
379   Ветка 2
380     Записывает в b_.f32[0] значение SIMDE_MATH_NANF
381     Выходит из ближайшего цикла или switch — break;
382   Ветка 3
383     Записывает в b_.f32[0] значение -SIMDE_MATH_NANF
384     Выходит из ближайшего цикла или switch — break;
385   Ветка 4
386     Записывает в b_.f32[0] значение -SIMDE_MATH_INFINITYF
387     Выходит из ближайшего цикла или switch — break;
388   Ветка 5
389     Записывает в b_.f32[0] значение SIMDE_MATH_INFINITYF
390     Выходит из ближайшего цикла или switch — break;
391   Ветка 6
392     Записывает в b_.f32[0] значение s_.f32[0] < SIMDE_FLOAT32_C(0.0) ? -SIMDE_MATH_INFINITYF : SIMDE_MATH_INFINITYF
393     Выходит из ближайшего цикла или switch — break;
394   Ветка 7
395     Записывает в b_.f32[0] значение SIMDE_FLOAT32_C(-0.0)
396     Выходит из ближайшего цикла или switch — break;
397   Ветка 8
398     Записывает в b_.f32[0] значение SIMDE_FLOAT32_C(0.0)
399     Выходит из ближайшего цикла или switch — break;
400   Ветка 9
401     Записывает в b_.f32[0] значение SIMDE_FLOAT32_C(-1.0)
402     Выходит из ближайшего цикла или switch — break;
403   Ветка 10
404     Записывает в b_.f32[0] значение SIMDE_FLOAT32_C(1.0)
405     Выходит из ближайшего цикла или switch — break;
406   Ветка 11
407     Записывает в b_.f32[0] значение SIMDE_FLOAT32_C(0.5)
408     Выходит из ближайшего цикла или switch — break;
409   Ветка 12
410     Записывает в b_.f32[0] значение SIMDE_FLOAT32_C(90.0)
411     Выходит из ближайшего цикла или switch — break;
412   Ветка 13
413     Записывает в b_.f32[0] значение SIMDE_MATH_PIF / 2
414     Выходит из ближайшего цикла или switch — break;
415   Ветка 14
416     Записывает в b_.f32[0] значение SIMDE_MATH_FLT_MAX
417     Выходит из ближайшего цикла или switch — break;
418   Ветка 15
419     Записывает в b_.f32[0] значение -SIMDE_MATH_FLT_MAX
420     Выходит из ближайшего цикла или switch — break;
423 Возвращает simde__m128_from_private(b_)
```

<a id="sym-2103676"></a>

## simde_mm_fixupimm_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 455 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fixupimm_pd(simde__m128d a,simde__m128d b,simde__m128i c,int imm8)
```

Границы Ctags с фрагментами · строки 455–536

```
457 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
457 Операция — ;
458 Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), s_ = simde__m128d_to_private(simde_x_mm_flushsubnormal_pd(b));
463 Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c);
465 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
466 Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
466 Фрагмент с неоднозначным синтаксисом — i++)
467 Объявляет — int32_t select = 1;
468 Выбор ветви — switch (simde_math_fpclassify(s_.f64[i]))
469   Ветка SIMDE_MATH_FP_NORMAL
470     Записывает в select значение (s_.f64[i] < SIMDE_FLOAT64_C(0.0)) ? 6 : (s_.f64[i] == SIMDE_FLOAT64_C(1.0)) ? 3 : 7
471     Выходит из ближайшего цикла или switch — break;
472   Ветка SIMDE_MATH_FP_ZERO
473     Записывает в select значение 2
474     Выходит из ближайшего цикла или switch — break;
475   Ветка SIMDE_MATH_FP_NAN
476     Записывает в select значение 0
477     Выходит из ближайшего цикла или switch — break;
478   Ветка SIMDE_MATH_FP_INFINITE
479     Записывает в select значение ((s_.f64[i] > SIMDE_FLOAT64_C(0.0)) ? 5 : 4)
480     Выходит из ближайшего цикла или switch — break;
483 Выбор ветви — switch (((c_.i64[i] >> (select << 2)) & 15))
484   Ветка 0
485     Записывает в r_.f64[i] значение a_.f64[i]
486     Выходит из ближайшего цикла или switch — break;
487   Ветка 1
488     Записывает в r_.f64[i] значение b_.f64[i]
489     Выходит из ближайшего цикла или switch — break;
490   Ветка 2
491     Записывает в r_.f64[i] значение SIMDE_MATH_NAN
492     Выходит из ближайшего цикла или switch — break;
493   Ветка 3
494     Записывает в r_.f64[i] значение -SIMDE_MATH_NAN
495     Выходит из ближайшего цикла или switch — break;
496   Ветка 4
497     Записывает в r_.f64[i] значение -SIMDE_MATH_INFINITY
498     Выходит из ближайшего цикла или switch — break;
499   Ветка 5
500     Записывает в r_.f64[i] значение SIMDE_MATH_INFINITY
501     Выходит из ближайшего цикла или switch — break;
502   Ветка 6
503     Записывает в r_.f64[i] значение s_.f64[i] < SIMDE_FLOAT64_C(0.0) ? -SIMDE_MATH_INFINITY : SIMDE_MATH_INFINITY
504     Выходит из ближайшего цикла или switch — break;
505   Ветка 7
506     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(-0.0)
507     Выходит из ближайшего цикла или switch — break;
508   Ветка 8
509     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(0.0)
510     Выходит из ближайшего цикла или switch — break;
511   Ветка 9
512     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(-1.0)
513     Выходит из ближайшего цикла или switch — break;
514   Ветка 10
515     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(1.0)
516     Выходит из ближайшего цикла или switch — break;
517   Ветка 11
518     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(0.5)
519     Выходит из ближайшего цикла или switch — break;
520   Ветка 12
521     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(90.0)
522     Выходит из ближайшего цикла или switch — break;
523   Ветка 13
524     Записывает в r_.f64[i] значение SIMDE_MATH_PI / 2
525     Выходит из ближайшего цикла или switch — break;
526   Ветка 14
527     Записывает в r_.f64[i] значение SIMDE_MATH_DBL_MAX
528     Выходит из ближайшего цикла или switch — break;
529   Ветка 15
530     Записывает в r_.f64[i] значение -SIMDE_MATH_DBL_MAX
531     Выходит из ближайшего цикла или switch — break;
535 Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2103677"></a>

## simde_mm256_fixupimm_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 567 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_fixupimm_pd(simde__m256d a,simde__m256d b,simde__m256i c,int imm8)
```

Границы Ctags с фрагментами · строки 567–648

```
569 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
569 Операция — ;
570 Объявляет — simde__m256d_private r_, a_ = simde__m256d_to_private(a), b_ = simde__m256d_to_private(b), s_ = simde__m256d_to_private(simde_x_mm256_flushsubnormal_pd(b));
575 Объявляет — simde__m256i_private c_ = simde__m256i_to_private(c);
577 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
578 Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
578 Фрагмент с неоднозначным синтаксисом — i++)
579 Объявляет — int32_t select = 1;
580 Выбор ветви — switch (simde_math_fpclassify(s_.f64[i]))
581   Ветка SIMDE_MATH_FP_NORMAL
582     Записывает в select значение (s_.f64[i] < SIMDE_FLOAT64_C(0.0)) ? 6 : (s_.f64[i] == SIMDE_FLOAT64_C(1.0)) ? 3 : 7
583     Выходит из ближайшего цикла или switch — break;
584   Ветка SIMDE_MATH_FP_ZERO
585     Записывает в select значение 2
586     Выходит из ближайшего цикла или switch — break;
587   Ветка SIMDE_MATH_FP_NAN
588     Записывает в select значение 0
589     Выходит из ближайшего цикла или switch — break;
590   Ветка SIMDE_MATH_FP_INFINITE
591     Записывает в select значение ((s_.f64[i] > SIMDE_FLOAT64_C(0.0)) ? 5 : 4)
592     Выходит из ближайшего цикла или switch — break;
595 Выбор ветви — switch (((c_.i64[i] >> (select << 2)) & 15))
596   Ветка 0
597     Записывает в r_.f64[i] значение a_.f64[i]
598     Выходит из ближайшего цикла или switch — break;
599   Ветка 1
600     Записывает в r_.f64[i] значение b_.f64[i]
601     Выходит из ближайшего цикла или switch — break;
602   Ветка 2
603     Записывает в r_.f64[i] значение SIMDE_MATH_NAN
604     Выходит из ближайшего цикла или switch — break;
605   Ветка 3
606     Записывает в r_.f64[i] значение -SIMDE_MATH_NAN
607     Выходит из ближайшего цикла или switch — break;
608   Ветка 4
609     Записывает в r_.f64[i] значение -SIMDE_MATH_INFINITY
610     Выходит из ближайшего цикла или switch — break;
611   Ветка 5
612     Записывает в r_.f64[i] значение SIMDE_MATH_INFINITY
613     Выходит из ближайшего цикла или switch — break;
614   Ветка 6
615     Записывает в r_.f64[i] значение s_.f64[i] < SIMDE_FLOAT64_C(0.0) ? -SIMDE_MATH_INFINITY : SIMDE_MATH_INFINITY
616     Выходит из ближайшего цикла или switch — break;
617   Ветка 7
618     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(-0.0)
619     Выходит из ближайшего цикла или switch — break;
620   Ветка 8
621     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(0.0)
622     Выходит из ближайшего цикла или switch — break;
623   Ветка 9
624     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(-1.0)
625     Выходит из ближайшего цикла или switch — break;
626   Ветка 10
627     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(1.0)
628     Выходит из ближайшего цикла или switch — break;
629   Ветка 11
630     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(0.5)
631     Выходит из ближайшего цикла или switch — break;
632   Ветка 12
633     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(90.0)
634     Выходит из ближайшего цикла или switch — break;
635   Ветка 13
636     Записывает в r_.f64[i] значение SIMDE_MATH_PI / 2
637     Выходит из ближайшего цикла или switch — break;
638   Ветка 14
639     Записывает в r_.f64[i] значение SIMDE_MATH_DBL_MAX
640     Выходит из ближайшего цикла или switch — break;
641   Ветка 15
642     Записывает в r_.f64[i] значение -SIMDE_MATH_DBL_MAX
643     Выходит из ближайшего цикла или switch — break;
647 Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2103678"></a>

## simde_mm512_fixupimm_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 679 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_fixupimm_pd(simde__m512d a,simde__m512d b,simde__m512i c,int imm8)
```

Границы Ctags с фрагментами · строки 679–760

```
681 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
681 Операция — ;
682 Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b), s_ = simde__m512d_to_private(simde_x_mm512_flushsubnormal_pd(b));
687 Объявляет — simde__m512i_private c_ = simde__m512i_to_private(c);
689 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
690 Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
690 Фрагмент с неоднозначным синтаксисом — i++)
691 Объявляет — int32_t select = 1;
692 Выбор ветви — switch (simde_math_fpclassify(s_.f64[i]))
693   Ветка SIMDE_MATH_FP_NORMAL
694     Записывает в select значение (s_.f64[i] < SIMDE_FLOAT64_C(0.0)) ? 6 : (s_.f64[i] == SIMDE_FLOAT64_C(1.0)) ? 3 : 7
695     Выходит из ближайшего цикла или switch — break;
696   Ветка SIMDE_MATH_FP_ZERO
697     Записывает в select значение 2
698     Выходит из ближайшего цикла или switch — break;
699   Ветка SIMDE_MATH_FP_NAN
700     Записывает в select значение 0
701     Выходит из ближайшего цикла или switch — break;
702   Ветка SIMDE_MATH_FP_INFINITE
703     Записывает в select значение ((s_.f64[i] > SIMDE_FLOAT64_C(0.0)) ? 5 : 4)
704     Выходит из ближайшего цикла или switch — break;
707 Выбор ветви — switch (((c_.i64[i] >> (select << 2)) & 15))
708   Ветка 0
709     Записывает в r_.f64[i] значение a_.f64[i]
710     Выходит из ближайшего цикла или switch — break;
711   Ветка 1
712     Записывает в r_.f64[i] значение b_.f64[i]
713     Выходит из ближайшего цикла или switch — break;
714   Ветка 2
715     Записывает в r_.f64[i] значение SIMDE_MATH_NAN
716     Выходит из ближайшего цикла или switch — break;
717   Ветка 3
718     Записывает в r_.f64[i] значение -SIMDE_MATH_NAN
719     Выходит из ближайшего цикла или switch — break;
720   Ветка 4
721     Записывает в r_.f64[i] значение -SIMDE_MATH_INFINITY
722     Выходит из ближайшего цикла или switch — break;
723   Ветка 5
724     Записывает в r_.f64[i] значение SIMDE_MATH_INFINITY
725     Выходит из ближайшего цикла или switch — break;
726   Ветка 6
727     Записывает в r_.f64[i] значение s_.f64[i] < SIMDE_FLOAT64_C(0.0) ? -SIMDE_MATH_INFINITY : SIMDE_MATH_INFINITY
728     Выходит из ближайшего цикла или switch — break;
729   Ветка 7
730     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(-0.0)
731     Выходит из ближайшего цикла или switch — break;
732   Ветка 8
733     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(0.0)
734     Выходит из ближайшего цикла или switch — break;
735   Ветка 9
736     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(-1.0)
737     Выходит из ближайшего цикла или switch — break;
738   Ветка 10
739     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(1.0)
740     Выходит из ближайшего цикла или switch — break;
741   Ветка 11
742     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(0.5)
743     Выходит из ближайшего цикла или switch — break;
744   Ветка 12
745     Записывает в r_.f64[i] значение SIMDE_FLOAT64_C(90.0)
746     Выходит из ближайшего цикла или switch — break;
747   Ветка 13
748     Записывает в r_.f64[i] значение SIMDE_MATH_PI / 2
749     Выходит из ближайшего цикла или switch — break;
750   Ветка 14
751     Записывает в r_.f64[i] значение SIMDE_MATH_DBL_MAX
752     Выходит из ближайшего цикла или switch — break;
753   Ветка 15
754     Записывает в r_.f64[i] значение -SIMDE_MATH_DBL_MAX
755     Выходит из ближайшего цикла или switch — break;
759 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103679"></a>

## simde_mm_fixupimm_sd

Source/ThirdParty/simde/include/simde/x86/avx512/fixupimm.h, строка 791 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fixupimm_sd(simde__m128d a,simde__m128d b,simde__m128i c,int imm8)
```

Границы Ctags с фрагментами · строки 791–868

```
793 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
793 Операция — ;
794 Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), s_ = simde__m128d_to_private(simde_x_mm_flushsubnormal_pd(b));
798 Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c);
800 Объявляет — int32_t select = 1;
801 Выбор ветви — switch (simde_math_fpclassify(s_.f64[0]))
802   Ветка SIMDE_MATH_FP_NORMAL
803     Записывает в select значение (s_.f64[0] < SIMDE_FLOAT64_C(0.0)) ? 6 : (s_.f64[0] == SIMDE_FLOAT64_C(1.0)) ? 3 : 7
804     Выходит из ближайшего цикла или switch — break;
805   Ветка SIMDE_MATH_FP_ZERO
806     Записывает в select значение 2
807     Выходит из ближайшего цикла или switch — break;
808   Ветка SIMDE_MATH_FP_NAN
809     Записывает в select значение 0
810     Выходит из ближайшего цикла или switch — break;
811   Ветка SIMDE_MATH_FP_INFINITE
812     Записывает в select значение ((s_.f64[0] > SIMDE_FLOAT64_C(0.0)) ? 5 : 4)
813     Выходит из ближайшего цикла или switch — break;
816 Выбор ветви — switch (((c_.i64[0] >> (select << 2)) & 15))
817   Ветка 0
818     Записывает в b_.f64[0] значение a_.f64[0]
819     Выходит из ближайшего цикла или switch — break;
820   Ветка 1
821     Записывает в b_.f64[0] значение b_.f64[0]
822     Выходит из ближайшего цикла или switch — break;
823   Ветка 2
824     Записывает в b_.f64[0] значение SIMDE_MATH_NAN
825     Выходит из ближайшего цикла или switch — break;
826   Ветка 3
827     Записывает в b_.f64[0] значение -SIMDE_MATH_NAN
828     Выходит из ближайшего цикла или switch — break;
829   Ветка 4
830     Записывает в b_.f64[0] значение -SIMDE_MATH_INFINITY
831     Выходит из ближайшего цикла или switch — break;
832   Ветка 5
833     Записывает в b_.f64[0] значение SIMDE_MATH_INFINITY
834     Выходит из ближайшего цикла или switch — break;
835   Ветка 6
836     Записывает в b_.f64[0] значение s_.f64[0] < SIMDE_FLOAT64_C(0.0) ? -SIMDE_MATH_INFINITY : SIMDE_MATH_INFINITY
837     Выходит из ближайшего цикла или switch — break;
838   Ветка 7
839     Записывает в b_.f64[0] значение SIMDE_FLOAT64_C(-0.0)
840     Выходит из ближайшего цикла или switch — break;
841   Ветка 8
842     Записывает в b_.f64[0] значение SIMDE_FLOAT64_C(0.0)
843     Выходит из ближайшего цикла или switch — break;
844   Ветка 9
845     Записывает в b_.f64[0] значение SIMDE_FLOAT64_C(-1.0)
846     Выходит из ближайшего цикла или switch — break;
847   Ветка 10
848     Записывает в b_.f64[0] значение SIMDE_FLOAT64_C(1.0)
849     Выходит из ближайшего цикла или switch — break;
850   Ветка 11
851     Записывает в b_.f64[0] значение SIMDE_FLOAT64_C(0.5)
852     Выходит из ближайшего цикла или switch — break;
853   Ветка 12
854     Записывает в b_.f64[0] значение SIMDE_FLOAT64_C(90.0)
855     Выходит из ближайшего цикла или switch — break;
856   Ветка 13
857     Записывает в b_.f64[0] значение SIMDE_MATH_PI / 2
858     Выходит из ближайшего цикла или switch — break;
859   Ветка 14
860     Записывает в b_.f64[0] значение SIMDE_MATH_DBL_MAX
861     Выходит из ближайшего цикла или switch — break;
862   Ветка 15
863     Записывает в b_.f64[0] значение -SIMDE_MATH_DBL_MAX
864     Выходит из ближайшего цикла или switch — break;
867 Возвращает simde__m128d_from_private(b_)
```

<a id="sym-2103680"></a>

## simde_x_mm_flushsubnormal_ps

Source/ThirdParty/simde/include/simde/x86/avx512/flushsubnormal.h, строка 12 · function

```
simde_x_mm_flushsubnormal_ps(simde__m128 a)
```

AST с фрагментами · строки 12–21

```
13 Объявляет — simde__m128_private a_ = simde__m128_to_private(a);
15 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
16 Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
16 Фрагмент с неоднозначным синтаксисом — i++)
17 Записывает в a_.f32[i] значение simde_math_issubnormalf(a_.f32[i]) ? 0 : a_.f32[i]
20 Возвращает simde__m128_from_private(a_)
```

<a id="sym-2103681"></a>

## simde_x_mm256_flushsubnormal_ps

Source/ThirdParty/simde/include/simde/x86/avx512/flushsubnormal.h, строка 25 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_x_mm256_flushsubnormal_ps(simde__m256 a)
```

AST с фрагментами · строки 25–34

```
26 Объявляет — simde__m256_private a_ = simde__m256_to_private(a);
28 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
29 Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
29 Фрагмент с неоднозначным синтаксисом — i++)
30 Записывает в a_.f32[i] значение simde_math_issubnormalf(a_.f32[i]) ? 0 : a_.f32[i]
33 Возвращает simde__m256_from_private(a_)
```

<a id="sym-2103682"></a>

## simde_x_mm512_flushsubnormal_ps

Source/ThirdParty/simde/include/simde/x86/avx512/flushsubnormal.h, строка 38 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_x_mm512_flushsubnormal_ps(simde__m512 a)
```

AST с фрагментами · строки 38–47

```
39 Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
41 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
42 Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
42 Фрагмент с неоднозначным синтаксисом — i++)
43 Записывает в a_.f32[i] значение simde_math_issubnormalf(a_.f32[i]) ? 0 : a_.f32[i]
46 Возвращает simde__m512_from_private(a_)
```

<a id="sym-2103683"></a>

## simde_x_mm_flushsubnormal_pd

Source/ThirdParty/simde/include/simde/x86/avx512/flushsubnormal.h, строка 51 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_x_mm_flushsubnormal_pd(simde__m128d a)
```

AST с фрагментами · строки 51–60

```
52 Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a);
54 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55 Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
55 Фрагмент с неоднозначным синтаксисом — i++)
56 Записывает в a_.f64[i] значение simde_math_issubnormal(a_.f64[i]) ? 0 : a_.f64[i]
59 Возвращает simde__m128d_from_private(a_)
```

<a id="sym-2103684"></a>

## simde_x_mm256_flushsubnormal_pd

Source/ThirdParty/simde/include/simde/x86/avx512/flushsubnormal.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_x_mm256_flushsubnormal_pd(simde__m256d a)
```

AST с фрагментами · строки 64–73

```
65 Объявляет — simde__m256d_private a_ = simde__m256d_to_private(a);
67 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
68 Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
68 Фрагмент с неоднозначным синтаксисом — i++)
69 Записывает в a_.f64[i] значение simde_math_issubnormal(a_.f64[i]) ? 0 : a_.f64[i]
72 Возвращает simde__m256d_from_private(a_)
```

<a id="sym-2103685"></a>

## simde_x_mm512_flushsubnormal_pd

Source/ThirdParty/simde/include/simde/x86/avx512/flushsubnormal.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_x_mm512_flushsubnormal_pd(simde__m512d a)
```

AST с фрагментами · строки 77–86

```
78 Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
80 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
81 Операция — i < (sizeof(a_.f64) / sizeof(a_.f64[0]))
81 Фрагмент с неоднозначным синтаксисом — i++)
82 Записывает в a_.f64[i] значение simde_math_issubnormal(a_.f64[i]) ? 0 : a_.f64[i]
85 Возвращает simde__m512d_from_private(a_)
```

<a id="sym-2103686"></a>

## simde_mm512_fmadd_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmadd.h, строка 41 · function

```
simde_mm512_fmadd_ps(simde__m512 a,simde__m512 b,simde__m512 c)
```

AST с фрагментами · строки 41–66

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Возвращает _mm512_fmadd_ps(a, b, c)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b), c_ = simde__m512_to_private(c);
51     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
52       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256) / sizeof(r_.m256[0])) ; i++)
53         Записывает в r_.m256[i] значение simde_mm256_fmadd_ps(a_.m256[i], b_.m256[i], c_.m256[i])
55       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
56         Записывает в r_.f32 значение (a_.f32 * b_.f32) + c_.f32
57         Ветка препроцессора — #else
58           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
59           Фрагмент с неоднозначным синтаксисом — i++)
60           Записывает в r_.f32[i] значение (a_.f32[i] * b_.f32[i]) + c_.f32[i]
64     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103687"></a>

## simde_mm512_mask_fmadd_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmadd.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_fmadd_ps(simde__m512 a,simde__mmask16 k,simde__m512 b,simde__m512 c)
```

AST · строки 74–80

```
75 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
76   Возвращает _mm512_mask_fmadd_ps(a, k, b, c)
77   Ветка препроцессора — #else
78     Возвращает simde_mm512_mask_mov_ps(a, k, simde_mm512_fmadd_ps(a, b, c))
```

<a id="sym-2103688"></a>

## simde_mm512_maskz_fmadd_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmadd.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_fmadd_ps(simde__mmask16 k,simde__m512 a,simde__m512 b,simde__m512 c)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
90   Возвращает _mm512_maskz_fmadd_ps(k, a, b, c)
91   Ветка препроцессора — #else
92     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_fmadd_ps(a, b, c))
```

<a id="sym-2103689"></a>

## simde_mm512_fmadd_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmadd.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_fmadd_pd(simde__m512d a,simde__m512d b,simde__m512d c)
```

AST с фрагментами · строки 102–127

```
103 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
104   Возвращает _mm512_fmadd_pd(a, b, c)
105   Ветка препроцессора — #else
106     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b), c_ = simde__m512d_to_private(c);
112     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
113       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256d) / sizeof(r_.m256d[0])) ; i++)
114         Записывает в r_.m256d[i] значение simde_mm256_fmadd_pd(a_.m256d[i], b_.m256d[i], c_.m256d[i])
116       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
117         Записывает в r_.f64 значение (a_.f64 * b_.f64) + c_.f64
118         Ветка препроцессора — #else
119           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
120           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
120           Фрагмент с неоднозначным синтаксисом — i++)
121           Записывает в r_.f64[i] значение (a_.f64[i] * b_.f64[i]) + c_.f64[i]
125     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103690"></a>

## simde_mm256_mask3_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 41 · function

```
simde_mm256_mask3_fmsub_pd(simde__m256d a,simde__m256d b,simde__m256d c,simde__mmask8 k)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
43   Возвращает _mm256_mask3_fmsub_pd(a, b, c, k)
44   Ветка препроцессора — #else
45     Возвращает simde_mm256_mask_mov_pd(c, k, simde_mm256_fmsub_pd(a, b, c))
```

<a id="sym-2103691"></a>

## simde_mm256_mask_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_fmsub_pd(simde__m256d a,simde__mmask8 k,simde__m256d b,simde__m256d c)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
57   Возвращает _mm256_mask_fmsub_pd(a, k, b, c)
58   Ветка препроцессора — #else
59     Возвращает simde_mm256_mask_mov_pd(a, k, simde_mm256_fmsub_pd(a, b, c))
```

<a id="sym-2103692"></a>

## simde_mm256_maskz_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_fmsub_pd(simde__mmask8 k,simde__m256d a,simde__m256d b,simde__m256d c)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
71   Возвращает _mm256_maskz_fmsub_pd(k, a, b, c)
72   Ветка препроцессора — #else
73     Возвращает simde_mm256_maskz_mov_pd(k, simde_mm256_fmsub_pd(a, b, c))
```

<a id="sym-2103693"></a>

## simde_mm_mask3_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask3_fmsub_pd(simde__m128d a,simde__m128d b,simde__m128d c,simde__mmask8 k)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
85   Возвращает _mm_mask3_fmsub_pd(a, b, c, k)
86   Ветка препроцессора — #else
87     Возвращает simde_mm_mask_mov_pd(c, k, simde_mm_fmsub_pd(a, b, c))
```

<a id="sym-2103694"></a>

## simde_mm_mask_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_fmsub_pd(simde__m128d a,simde__mmask8 k,simde__m128d b,simde__m128d c)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
99   Возвращает _mm_mask_fmsub_pd(a, k, b, c)
100   Ветка препроцессора — #else
101     Возвращает simde_mm_mask_mov_pd(a, k, simde_mm_fmsub_pd(a, b, c))
```

<a id="sym-2103695"></a>

## simde_mm_maskz_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_fmsub_pd(simde__mmask8 k,simde__m128d a,simde__m128d b,simde__m128d c)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
113   Возвращает _mm_maskz_fmsub_pd(k, a, b, c)
114   Ветка препроцессора — #else
115     Возвращает simde_mm_maskz_mov_pd(k, simde_mm_fmsub_pd(a, b, c))
```

<a id="sym-2103696"></a>

## simde_mm256_mask3_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask3_fmsub_ps(simde__m256 a,simde__m256 b,simde__m256 c,simde__mmask8 k)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
127   Возвращает _mm256_mask3_fmsub_ps(a, b, c, k)
128   Ветка препроцессора — #else
129     Возвращает simde_mm256_mask_mov_ps(c, k, simde_mm256_fmsub_ps(a, b, c))
```

<a id="sym-2103697"></a>

## simde_mm256_mask_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_fmsub_ps(simde__m256 a,simde__mmask8 k,simde__m256 b,simde__m256 c)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
141   Возвращает _mm256_mask_fmsub_ps(a, k, b, c)
142   Ветка препроцессора — #else
143     Возвращает simde_mm256_mask_mov_ps(a, k, simde_mm256_fmsub_ps(a, b, c))
```

<a id="sym-2103698"></a>

## simde_mm256_maskz_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_fmsub_ps(simde__mmask8 k,simde__m256 a,simde__m256 b,simde__m256 c)
```

AST · строки 153–159

```
154 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
155   Возвращает _mm256_maskz_fmsub_ps(k, a, b, c)
156   Ветка препроцессора — #else
157     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_fmsub_ps(a, b, c))
```

<a id="sym-2103699"></a>

## simde_mm_mask3_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask3_fmsub_ps(simde__m128 a,simde__m128 b,simde__m128 c,simde__mmask8 k)
```

AST · строки 167–173

```
168 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
169   Возвращает _mm_mask3_fmsub_ps(a, b, c, k)
170   Ветка препроцессора — #else
171     Возвращает simde_mm_mask_mov_ps(c, k, simde_mm_fmsub_ps(a, b, c))
```

<a id="sym-2103700"></a>

## simde_mm_mask_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_fmsub_ps(simde__m128 a,simde__mmask8 k,simde__m128 b,simde__m128 c)
```

AST · строки 181–187

```
182 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
183   Возвращает _mm_mask_fmsub_ps(a, k, b, c)
184   Ветка препроцессора — #else
185     Возвращает simde_mm_mask_mov_ps(a, k, simde_mm_fmsub_ps(a, b, c))
```

<a id="sym-2103701"></a>

## simde_mm_maskz_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_fmsub_ps(simde__mmask8 k,simde__m128 a,simde__m128 b,simde__m128 c)
```

AST · строки 195–201

```
196 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
197   Возвращает _mm_maskz_fmsub_ps(k, a, b, c)
198   Ветка препроцессора — #else
199     Возвращает simde_mm_maskz_mov_ps(k, simde_mm_fmsub_ps(a, b, c))
```

<a id="sym-2103702"></a>

## simde_mm512_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_fmsub_ps(simde__m512 a,simde__m512 b,simde__m512 c)
```

AST с фрагментами · строки 209–234

```
210 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
211   Возвращает _mm512_fmsub_ps(a, b, c)
212   Ветка препроцессора — #else
213     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b), c_ = simde__m512_to_private(c);
219     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
220       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256) / sizeof(r_.m256[0])) ; i++)
221         Записывает в r_.m256[i] значение simde_mm256_fmsub_ps(a_.m256[i], b_.m256[i], c_.m256[i])
223       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
224         Записывает в r_.f32 значение (a_.f32 * b_.f32) - c_.f32
225         Ветка препроцессора — #else
226           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
227           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
227           Фрагмент с неоднозначным синтаксисом — i++)
228           Записывает в r_.f32[i] значение (a_.f32[i] * b_.f32[i]) - c_.f32[i]
232     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103703"></a>

## simde_mm512_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fmsub.h, строка 242 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_fmsub_pd(simde__m512d a,simde__m512d b,simde__m512d c)
```

AST с фрагментами · строки 242–267

```
243 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
244   Возвращает _mm512_fmsub_pd(a, b, c)
245   Ветка препроцессора — #else
246     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b), c_ = simde__m512d_to_private(c);
252     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
253       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256d) / sizeof(r_.m256d[0])) ; i++)
254         Записывает в r_.m256d[i] значение simde_mm256_fmsub_pd(a_.m256d[i], b_.m256d[i], c_.m256d[i])
256       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
257         Записывает в r_.f64 значение (a_.f64 * b_.f64) - c_.f64
258         Ветка препроцессора — #else
259           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
260           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
260           Фрагмент с неоднозначным синтаксисом — i++)
261           Записывает в r_.f64[i] значение (a_.f64[i] * b_.f64[i]) - c_.f64[i]
265     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103704"></a>

## simde_mm512_fnmadd_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fnmadd.h, строка 41 · function

```
simde_mm512_fnmadd_ps(simde__m512 a,simde__m512 b,simde__m512 c)
```

AST с фрагментами · строки 41–66

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Возвращает _mm512_fnmadd_ps(a, b, c)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b), c_ = simde__m512_to_private(c);
51     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
52       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256) / sizeof(r_.m256[0])) ; i++)
53         Записывает в r_.m256[i] значение simde_mm256_fnmadd_ps(a_.m256[i], b_.m256[i], c_.m256[i])
55       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
56         Записывает в r_.f32 значение -(a_.f32 * b_.f32) + c_.f32
57         Ветка препроцессора — #else
58           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
59           Фрагмент с неоднозначным синтаксисом — i++)
60           Записывает в r_.f32[i] значение -(a_.f32[i] * b_.f32[i]) + c_.f32[i]
64     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103705"></a>

## simde_mm512_fnmadd_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fnmadd.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_fnmadd_pd(simde__m512d a,simde__m512d b,simde__m512d c)
```

AST с фрагментами · строки 74–99

```
75 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
76   Возвращает _mm512_fnmadd_pd(a, b, c)
77   Ветка препроцессора — #else
78     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b), c_ = simde__m512d_to_private(c);
84     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
85       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256d) / sizeof(r_.m256d[0])) ; i++)
86         Записывает в r_.m256d[i] значение simde_mm256_fnmadd_pd(a_.m256d[i], b_.m256d[i], c_.m256d[i])
88       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
89         Записывает в r_.f64 значение -(a_.f64 * b_.f64) + c_.f64
90         Ветка препроцессора — #else
91           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
92           Фрагмент с неоднозначным синтаксисом — i++)
93           Записывает в r_.f64[i] значение -(a_.f64[i] * b_.f64[i]) + c_.f64[i]
97     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103706"></a>

## simde_mm512_fnmsub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/fnmsub.h, строка 41 · function

```
simde_mm512_fnmsub_ps(simde__m512 a,simde__m512 b,simde__m512 c)
```

AST с фрагментами · строки 41–66

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Возвращает _mm512_fnmsub_ps(a, b, c)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b), c_ = simde__m512_to_private(c);
51     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
52       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256) / sizeof(r_.m256[0])) ; i++)
53         Записывает в r_.m256[i] значение simde_mm256_fnmsub_ps(a_.m256[i], b_.m256[i], c_.m256[i])
55       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
56         Записывает в r_.f32 значение -(a_.f32 * b_.f32) - c_.f32
57         Ветка препроцессора — #else
58           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
59           Фрагмент с неоднозначным синтаксисом — i++)
60           Записывает в r_.f32[i] значение -(a_.f32[i] * b_.f32[i]) - c_.f32[i]
64     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103707"></a>

## simde_mm512_fnmsub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/fnmsub.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_fnmsub_pd(simde__m512d a,simde__m512d b,simde__m512d c)
```

AST с фрагментами · строки 74–99

```
75 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
76   Возвращает _mm512_fnmsub_pd(a, b, c)
77   Ветка препроцессора — #else
78     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b), c_ = simde__m512d_to_private(c);
84     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
85       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256d) / sizeof(r_.m256d[0])) ; i++)
86         Записывает в r_.m256d[i] значение simde_mm256_fnmsub_pd(a_.m256d[i], b_.m256d[i], c_.m256d[i])
88       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
89         Записывает в r_.f64 значение -(a_.f64 * b_.f64) - c_.f64
90         Ветка препроцессора — #else
91           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
92           Фрагмент с неоднозначным синтаксисом — i++)
93           Записывает в r_.f64[i] значение -(a_.f64[i] * b_.f64[i]) - c_.f64[i]
97     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103708"></a>

## simde_mm256_fpclass_ps_mask

Source/ThirdParty/simde/include/simde/x86/avx512/fpclass.h, строка 38 · function

```
simde_mm256_fpclass_ps_mask(simde__m256 a,int imm8)
```

Границы Ctags · строки 38–47

```
40 Объявляет — simde__mmask8 r = 0;
41 Объявляет — simde__m256_private a_ = simde__m256_to_private(a);
43 Цикл — for (size_t i = 0 ; i < (sizeof(a_.f32) / sizeof(a_.f32[0])) ; i++)
44   Обновляет r операцией |= с simde_math_fpclassf(a_.f32[i], imm8) ? (UINT8_C(1) << i) : 0
46 Возвращает r
```

<a id="sym-2103709"></a>

## simde_mm512_fpclass_ph_mask

Source/ThirdParty/simde/include/simde/x86/avx512/fpclass.h, строка 58 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_fpclass_ph_mask(simde__m512h a,int imm8)
```

Границы Ctags · строки 58–67

```
60 Объявляет — simde__mmask32 r = 0;
61 Объявляет — simde__m512h_private a_ = simde__m512h_to_private(a);
63 Цикл — for (size_t i = 0 ; i < (sizeof(a_.f16) / sizeof(a_.f16[0])) ; i++)
64   Обновляет r операцией |= с simde_fpclasshf(a_.f16[i], imm8) ? (UINT8_C(1) << i) : 0
66 Возвращает r
```

<a id="sym-2103710"></a>

## simde_mm512_fpclass_pd_mask

Source/ThirdParty/simde/include/simde/x86/avx512/fpclass.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_fpclass_pd_mask(simde__m512d a,int imm8)
```

Границы Ctags · строки 78–87

```
80 Объявляет — simde__mmask8 r = 0;
81 Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
83 Цикл — for (size_t i = 0 ; i < (sizeof(a_.f64) / sizeof(a_.f64[0])) ; i++)
84   Обновляет r операцией |= с simde_math_fpclass(a_.f64[i], imm8) ? (UINT8_C(1) << i) : 0
86 Возвращает r
```

<a id="sym-2103711"></a>

## simde_mm512_i32gather_ps

Source/ThirdParty/simde/include/simde/x86/avx512/gather.h, строка 40 · function

```
simde_mm512_i32gather_ps(simde__m512i vindex,const void * base_addr,const int32_t scale)
```

Границы Ctags с фрагментами · строки 40–56

```
43 Объявляет — simde__m512i_private vindex_ = simde__m512i_to_private(vindex);
44 Объявляет — simde__m512_private r_ = simde__m512_to_private(simde_mm512_setzero_ps());
45 Объявляет — const uint8_t* addr = HEDLEY_REINTERPRET_CAST(const uint8_t*, base_addr);
47 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
48 Операция — i < (sizeof(vindex_.i32) / sizeof(vindex_.i32[0]))
48 Фрагмент с неоднозначным синтаксисом — i++)
49 Объявляет — const uint8_t* src = addr + (HEDLEY_STATIC_CAST(size_t , vindex_.i32[i]) * HEDLEY_STATIC_CAST(size_t , scale));
50 Объявляет — simde_float32 dst;
51 Вызывает simde_memcpy(&dst, src, sizeof(dst))
52 Записывает в r_.f32[i] значение dst
55 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103712"></a>

## simde_mm512_i64gather_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/gather.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm512_i64gather_epi32(simde__m512i vindex,const void * base_addr,const int32_t scale)
```

Границы Ctags с фрагментами · строки 77–95

```
80 Объявляет — simde__m512i_private vindex_;
81 Объявляет — simde__m256i_private r_;
82 Записывает в vindex_ значение simde__m512i_to_private(vindex)
83 Записывает в r_ значение simde__m256i_to_private(simde_mm256_setzero_si256())
84 Объявляет — const uint8_t* addr = HEDLEY_REINTERPRET_CAST(const uint8_t*, base_addr);
86 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
87 Операция — i < (sizeof(vindex_.i64) / sizeof(vindex_.i64[0]))
87 Фрагмент с неоднозначным синтаксисом — i++)
88 Объявляет — const uint8_t* src = addr + (HEDLEY_STATIC_CAST(size_t , vindex_.i64[i]) * HEDLEY_STATIC_CAST(size_t , scale));
89 Объявляет — int32_t dst;
90 Вызывает simde_memcpy(&dst, src, sizeof(dst))
91 Записывает в r_.i32[i] значение dst
94 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103713"></a>

## simde_mm512_i64gather_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/gather.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_i64gather_epi64(simde__m512i vindex,const void * base_addr,const int32_t scale)
```

Границы Ctags с фрагментами · строки 126–143

```
129 Объявляет — simde__m512i_private vindex_ = simde__m512i_to_private(vindex), r_ = simde__m512i_to_private(simde_mm512_setzero_si512());
132 Объявляет — const uint8_t* addr = HEDLEY_REINTERPRET_CAST(const uint8_t*, base_addr);
134 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
135 Операция — i < (sizeof(vindex_.i64) / sizeof(vindex_.i64[0]))
135 Фрагмент с неоднозначным синтаксисом — i++)
136 Объявляет — const uint8_t* src = addr + (HEDLEY_STATIC_CAST(size_t , vindex_.i64[i]) * HEDLEY_STATIC_CAST(size_t , scale));
137 Объявляет — int64_t dst;
138 Вызывает simde_memcpy(&dst, src, sizeof(dst))
139 Записывает в r_.i64[i] значение dst
142 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103714"></a>

## simde_mm512_i64gather_pd

Source/ThirdParty/simde/include/simde/x86/avx512/gather.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_i64gather_pd(simde__m512i vindex,const void * base_addr,const int32_t scale)
```

Границы Ctags с фрагментами · строки 174–192

```
177 Объявляет — simde__m512i_private vindex_;
178 Объявляет — simde__m512d_private r_;
179 Записывает в vindex_ значение simde__m512i_to_private(vindex)
180 Записывает в r_ значение simde__m512d_to_private(simde_mm512_setzero_pd())
181 Объявляет — const uint8_t* addr = HEDLEY_REINTERPRET_CAST(const uint8_t*, base_addr);
183 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
184 Операция — i < (sizeof(vindex_.i64) / sizeof(vindex_.i64[0]))
184 Фрагмент с неоднозначным синтаксисом — i++)
185 Объявляет — const uint8_t* src = addr + (HEDLEY_STATIC_CAST(size_t , vindex_.i64[i]) * HEDLEY_STATIC_CAST(size_t , scale));
186 Объявляет — simde_float64 dst;
187 Вызывает simde_memcpy(&dst, src, sizeof(dst))
188 Записывает в r_.f64[i] значение dst
191 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103715"></a>

## simde_mm512_i64gather_ps

Source/ThirdParty/simde/include/simde/x86/avx512/gather.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm512_i64gather_ps(simde__m512i vindex,const void * base_addr,const int32_t scale)
```

Границы Ctags с фрагментами · строки 223–241

```
226 Объявляет — simde__m512i_private vindex_;
227 Объявляет — simde__m256_private r_;
228 Записывает в vindex_ значение simde__m512i_to_private(vindex)
229 Записывает в r_ значение simde__m256_to_private(simde_mm256_setzero_ps())
230 Объявляет — const uint8_t* addr = HEDLEY_REINTERPRET_CAST(const uint8_t*, base_addr);
232 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
233 Операция — i < (sizeof(vindex_.i64) / sizeof(vindex_.i64[0]))
233 Фрагмент с неоднозначным синтаксисом — i++)
234 Объявляет — const uint8_t* src = addr + (HEDLEY_STATIC_CAST(size_t , vindex_.i64[i]) * HEDLEY_STATIC_CAST(size_t , scale));
235 Объявляет — simde_float32 dst;
236 Вызывает simde_memcpy(&dst, src, sizeof(dst))
237 Записывает в r_.f32[i] значение dst
240 Возвращает simde__m256_from_private(r_)
```

<a id="sym-2103716"></a>

## simde_mm512_insertf32x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 41 · function

```
simde_mm512_insertf32x4(simde__m512 a,simde__m128 b,int imm8)
```

Границы Ctags · строки 41–60

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
44   Объявляет — simde__m512 r;
45   Выбор ветви — switch(imm8)
46     Ветка 0
46       Записывает в r значение _mm512_insertf32x4(a, b, 0)
46       Выходит из ближайшего цикла или switch — break;
47     Ветка 1
47       Записывает в r значение _mm512_insertf32x4(a, b, 1)
47       Выходит из ближайшего цикла или switch — break;
48     Ветка 2
48       Записывает в r значение _mm512_insertf32x4(a, b, 2)
48       Выходит из ближайшего цикла или switch — break;
49     Ветка 3
49       Записывает в r значение _mm512_insertf32x4(a, b, 3)
49       Выходит из ближайшего цикла или switch — break;
50     Ветка default
50       Вызывает HEDLEY_UNREACHABLE()
50       Записывает в r значение simde_mm512_setzero_ps()
50       Выходит из ближайшего цикла или switch — break;
52   Возвращает r
53   Ветка препроцессора — #else
54     Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
56     Записывает в a_.m128[imm8 & 3] значение b
58     Возвращает simde__m512_from_private(a_)
```

<a id="sym-2103717"></a>

## simde_mm512_mask_insertf32x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_insertf32x4(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m128 b,int imm8)
```

Границы Ctags · строки 68–79

```
70 Объявляет — simde__m512 r;
72 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0))
73   Вызывает SIMDE_CONSTIFY_4_(_mm512_mask_insertf32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, src, k, a, b)
74   Возвращает r
75   Ветка препроцессора — #else
76     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_insertf32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, a, b)
77     Возвращает simde_mm512_mask_mov_ps(src, k, r)
```

<a id="sym-2103718"></a>

## simde_mm512_maskz_insertf32x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_insertf32x4(simde__mmask16 k,simde__m512 a,simde__m128 b,int imm8)
```

Границы Ctags · строки 87–98

```
89 Объявляет — simde__m512 r;
91 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0))
92   Вызывает SIMDE_CONSTIFY_4_(_mm512_maskz_insertf32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, k, a, b)
93   Возвращает r
94   Ветка препроцессора — #else
95     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_insertf32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, a, b)
96     Возвращает simde_mm512_maskz_mov_ps(k, r)
```

<a id="sym-2103719"></a>

## simde_mm512_insertf64x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_insertf64x4(simde__m512d a,simde__m256d b,int imm8)
```

Границы Ctags · строки 106–113

```
108 Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
110 Записывает в a_.m256d[imm8 & 1] значение b
112 Возвращает simde__m512d_from_private(a_)
```

<a id="sym-2103720"></a>

## simde_mm512_mask_insertf64x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_insertf64x4(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m256d b,int imm8)
```

Границы Ctags · строки 124–135

```
126 Объявляет — simde__m512d r;
128 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
129   Вызывает SIMDE_CONSTIFY_2_(_mm512_mask_insertf64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, src, k, a, b)
130   Возвращает r
131   Ветка препроцессора — #else
132     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_insertf64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, a, b)
133     Возвращает simde_mm512_mask_mov_pd(src, k, r)
```

<a id="sym-2103721"></a>

## simde_mm512_maskz_insertf64x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_insertf64x4(simde__mmask8 k,simde__m512d a,simde__m256d b,int imm8)
```

Границы Ctags · строки 143–154

```
145 Объявляет — simde__m512d r;
147 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
148   Вызывает SIMDE_CONSTIFY_2_(_mm512_maskz_insertf64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, k, a, b)
149   Возвращает r
150   Ветка препроцессора — #else
151     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_insertf64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, a, b)
152     Возвращает simde_mm512_maskz_mov_pd(k, r)
```

<a id="sym-2103722"></a>

## simde_mm512_inserti32x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_inserti32x4(simde__m512i a,simde__m128i b,int imm8)
```

Границы Ctags · строки 162–169

```
164 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
166 Записывает в a_.m128i[imm8 & 3] значение b
168 Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103723"></a>

## simde_mm512_mask_inserti32x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 180 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_inserti32x4(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m128i b,int imm8)
```

Границы Ctags · строки 180–191

```
182 Объявляет — simde__m512i r;
184 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0))
185   Вызывает SIMDE_CONSTIFY_4_(_mm512_mask_inserti32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, src, k, a, b)
186   Возвращает r
187   Ветка препроцессора — #else
188     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_inserti32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, a, b)
189     Возвращает simde_mm512_mask_mov_epi32(src, k, r)
```

<a id="sym-2103724"></a>

## simde_mm512_maskz_inserti32x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_inserti32x4(simde__mmask16 k,simde__m512i a,simde__m128i b,int imm8)
```

Границы Ctags · строки 199–210

```
201 Объявляет — simde__m512i r;
203 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0))
204   Вызывает SIMDE_CONSTIFY_4_(_mm512_maskz_inserti32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, k, a, b)
205   Возвращает r
206   Ветка препроцессора — #else
207     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_inserti32x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, a, b)
208     Возвращает simde_mm512_maskz_mov_epi32(k, r)
```

<a id="sym-2103725"></a>

## simde_mm512_inserti64x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 218 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_inserti64x4(simde__m512i a,simde__m256i b,int imm8)
```

Границы Ctags · строки 218–225

```
220 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
222 Записывает в a_.m256i[imm8 & 1] значение b
224 Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103726"></a>

## simde_mm512_mask_inserti64x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_inserti64x4(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m256i b,int imm8)
```

Границы Ctags · строки 236–247

```
238 Объявляет — simde__m512i r;
240 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
241   Вызывает SIMDE_CONSTIFY_2_(_mm512_mask_inserti64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, src, k, a, b)
242   Возвращает r
243   Ветка препроцессора — #else
244     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_inserti64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, a, b)
245     Возвращает simde_mm512_mask_mov_epi64(src, k, r)
```

<a id="sym-2103727"></a>

## simde_mm512_maskz_inserti64x4

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_inserti64x4(simde__mmask8 k,simde__m512i a,simde__m256i b,int imm8)
```

Границы Ctags · строки 255–266

```
257 Объявляет — simde__m512i r;
259 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
260   Вызывает SIMDE_CONSTIFY_2_(_mm512_maskz_inserti64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, k, a, b)
261   Возвращает r
262   Ветка препроцессора — #else
263     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_inserti64x4, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, a, b)
264     Возвращает simde_mm512_maskz_mov_epi64(k, r)
```

<a id="sym-2103728"></a>

## simde_mm512_insertf32x8

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 274 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_insertf32x8(simde__m512 a,simde__m256 b,int imm8)
```

Границы Ctags · строки 274–281

```
276 Объявляет — simde__m512_private a_ = simde__m512_to_private(a);
278 Записывает в a_.m256[imm8 & 1] значение b
280 Возвращает simde__m512_from_private(a_)
```

<a id="sym-2103729"></a>

## simde_mm512_mask_insertf32x8

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 292 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_insertf32x8(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m256 b,const int imm8)
```

AST · строки 292–302

```
293 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
294   Объявляет — simde__m512 r;
295   Вызывает SIMDE_CONSTIFY_2_(_mm512_mask_insertf32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, src, k, a, b)
296   Возвращает r
297   Ветка препроцессора — #else
298     Объявляет — simde__m512 r;
299     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_insertf32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, a, b)
300     Возвращает simde_mm512_mask_mov_ps(src, k, r)
```

<a id="sym-2103730"></a>

## simde_mm512_maskz_insertf32x8

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_insertf32x8(simde__mmask16 k,simde__m512 a,simde__m256 b,const int imm8)
```

AST · строки 310–320

```
311 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
312   Объявляет — simde__m512 r;
313   Вызывает SIMDE_CONSTIFY_2_(_mm512_maskz_insertf32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, k, a, b)
314   Возвращает r
315   Ветка препроцессора — #else
316     Объявляет — simde__m512 r;
317     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_insertf32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_ps ()), imm8, a, b)
318     Возвращает simde_mm512_maskz_mov_ps(k, r)
```

<a id="sym-2103731"></a>

## simde_mm512_insertf64x2

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 328 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_insertf64x2(simde__m512d a,simde__m128d b,int imm8)
```

Границы Ctags · строки 328–335

```
330 Объявляет — simde__m512d_private a_ = simde__m512d_to_private(a);
332 Записывает в a_.m128d[imm8 & 3] значение b
334 Возвращает simde__m512d_from_private(a_)
```

<a id="sym-2103732"></a>

## simde_mm512_mask_insertf64x2

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 346 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_insertf64x2(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m128d b,const int imm8)
```

AST · строки 346–356

```
347 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
348   Объявляет — simde__m512d r;
349   Вызывает SIMDE_CONSTIFY_4_(_mm512_mask_insertf64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, src, k, a, b)
350   Возвращает r
351   Ветка препроцессора — #else
352     Объявляет — simde__m512d r;
353     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_insertf64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, a, b)
354     Возвращает simde_mm512_mask_mov_pd(src, k, r)
```

<a id="sym-2103733"></a>

## simde_mm512_maskz_insertf64x2

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 364 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_insertf64x2(simde__mmask8 k,simde__m512d a,simde__m128d b,const int imm8)
```

AST · строки 364–374

```
365 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
366   Объявляет — simde__m512d r;
367   Вызывает SIMDE_CONSTIFY_4_(_mm512_maskz_insertf64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, k, a, b)
368   Возвращает r
369   Ветка препроцессора — #else
370     Объявляет — simde__m512d r;
371     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_insertf64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_pd ()), imm8, a, b)
372     Возвращает simde_mm512_maskz_mov_pd(k, r)
```

<a id="sym-2103734"></a>

## simde_mm512_inserti32x8

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 382 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_inserti32x8(simde__m512i a,simde__m256i b,int imm8)
```

Границы Ctags · строки 382–389

```
384 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
386 Записывает в a_.m256i[imm8 & 1] значение b
388 Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103735"></a>

## simde_mm512_mask_inserti32x8

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 400 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_inserti32x8(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m256i b,const int imm8)
```

AST · строки 400–410

```
401 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
402   Объявляет — simde__m512i r;
403   Вызывает SIMDE_CONSTIFY_2_(_mm512_mask_inserti32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_epi32 ()), imm8, src, k, a, b)
404   Возвращает r
405   Ветка препроцессора — #else
406     Объявляет — simde__m512i r;
407     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_inserti32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_epi32 ()), imm8, a, b)
408     Возвращает simde_mm512_mask_mov_epi32(src, k, r)
```

<a id="sym-2103736"></a>

## simde_mm512_maskz_inserti32x8

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 418 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_inserti32x8(simde__mmask16 k,simde__m512i a,simde__m256i b,const int imm8)
```

AST · строки 418–428

```
419 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
420   Объявляет — simde__m512i r;
421   Вызывает SIMDE_CONSTIFY_2_(_mm512_maskz_inserti32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_epi32 ()), imm8, k, a, b)
422   Возвращает r
423   Ветка препроцессора — #else
424     Объявляет — simde__m512i r;
425     Вызывает SIMDE_CONSTIFY_2_(simde_mm512_inserti32x8, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_epi32 ()), imm8, a, b)
426     Возвращает simde_mm512_maskz_mov_epi32(k, r)
```

<a id="sym-2103737"></a>

## simde_mm512_inserti64x2

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 436 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_inserti64x2(simde__m512i a,simde__m128i b,int imm8)
```

Границы Ctags · строки 436–443

```
438 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
440 Записывает в a_.m128i[imm8 & 3] значение b
442 Возвращает simde__m512i_from_private(a_)
```

<a id="sym-2103738"></a>

## simde_mm512_mask_inserti64x2

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_inserti64x2(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m128i b,const int imm8)
```

AST · строки 454–464

```
455 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
456   Объявляет — simde__m512i r;
457   Вызывает SIMDE_CONSTIFY_4_(_mm512_mask_inserti64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, src, k, a, b)
458   Возвращает r
459   Ветка препроцессора — #else
460     Объявляет — simde__m512i r;
461     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_inserti64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, a, b)
462     Возвращает simde_mm512_mask_mov_epi64(src, k, r)
```

<a id="sym-2103739"></a>

## simde_mm512_maskz_inserti64x2

Source/ThirdParty/simde/include/simde/x86/avx512/insert.h, строка 472 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_inserti64x2(simde__mmask8 k,simde__m512i a,simde__m128i b,const int imm8)
```

AST · строки 472–482

```
473 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
474   Объявляет — simde__m512i r;
475   Вызывает SIMDE_CONSTIFY_4_(_mm512_maskz_inserti64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, k, a, b)
476   Возвращает r
477   Ветка препроцессора — #else
478     Объявляет — simde__m512i r;
479     Вызывает SIMDE_CONSTIFY_4_(simde_mm512_inserti64x2, r, (HEDLEY_UNREACHABLE(), simde_mm512_setzero_si512 ()), imm8, a, b)
480     Возвращает simde_mm512_maskz_mov_epi64(k, r)
```

<a id="sym-2103740"></a>

## simde_mm512_kand

Source/ThirdParty/simde/include/simde/x86/avx512/kand.h, строка 38 · function

```
simde_mm512_kand(simde__mmask16 a,simde__mmask16 b)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
40   Возвращает _mm512_kand(a, b)
41   Ветка препроцессора — #else
42     Возвращает a & b
```

<a id="sym-2103741"></a>

## simde_knot_mask8

Source/ThirdParty/simde/include/simde/x86/avx512/knot.h, строка 38 · function

```
simde_knot_mask8(simde__mmask8 a)
```

AST · строки 38–46

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) \
42   Возвращает _knot_mask8(a)
43   Ветка препроцессора — #else
44     Возвращает ~a
```

<a id="sym-2103742"></a>

## simde_knot_mask16

Source/ThirdParty/simde/include/simde/x86/avx512/knot.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_knot_mask16(simde__mmask16 a)
```

AST · строки 54–62

```
55 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) \
58   Возвращает _knot_mask16(a)
59   Ветка препроцессора — #else
60     Возвращает ~a
```

<a id="sym-2103743"></a>

## simde_knot_mask32

Source/ThirdParty/simde/include/simde/x86/avx512/knot.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_knot_mask32(simde__mmask32 a)
```

AST · строки 73–81

```
74 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) \
77   Возвращает _knot_mask32(a)
78   Ветка препроцессора — #else
79     Возвращает ~a
```

<a id="sym-2103744"></a>

## simde_knot_mask64

Source/ThirdParty/simde/include/simde/x86/avx512/knot.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_knot_mask64(simde__mmask64 a)
```

AST · строки 89–97

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) \
93   Возвращает _knot_mask64(a)
94   Ветка препроцессора — #else
95     Возвращает ~a
```

<a id="sym-2103745"></a>

## simde_kshiftli_mask16

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 39 · function

```
simde_kshiftli_mask16(simde__mmask16 a,unsigned int count)
```

Границы Ctags · строки 39–42

```
41 Возвращает HEDLEY_STATIC_CAST(simde__mmask16, (count <= 15) ? (a << count) : 0)
```

<a id="sym-2103746"></a>

## simde_kshiftli_mask32

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_kshiftli_mask32(simde__mmask32 a,unsigned int count)
```

Границы Ctags · строки 53–56

```
55 Возвращает (count <= 31) ? (a << count) : 0
```

<a id="sym-2103747"></a>

## simde_kshiftli_mask64

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_kshiftli_mask64(simde__mmask64 a,unsigned int count)
```

Границы Ctags · строки 67–70

```
69 Возвращает (count <= 63) ? (a << count) : 0
```

<a id="sym-2103748"></a>

## simde_kshiftli_mask8

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_kshiftli_mask8(simde__mmask8 a,unsigned int count)
```

Границы Ctags · строки 81–84

```
83 Возвращает HEDLEY_STATIC_CAST(simde__mmask8, (count <= 7) ? (a << count) : 0)
```

<a id="sym-2103749"></a>

## simde_kshiftri_mask16

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_kshiftri_mask16(simde__mmask16 a,unsigned int count)
```

Границы Ctags · строки 95–98

```
97 Возвращает HEDLEY_STATIC_CAST(simde__mmask16, (count <= 15) ? (a >> count) : 0)
```

<a id="sym-2103750"></a>

## simde_kshiftri_mask32

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_kshiftri_mask32(simde__mmask32 a,unsigned int count)
```

Границы Ctags · строки 109–112

```
111 Возвращает (count <= 31) ? (a >> count) : 0
```

<a id="sym-2103751"></a>

## simde_kshiftri_mask64

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_kshiftri_mask64(simde__mmask64 a,unsigned int count)
```

Границы Ctags · строки 123–126

```
125 Возвращает (count <= 63) ? (a >> count) : 0
```

<a id="sym-2103752"></a>

## simde_kshiftri_mask8

Source/ThirdParty/simde/include/simde/x86/avx512/kshift.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_kshiftri_mask8(simde__mmask8 a,unsigned int count)
```

Границы Ctags · строки 137–140

```
139 Возвращает HEDLEY_STATIC_CAST(simde__mmask8, (count <= 7) ? (a >> count) : 0)
```

<a id="sym-2103753"></a>

## simde_kxor_mask8

Source/ThirdParty/simde/include/simde/x86/avx512/kxor.h, строка 38 · function

```
simde_kxor_mask8(simde__mmask8 a,simde__mmask8 b)
```

AST · строки 38–46

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) \
42   Возвращает _kxor_mask8(a, b)
43   Ветка препроцессора — #else
44     Возвращает a^b
```

<a id="sym-2103754"></a>

## simde_kxor_mask16

Source/ThirdParty/simde/include/simde/x86/avx512/kxor.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_kxor_mask16(simde__mmask16 a,simde__mmask16 b)
```

AST · строки 54–62

```
55 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) \
58   Возвращает _kxor_mask16(a, b)
59   Ветка препроцессора — #else
60     Возвращает a^b
```

<a id="sym-2103755"></a>

## simde_kxor_mask32

Source/ThirdParty/simde/include/simde/x86/avx512/kxor.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_kxor_mask32(simde__mmask32 a,simde__mmask32 b)
```

AST · строки 74–82

```
75 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) \
78   Возвращает _kxor_mask32(a, b)
79   Ветка препроцессора — #else
80     Возвращает a^b
```

<a id="sym-2103756"></a>

## simde_kxor_mask64

Source/ThirdParty/simde/include/simde/x86/avx512/kxor.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_kxor_mask64(simde__mmask64 a,simde__mmask64 b)
```

AST · строки 90–98

```
91 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) \
94   Возвращает _kxor_mask64(a, b)
95   Ветка препроцессора — #else
96     Возвращает a^b
```

<a id="sym-2103757"></a>

## simde_mm512_load_pd

Source/ThirdParty/simde/include/simde/x86/avx512/load.h, строка 38 · function

```
simde_mm512_load_pd(void const * mem_addr)
```

AST · строки 38–46

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
40   Возвращает _mm512_load_pd(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512d))
41   Ветка препроцессора — #else
42     Объявляет — simde__m512d r;
43     Вызывает simde_memcpy(&r, SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512d), sizeof(r))
44     Возвращает r
```

<a id="sym-2103758"></a>

## simde_mm512_load_ps

Source/ThirdParty/simde/include/simde/x86/avx512/load.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_load_ps(void const * mem_addr)
```

AST · строки 54–62

```
55 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
56   Возвращает _mm512_load_ps(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512))
57   Ветка препроцессора — #else
58     Объявляет — simde__m512 r;
59     Вызывает simde_memcpy(&r, SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512), sizeof(r))
60     Возвращает r
```

<a id="sym-2103759"></a>

## simde_mm512_load_ph

Source/ThirdParty/simde/include/simde/x86/avx512/load.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_load_ph(void const * mem_addr)
```

AST · строки 70–78

```
71 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
72   Возвращает _mm512_load_ph(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512h))
73   Ветка препроцессора — #else
74     Объявляет — simde__m512h r;
75     Вызывает simde_memcpy(&r, SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512h), sizeof(r))
76     Возвращает r
```

<a id="sym-2103760"></a>

## simde_mm512_load_si512

Source/ThirdParty/simde/include/simde/x86/avx512/load.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_load_si512(void const * mem_addr)
```

AST · строки 86–94

```
87 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
88   Возвращает _mm512_load_si512(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512i))
89   Ветка препроцессора — #else
90     Объявляет — simde__m512i r;
91     Вызывает simde_memcpy(&r, SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512i), sizeof(r))
92     Возвращает r
```

<a id="sym-2103761"></a>

## simde_mm512_loadu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 39 · function

```
simde_mm512_loadu_ps(void const * mem_addr)
```

AST с фрагментами · строки 39–51

```
40 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
41   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_REV_298042)
42     Возвращает _mm512_loadu_ps(SIMDE_ALIGN_CAST(const float *, mem_addr))
43     Ветка препроцессора — #else
44       Возвращает _mm512_loadu_ps(mem_addr)
46   Ветка препроцессора — #else
47     Объявляет — simde__m512 r;
48     Вызывает simde_memcpy(&r, mem_addr, sizeof(r))
49     Возвращает r
```

<a id="sym-2103762"></a>

## simde_mm512_loadu_pd

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 59 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_loadu_pd(void const * mem_addr)
```

AST с фрагментами · строки 59–71

```
60 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
61   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_REV_298042)
62     Возвращает _mm512_loadu_pd(SIMDE_ALIGN_CAST(const double *, mem_addr))
63     Ветка препроцессора — #else
64       Возвращает _mm512_loadu_pd(mem_addr)
66   Ветка препроцессора — #else
67     Объявляет — simde__m512d r;
68     Вызывает simde_memcpy(&r, mem_addr, sizeof(r))
69     Возвращает r
```

<a id="sym-2103763"></a>

## simde_mm512_loadu_ph

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_loadu_ph(void const * mem_addr)
```

AST · строки 79–87

```
80 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
81   Возвращает _mm512_loadu_ph(mem_addr)
82   Ветка препроцессора — #else
83     Объявляет — simde__m512h r;
84     Вызывает simde_memcpy(&r, mem_addr, sizeof(r))
85     Возвращает r
```

<a id="sym-2103764"></a>

## simde_mm512_loadu_si512

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_loadu_si512(void const * mem_addr)
```

AST с фрагментами · строки 95–110

```
96 Объявляет — simde__m512i r;
97 Ветка препроцессора — #if HEDLEY_GNUC_HAS_ATTRIBUTE(may_alias,3,3,0)
98   Вложенное определение — HEDLEY_DIAGNOSTIC_PUSH
102   Фрагмент с неоднозначным синтаксисом — __attribute__((__packed__, __may_alias__))
102   Операция — ;
103   Записывает в r значение HEDLEY_REINTERPRET_CAST(const struct simde_mm512_loadu_si512_s *, mem_addr)->v
104   Объявляет — HEDLEY_DIAGNOSTIC_POP #else simde_memcpy(&r, mem_addr, sizeof(r));
109 Возвращает r
```

<a id="sym-2103765"></a>

## simde_mm256_maskz_loadu_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_loadu_epi16(simde__mmask16 k,void const * mem_addr)
```

AST с фрагментами · строки 143–149

```
144 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
145   Возвращает _mm256_maskz_loadu_epi16(k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
146   Ветка препроцессора — #else
147     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_loadu_epi16(mem_addr))
```

<a id="sym-2103766"></a>

## simde_mm256_maskz_loadu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 157 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_loadu_ps(simde__mmask8 k,void const * mem_addr)
```

AST с фрагментами · строки 157–163

```
158 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
159   Возвращает _mm256_maskz_loadu_ps(k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
160   Ветка препроцессора — #else
161     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_loadu_ps(HEDLEY_REINTERPRET_CAST(const float*, mem_addr)))
```

<a id="sym-2103767"></a>

## simde_mm512_mask_loadu_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_loadu_epi16(simde__m512i src,simde__mmask32 k,void const * mem_addr)
```

AST с фрагментами · строки 171–177

```
172 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
173   Возвращает _mm512_mask_loadu_epi16(src, k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
174   Ветка препроцессора — #else
175     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_loadu_epi16(mem_addr))
```

<a id="sym-2103768"></a>

## simde_mm512_maskz_loadu_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_loadu_epi16(simde__mmask32 k,void const * mem_addr)
```

AST с фрагментами · строки 185–191

```
186 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
187   Возвращает _mm512_maskz_loadu_epi16(k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
188   Ветка препроцессора — #else
189     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_loadu_epi16(mem_addr))
```

<a id="sym-2103769"></a>

## simde_mm512_mask_loadu_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_loadu_epi32(simde__m512i src,simde__mmask16 k,void const * mem_addr)
```

AST с фрагментами · строки 199–205

```
200 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
201   Возвращает _mm512_mask_loadu_epi32(src, k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
202   Ветка препроцессора — #else
203     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_loadu_epi32(mem_addr))
```

<a id="sym-2103770"></a>

## simde_mm512_mask_loadu_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_loadu_epi64(simde__m512i src,simde__mmask8 k,void const * mem_addr)
```

AST с фрагментами · строки 213–219

```
214 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
215   Возвращает _mm512_mask_loadu_epi64(src, k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
216   Ветка препроцессора — #else
217     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_loadu_epi64(mem_addr))
```

<a id="sym-2103771"></a>

## simde_mm512_maskz_loadu_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 227 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_loadu_epi64(simde__mmask8 k,void const * mem_addr)
```

AST с фрагментами · строки 227–233

```
228 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
229   Возвращает _mm512_maskz_loadu_epi64(k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
230   Ветка препроцессора — #else
231     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_loadu_epi64(mem_addr))
```

<a id="sym-2103772"></a>

## simde_mm512_mask_loadu_pd

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_loadu_pd(simde__m512d src,simde__mmask8 k,void const * mem_addr)
```

AST с фрагментами · строки 241–247

```
242 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
243   Возвращает _mm512_mask_loadu_pd(src, k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
244   Ветка препроцессора — #else
245     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_loadu_pd(mem_addr))
```

<a id="sym-2103773"></a>

## simde_mm512_mask_loadu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_loadu_ps(simde__m512 src,simde__mmask16 k,void const * mem_addr)
```

AST с фрагментами · строки 255–261

```
256 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
257   Возвращает _mm512_mask_loadu_ps(src, k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
258   Ветка препроцессора — #else
259     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_loadu_ps(mem_addr))
```

<a id="sym-2103774"></a>

## simde_mm512_maskz_loadu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_loadu_ps(simde__mmask16 k,void const * mem_addr)
```

AST с фрагментами · строки 269–275

```
270 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
271   Возвращает _mm512_maskz_loadu_ps(k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
272   Ветка препроцессора — #else
273     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_loadu_ps(mem_addr))
```

<a id="sym-2103775"></a>

## simde_mm512_maskz_loadu_pd

Source/ThirdParty/simde/include/simde/x86/avx512/loadu.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_loadu_pd(simde__mmask8 k,void const * mem_addr)
```

AST с фрагментами · строки 283–289

```
284 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
285   Возвращает _mm512_maskz_loadu_pd(k, HEDLEY_REINTERPRET_CAST(void const*, mem_addr))
286   Ветка препроцессора — #else
287     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_loadu_pd(mem_addr))
```

<a id="sym-2103776"></a>

## simde_x_avx512cd_lz_lookup

Source/ThirdParty/simde/include/simde/x86/avx512/lzcnt.h, строка 91 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ uint8_t simde_x_avx512cd_lz_lookup(const uint8_t value)
```

AST · строки 91–111

```
92 Объявляет — static const uint8_t lut[256] = { 7, 7, 6, 6, 5, 5, 5, 5, 4, 4, 4, 4, 4, 4, 4, 4, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
110 Возвращает lut[value]
```

<a id="sym-2103777"></a>

## simde_x_clz32

Source/ThirdParty/simde/include/simde/x86/avx512/lzcnt.h, строка 114 · function

```
int simde_x_clz32(uint32_t x)
```

AST с фрагментами · строки 114–130

```
115 Объявляет — size_t s = sizeof(x) * 8;
116 Объявляет — uint32_t r;
118 Цикл с условием — while ((s -= 8) != 0)
119   Записывает в r значение x >> s
120   Если (r != 0)
121     Возвращает simde_x_avx512cd_lz_lookup(HEDLEY_STATIC_CAST(uint8_t, r)) + (((sizeof(x) - 1) * 8) - s)
125 Если (x == 0)
126   Возвращает (int) ((sizeof(x) * 8) - 1)
127 Иначе
128   Возвращает simde_x_avx512cd_lz_lookup(HEDLEY_STATIC_CAST(uint8_t, x)) + ((sizeof(x) - 1) * 8)
```

<a id="sym-2103778"></a>

## simde_x_clz64

Source/ThirdParty/simde/include/simde/x86/avx512/lzcnt.h, строка 134 · function

```
int simde_x_clz64(uint64_t x)
```

AST с фрагментами · строки 134–150

```
135 Объявляет — size_t s = sizeof(x) * 8;
136 Объявляет — uint64_t r;
138 Цикл с условием — while ((s -= 8) != 0)
139   Записывает в r значение x >> s
140   Если (r != 0)
141     Возвращает simde_x_avx512cd_lz_lookup(HEDLEY_STATIC_CAST(uint8_t, r)) + (((sizeof(x) - 1) * 8) - s)
145 Если (x == 0)
146   Возвращает (int) ((sizeof(x) * 8) - 1)
147 Иначе
148   Возвращает simde_x_avx512cd_lz_lookup(HEDLEY_STATIC_CAST(uint8_t, x)) + ((sizeof(x) - 1) * 8)
```

<a id="sym-2103779"></a>

## simde_mm_lzcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/lzcnt.h, строка 156 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_lzcnt_epi32(simde__m128i a)
```

AST с фрагментами · строки 156–183

```
157 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
158   Возвращает _mm_lzcnt_epi32(a)
159   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
161     Записывает в a значение _mm_andnot_si128(_mm_srli_epi32(a, 8), a)
162     Записывает в a значение _mm_castps_si128(_mm_cvtepi32_ps(a))
163     Записывает в a значение _mm_srli_epi32(a, 23)
164     Записывает в a значение _mm_subs_epu16(_mm_set1_epi32(158), a)
165     Записывает в a значение _mm_min_epi16(a, _mm_set1_epi32(32))
166     Возвращает a
167     Ветка препроцессора — #else
168       Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
172       Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
173         Записывает в r_.altivec_u32 значение vec_cntlz(a_.altivec_u32)
174         Ветка препроцессора — #else
175           Объявляет — SIMDE_VECTORIZE for (size_t i = 0;
176           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
176           Фрагмент с неоднозначным синтаксисом — i++)
177           Записывает в r_.i32[i] значение (HEDLEY_UNLIKELY(a_.i32[i] == 0) ? HEDLEY_STATIC_CAST(int32_t, sizeof(int32_t) * CHAR_BIT) : HEDLEY_STATIC_CAST(int32_t, simde_x_clz32(HEDLEY_STATIC_CAST(uint32_t, a_.i32[i]))))
181       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103780"></a>

## simde_mm_mask_lzcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/lzcnt.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_lzcnt_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 191–197

```
192 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
193   Возвращает _mm_mask_lzcnt_epi32(src, k, a)
194   Ветка препроцессора — #else
195     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_lzcnt_epi32(a))
```

<a id="sym-2103781"></a>

## simde_mm_maskz_lzcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/lzcnt.h, строка 205 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_lzcnt_epi32(simde__mmask8 k,simde__m128i a)
```

AST · строки 205–211

```
206 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512CD_NATIVE)
207   Возвращает _mm_maskz_lzcnt_epi32(k, a)
208   Ветка препроцессора — #else
209     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_lzcnt_epi32(a))
```

<a id="sym-2103782"></a>

## simde_mm_mask_madd_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/madd.h, строка 41 · function

```
simde_mm_mask_madd_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
43   Возвращает _mm_mask_madd_epi16(src, k, a, b)
44   Ветка препроцессора — #else
45     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_madd_epi16(a, b))
```

<a id="sym-2103783"></a>

## simde_mm_maskz_madd_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/madd.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_madd_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
57   Возвращает _mm_maskz_madd_epi16(k, a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_madd_epi16(a, b))
```

<a id="sym-2103784"></a>

## simde_mm256_mask_madd_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/madd.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_madd_epi16(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
71   Возвращает _mm256_mask_madd_epi16(src, k, a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_madd_epi16(a, b))
```

<a id="sym-2103785"></a>

## simde_mm256_maskz_madd_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/madd.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_madd_epi16(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
85   Возвращает _mm256_maskz_madd_epi16(k, a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_madd_epi16(a, b))
```

<a id="sym-2103786"></a>

## simde_mm512_madd_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/madd.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_madd_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 97–120

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
99   Возвращает _mm512_madd_epi16(a, b)
100   Ветка препроцессора — #else
101     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
105     Ветка препроцессора — #if 0 && SIMDE_NATURAL_VECTOR_SIZE_LE(256) || defined(SIMDE_BUG_CLANG_BAD_MADD)
106       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
107         Записывает в r_.m256i[i] значение simde_mm256_madd_epi16(a_.m256i[i], b_.m256i[i])
109       Ветка препроцессора — #else
110         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111         Операция — i < (sizeof(r_) / sizeof(r_.i16[0]))
111         Фрагмент с неоднозначным синтаксисом — i += 2)
112         Записывает в r_.i32[i / 2] значение (HEDLEY_STATIC_CAST(int32_t, a_.i16[ i ]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[ i ])) + (HEDLEY_STATIC_CAST(int32_t, a_.i16[i + 1]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i + 1]))
118     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103787"></a>

## simde_mm512_mask_madd_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/madd.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_madd_epi16(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 128–134

```
129 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
130   Возвращает _mm512_mask_madd_epi16(src, k, a, b)
131   Ветка препроцессора — #else
132     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_madd_epi16(a, b))
```

<a id="sym-2103788"></a>

## simde_mm512_maskz_madd_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/madd.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_madd_epi16(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 142–148

```
143 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
144   Возвращает _mm512_maskz_madd_epi16(k, a, b)
145   Ветка препроцессора — #else
146     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_madd_epi16(a, b))
```

<a id="sym-2103789"></a>

## simde_mm_mask_maddubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/maddubs.h, строка 42 · function

```
simde_mm_mask_maddubs_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
44   Возвращает _mm_mask_maddubs_epi16(src, k, a, b)
45   Ветка препроцессора — #else
46     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_maddubs_epi16(a, b))
```

<a id="sym-2103790"></a>

## simde_mm_maskz_maddubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/maddubs.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_maddubs_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE ) && defined(SIMDE_X86_AVX512VL_NATIVE)
58   Возвращает _mm_maskz_maddubs_epi16(k, a, b)
59   Ветка препроцессора — #else
60     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_maddubs_epi16(a, b))
```

<a id="sym-2103791"></a>

## simde_mm256_mask_maddubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/maddubs.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_maddubs_epi16(simde__m256i src,simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
72   Возвращает _mm256_mask_maddubs_epi16(src, k, a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_maddubs_epi16(a, b))
```

<a id="sym-2103792"></a>

## simde_mm256_maskz_maddubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/maddubs.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_maddubs_epi16(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
86   Возвращает _mm256_maskz_maddubs_epi16(k, a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_maddubs_epi16(a, b))
```

<a id="sym-2103793"></a>

## simde_mm512_maddubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/maddubs.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maddubs_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 98–122

```
99 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
100   Возвращает _mm512_maddubs_epi16(a, b)
101   Ветка препроцессора — #else
102     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
106     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256) || defined(SIMDE_BUG_CLANG_BAD_MADD)
107       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
108         Записывает в r_.m256i[i] значение simde_mm256_maddubs_epi16(a_.m256i[i], b_.m256i[i])
110       Ветка препроцессора — #else
111         Цикл — for (size_t i = 0 ; i < (sizeof(r_.i16) / sizeof(r_.i16[0])) ; i++)
112           Объявляет — const int idx = HEDLEY_STATIC_CAST(int, i) << 1;
113           Объявляет — int32_t ts = (HEDLEY_STATIC_CAST(int16_t, a_.u8[ idx ]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[ idx ])) + (HEDLEY_STATIC_CAST(int16_t, a_.u8[idx + 1]) * HEDLEY_STATIC_CAST(int16_t, b_.i8[idx + 1])); r_.i16[i] = (ts > INT16_MIN) ? ((ts < INT16_MAX) ? HEDLEY_STATIC_CAST(int16_t, ts) : INT16_MAX) : INT16_MIN;
120     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103794"></a>

## simde_mm512_mask_maddubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/maddubs.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_maddubs_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 130–136

```
131 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
132   Возвращает _mm512_mask_maddubs_epi16(src, k, a, b)
133   Ветка препроцессора — #else
134     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_maddubs_epi16(a, b))
```

<a id="sym-2103795"></a>

## simde_mm512_maskz_maddubs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/maddubs.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_maddubs_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 144–150

```
145 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
146   Возвращает _mm512_maskz_maddubs_epi16(k, a, b)
147   Ветка препроцессора — #else
148     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_maddubs_epi16(a, b))
```

<a id="sym-2103796"></a>

## simde_mm512_max_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 41 · function

```
simde_mm512_max_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–57

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_max_epi8(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
51     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
51     Фрагмент с неоднозначным синтаксисом — i++)
52     Записывает в r_.i8[i] значение (a_.i8[i] > b_.i8[i]) ? a_.i8[i] : b_.i8[i]
55     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103797"></a>

## simde_mm512_mask_max_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 64–70

```
65 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
66   Возвращает _mm512_mask_max_epi8(src, k, a, b)
67   Ветка препроцессора — #else
68     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_max_epi8(a, b))
```

<a id="sym-2103798"></a>

## simde_mm512_maskz_max_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 78–84

```
79 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
80   Возвращает _mm512_maskz_max_epi8(k, a, b)
81   Ветка препроцессора — #else
82     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_max_epi8(a, b))
```

<a id="sym-2103799"></a>

## simde_mm512_max_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_max_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 92–114

```
93 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
94   Возвращает _mm512_max_epu8(a, b)
95   Ветка препроцессора — #else
96     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
101     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
102       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
103         Записывает в r_.m256i[i] значение simde_mm256_max_epu8(a_.m256i[i], b_.m256i[i])
105       Ветка препроцессора — #else
106         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
107         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
107         Фрагмент с неоднозначным синтаксисом — i++)
108         Записывает в r_.u8[i] значение (a_.u8[i] > b_.u8[i]) ? a_.u8[i] : b_.u8[i]
112     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103800"></a>

## simde_mm512_mask_max_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 122 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epu8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 122–128

```
123 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
124   Возвращает _mm512_mask_max_epu8(src, k, a, b)
125   Ветка препроцессора — #else
126     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_max_epu8(a, b))
```

<a id="sym-2103801"></a>

## simde_mm512_maskz_max_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epu8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 136–142

```
137 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
138   Возвращает _mm512_maskz_max_epu8(k, a, b)
139   Ветка препроцессора — #else
140     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_max_epu8(a, b))
```

<a id="sym-2103802"></a>

## simde_mm512_max_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 150 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_max_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 150–166

```
151 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
152   Возвращает _mm512_max_epi16(a, b)
153   Ветка препроцессора — #else
154     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
159     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
160     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
160     Фрагмент с неоднозначным синтаксисом — i++)
161     Записывает в r_.i16[i] значение (a_.i16[i] > b_.i16[i]) ? a_.i16[i] : b_.i16[i]
164     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103803"></a>

## simde_mm512_mask_max_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 173–179

```
174 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
175   Возвращает _mm512_mask_max_epi16(src, k, a, b)
176   Ветка препроцессора — #else
177     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_max_epi16(a, b))
```

<a id="sym-2103804"></a>

## simde_mm512_maskz_max_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 187–193

```
188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
189   Возвращает _mm512_maskz_max_epi16(k, a, b)
190   Ветка препроцессора — #else
191     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_max_epi16(a, b))
```

<a id="sym-2103805"></a>

## simde_mm512_max_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_max_epu16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 201–223

```
202 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
203   Возвращает _mm512_max_epu16(a, b)
204   Ветка препроцессора — #else
205     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
210     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
211       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
212         Записывает в r_.m256i[i] значение simde_mm256_max_epu16(a_.m256i[i], b_.m256i[i])
214       Ветка препроцессора — #else
215         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
216         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
216         Фрагмент с неоднозначным синтаксисом — i++)
217         Записывает в r_.u16[i] значение (a_.u16[i] > b_.u16[i]) ? a_.u16[i] : b_.u16[i]
221     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103806"></a>

## simde_mm512_mask_max_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epu16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 231–237

```
232 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
233   Возвращает _mm512_mask_max_epu16(src, k, a, b)
234   Ветка препроцессора — #else
235     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_max_epu16(a, b))
```

<a id="sym-2103807"></a>

## simde_mm512_maskz_max_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epu16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 245–251

```
246 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
247   Возвращает _mm512_maskz_max_epu16(k, a, b)
248   Ветка препроцессора — #else
249     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_max_epu16(a, b))
```

<a id="sym-2103808"></a>

## simde_mm512_max_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_max_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 259–280

```
260 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
261   Возвращает _mm512_max_epi32(a, b)
262   Ветка препроцессора — #else
263     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
268     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
269       Записывает в r_.m256i[0] значение simde_mm256_max_epi32(a_.m256i[0], b_.m256i[0])
270       Записывает в r_.m256i[1] значение simde_mm256_max_epi32(a_.m256i[1], b_.m256i[1])
271       Ветка препроцессора — #else
272         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
273         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
273         Фрагмент с неоднозначным синтаксисом — i++)
274         Записывает в r_.i32[i] значение a_.i32[i] > b_.i32[i] ? a_.i32[i] : b_.i32[i]
278     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103809"></a>

## simde_mm512_mask_max_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 288–294

```
289 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
290   Возвращает _mm512_mask_max_epi32(src, k, a, b)
291   Ветка препроцессора — #else
292     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_max_epi32(a, b))
```

<a id="sym-2103810"></a>

## simde_mm512_maskz_max_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 302–308

```
303 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
304   Возвращает _mm512_maskz_max_epi32(k, a, b)
305   Ветка препроцессора — #else
306     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_max_epi32(a, b))
```

<a id="sym-2103811"></a>

## simde_mm512_max_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 316 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_max_epu32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 316–337

```
317 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
318   Возвращает _mm512_max_epu32(a, b)
319   Ветка препроцессора — #else
320     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
325     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
326       Записывает в r_.m256i[0] значение simde_mm256_max_epu32(a_.m256i[0], b_.m256i[0])
327       Записывает в r_.m256i[1] значение simde_mm256_max_epu32(a_.m256i[1], b_.m256i[1])
328       Ветка препроцессора — #else
329         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
330         Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
330         Фрагмент с неоднозначным синтаксисом — i++)
331         Записывает в r_.u32[i] значение (a_.u32[i] > b_.u32[i]) ? a_.u32[i] : b_.u32[i]
335     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103812"></a>

## simde_mm512_mask_max_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epu32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 345–351

```
346 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
347   Возвращает _mm512_mask_max_epu32(src, k, a, b)
348   Ветка препроцессора — #else
349     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_max_epu32(a, b))
```

<a id="sym-2103813"></a>

## simde_mm512_maskz_max_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 359 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epu32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 359–365

```
360 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
361   Возвращает _mm512_maskz_max_epu32(k, a, b)
362   Ветка препроцессора — #else
363     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_max_epu32(a, b))
```

<a id="sym-2103814"></a>

## simde_mm512_max_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_max_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 373–389

```
374 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
375   Возвращает _mm512_max_epi64(a, b)
376   Ветка препроцессора — #else
377     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
382     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
383     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
383     Фрагмент с неоднозначным синтаксисом — i++)
384     Записывает в r_.i64[i] значение a_.i64[i] > b_.i64[i] ? a_.i64[i] : b_.i64[i]
387     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103815"></a>

## simde_mm512_mask_max_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 397 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 397–403

```
398 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
399   Возвращает _mm512_mask_max_epi64(src, k, a, b)
400   Ветка препроцессора — #else
401     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_max_epi64(a, b))
```

<a id="sym-2103816"></a>

## simde_mm512_maskz_max_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 411 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 411–417

```
412 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
413   Возвращает _mm512_maskz_max_epi64(k, a, b)
414   Ветка препроцессора — #else
415     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_max_epi64(a, b))
```

<a id="sym-2103817"></a>

## simde_mm512_max_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 425 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_max_epu64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 425–441

```
426 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
427   Возвращает _mm512_max_epu64(a, b)
428   Ветка препроцессора — #else
429     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
434     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
435     Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
435     Фрагмент с неоднозначным синтаксисом — i++)
436     Записывает в r_.u64[i] значение (a_.u64[i] > b_.u64[i]) ? a_.u64[i] : b_.u64[i]
439     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103818"></a>

## simde_mm512_mask_max_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_max_epu64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 449–455

```
450 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
451   Возвращает _mm512_mask_max_epu64(src, k, a, b)
452   Ветка препроцессора — #else
453     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_max_epu64(a, b))
```

<a id="sym-2103819"></a>

## simde_mm512_maskz_max_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 463 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_max_epu64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 463–469

```
464 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
465   Возвращает _mm512_maskz_max_epu64(k, a, b)
466   Ветка препроцессора — #else
467     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_max_epu64(a, b))
```

<a id="sym-2103820"></a>

## simde_mm512_max_ps

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 477 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_max_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 477–498

```
478 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
479   Возвращает _mm512_max_ps(a, b)
480   Ветка препроцессора — #else
481     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
486     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
487       Записывает в r_.m256[0] значение simde_mm256_max_ps(a_.m256[0], b_.m256[0])
488       Записывает в r_.m256[1] значение simde_mm256_max_ps(a_.m256[1], b_.m256[1])
489       Ветка препроцессора — #else
490         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
491         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
491         Фрагмент с неоднозначным синтаксисом — i++)
492         Записывает в r_.f32[i] значение a_.f32[i] > b_.f32[i] ? a_.f32[i] : b_.f32[i]
496     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103821"></a>

## simde_mm512_mask_max_ps

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 506 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_max_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 506–512

```
507 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
508   Возвращает _mm512_mask_max_ps(src, k, a, b)
509   Ветка препроцессора — #else
510     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_max_ps(a, b))
```

<a id="sym-2103822"></a>

## simde_mm512_maskz_max_ps

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 520 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_max_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 520–526

```
521 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
522   Возвращает _mm512_maskz_max_ps(k, a, b)
523   Ветка препроцессора — #else
524     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_max_ps(a, b))
```

<a id="sym-2103823"></a>

## simde_mm512_max_pd

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 534 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_max_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 534–550

```
535 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
536   Возвращает _mm512_max_pd(a, b)
537   Ветка препроцессора — #else
538     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
543     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
544     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
544     Фрагмент с неоднозначным синтаксисом — i++)
545     Записывает в r_.f64[i] значение a_.f64[i] > b_.f64[i] ? a_.f64[i] : b_.f64[i]
548     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103824"></a>

## simde_mm512_max_ph

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 558 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_max_ph(simde__m512h a,simde__m512h b)
```

AST с фрагментами · строки 558–574

```
559 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
560   Возвращает _mm512_max_ph(a, b)
561   Ветка препроцессора — #else
562     Объявляет — simde__m512h_private r_, a_ = simde__m512h_to_private(a), b_ = simde__m512h_to_private(b);
567     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
568     Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
568     Фрагмент с неоднозначным синтаксисом — i++)
569     Записывает в r_.f16[i] значение simde_float16_to_float32(a_.f16[i]) > simde_float16_to_float32(b_.f16[i]) ? a_.f16[i] : b_.f16[i]
572     Возвращает simde__m512h_from_private(r_)
```

<a id="sym-2103825"></a>

## simde_mm512_mask_max_pd

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 582 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_max_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 582–588

```
583 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
584   Возвращает _mm512_mask_max_pd(src, k, a, b)
585   Ветка препроцессора — #else
586     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_max_pd(a, b))
```

<a id="sym-2103826"></a>

## simde_mm512_maskz_max_pd

Source/ThirdParty/simde/include/simde/x86/avx512/max.h, строка 596 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_max_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 596–602

```
597 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
598   Возвращает _mm512_maskz_max_pd(k, a, b)
599   Ветка препроцессора — #else
600     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_max_pd(a, b))
```

<a id="sym-2103827"></a>

## simde_mm512_min_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 41 · function

```
simde_mm512_min_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–57

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_min_epi8(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
51     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
51     Фрагмент с неоднозначным синтаксисом — i++)
52     Записывает в r_.i8[i] значение (a_.i8[i] < b_.i8[i]) ? a_.i8[i] : b_.i8[i]
55     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103828"></a>

## simde_mm512_mask_min_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 64–70

```
65 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
66   Возвращает _mm512_mask_min_epi8(src, k, a, b)
67   Ветка препроцессора — #else
68     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_min_epi8(a, b))
```

<a id="sym-2103829"></a>

## simde_mm512_maskz_min_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 78–84

```
79 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
80   Возвращает _mm512_maskz_min_epi8(k, a, b)
81   Ветка препроцессора — #else
82     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_min_epi8(a, b))
```

<a id="sym-2103830"></a>

## simde_mm512_min_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_min_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 92–114

```
93 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
94   Возвращает _mm512_min_epu8(a, b)
95   Ветка препроцессора — #else
96     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
101     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
102       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
103         Записывает в r_.m256i[i] значение simde_mm256_min_epu8(a_.m256i[i], b_.m256i[i])
105       Ветка препроцессора — #else
106         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
107         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
107         Фрагмент с неоднозначным синтаксисом — i++)
108         Записывает в r_.u8[i] значение (a_.u8[i] < b_.u8[i]) ? a_.u8[i] : b_.u8[i]
112     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103831"></a>

## simde_mm512_mask_min_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 122 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epu8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 122–128

```
123 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
124   Возвращает _mm512_mask_min_epu8(src, k, a, b)
125   Ветка препроцессора — #else
126     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_min_epu8(a, b))
```

<a id="sym-2103832"></a>

## simde_mm512_maskz_min_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epu8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 136–142

```
137 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
138   Возвращает _mm512_maskz_min_epu8(k, a, b)
139   Ветка препроцессора — #else
140     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_min_epu8(a, b))
```

<a id="sym-2103833"></a>

## simde_mm512_min_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 150 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_min_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 150–166

```
151 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
152   Возвращает _mm512_min_epi16(a, b)
153   Ветка препроцессора — #else
154     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
159     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
160     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
160     Фрагмент с неоднозначным синтаксисом — i++)
161     Записывает в r_.i16[i] значение (a_.i16[i] < b_.i16[i]) ? a_.i16[i] : b_.i16[i]
164     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103834"></a>

## simde_mm512_mask_min_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 173–179

```
174 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
175   Возвращает _mm512_mask_min_epi16(src, k, a, b)
176   Ветка препроцессора — #else
177     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_min_epi16(a, b))
```

<a id="sym-2103835"></a>

## simde_mm512_maskz_min_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 187–193

```
188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
189   Возвращает _mm512_maskz_min_epi16(k, a, b)
190   Ветка препроцессора — #else
191     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_min_epi16(a, b))
```

<a id="sym-2103836"></a>

## simde_mm512_min_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_min_epu16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 201–223

```
202 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
203   Возвращает _mm512_min_epu16(a, b)
204   Ветка препроцессора — #else
205     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
210     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
211       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
212         Записывает в r_.m256i[i] значение simde_mm256_min_epu16(a_.m256i[i], b_.m256i[i])
214       Ветка препроцессора — #else
215         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
216         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
216         Фрагмент с неоднозначным синтаксисом — i++)
217         Записывает в r_.u16[i] значение (a_.u16[i] < b_.u16[i]) ? a_.u16[i] : b_.u16[i]
221     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103837"></a>

## simde_mm512_mask_min_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epu16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 231–237

```
232 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
233   Возвращает _mm512_mask_min_epu16(src, k, a, b)
234   Ветка препроцессора — #else
235     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_min_epu16(a, b))
```

<a id="sym-2103838"></a>

## simde_mm512_maskz_min_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epu16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 245–251

```
246 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
247   Возвращает _mm512_maskz_min_epu16(k, a, b)
248   Ветка препроцессора — #else
249     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_min_epu16(a, b))
```

<a id="sym-2103839"></a>

## simde_mm512_min_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_min_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 259–280

```
260 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
261   Возвращает _mm512_min_epi32(a, b)
262   Ветка препроцессора — #else
263     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
268     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
269       Записывает в r_.m256i[0] значение simde_mm256_min_epi32(a_.m256i[0], b_.m256i[0])
270       Записывает в r_.m256i[1] значение simde_mm256_min_epi32(a_.m256i[1], b_.m256i[1])
271       Ветка препроцессора — #else
272         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
273         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
273         Фрагмент с неоднозначным синтаксисом — i++)
274         Записывает в r_.i32[i] значение a_.i32[i] < b_.i32[i] ? a_.i32[i] : b_.i32[i]
278     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103840"></a>

## simde_mm512_mask_min_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 288–294

```
289 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
290   Возвращает _mm512_mask_min_epi32(src, k, a, b)
291   Ветка препроцессора — #else
292     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_min_epi32(a, b))
```

<a id="sym-2103841"></a>

## simde_mm512_maskz_min_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 302–308

```
303 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
304   Возвращает _mm512_maskz_min_epi32(k, a, b)
305   Ветка препроцессора — #else
306     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_min_epi32(a, b))
```

<a id="sym-2103842"></a>

## simde_mm512_min_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 316 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_min_epu32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 316–337

```
317 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
318   Возвращает _mm512_min_epu32(a, b)
319   Ветка препроцессора — #else
320     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
325     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
326       Записывает в r_.m256i[0] значение simde_mm256_min_epu32(a_.m256i[0], b_.m256i[0])
327       Записывает в r_.m256i[1] значение simde_mm256_min_epu32(a_.m256i[1], b_.m256i[1])
328       Ветка препроцессора — #else
329         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
330         Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
330         Фрагмент с неоднозначным синтаксисом — i++)
331         Записывает в r_.u32[i] значение (a_.u32[i] < b_.u32[i]) ? a_.u32[i] : b_.u32[i]
335     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103843"></a>

## simde_mm512_mask_min_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epu32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 345–351

```
346 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
347   Возвращает _mm512_mask_min_epu32(src, k, a, b)
348   Ветка препроцессора — #else
349     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_min_epu32(a, b))
```

<a id="sym-2103844"></a>

## simde_mm512_maskz_min_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 359 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epu32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 359–365

```
360 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
361   Возвращает _mm512_maskz_min_epu32(k, a, b)
362   Ветка препроцессора — #else
363     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_min_epu32(a, b))
```

<a id="sym-2103845"></a>

## simde_mm512_min_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_min_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 373–389

```
374 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
375   Возвращает _mm512_min_epi64(a, b)
376   Ветка препроцессора — #else
377     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
382     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
383     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
383     Фрагмент с неоднозначным синтаксисом — i++)
384     Записывает в r_.i64[i] значение a_.i64[i] < b_.i64[i] ? a_.i64[i] : b_.i64[i]
387     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103846"></a>

## simde_mm512_mask_min_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 397 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 397–403

```
398 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
399   Возвращает _mm512_mask_min_epi64(src, k, a, b)
400   Ветка препроцессора — #else
401     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_min_epi64(a, b))
```

<a id="sym-2103847"></a>

## simde_mm512_maskz_min_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 411 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 411–417

```
412 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
413   Возвращает _mm512_maskz_min_epi64(k, a, b)
414   Ветка препроцессора — #else
415     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_min_epi64(a, b))
```

<a id="sym-2103848"></a>

## simde_mm512_min_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 425 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_min_epu64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 425–441

```
426 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
427   Возвращает _mm512_min_epu64(a, b)
428   Ветка препроцессора — #else
429     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
434     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
435     Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
435     Фрагмент с неоднозначным синтаксисом — i++)
436     Записывает в r_.u64[i] значение (a_.u64[i] < b_.u64[i]) ? a_.u64[i] : b_.u64[i]
439     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103849"></a>

## simde_mm512_mask_min_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_min_epu64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 449–455

```
450 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
451   Возвращает _mm512_mask_min_epu64(src, k, a, b)
452   Ветка препроцессора — #else
453     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_min_epu64(a, b))
```

<a id="sym-2103850"></a>

## simde_mm512_maskz_min_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 463 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_min_epu64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 463–469

```
464 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
465   Возвращает _mm512_maskz_min_epu64(k, a, b)
466   Ветка препроцессора — #else
467     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_min_epu64(a, b))
```

<a id="sym-2103851"></a>

## simde_mm512_min_ps

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 477 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_min_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 477–498

```
478 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
479   Возвращает _mm512_min_ps(a, b)
480   Ветка препроцессора — #else
481     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
486     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
487       Записывает в r_.m256[0] значение simde_mm256_min_ps(a_.m256[0], b_.m256[0])
488       Записывает в r_.m256[1] значение simde_mm256_min_ps(a_.m256[1], b_.m256[1])
489       Ветка препроцессора — #else
490         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
491         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
491         Фрагмент с неоднозначным синтаксисом — i++)
492         Записывает в r_.f32[i] значение a_.f32[i] < b_.f32[i] ? a_.f32[i] : b_.f32[i]
496     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103852"></a>

## simde_mm512_mask_min_ps

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 506 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_min_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 506–512

```
507 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
508   Возвращает _mm512_mask_min_ps(src, k, a, b)
509   Ветка препроцессора — #else
510     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_min_ps(a, b))
```

<a id="sym-2103853"></a>

## simde_mm512_maskz_min_ps

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 520 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_min_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 520–526

```
521 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
522   Возвращает _mm512_maskz_min_ps(k, a, b)
523   Ветка препроцессора — #else
524     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_min_ps(a, b))
```

<a id="sym-2103854"></a>

## simde_mm512_min_pd

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 534 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_min_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 534–550

```
535 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
536   Возвращает _mm512_min_pd(a, b)
537   Ветка препроцессора — #else
538     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
543     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
544     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
544     Фрагмент с неоднозначным синтаксисом — i++)
545     Записывает в r_.f64[i] значение a_.f64[i] < b_.f64[i] ? a_.f64[i] : b_.f64[i]
548     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103855"></a>

## simde_mm512_mask_min_pd

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 558 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_min_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 558–564

```
559 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
560   Возвращает _mm512_mask_min_pd(src, k, a, b)
561   Ветка препроцессора — #else
562     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_min_pd(a, b))
```

<a id="sym-2103856"></a>

## simde_mm512_maskz_min_pd

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 572 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_min_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 572–578

```
573 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
574   Возвращает _mm512_maskz_min_pd(k, a, b)
575   Ветка препроцессора — #else
576     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_min_pd(a, b))
```

<a id="sym-2103857"></a>

## simde_mm512_min_ph

Source/ThirdParty/simde/include/simde/x86/avx512/min.h, строка 586 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_min_ph(simde__m512h a,simde__m512h b)
```

AST с фрагментами · строки 586–602

```
587 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
588   Возвращает _mm512_min_ph(a, b)
589   Ветка препроцессора — #else
590     Объявляет — simde__m512h_private r_, a_ = simde__m512h_to_private(a), b_ = simde__m512h_to_private(b);
595     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
596     Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
596     Фрагмент с неоднозначным синтаксисом — i++)
597     Записывает в r_.f16[i] значение simde_float16_to_float32(a_.f16[i]) < simde_float16_to_float32(b_.f16[i]) ? a_.f16[i] : b_.f16[i]
600     Возвращает simde__m512h_from_private(r_)
```

<a id="sym-2103858"></a>

## simde_mm_mask_mov_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 41 · function

```
simde_mm_mask_mov_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a)
```

AST с фрагментами · строки 41–57

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
43   Возвращает _mm_mask_mov_epi8(src, k, a)
44   Ветка препроцессора — #else
45     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), r_;
50     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
51     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
51     Фрагмент с неоднозначным синтаксисом — i++)
52     Записывает в r_.i8[i] значение ((k >> i) & 1) ? a_.i8[i] : src_.i8[i]
55     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103859"></a>

## simde_mm_mask_mov_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_mov_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST с фрагментами · строки 65–81

```
66 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
67   Возвращает _mm_mask_mov_epi16(src, k, a)
68   Ветка препроцессора — #else
69     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), r_;
74     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
75     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
75     Фрагмент с неоднозначным синтаксисом — i++)
76     Записывает в r_.i16[i] значение ((k >> i) & 1) ? a_.i16[i] : src_.i16[i]
79     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103860"></a>

## simde_mm_mask_mov_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_mov_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST с фрагментами · строки 89–105

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
91   Возвращает _mm_mask_mov_epi32(src, k, a)
92   Ветка препроцессора — #else
93     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), r_;
98     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
99     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
99     Фрагмент с неоднозначным синтаксисом — i++)
100     Записывает в r_.i32[i] значение ((k >> i) & 1) ? a_.i32[i] : src_.i32[i]
103     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103861"></a>

## simde_mm_mask_mov_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_mov_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST с фрагментами · строки 113–130

```
114 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
115   Возвращает _mm_mask_mov_epi64(src, k, a)
116   Ветка препроцессора — #else
117     Объявляет — simde__m128i_private src_ = simde__m128i_to_private(src), a_ = simde__m128i_to_private(a), r_;
123     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
124     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
124     Фрагмент с неоднозначным синтаксисом — i++)
125     Записывает в r_.i64[i] значение ((k >> i) & 1) ? a_.i64[i] : src_.i64[i]
128     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103862"></a>

## simde_mm_mask_mov_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_mov_pd(simde__m128d src,simde__mmask8 k,simde__m128d a)
```

AST · строки 138–144

```
139 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
140   Возвращает _mm_mask_mov_pd(src, k, a)
141   Ветка препроцессора — #else
142     Возвращает simde_mm_castsi128_pd(simde_mm_mask_mov_epi64(simde_mm_castpd_si128(src), k, simde_mm_castpd_si128(a)))
```

<a id="sym-2103863"></a>

## simde_mm_mask_mov_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_mov_ps(simde__m128 src,simde__mmask8 k,simde__m128 a)
```

AST · строки 152–158

```
153 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
154   Возвращает _mm_mask_mov_ps(src, k, a)
155   Ветка препроцессора — #else
156     Возвращает simde_mm_castsi128_ps(simde_mm_mask_mov_epi32(simde_mm_castps_si128(src), k, simde_mm_castps_si128(a)))
```

<a id="sym-2103864"></a>

## simde_mm256_mask_mov_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 166 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_mov_epi8(simde__m256i src,simde__mmask32 k,simde__m256i a)
```

AST с фрагментами · строки 166–187

```
167 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
168   Возвращает _mm256_mask_mov_epi8(src, k, a)
169   Ветка препроцессора — #else
170     Объявляет — simde__m256i_private r_, src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a);
175     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
176       Записывает в r_.m128i[0] значение simde_mm_mask_mov_epi8(src_.m128i[0], HEDLEY_STATIC_CAST(simde__mmask16, k ), a_.m128i[0])
177       Записывает в r_.m128i[1] значение simde_mm_mask_mov_epi8(src_.m128i[1], HEDLEY_STATIC_CAST(simde__mmask16, k >> 16), a_.m128i[1])
178       Ветка препроцессора — #else
179         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
180         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
180         Фрагмент с неоднозначным синтаксисом — i++)
181         Записывает в r_.i8[i] значение ((k >> i) & 1) ? a_.i8[i] : src_.i8[i]
185     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103865"></a>

## simde_mm256_mask_mov_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_mov_epi16(simde__m256i src,simde__mmask16 k,simde__m256i a)
```

AST с фрагментами · строки 195–216

```
196 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
197   Возвращает _mm256_mask_mov_epi16(src, k, a)
198   Ветка препроцессора — #else
199     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a), r_;
204     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
205       Записывает в r_.m128i[0] значение simde_mm_mask_mov_epi16(src_.m128i[0], HEDLEY_STATIC_CAST(simde__mmask8, k ), a_.m128i[0])
206       Записывает в r_.m128i[1] значение simde_mm_mask_mov_epi16(src_.m128i[1], HEDLEY_STATIC_CAST(simde__mmask8, k >> 8), a_.m128i[1])
207       Ветка препроцессора — #else
208         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
209         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
209         Фрагмент с неоднозначным синтаксисом — i++)
210         Записывает в r_.i16[i] значение ((k >> i) & 1) ? a_.i16[i] : src_.i16[i]
214     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103866"></a>

## simde_mm256_mask_mov_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_mov_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 224–245

```
225 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
226   Возвращает _mm256_mask_mov_epi32(src, k, a)
227   Ветка препроцессора — #else
228     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a), r_;
233     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
234       Записывает в r_.m128i[0] значение simde_mm_mask_mov_epi32(src_.m128i[0], k , a_.m128i[0])
235       Записывает в r_.m128i[1] значение simde_mm_mask_mov_epi32(src_.m128i[1], k >> 4, a_.m128i[1])
236       Ветка препроцессора — #else
237         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
238         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
238         Фрагмент с неоднозначным синтаксисом — i++)
239         Записывает в r_.i32[i] значение ((k >> i) & 1) ? a_.i32[i] : src_.i32[i]
243     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103867"></a>

## simde_mm256_mask_mov_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_mov_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 253–275

```
254 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
255   Возвращает _mm256_mask_mov_epi64(src, k, a)
256   Ветка препроцессора — #else
257     Объявляет — simde__m256i_private src_ = simde__m256i_to_private(src), a_ = simde__m256i_to_private(a), r_;
263     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
264       Записывает в r_.m128i[0] значение simde_mm_mask_mov_epi64(src_.m128i[0], k , a_.m128i[0])
265       Записывает в r_.m128i[1] значение simde_mm_mask_mov_epi64(src_.m128i[1], k >> 2, a_.m128i[1])
266       Ветка препроцессора — #else
267         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
268         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
268         Фрагмент с неоднозначным синтаксисом — i++)
269         Записывает в r_.i64[i] значение ((k >> i) & 1) ? a_.i64[i] : src_.i64[i]
273     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103868"></a>

## simde_mm256_mask_mov_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_mov_pd(simde__m256d src,simde__mmask8 k,simde__m256d a)
```

AST · строки 283–289

```
284 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
285   Возвращает _mm256_mask_mov_pd(src, k, a)
286   Ветка препроцессора — #else
287     Возвращает simde_mm256_castsi256_pd(simde_mm256_mask_mov_epi64(simde_mm256_castpd_si256(src), k, simde_mm256_castpd_si256(a)))
```

<a id="sym-2103869"></a>

## simde_mm256_mask_mov_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 297 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_mov_ps(simde__m256 src,simde__mmask8 k,simde__m256 a)
```

AST · строки 297–303

```
298 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
299   Возвращает _mm256_mask_mov_ps(src, k, a)
300   Ветка препроцессора — #else
301     Возвращает simde_mm256_castsi256_ps(simde_mm256_mask_mov_epi32(simde_mm256_castps_si256(src), k, simde_mm256_castps_si256(a)))
```

<a id="sym-2103870"></a>

## simde_mm512_mask_mov_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 311 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mov_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a)
```

AST с фрагментами · строки 311–332

```
312 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
313   Возвращает _mm512_mask_mov_epi8(src, k, a)
314   Ветка препроцессора — #else
315     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), r_;
320     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
321       Записывает в r_.m256i[0] значение simde_mm256_mask_mov_epi8(src_.m256i[0], HEDLEY_STATIC_CAST(simde__mmask32, k ), a_.m256i[0])
322       Записывает в r_.m256i[1] значение simde_mm256_mask_mov_epi8(src_.m256i[1], HEDLEY_STATIC_CAST(simde__mmask32, k >> 32), a_.m256i[1])
323       Ветка препроцессора — #else
324         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
325         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
325         Фрагмент с неоднозначным синтаксисом — i++)
326         Записывает в r_.i8[i] значение ((k >> i) & 1) ? a_.i8[i] : src_.i8[i]
330     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103871"></a>

## simde_mm512_mask_mov_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 340 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mov_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a)
```

AST с фрагментами · строки 340–361

```
341 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
342   Возвращает _mm512_mask_mov_epi16(src, k, a)
343   Ветка препроцессора — #else
344     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), r_;
349     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
350       Записывает в r_.m256i[0] значение simde_mm256_mask_mov_epi16(src_.m256i[0], HEDLEY_STATIC_CAST(simde__mmask16, k ), a_.m256i[0])
351       Записывает в r_.m256i[1] значение simde_mm256_mask_mov_epi16(src_.m256i[1], HEDLEY_STATIC_CAST(simde__mmask16, k >> 16), a_.m256i[1])
352       Ветка препроцессора — #else
353         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
354         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
354         Фрагмент с неоднозначным синтаксисом — i++)
355         Записывает в r_.i16[i] значение ((k >> i) & 1) ? a_.i16[i] : src_.i16[i]
359     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103872"></a>

## simde_mm512_mask_mov_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 369 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mov_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 369–390

```
370 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
371   Возвращает _mm512_mask_mov_epi32(src, k, a)
372   Ветка препроцессора — #else
373     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), r_;
378     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
379       Записывает в r_.m256i[0] значение simde_mm256_mask_mov_epi32(src_.m256i[0], HEDLEY_STATIC_CAST(simde__mmask8, k ), a_.m256i[0])
380       Записывает в r_.m256i[1] значение simde_mm256_mask_mov_epi32(src_.m256i[1], HEDLEY_STATIC_CAST(simde__mmask8, k >> 8), a_.m256i[1])
381       Ветка препроцессора — #else
382         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
383         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
383         Фрагмент с неоднозначным синтаксисом — i++)
384         Записывает в r_.i32[i] значение ((k >> i) & 1) ? a_.i32[i] : src_.i32[i]
388     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103873"></a>

## simde_mm512_mask_mov_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 398 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mov_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 398–420

```
399 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
400   Возвращает _mm512_mask_mov_epi64(src, k, a)
401   Ветка препроцессора — #else
402     Объявляет — simde__m512i_private src_ = simde__m512i_to_private(src), a_ = simde__m512i_to_private(a), r_;
408     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
409       Записывает в r_.m256i[0] значение simde_mm256_mask_mov_epi64(src_.m256i[0], k , a_.m256i[0])
410       Записывает в r_.m256i[1] значение simde_mm256_mask_mov_epi64(src_.m256i[1], k >> 4, a_.m256i[1])
411       Ветка препроцессора — #else
412         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
413         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
413         Фрагмент с неоднозначным синтаксисом — i++)
414         Записывает в r_.i64[i] значение ((k >> i) & 1) ? a_.i64[i] : src_.i64[i]
418     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103874"></a>

## simde_mm512_mask_mov_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 428 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_mov_pd(simde__m512d src,simde__mmask8 k,simde__m512d a)
```

AST · строки 428–434

```
429 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
430   Возвращает _mm512_mask_mov_pd(src, k, a)
431   Ветка препроцессора — #else
432     Возвращает simde_mm512_castsi512_pd(simde_mm512_mask_mov_epi64(simde_mm512_castpd_si512(src), k, simde_mm512_castpd_si512(a)))
```

<a id="sym-2103875"></a>

## simde_mm512_mask_mov_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 442 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_mov_ps(simde__m512 src,simde__mmask16 k,simde__m512 a)
```

AST · строки 442–448

```
443 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
444   Возвращает _mm512_mask_mov_ps(src, k, a)
445   Ветка препроцессора — #else
446     Возвращает simde_mm512_castsi512_ps(simde_mm512_mask_mov_epi32(simde_mm512_castps_si512(src), k, simde_mm512_castps_si512(a)))
```

<a id="sym-2103876"></a>

## simde_x_mm512_mask_mov_ph

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 456 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_x_mm512_mask_mov_ph(simde__m512h src,simde__mmask32 k,simde__m512h a)
```

AST · строки 456–458

```
457 Возвращает simde_mm512_castsi512_ph(simde_mm512_mask_mov_epi16(simde_mm512_castph_si512(src), k, simde_mm512_castph_si512(a)))
```

<a id="sym-2103877"></a>

## simde_mm_maskz_mov_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 462 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_mov_epi8(simde__mmask16 k,simde__m128i a)
```

AST с фрагментами · строки 462–477

```
463 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
464   Возвращает _mm_maskz_mov_epi8(k, a)
465   Ветка препроцессора — #else
466     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), r_;
470     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
471     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
471     Фрагмент с неоднозначным синтаксисом — i++)
472     Записывает в r_.i8[i] значение ((k >> i) & 1) ? a_.i8[i] : INT8_C(0)
475     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103878"></a>

## simde_mm_maskz_mov_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 485 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_mov_epi16(simde__mmask8 k,simde__m128i a)
```

AST с фрагментами · строки 485–500

```
486 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
487   Возвращает _mm_maskz_mov_epi16(k, a)
488   Ветка препроцессора — #else
489     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), r_;
493     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
494     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
494     Фрагмент с неоднозначным синтаксисом — i++)
495     Записывает в r_.i16[i] значение ((k >> i) & 1) ? a_.i16[i] : INT16_C(0)
498     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103879"></a>

## simde_mm_maskz_mov_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 508 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_mov_epi32(simde__mmask8 k,simde__m128i a)
```

AST с фрагментами · строки 508–523

```
509 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
510   Возвращает _mm_maskz_mov_epi32(k, a)
511   Ветка препроцессора — #else
512     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), r_;
516     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
517     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
517     Фрагмент с неоднозначным синтаксисом — i++)
518     Записывает в r_.i32[i] значение ((k >> i) & 1) ? a_.i32[i] : INT32_C(0)
521     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103880"></a>

## simde_mm_maskz_mov_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 531 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_mov_epi64(simde__mmask8 k,simde__m128i a)
```

AST с фрагментами · строки 531–547

```
532 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
533   Возвращает _mm_maskz_mov_epi64(k, a)
534   Ветка препроцессора — #else
535     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), r_;
540     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
541     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
541     Фрагмент с неоднозначным синтаксисом — i++)
542     Записывает в r_.i64[i] значение ((k >> i) & 1) ? a_.i64[i] : INT64_C(0)
545     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103881"></a>

## simde_mm_maskz_mov_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 555 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_mov_pd(simde__mmask8 k,simde__m128d a)
```

AST · строки 555–561

```
556 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
557   Возвращает _mm_maskz_mov_pd(k, a)
558   Ветка препроцессора — #else
559     Возвращает simde_mm_castsi128_pd(simde_mm_maskz_mov_epi64(k, simde_mm_castpd_si128(a)))
```

<a id="sym-2103882"></a>

## simde_mm_maskz_mov_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 569 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_mov_ps(simde__mmask8 k,simde__m128 a)
```

AST · строки 569–575

```
570 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
571   Возвращает _mm_maskz_mov_ps(k, a)
572   Ветка препроцессора — #else
573     Возвращает simde_mm_castsi128_ps(simde_mm_maskz_mov_epi32(k, simde_mm_castps_si128(a)))
```

<a id="sym-2103883"></a>

## simde_mm256_maskz_mov_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 583 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_mov_epi8(simde__mmask32 k,simde__m256i a)
```

AST с фрагментами · строки 583–603

```
584 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
585   Возвращает _mm256_maskz_mov_epi8(k, a)
586   Ветка препроцессора — #else
587     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), r_;
591     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
592       Записывает в r_.m128i[0] значение simde_mm_maskz_mov_epi8(HEDLEY_STATIC_CAST(simde__mmask16, k ), a_.m128i[0])
593       Записывает в r_.m128i[1] значение simde_mm_maskz_mov_epi8(HEDLEY_STATIC_CAST(simde__mmask16, k >> 16), a_.m128i[1])
594       Ветка препроцессора — #else
595         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
596         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
596         Фрагмент с неоднозначным синтаксисом — i++)
597         Записывает в r_.i8[i] значение ((k >> i) & 1) ? a_.i8[i] : INT8_C(0)
601     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103884"></a>

## simde_mm256_maskz_mov_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 611 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_mov_epi16(simde__mmask16 k,simde__m256i a)
```

AST с фрагментами · строки 611–631

```
612 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
613   Возвращает _mm256_maskz_mov_epi16(k, a)
614   Ветка препроцессора — #else
615     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), r_;
619     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
620       Записывает в r_.m128i[0] значение simde_mm_maskz_mov_epi16(HEDLEY_STATIC_CAST(simde__mmask8, k ), a_.m128i[0])
621       Записывает в r_.m128i[1] значение simde_mm_maskz_mov_epi16(HEDLEY_STATIC_CAST(simde__mmask8, k >> 8), a_.m128i[1])
622       Ветка препроцессора — #else
623         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
624         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
624         Фрагмент с неоднозначным синтаксисом — i++)
625         Записывает в r_.i16[i] значение ((k >> i) & 1) ? a_.i16[i] : INT16_C(0)
629     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103885"></a>

## simde_mm256_maskz_mov_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 639 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_mov_epi32(simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 639–659

```
640 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
641   Возвращает _mm256_maskz_mov_epi32(k, a)
642   Ветка препроцессора — #else
643     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), r_;
647     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
648       Записывает в r_.m128i[0] значение simde_mm_maskz_mov_epi32(k , a_.m128i[0])
649       Записывает в r_.m128i[1] значение simde_mm_maskz_mov_epi32(k >> 4, a_.m128i[1])
650       Ветка препроцессора — #else
651         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
652         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
652         Фрагмент с неоднозначным синтаксисом — i++)
653         Записывает в r_.i32[i] значение ((k >> i) & 1) ? a_.i32[i] : INT32_C(0)
657     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103886"></a>

## simde_mm256_maskz_mov_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 667 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_mov_epi64(simde__mmask8 k,simde__m256i a)
```

AST с фрагментами · строки 667–688

```
668 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
669   Возвращает _mm256_maskz_mov_epi64(k, a)
670   Ветка препроцессора — #else
671     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), r_;
676     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
677       Записывает в r_.m128i[0] значение simde_mm_maskz_mov_epi64(k , a_.m128i[0])
678       Записывает в r_.m128i[1] значение simde_mm_maskz_mov_epi64(k >> 2, a_.m128i[1])
679       Ветка препроцессора — #else
680         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
681         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
681         Фрагмент с неоднозначным синтаксисом — i++)
682         Записывает в r_.i64[i] значение ((k >> i) & 1) ? a_.i64[i] : INT64_C(0)
686     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103887"></a>

## simde_mm256_maskz_mov_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 696 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_mov_pd(simde__mmask8 k,simde__m256d a)
```

AST · строки 696–702

```
697 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
698   Возвращает _mm256_maskz_mov_pd(k, a)
699   Ветка препроцессора — #else
700     Возвращает simde_mm256_castsi256_pd(simde_mm256_maskz_mov_epi64(k, simde_mm256_castpd_si256(a)))
```

<a id="sym-2103888"></a>

## simde_mm256_maskz_mov_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 710 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_mov_ps(simde__mmask8 k,simde__m256 a)
```

AST · строки 710–716

```
711 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
712   Возвращает _mm256_maskz_mov_ps(k, a)
713   Ветка препроцессора — #else
714     Возвращает simde_mm256_castsi256_ps(simde_mm256_maskz_mov_epi32(k, simde_mm256_castps_si256(a)))
```

<a id="sym-2103889"></a>

## simde_mm512_maskz_mov_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 724 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mov_epi8(simde__mmask64 k,simde__m512i a)
```

AST · строки 724–743

```
725 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
726   Возвращает _mm512_maskz_mov_epi8(k, a)
727   Ветка препроцессора — #else
728     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), r_;
732     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
733       Записывает в r_.m256i[0] значение simde_mm256_maskz_mov_epi8(HEDLEY_STATIC_CAST(simde__mmask32, k ), a_.m256i[0])
734       Записывает в r_.m256i[1] значение simde_mm256_maskz_mov_epi8(HEDLEY_STATIC_CAST(simde__mmask32, k >> 32), a_.m256i[1])
735       Ветка препроцессора — #else
736         Цикл — for (size_t i = 0 ; i < (sizeof(r_.i8) / sizeof(r_.i8[0])) ; i++)
737           Записывает в r_.i8[i] значение ((k >> i) & 1) ? a_.i8[i] : INT8_C(0)
741     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103890"></a>

## simde_mm512_maskz_mov_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 751 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mov_epi16(simde__mmask32 k,simde__m512i a)
```

AST с фрагментами · строки 751–771

```
752 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
753   Возвращает _mm512_maskz_mov_epi16(k, a)
754   Ветка препроцессора — #else
755     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), r_;
759     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
760       Записывает в r_.m256i[0] значение simde_mm256_maskz_mov_epi16(HEDLEY_STATIC_CAST(simde__mmask16, k ), a_.m256i[0])
761       Записывает в r_.m256i[1] значение simde_mm256_maskz_mov_epi16(HEDLEY_STATIC_CAST(simde__mmask16, k >> 16), a_.m256i[1])
762       Ветка препроцессора — #else
763         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
764         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
764         Фрагмент с неоднозначным синтаксисом — i++)
765         Записывает в r_.i16[i] значение ((k >> i) & 1) ? a_.i16[i] : INT16_C(0)
769     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103891"></a>

## simde_mm512_maskz_mov_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 779 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mov_epi32(simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 779–799

```
780 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
781   Возвращает _mm512_maskz_mov_epi32(k, a)
782   Ветка препроцессора — #else
783     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), r_;
787     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
788       Записывает в r_.m256i[0] значение simde_mm256_maskz_mov_epi32(HEDLEY_STATIC_CAST(simde__mmask8, k ), a_.m256i[0])
789       Записывает в r_.m256i[1] значение simde_mm256_maskz_mov_epi32(HEDLEY_STATIC_CAST(simde__mmask8, k >> 8), a_.m256i[1])
790       Ветка препроцессора — #else
791         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
792         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
792         Фрагмент с неоднозначным синтаксисом — i++)
793         Записывает в r_.i32[i] значение ((k >> i) & 1) ? a_.i32[i] : INT32_C(0)
797     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103892"></a>

## simde_mm512_maskz_mov_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 807 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mov_epi64(simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 807–828

```
808 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
809   Возвращает _mm512_maskz_mov_epi64(k, a)
810   Ветка препроцессора — #else
811     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), r_;
816     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
817       Записывает в r_.m256i[0] значение simde_mm256_maskz_mov_epi64(k , a_.m256i[0])
818       Записывает в r_.m256i[1] значение simde_mm256_maskz_mov_epi64(k >> 4, a_.m256i[1])
819       Ветка препроцессора — #else
820         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
821         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
821         Фрагмент с неоднозначным синтаксисом — i++)
822         Записывает в r_.i64[i] значение ((k >> i) & 1) ? a_.i64[i] : INT64_C(0)
826     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103893"></a>

## simde_mm512_maskz_mov_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 836 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_mov_pd(simde__mmask8 k,simde__m512d a)
```

AST · строки 836–842

```
837 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
838   Возвращает _mm512_maskz_mov_pd(k, a)
839   Ветка препроцессора — #else
840     Возвращает simde_mm512_castsi512_pd(simde_mm512_maskz_mov_epi64(k, simde_mm512_castpd_si512(a)))
```

<a id="sym-2103894"></a>

## simde_mm512_maskz_mov_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mov.h, строка 850 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_mov_ps(simde__mmask16 k,simde__m512 a)
```

AST · строки 850–856

```
851 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
852   Возвращает _mm512_maskz_mov_ps(k, a)
853   Ветка препроцессора — #else
854     Возвращает simde_mm512_castsi512_ps(simde_mm512_maskz_mov_epi32(k, simde_mm512_castps_si512(a)))
```

<a id="sym-2103895"></a>

## simde_mm_movepi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 42 · function

```
simde_mm_movepi8_mask(simde__m128i a)
```

AST с фрагментами · строки 42–58

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
44   Возвращает _mm_movepi8_mask(a)
45   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
46     Возвращает HEDLEY_STATIC_CAST(simde__mmask16, simde_mm_movemask_epi8(a))
47     Ветка препроцессора — #else
48       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
49       Объявляет — simde__mmask16 r = 0;
51       Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
52       Цикл — for (size_t i = 0 ; i < (sizeof(a_.i8) / sizeof(a_.i8[0])) ; i++)
53         Обновляет r операцией |= с (a_.i8[i] < 0) ? (UINT64_C(1) << i) : 0
56       Возвращает r
```

<a id="sym-2103896"></a>

## simde_mm_movepi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_movepi16_mask(simde__m128i a)
```

AST с фрагментами · строки 66–89

```
67 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
68   Возвращает _mm_movepi16_mask(a)
69   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
72     Объявляет — uint_fast16_t r = HEDLEY_STATIC_CAST(uint_fast16_t, simde_mm_movemask_epi8(a));
73     Записывает в r значение ( (r >> 1)) & UINT32_C(0x5555)
74     Записывает в r значение (r | (r >> 1)) & UINT32_C(0x3333)
75     Записывает в r значение (r | (r >> 2)) & UINT32_C(0x0f0f)
76     Записывает в r значение (r | (r >> 4)) & UINT32_C(0x00ff)
77     Возвращает HEDLEY_STATIC_CAST(simde__mmask8, r)
78     Ветка препроцессора — #else
79       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
80       Объявляет — simde__mmask8 r = 0;
82       Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
83       Цикл — for (size_t i = 0 ; i < (sizeof(a_.i16) / sizeof(a_.i16[0])) ; i++)
84         Обновляет r операцией |= с (a_.i16[i] < 0) ? (UINT32_C(1) << i) : 0
87       Возвращает r
```

<a id="sym-2103897"></a>

## simde_mm_movepi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_movepi32_mask(simde__m128i a)
```

AST с фрагментами · строки 97–113

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
99   Возвращает _mm_movepi32_mask(a)
100   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
101     Возвращает HEDLEY_STATIC_CAST(simde__mmask8, simde_mm_movemask_ps(simde_mm_castsi128_ps(a)))
102     Ветка препроцессора — #else
103       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
104       Объявляет — simde__mmask8 r = 0;
106       Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
107       Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; i++)
108         Обновляет r операцией |= с (a_.i32[i] < 0) ? (UINT32_C(1) << i) : 0
111       Возвращает r
```

<a id="sym-2103898"></a>

## simde_mm_movepi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm_movepi64_mask(simde__m128i a)
```

AST с фрагментами · строки 121–137

```
122 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
123   Возвращает _mm_movepi64_mask(a)
124   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
125     Возвращает HEDLEY_STATIC_CAST(simde__mmask8, simde_mm_movemask_pd(simde_mm_castsi128_pd(a)))
126     Ветка препроцессора — #else
127       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
128       Объявляет — simde__mmask8 r = 0;
130       Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
131       Цикл — for (size_t i = 0 ; i < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; i++)
132         Обновляет r операцией |= с (a_.i64[i] < 0) ? (UINT32_C(1) << i) : 0
135       Возвращает r
```

<a id="sym-2103899"></a>

## simde_mm256_movepi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm256_movepi8_mask(simde__m256i a)
```

AST с фрагментами · строки 145–165

```
146 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
147   Возвращает _mm256_movepi8_mask(a)
148   Ветка препроцессора — #else
149     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
150     Объявляет — simde__mmask32 r = 0;
152     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
153       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m128i) / sizeof(a_.m128i[0])) ; i++)
154         Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask32, simde_mm_movepi8_mask(a_.m128i[i])) << (i * 16)
156       Ветка препроцессора — #else
157         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
158         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i8) / sizeof(a_.i8[0])) ; i++)
159           Обновляет r операцией |= с (a_.i8[i] < 0) ? (UINT64_C(1) << i) : 0
163     Возвращает HEDLEY_STATIC_CAST(simde__mmask32, r)
```

<a id="sym-2103900"></a>

## simde_mm256_movepi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm256_movepi16_mask(simde__m256i a)
```

AST с фрагментами · строки 173–193

```
174 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
175   Возвращает _mm256_movepi16_mask(a)
176   Ветка препроцессора — #else
177     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
178     Объявляет — simde__mmask16 r = 0;
180     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
181       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m128i) / sizeof(a_.m128i[0])) ; i++)
182         Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask16, simde_mm_movepi16_mask(a_.m128i[i])) << (i * 8)
184       Ветка препроцессора — #else
185         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
186         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i16) / sizeof(a_.i16[0])) ; i++)
187           Обновляет r операцией |= с (a_.i16[i] < 0) ? (UINT32_C(1) << i) : 0
191     Возвращает r
```

<a id="sym-2103901"></a>

## simde_mm256_movepi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_movepi32_mask(simde__m256i a)
```

AST с фрагментами · строки 201–221

```
202 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
203   Возвращает _mm256_movepi32_mask(a)
204   Ветка препроцессора — #else
205     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
206     Объявляет — simde__mmask8 r = 0;
208     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
209       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m128i) / sizeof(a_.m128i[0])) ; i++)
210         Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask16, simde_mm_movepi32_mask(a_.m128i[i])) << (i * 4)
212       Ветка препроцессора — #else
213         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
214         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; i++)
215           Обновляет r операцией |= с (a_.i32[i] < 0) ? (UINT32_C(1) << i) : 0
219     Возвращает r
```

<a id="sym-2103902"></a>

## simde_mm256_movepi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_movepi64_mask(simde__m256i a)
```

AST с фрагментами · строки 229–249

```
230 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
231   Возвращает _mm256_movepi64_mask(a)
232   Ветка препроцессора — #else
233     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a);
234     Объявляет — simde__mmask8 r = 0;
236     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
237       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m128i) / sizeof(a_.m128i[0])) ; i++)
238         Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask8, simde_mm_movepi64_mask(a_.m128i[i])) << (i * 2)
240       Ветка препроцессора — #else
241         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
242         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; i++)
243           Обновляет r операцией |= с (a_.i64[i] < 0) ? (UINT32_C(1) << i) : 0
247     Возвращает r
```

<a id="sym-2103903"></a>

## simde_mm512_movepi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 257 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_movepi8_mask(simde__m512i a)
```

AST с фрагментами · строки 257–279

```
258 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
259   Возвращает _mm512_movepi8_mask(a)
260   Ветка препроцессора — #else
261     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
262     Объявляет — simde__mmask64 r = 0;
264     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
265       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
266         Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask64, simde_mm256_movepi8_mask(a_.m256i[i])) << (i * 32)
268       Ветка препроцессора — #else
269         Записывает в r значение 0
271         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
272         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i8) / sizeof(a_.i8[0])) ; i++)
273           Обновляет r операцией |= с (a_.i8[i] < 0) ? (UINT64_C(1) << i) : 0
277     Возвращает HEDLEY_STATIC_CAST(simde__mmask64, r)
```

<a id="sym-2103904"></a>

## simde_mm512_movepi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 287 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_movepi16_mask(simde__m512i a)
```

AST с фрагментами · строки 287–307

```
288 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
289   Возвращает _mm512_movepi16_mask(a)
290   Ветка препроцессора — #else
291     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
292     Объявляет — simde__mmask32 r = 0;
294     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
295       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
296         Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask32, simde_mm256_movepi16_mask(a_.m256i[i])) << (i * 16)
298       Ветка препроцессора — #else
299         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
300         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i16) / sizeof(a_.i16[0])) ; i++)
301           Обновляет r операцией |= с (a_.i16[i] < 0) ? (UINT32_C(1) << i) : 0
305     Возвращает r
```

<a id="sym-2103905"></a>

## simde_mm512_movepi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_movepi32_mask(simde__m512i a)
```

AST с фрагментами · строки 315–335

```
316 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
317   Возвращает _mm512_movepi32_mask(a)
318   Ветка препроцессора — #else
319     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
320     Объявляет — simde__mmask16 r = 0;
322     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
323       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
324         Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask16, simde_mm256_movepi32_mask(a_.m256i[i])) << (i * 8)
326       Ветка препроцессора — #else
327         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
328         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; i++)
329           Обновляет r операцией |= с (a_.i32[i] < 0) ? (UINT32_C(1) << i) : 0
333     Возвращает r
```

<a id="sym-2103906"></a>

## simde_mm512_movepi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/mov_mask.h, строка 343 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_movepi64_mask(simde__m512i a)
```

AST с фрагментами · строки 343–363

```
344 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
345   Возвращает _mm512_movepi64_mask(a)
346   Ветка препроцессора — #else
347     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a);
348     Объявляет — simde__mmask8 r = 0;
350     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
351       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
352         Обновляет r операцией |= с simde_mm256_movepi64_mask(a_.m256i[i]) << (i * 4)
354       Ветка препроцессора — #else
355         Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
356         Цикл — for (size_t i = 0 ; i < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; i++)
357           Обновляет r операцией |= с (a_.i64[i] < 0) ? (UINT32_C(1) << i) : 0
361     Возвращает r
```

<a id="sym-2103907"></a>

## simde_mm_movm_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 41 · function

```
simde_mm_movm_epi8(simde__mmask16 k)
```

AST с фрагментами · строки 41–74

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
43   Возвращает _mm_movm_epi8(k)
44   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
45     Объявляет — const simde__m128i zero = simde_mm_setzero_si128();
46     Объявляет — const simde__m128i bits = simde_mm_set_epi16(0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80);
47     Объявляет — const simde__m128i shuffle = simde_mm_set_epi8(15, 13, 11, 9, 7, 5, 3, 1, 14, 12, 10, 8, 6, 4, 2, 0);
48     Объявляет — simde__m128i r;
50     Записывает в r значение simde_mm_set1_epi16(HEDLEY_STATIC_CAST(short, k))
51     Записывает в r значение simde_mm_mullo_epi16(r, bits)
52     Записывает в r значение simde_mm_shuffle_epi8(r, shuffle)
53     Записывает в r значение simde_mm_cmpgt_epi8(zero, r)
55     Возвращает r
56     Ветка препроцессора — #else
57       Объявляет — simde__m128i_private r_;
59       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
60         Объявляет — static const int8_t pos_data[] = { 7, 6, 5, 4, 3, 2, 1, 0 };
61         Объявляет — int8x8_t pos = vld1_s8(pos_data);
62         Записывает в r_.neon_i8 значение vcombine_s8( vshr_n_s8(vshl_s8(vdup_n_s8(HEDLEY_STATIC_CAST(int8_t, k)), pos), 7), vshr_n_s8(vshl_s8(vdup_n_s8(HEDLEY_STATIC_CAST(int8_t, k >> 8)), pos), 7))
65         Ветка препроцессора — #else
66           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
67           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
67           Фрагмент с неоднозначным синтаксисом — i++)
68           Записывает в r_.i8[i] значение ((k >> i) & 1) ? ~INT8_C(0) : INT8_C(0)
72       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103908"></a>

## simde_mm256_movm_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_movm_epi8(simde__mmask32 k)
```

AST с фрагментами · строки 82–112

```
83 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
84   Возвращает _mm256_movm_epi8(k)
85   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
86     Объявляет — const simde__m256i zero = simde_mm256_setzero_si256();
87     Объявляет — const simde__m256i bits = simde_mm256_broadcastsi128_si256(simde_mm_set_epi16(0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80));
88     Объявляет — const simde__m256i shuffle = simde_mm256_broadcastsi128_si256(simde_mm_set_epi8(15, 13, 11, 9, 7, 5, 3, 1, 14, 12, 10, 8, 6, 4, 2, 0));
89     Объявляет — simde__m256i r;
91     Записывает в r значение simde_mm256_set_m128i(_mm_set1_epi16(HEDLEY_STATIC_CAST(short, k >> 16)), _mm_set1_epi16(HEDLEY_STATIC_CAST(short, k)))
92     Записывает в r значение simde_mm256_mullo_epi16(r, bits)
93     Записывает в r значение simde_mm256_shuffle_epi8(r, shuffle)
94     Записывает в r значение simde_mm256_cmpgt_epi8(zero, r)
96     Возвращает r
97     Ветка препроцессора — #else
98       Объявляет — simde__m256i_private r_;
100       Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
101         Записывает в r_.m128i[0] значение simde_mm_movm_epi8(HEDLEY_STATIC_CAST(simde__mmask16, k))
102         Записывает в r_.m128i[1] значение simde_mm_movm_epi8(HEDLEY_STATIC_CAST(simde__mmask16, k >> 16))
103         Ветка препроцессора — #else
104           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
105           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
105           Фрагмент с неоднозначным синтаксисом — i++)
106           Записывает в r_.i8[i] значение ((k >> i) & 1) ? ~INT8_C(0) : INT8_C(0)
110       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103909"></a>

## simde_mm512_movm_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_movm_epi8(simde__mmask64 k)
```

AST с фрагментами · строки 120–138

```
121 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
122   Возвращает _mm512_movm_epi8(k)
123   Ветка препроцессора — #else
124     Объявляет — simde__m512i_private r_;
126     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
127       Записывает в r_.m256i[0] значение simde_mm256_movm_epi8(HEDLEY_STATIC_CAST(simde__mmask32, k))
128       Записывает в r_.m256i[1] значение simde_mm256_movm_epi8(HEDLEY_STATIC_CAST(simde__mmask32, k >> 32))
129       Ветка препроцессора — #else
130         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
131         Фрагмент с неоднозначным синтаксисом — i++)
132         Записывает в r_.i8[i] значение ((k >> i) & 1) ? ~INT8_C(0) : INT8_C(0)
136     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103910"></a>

## simde_mm_movm_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 146 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_movm_epi16(simde__mmask8 k)
```

AST с фрагментами · строки 146–174

```
147 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
148   Возвращает _mm_movm_epi16(k)
149   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
150     Объявляет — const simde__m128i bits = simde_mm_set_epi16(0x0100, 0x0200, 0x0400, 0x0800, 0x1000, 0x2000, 0x4000, INT16_MIN /* 0x8000 */);
151     Объявляет — simde__m128i r;
153     Записывает в r значение simde_mm_set1_epi16(HEDLEY_STATIC_CAST(short, k))
154     Записывает в r значение simde_mm_mullo_epi16(r, bits)
155     Записывает в r значение simde_mm_srai_epi16(r, 15)
157     Возвращает r
158     Ветка препроцессора — #else
159       Объявляет — simde__m128i_private r_;
161       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162         Объявляет — static const int16_t pos_data[] = { 15, 14, 13, 12, 11, 10, 9, 8 };
163         Объявляет — const int16x8_t pos = vld1q_s16(pos_data);
164         Записывает в r_.neon_i16 значение vshrq_n_s16(vshlq_s16(vdupq_n_s16(HEDLEY_STATIC_CAST(int16_t, k)), pos), 15)
165         Ветка препроцессора — #else
166           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
167           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
167           Фрагмент с неоднозначным синтаксисом — i++)
168           Записывает в r_.i16[i] значение ((k >> i) & 1) ? ~INT16_C(0) : INT16_C(0)
172       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103911"></a>

## simde_mm256_movm_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_movm_epi16(simde__mmask16 k)
```

AST с фрагментами · строки 182–210

```
183 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
184   Возвращает _mm256_movm_epi16(k)
185   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
186     Объявляет — const __m256i bits = _mm256_set_epi16(0x0001, 0x0002, 0x0004, 0x0008, 0x0010, 0x0020, 0x0040, 0x0080, 0x0100, 0x0200, 0x0400, 0x0800, 0x1000, 0x2000, 0x4000, INT16_MIN /* 0x8000 */);
188     Объявляет — __m256i r;
190     Записывает в r значение _mm256_set1_epi16(HEDLEY_STATIC_CAST(short, k))
191     Записывает в r значение _mm256_mullo_epi16(r, bits)
192     Записывает в r значение _mm256_srai_epi16(r, 15)
194     Возвращает r
195     Ветка препроцессора — #else
196       Объявляет — simde__m256i_private r_;
198       Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
199         Записывает в r_.m128i[0] значение simde_mm_movm_epi16(HEDLEY_STATIC_CAST(simde__mmask8, k))
200         Записывает в r_.m128i[1] значение simde_mm_movm_epi16(HEDLEY_STATIC_CAST(simde__mmask8, k >> 8))
201         Ветка препроцессора — #else
202           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
203           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
203           Фрагмент с неоднозначным синтаксисом — i++)
204           Записывает в r_.i16[i] значение ((k >> i) & 1) ? ~INT16_C(0) : INT16_C(0)
208       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103912"></a>

## simde_mm512_movm_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 218 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_movm_epi16(simde__mmask32 k)
```

AST с фрагментами · строки 218–236

```
219 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
220   Возвращает _mm512_movm_epi16(k)
221   Ветка препроцессора — #else
222     Объявляет — simde__m512i_private r_;
224     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
225       Записывает в r_.m256i[0] значение simde_mm256_movm_epi16(HEDLEY_STATIC_CAST(simde__mmask16, k))
226       Записывает в r_.m256i[1] значение simde_mm256_movm_epi16(HEDLEY_STATIC_CAST(simde__mmask16, k >> 16))
227       Ветка препроцессора — #else
228         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
229         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
229         Фрагмент с неоднозначным синтаксисом — i++)
230         Записывает в r_.i16[i] значение ((k >> i) & 1) ? ~INT16_C(0) : INT16_C(0)
234     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103913"></a>

## simde_mm_movm_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 244 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_movm_epi32(simde__mmask8 k)
```

AST с фрагментами · строки 244–281

```
245 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
246   Возвращает _mm_movm_epi32(k)
247   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
248     Объявляет — const __m128i shifts = _mm_set_epi32(28, 29, 30, 31);
249     Объявляет — __m128i r;
251     Записывает в r значение _mm_set1_epi32(HEDLEY_STATIC_CAST(int, k))
252     Записывает в r значение _mm_sllv_epi32(r, shifts)
253     Записывает в r значение _mm_srai_epi32(r, 31)
255     Возвращает r
256     Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
257       Объявляет — const simde__m128i bits = simde_mm_set_epi32(0x10000000, 0x20000000, 0x40000000, INT32_MIN /* 0x80000000 */);
258       Объявляет — simde__m128i r;
260       Записывает в r значение simde_mm_set1_epi16(HEDLEY_STATIC_CAST(short, k))
261       Записывает в r значение simde_mm_mullo_epi16(r, bits)
262       Записывает в r значение simde_mm_srai_epi32(r, 31)
264       Возвращает r
265       Ветка препроцессора — #else
266         Объявляет — simde__m128i_private r_;
268         Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
269           Объявляет — static const int32_t pos_data[] = { 31, 30, 29, 28 };
270           Объявляет — const int32x4_t pos = vld1q_s32(pos_data);
271           Записывает в r_.neon_i32 значение vshrq_n_s32(vshlq_s32(vdupq_n_s32(HEDLEY_STATIC_CAST(int32_t, k)), pos), 31)
272           Ветка препроцессора — #else
273             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
274             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
274             Фрагмент с неоднозначным синтаксисом — i++)
275             Записывает в r_.i32[i] значение ((k >> i) & 1) ? ~INT32_C(0) : INT32_C(0)
279         Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103914"></a>

## simde_mm256_movm_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 289 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_movm_epi32(simde__mmask8 k)
```

AST с фрагментами · строки 289–316

```
290 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
291   Возвращает _mm256_movm_epi32(k)
292   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
293     Объявляет — const __m256i shifts = _mm256_set_epi32(24, 25, 26, 27, 28, 29, 30, 31);
294     Объявляет — __m256i r;
296     Записывает в r значение _mm256_set1_epi32(HEDLEY_STATIC_CAST(int, k))
297     Записывает в r значение _mm256_sllv_epi32(r, shifts)
298     Записывает в r значение _mm256_srai_epi32(r, 31)
300     Возвращает r
301     Ветка препроцессора — #else
302       Объявляет — simde__m256i_private r_;
304       Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
305         Записывает в r_.m128i[0] значение simde_mm_movm_epi32(k )
306         Записывает в r_.m128i[1] значение simde_mm_movm_epi32(k >> 4)
307         Ветка препроцессора — #else
308           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
309           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
309           Фрагмент с неоднозначным синтаксисом — i++)
310           Записывает в r_.i32[i] значение ((k >> i) & 1) ? ~INT32_C(0) : INT32_C(0)
314       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103915"></a>

## simde_mm512_movm_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 324 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_movm_epi32(simde__mmask16 k)
```

AST с фрагментами · строки 324–342

```
325 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
326   Возвращает _mm512_movm_epi32(k)
327   Ветка препроцессора — #else
328     Объявляет — simde__m512i_private r_;
330     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
331       Записывает в r_.m256i[0] значение simde_mm256_movm_epi32(HEDLEY_STATIC_CAST(simde__mmask8, k ))
332       Записывает в r_.m256i[1] значение simde_mm256_movm_epi32(HEDLEY_STATIC_CAST(simde__mmask8, k >> 8))
333       Ветка препроцессора — #else
334         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
335         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
335         Фрагмент с неоднозначным синтаксисом — i++)
336         Записывает в r_.i32[i] значение ((k >> i) & 1) ? ~INT32_C(0) : INT32_C(0)
340     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103916"></a>

## simde_mm_movm_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 350 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_movm_epi64(simde__mmask8 k)
```

AST с фрагментами · строки 350–388

```
351 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
352   Возвращает _mm_movm_epi64(k)
354   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
355     Объявляет — const __m128i shifts = _mm_set_epi32(30, 30, 31, 31);
356     Объявляет — __m128i r;
358     Записывает в r значение _mm_set1_epi32(HEDLEY_STATIC_CAST(int, k))
359     Записывает в r значение _mm_sllv_epi32(r, shifts)
360     Записывает в r значение _mm_srai_epi32(r, 31)
362     Возвращает r
363     Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
364       Объявляет — const simde__m128i bits = simde_mm_set_epi32(0x40000000, 0x40000000, INT32_MIN /* 0x80000000 */, INT32_MIN /* 0x80000000 */);
365       Объявляет — simde__m128i r;
367       Записывает в r значение simde_mm_set1_epi16(HEDLEY_STATIC_CAST(short, k))
368       Записывает в r значение simde_mm_mullo_epi16(r, bits)
369       Записывает в r значение simde_mm_srai_epi32(r, 31)
371       Возвращает r
372       Ветка препроцессора — #else
373         Объявляет — simde__m128i_private r_;
375         Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
376           Объявляет — static const int64_t pos_data[] = { 63, 62 };
377           Объявляет — const int64x2_t pos = vld1q_s64(pos_data);
378           Записывает в r_.neon_i64 значение vshrq_n_s64(vshlq_s64(vdupq_n_s64(HEDLEY_STATIC_CAST(int64_t, k)), pos), 63)
379           Ветка препроцессора — #else
380             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
381             Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
381             Фрагмент с неоднозначным синтаксисом — i++)
382             Записывает в r_.i64[i] значение ((k >> i) & 1) ? ~INT64_C(0) : INT64_C(0)
386         Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103917"></a>

## simde_mm256_movm_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 396 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_movm_epi64(simde__mmask8 k)
```

AST с фрагментами · строки 396–424

```
397 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
398   Возвращает _mm256_movm_epi64(k)
399   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
400     Объявляет — const __m256i shifts = _mm256_set_epi32(28, 28, 29, 29, 30, 30, 31, 31);
401     Объявляет — __m256i r;
403     Записывает в r значение _mm256_set1_epi32(HEDLEY_STATIC_CAST(int, k))
404     Записывает в r значение _mm256_sllv_epi32(r, shifts)
405     Записывает в r значение _mm256_srai_epi32(r, 31)
407     Возвращает r
408     Ветка препроцессора — #else
409       Объявляет — simde__m256i_private r_;
412       Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
413         Записывает в r_.m128i[0] значение simde_mm_movm_epi64(k )
414         Записывает в r_.m128i[1] значение simde_mm_movm_epi64(k >> 2)
415         Ветка препроцессора — #else
416           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
417           Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
417           Фрагмент с неоднозначным синтаксисом — i++)
418           Записывает в r_.i64[i] значение ((k >> i) & 1) ? ~INT64_C(0) : INT64_C(0)
422       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103918"></a>

## simde_mm512_movm_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/movm.h, строка 432 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_movm_epi64(simde__mmask8 k)
```

AST с фрагментами · строки 432–451

```
433 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
434   Возвращает _mm512_movm_epi64(k)
435   Ветка препроцессора — #else
436     Объявляет — simde__m512i_private r_;
439     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
440       Записывает в r_.m256i[0] значение simde_mm256_movm_epi64(k )
441       Записывает в r_.m256i[1] значение simde_mm256_movm_epi64(k >> 4)
442       Ветка препроцессора — #else
443         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
444         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
444         Фрагмент с неоднозначным синтаксисом — i++)
445         Записывает в r_.i64[i] значение ((k >> i) & 1) ? ~INT64_C(0) : INT64_C(0)
449     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103919"></a>

## simde_mm512_mul_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 41 · function

```
simde_mm512_mul_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 41–61

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Возвращает _mm512_mul_ps(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
50     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
51       Записывает в r_.f32 значение a_.f32 * b_.f32
52       Ветка препроцессора — #else
53         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54         Операция — i < (sizeof(r_.m256) / sizeof(r_.m256[0]))
54         Фрагмент с неоднозначным синтаксисом — i++)
55         Записывает в r_.m256[i] значение simde_mm256_mul_ps(a_.m256[i], b_.m256[i])
59     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103920"></a>

## simde_mm512_mask_mul_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_mul_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
71   Возвращает _mm512_mask_mul_ps(src, k, a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_mul_ps(a, b))
```

<a id="sym-2103921"></a>

## simde_mm512_maskz_mul_ps

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_mul_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
85   Возвращает _mm512_maskz_mul_ps(k, a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_mul_ps(a, b))
```

<a id="sym-2103922"></a>

## simde_mm512_mul_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mul_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 97–117

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
99   Возвращает _mm512_mul_pd(a, b)
100   Ветка препроцессора — #else
101     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
106     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
107       Записывает в r_.f64 значение a_.f64 * b_.f64
108       Ветка препроцессора — #else
109         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
110         Операция — i < (sizeof(r_.m256d) / sizeof(r_.m256d[0]))
110         Фрагмент с неоднозначным синтаксисом — i++)
111         Записывает в r_.m256d[i] значение simde_mm256_mul_pd(a_.m256d[i], b_.m256d[i])
115     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103923"></a>

## simde_mm512_mask_mul_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_mul_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
127   Возвращает _mm512_mask_mul_pd(src, k, a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_mul_pd(a, b))
```

<a id="sym-2103924"></a>

## simde_mm512_maskz_mul_pd

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_mul_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
141   Возвращает _mm512_maskz_mul_pd(k, a, b)
142   Ветка препроцессора — #else
143     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_mul_pd(a, b))
```

<a id="sym-2103925"></a>

## simde_mm512_mul_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mul_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 153–180

```
154 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
155   Возвращает _mm512_mul_epi32(a, b)
156   Ветка препроцессора — #else
157     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
162     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_SHUFFLE_VECTOR_)
163       Объявляет — simde__m512i_private x;
164       Операция — __typeof__(r_.i64) ta, tb
167       Записывает в x.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 64, a_.i32, b_.i32, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
169       Вызывает SIMDE_CONVERT_VECTOR_(ta, x.m256i_private[0].i32)
170       Вызывает SIMDE_CONVERT_VECTOR_(tb, x.m256i_private[1].i32)
171       Записывает в r_.i64 значение ta * tb
172       Ветка препроцессора — #else
173         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
174         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
174         Фрагмент с неоднозначным синтаксисом — i++)
175         Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i32[i << 1]) * HEDLEY_STATIC_CAST(int64_t, b_.i32[i << 1])
178     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103926"></a>

## simde_mm512_mask_mul_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mul_epi32(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 188–194

```
189 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
190   Возвращает _mm512_mask_mul_epi32(src, k, a, b)
191   Ветка препроцессора — #else
192     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_mul_epi32(a, b))
```

<a id="sym-2103927"></a>

## simde_mm512_maskz_mul_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mul_epi32(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 202–208

```
203 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
204   Возвращает _mm512_maskz_mul_epi32(k, a, b)
205   Ветка препроцессора — #else
206     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_mul_epi32(a, b))
```

<a id="sym-2103928"></a>

## simde_mm512_mul_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mul_epu32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 216–242

```
217 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
218   Возвращает _mm512_mul_epu32(a, b)
219   Ветка препроцессора — #else
220     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
225     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_SHUFFLE_VECTOR_)
226       Объявляет — simde__m512i_private x;
227       Операция — __typeof__(r_.u64) ta, tb
229       Записывает в x.u32 значение SIMDE_SHUFFLE_VECTOR_(32, 64, a_.u32, b_.u32, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
230       Вызывает SIMDE_CONVERT_VECTOR_(ta, x.m256i_private[0].u32)
231       Вызывает SIMDE_CONVERT_VECTOR_(tb, x.m256i_private[1].u32)
232       Записывает в r_.u64 значение ta * tb
233       Ветка препроцессора — #else
234         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
235         Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
235         Фрагмент с неоднозначным синтаксисом — i++)
236         Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.u32[i << 1]) * HEDLEY_STATIC_CAST(uint64_t, b_.u32[i << 1])
240     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103929"></a>

## simde_mm512_mask_mul_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mul_epu32(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 250–256

```
251 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
252   Возвращает _mm512_mask_mul_epu32(src, k, a, b)
253   Ветка препроцессора — #else
254     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_mul_epu32(a, b))
```

<a id="sym-2103930"></a>

## simde_mm512_maskz_mul_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/mul.h, строка 264 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mul_epu32(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 264–270

```
265 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
266   Возвращает _mm512_maskz_mul_epu32(k, a, b)
267   Ветка препроцессора — #else
268     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_mul_epu32(a, b))
```

<a id="sym-2103931"></a>

## simde_mm512_mulhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mulhi.h, строка 40 · function

```
simde_mm512_mulhi_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 40–56

```
41 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
42   Возвращает _mm512_mulhi_epi16(a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST
54     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103932"></a>

## simde_mm512_mulhrs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mulhrs.h, строка 40 · function

```
simde_mm512_mulhrs_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 40–56

```
41 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
42   Возвращает _mm512_mulhrs_epi16(a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, (((HEDLEY_STATIC_CAST(int32_t, a_.i16[i]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i])) + 0x4000) >> 15))
54     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103933"></a>

## simde_mm512_mullo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/mullo.h, строка 40 · function

```
simde_mm512_mullo_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 40–56

```
41 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
42   Возвращает _mm512_mullo_epi16(a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i16[i] * b_.i16[i])
54     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103934"></a>

## simde_mm512_mullo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mullo.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mullo_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 64–80

```
65 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
66   Возвращает _mm512_mullo_epi32(a, b)
67   Ветка препроцессора — #else
68     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
73     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
74     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
74     Фрагмент с неоднозначным синтаксисом — i++)
75     Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i32[i] * b_.i32[i])
78     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103935"></a>

## simde_mm512_mask_mullo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mullo.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mullo_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
90   Возвращает _mm512_mask_mullo_epi32(src, k, a, b)
91   Ветка препроцессора — #else
92     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_mullo_epi32(a, b))
```

<a id="sym-2103936"></a>

## simde_mm512_maskz_mullo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/mullo.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mullo_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 102–108

```
103 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
104   Возвращает _mm512_maskz_mullo_epi32(k, a, b)
105   Ветка препроцессора — #else
106     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_mullo_epi32(a, b))
```

<a id="sym-2103937"></a>

## simde_mm512_mullo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mullo.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mullo_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 116–132

```
117 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
118   Возвращает _mm512_mullo_epi64(a, b)
119   Ветка препроцессора — #else
120     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
125     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
126     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
126     Фрагмент с неоднозначным синтаксисом — i++)
127     Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i64[i] * b_.i64[i])
130     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103938"></a>

## simde_mm512_mask_mullo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mullo.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_mullo_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 140–146

```
141 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
142   Возвращает _mm512_mask_mullo_epi64(src, k, a, b)
143   Ветка препроцессора — #else
144     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_mullo_epi64(a, b))
```

<a id="sym-2103939"></a>

## simde_mm512_maskz_mullo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/mullo.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_mullo_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 154–160

```
155 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
156   Возвращает _mm512_maskz_mullo_epi64(k, a, b)
157   Ветка препроцессора — #else
158     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_mullo_epi64(a, b))
```

<a id="sym-2103940"></a>

## simde_mm_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 13 · function

```
simde_mm_multishift_epi64_epi8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 13–29

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
15   Возвращает _mm_multishift_epi64_epi8(a, b)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
22     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
23     Операция — i < sizeof(r_.u8) / sizeof(r_.u8[0])
23     Фрагмент с неоднозначным синтаксисом — i++)
24     Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, (b_.u64[i / 8] >> (a_.u8[i] & 63)) | (b_.u64[i / 8] << (64 - (a_.u8[i] & 63))))
27     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103941"></a>

## simde_mm_mask_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 37 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_multishift_epi64_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 37–43

```
38 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
39   Возвращает _mm_mask_multishift_epi64_epi8(src, k, a, b)
40   Ветка препроцессора — #else
41     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_multishift_epi64_epi8(a, b))
```

<a id="sym-2103942"></a>

## simde_mm_maskz_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 51 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_multishift_epi64_epi8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 51–57

```
52 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
53   Возвращает _mm_maskz_multishift_epi64_epi8(k, a, b)
54   Ветка препроцессора — #else
55     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_multishift_epi64_epi8(a, b))
```

<a id="sym-2103943"></a>

## simde_mm256_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_multishift_epi64_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 65–81

```
66 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
67   Возвращает _mm256_multishift_epi64_epi8(a, b)
68   Ветка препроцессора — #else
69     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
74     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
75     Операция — i < sizeof(r_.u8) / sizeof(r_.u8[0])
75     Фрагмент с неоднозначным синтаксисом — i++)
76     Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, (b_.u64[i / 8] >> (a_.u8[i] & 63)) | (b_.u64[i / 8] << (64 - (a_.u8[i] & 63))))
79     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103944"></a>

## simde_mm256_mask_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_multishift_epi64_epi8(simde__m256i src,simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 89–95

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
91   Возвращает _mm256_mask_multishift_epi64_epi8(src, k, a, b)
92   Ветка препроцессора — #else
93     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_multishift_epi64_epi8(a, b))
```

<a id="sym-2103945"></a>

## simde_mm256_maskz_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_multishift_epi64_epi8(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 103–109

```
104 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
105   Возвращает _mm256_maskz_multishift_epi64_epi8(k, a, b)
106   Ветка препроцессора — #else
107     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_multishift_epi64_epi8(a, b))
```

<a id="sym-2103946"></a>

## simde_mm512_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_multishift_epi64_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 117–133

```
118 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
119   Возвращает _mm512_multishift_epi64_epi8(a, b)
120   Ветка препроцессора — #else
121     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
126     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
127     Операция — i < sizeof(r_.u8) / sizeof(r_.u8[0])
127     Фрагмент с неоднозначным синтаксисом — i++)
128     Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, (b_.u64[i / 8] >> (a_.u8[i] & 63)) | (b_.u64[i / 8] << (64 - (a_.u8[i] & 63))))
131     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103947"></a>

## simde_mm512_mask_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_multishift_epi64_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 141–147

```
142 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
143   Возвращает _mm512_mask_multishift_epi64_epi8(src, k, a, b)
144   Ветка препроцессора — #else
145     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_multishift_epi64_epi8(a, b))
```

<a id="sym-2103948"></a>

## simde_mm512_maskz_multishift_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/multishift.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_multishift_epi64_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 155–161

```
156 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
157   Возвращает _mm512_maskz_multishift_epi64_epi8(k, a, b)
158   Ветка препроцессора — #else
159     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_multishift_epi64_epi8(a, b))
```

<a id="sym-2103949"></a>

## simde_x_mm512_negate_ps

Source/ThirdParty/simde/include/simde/x86/avx512/negate.h, строка 41 · function

```
simde_x_mm512_negate_ps(simde__m512 a)
```

AST с фрагментами · строки 41–60

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
43   Возвращает simde_mm512_xor_ps(a,_mm512_set1_ps(SIMDE_FLOAT32_C(-0.0)))
44   Ветка препроцессора — #else
45     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a);
49     Ветка препроцессора — #if defined(SIMDE_VECTOR_NEGATE)
50       Записывает в r_.f32 значение -a_.f32
51       Ветка препроцессора — #else
52         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
53         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
53         Фрагмент с неоднозначным синтаксисом — i++)
54         Записывает в r_.f32[i] значение -a_.f32[i]
58     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103950"></a>

## simde_x_mm512_negate_pd

Source/ThirdParty/simde/include/simde/x86/avx512/negate.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_x_mm512_negate_pd(simde__m512d a)
```

AST с фрагментами · строки 64–83

```
65 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
66   Возвращает simde_mm512_xor_pd(a, _mm512_set1_pd(SIMDE_FLOAT64_C(-0.0)))
67   Ветка препроцессора — #else
68     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a);
72     Ветка препроцессора — #if defined(SIMDE_VECTOR_NEGATE)
73       Записывает в r_.f64 значение -a_.f64
74       Ветка препроцессора — #else
75         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
76         Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
76         Фрагмент с неоднозначным синтаксисом — i++)
77         Записывает в r_.f64[i] значение -a_.f64[i]
81     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103951"></a>

## simde_mm512_or_ps

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 42 · function

```
simde_mm512_or_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 42–65

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
44   Возвращает _mm512_or_ps(a, b)
45   Ветка препроцессора — #else
46     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
51     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
52       Записывает в r_.m256[0] значение simde_mm256_or_ps(a_.m256[0], b_.m256[0])
53       Записывает в r_.m256[1] значение simde_mm256_or_ps(a_.m256[1], b_.m256[1])
54       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
55         Записывает в r_.i32f значение a_.i32f | b_.i32f
56         Ветка препроцессора — #else
57           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
58           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
58           Фрагмент с неоднозначным синтаксисом — i++)
59           Записывает в r_.i32f[i] значение a_.i32f[i] | b_.i32f[i]
63     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2103952"></a>

## simde_mm512_mask_or_ps

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_or_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 73–79

```
74 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
75   Возвращает _mm512_mask_or_ps(src, k, a, b)
76   Ветка препроцессора — #else
77     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_or_ps(a, b))
```

<a id="sym-2103953"></a>

## simde_mm512_maskz_or_ps

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_or_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 87–93

```
88 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
89   Возвращает _mm512_maskz_or_ps(k, a, b)
90   Ветка препроцессора — #else
91     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_or_ps(a, b))
```

<a id="sym-2103954"></a>

## simde_mm512_or_pd

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_or_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 101–124

```
102 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
103   Возвращает _mm512_or_pd(a, b)
104   Ветка препроцессора — #else
105     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
110     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
111       Записывает в r_.m256d[0] значение simde_mm256_or_pd(a_.m256d[0], b_.m256d[0])
112       Записывает в r_.m256d[1] значение simde_mm256_or_pd(a_.m256d[1], b_.m256d[1])
113       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
114         Записывает в r_.i32f значение a_.i32f | b_.i32f
115         Ветка препроцессора — #else
116           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
117           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
117           Фрагмент с неоднозначным синтаксисом — i++)
118           Записывает в r_.i32f[i] значение a_.i32f[i] | b_.i32f[i]
122     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2103955"></a>

## simde_mm512_mask_or_pd

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 132 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_or_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 132–138

```
133 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
134   Возвращает _mm512_mask_or_pd(src, k, a, b)
135   Ветка препроцессора — #else
136     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_or_pd(a, b))
```

<a id="sym-2103956"></a>

## simde_mm512_maskz_or_pd

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 146 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_or_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 146–152

```
147 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
148   Возвращает _mm512_maskz_or_pd(k, a, b)
149   Ветка препроцессора — #else
150     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_or_pd(a, b))
```

<a id="sym-2103957"></a>

## simde_mm512_or_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_or_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 160–180

```
161 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
162   Возвращает _mm512_or_epi32(a, b)
163   Ветка препроцессора — #else
164     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
169     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
170       Записывает в r_.i32 значение a_.i32 | b_.i32
171       Ветка препроцессора — #else
172         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
173         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
173         Фрагмент с неоднозначным синтаксисом — i++)
174         Записывает в r_.i32[i] значение a_.i32[i] | b_.i32[i]
178     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103958"></a>

## simde_mm512_mask_or_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_or_epi32(simde__m512i src,simde__mmask16 k,simde__m512i v2,simde__m512i v3)
```

AST · строки 188–194

```
189 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
190   Возвращает _mm512_mask_or_epi32(src, k, v2, v3)
191   Ветка препроцессора — #else
192     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_or_epi32(v2, v3))
```

<a id="sym-2103959"></a>

## simde_mm512_maskz_or_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_or_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 202–208

```
203 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
204   Возвращает _mm512_maskz_or_epi32(k, a, b)
205   Ветка препроцессора — #else
206     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_or_epi32(a, b))
```

<a id="sym-2103960"></a>

## simde_mm512_or_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_or_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 216–240

```
217 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
218   Возвращает _mm512_or_epi64(a, b)
219   Ветка препроцессора — #else
220     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
225     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
226       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
227         Записывает в r_.m256i[i] значение simde_mm256_or_si256(a_.m256i[i], b_.m256i[i])
229       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
230         Записывает в r_.i32f значение a_.i32f | b_.i32f
231         Ветка препроцессора — #else
232           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
233           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
233           Фрагмент с неоднозначным синтаксисом — i++)
234           Записывает в r_.i32f[i] значение a_.i32f[i] | b_.i32f[i]
238     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103961"></a>

## simde_mm512_mask_or_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 248 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_or_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 248–254

```
249 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
250   Возвращает _mm512_mask_or_epi64(src, k, a, b)
251   Ветка препроцессора — #else
252     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_or_epi64(a, b))
```

<a id="sym-2103962"></a>

## simde_mm512_maskz_or_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_or_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 262–268

```
263 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
264   Возвращает _mm512_maskz_or_epi64(k, a, b)
265   Ветка препроцессора — #else
266     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_or_epi64(a, b))
```

<a id="sym-2103963"></a>

## simde_mm512_or_si512

Source/ThirdParty/simde/include/simde/x86/avx512/or.h, строка 276 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_or_si512(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 276–299

```
277 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
278   Возвращает _mm512_or_si512(a, b)
279   Ветка препроцессора — #else
280     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
285     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
286       Записывает в r_.m256i[0] значение simde_mm256_or_si256(a_.m256i[0], b_.m256i[0])
287       Записывает в r_.m256i[1] значение simde_mm256_or_si256(a_.m256i[1], b_.m256i[1])
288       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
289         Записывает в r_.i32f значение a_.i32f | b_.i32f
290         Ветка препроцессора — #else
291           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
292           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
292           Фрагмент с неоднозначным синтаксисом — i++)
293           Записывает в r_.i32f[i] значение a_.i32f[i] | b_.i32f[i]
297     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103964"></a>

## simde_mm512_packs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/packs.h, строка 41 · function

```
simde_mm512_packs_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–73

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_packs_epi16(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
51       Записывает в r_.m256i[0] значение simde_mm256_packs_epi16(a_.m256i[0], b_.m256i[0])
52       Записывает в r_.m256i[1] значение simde_mm256_packs_epi16(a_.m256i[1], b_.m256i[1])
53       Ветка препроцессора — #else
54         Объявляет — const size_t halfway_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 2;
55         Объявляет — const size_t quarter_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 4;
56         Объявляет — const size_t octet_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 8;
58         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59         Операция — i < octet_point
59         Фрагмент с неоднозначным синтаксисом — i++)
60         Записывает в r_.i8[i] значение (a_.i16[i] > INT8_MAX) ? INT8_MAX : ((a_.i16[i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, a_.i16[i]))
61         Записывает в r_.i8[i + octet_point] значение (b_.i16[i] > INT8_MAX) ? INT8_MAX : ((b_.i16[i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, b_.i16[i]))
62         Записывает в r_.i8[quarter_point + i] значение (a_.i16[octet_point + i] > INT8_MAX) ? INT8_MAX : ((a_.i16[octet_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, a_.i16[octet_point + i]))
63         Записывает в r_.i8[quarter_point + i + octet_point] значение (b_.i16[octet_point + i] > INT8_MAX) ? INT8_MAX : ((b_.i16[octet_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, b_.i16[octet_point + i]))
64         Записывает в r_.i8[halfway_point + i] значение (a_.i16[quarter_point + i] > INT8_MAX) ? INT8_MAX : ((a_.i16[quarter_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, a_.i16[quarter_point + i]))
65         Записывает в r_.i8[halfway_point + i + octet_point] значение (b_.i16[quarter_point + i] > INT8_MAX) ? INT8_MAX : ((b_.i16[quarter_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, b_.i16[quarter_point + i]))
66         Записывает в r_.i8[halfway_point + quarter_point + i] значение (a_.i16[quarter_point + octet_point + i] > INT8_MAX) ? INT8_MAX : ((a_.i16[quarter_point + octet_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, a_.i16[quarter_point + octet_point + i]))
67         Записывает в r_.i8[halfway_point + quarter_point + i + octet_point] значение (b_.i16[quarter_point + octet_point + i] > INT8_MAX) ? INT8_MAX : ((b_.i16[quarter_point + octet_point + i] < INT8_MIN) ? INT8_MIN : HEDLEY_STATIC_CAST(int8_t, b_.i16[quarter_point + octet_point + i]))
71     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103965"></a>

## simde_mm512_packs_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/packs.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_packs_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 81–113

```
82 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
83   Возвращает _mm512_packs_epi32(a, b)
84   Ветка препроцессора — #else
85     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
90     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
91       Записывает в r_.m256i[0] значение simde_mm256_packs_epi32(a_.m256i[0], b_.m256i[0])
92       Записывает в r_.m256i[1] значение simde_mm256_packs_epi32(a_.m256i[1], b_.m256i[1])
93       Ветка препроцессора — #else
94         Объявляет — const size_t halfway_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 2;
95         Объявляет — const size_t quarter_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 4;
96         Объявляет — const size_t octet_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 8;
98         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
99         Операция — i < octet_point
99         Фрагмент с неоднозначным синтаксисом — i++)
100         Записывает в r_.i16[i] значение (a_.i32[i] > INT16_MAX) ? INT16_MAX : ((a_.i32[i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, a_.i32[i]))
101         Записывает в r_.i16[i + octet_point] значение (b_.i32[i] > INT16_MAX) ? INT16_MAX : ((b_.i32[i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, b_.i32[i]))
102         Записывает в r_.i16[quarter_point + i] значение (a_.i32[octet_point + i] > INT16_MAX) ? INT16_MAX : ((a_.i32[octet_point + i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, a_.i32[octet_point + i]))
103         Записывает в r_.i16[quarter_point + i + octet_point] значение (b_.i32[octet_point + i] > INT16_MAX) ? INT16_MAX : ((b_.i32[octet_point + i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, b_.i32[octet_point + i]))
104         Записывает в r_.i16[halfway_point + i] значение (a_.i32[quarter_point + i] > INT16_MAX) ? INT16_MAX : ((a_.i32[quarter_point +i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, a_.i32[quarter_point + i]))
105         Записывает в r_.i16[halfway_point + i + octet_point] значение (b_.i32[quarter_point + i] > INT16_MAX) ? INT16_MAX : ((b_.i32[quarter_point + i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, b_.i32[quarter_point +i]))
106         Записывает в r_.i16[halfway_point + quarter_point + i] значение (a_.i32[quarter_point + octet_point + i] > INT16_MAX) ? INT16_MAX : ((a_.i32[quarter_point + octet_point + i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, a_.i32[quarter_point + octet_point + i]))
107         Записывает в r_.i16[halfway_point + quarter_point + i + octet_point] значение (b_.i32[quarter_point + octet_point + i] > INT16_MAX) ? INT16_MAX : ((b_.i32[quarter_point + octet_point + i] < INT16_MIN) ? INT16_MIN : HEDLEY_STATIC_CAST(int16_t, b_.i32[quarter_point + octet_point + i]))
111     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103966"></a>

## simde_mm512_packus_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/packus.h, строка 41 · function

```
simde_mm512_packus_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–73

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_packus_epi16(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
51       Записывает в r_.m256i[0] значение simde_mm256_packus_epi16(a_.m256i[0], b_.m256i[0])
52       Записывает в r_.m256i[1] значение simde_mm256_packus_epi16(a_.m256i[1], b_.m256i[1])
53       Ветка препроцессора — #else
54         Объявляет — const size_t halfway_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 2;
55         Объявляет — const size_t quarter_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 4;
56         Объявляет — const size_t octet_point = (sizeof(r_.i8) / sizeof(r_.i8[0])) / 8;
58         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
59         Операция — i < octet_point
59         Фрагмент с неоднозначным синтаксисом — i++)
60         Записывает в r_.u8[i] значение (a_.i16[i] > UINT8_MAX) ? UINT8_MAX : ((a_.i16[i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, a_.i16[i]))
61         Записывает в r_.u8[i + octet_point] значение (b_.i16[i] > UINT8_MAX) ? UINT8_MAX : ((b_.i16[i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, b_.i16[i]))
62         Записывает в r_.u8[quarter_point + i] значение (a_.i16[octet_point + i] > UINT8_MAX) ? UINT8_MAX : ((a_.i16[octet_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, a_.i16[octet_point + i]))
63         Записывает в r_.u8[quarter_point + i + octet_point] значение (b_.i16[octet_point + i] > UINT8_MAX) ? UINT8_MAX : ((b_.i16[octet_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, b_.i16[octet_point + i]))
64         Записывает в r_.u8[halfway_point + i] значение (a_.i16[quarter_point + i] > UINT8_MAX) ? UINT8_MAX : ((a_.i16[quarter_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, a_.i16[quarter_point + i]))
65         Записывает в r_.u8[halfway_point + i + octet_point] значение (b_.i16[quarter_point + i] > UINT8_MAX) ? UINT8_MAX : ((b_.i16[quarter_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, b_.i16[quarter_point + i]))
66         Записывает в r_.u8[halfway_point + quarter_point + i] значение (a_.i16[quarter_point + octet_point + i] > UINT8_MAX) ? UINT8_MAX : ((a_.i16[quarter_point + octet_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, a_.i16[quarter_point + octet_point + i]))
67         Записывает в r_.u8[halfway_point + quarter_point + i + octet_point] значение (b_.i16[quarter_point + octet_point + i] > UINT8_MAX) ? UINT8_MAX : ((b_.i16[quarter_point + octet_point + i] < 0) ? UINT8_C(0) : HEDLEY_STATIC_CAST(uint8_t, b_.i16[quarter_point + octet_point + i]))
71     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103967"></a>

## simde_mm512_packus_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/packus.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_packus_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 81–113

```
82 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
83   Возвращает _mm512_packus_epi32(a, b)
84   Ветка препроцессора — #else
85     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
90     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
91       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
92         Записывает в r_.m256i[i] значение simde_mm256_packus_epi32(a_.m256i[i], b_.m256i[i])
94       Ветка препроцессора — #else
95         Объявляет — const size_t halfway_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 2;
96         Объявляет — const size_t quarter_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 4;
97         Объявляет — const size_t octet_point = (sizeof(r_.i16) / sizeof(r_.i16[0])) / 8;
98         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
99         Операция — i < octet_point
99         Фрагмент с неоднозначным синтаксисом — i++)
100         Записывает в r_.u16[i] значение (a_.i32[i] > UINT16_MAX) ? UINT16_MAX : ((a_.i32[i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, a_.i32[i]))
101         Записывает в r_.u16[i + octet_point] значение (b_.i32[i] > UINT16_MAX) ? UINT16_MAX : ((b_.i32[i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, b_.i32[i]))
102         Записывает в r_.u16[quarter_point + i] значение (a_.i32[octet_point + i] > UINT16_MAX) ? UINT16_MAX : ((a_.i32[octet_point + i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, a_.i32[octet_point + i]))
103         Записывает в r_.u16[quarter_point + i + octet_point] значение (b_.i32[octet_point + i] > UINT16_MAX) ? UINT16_MAX : ((b_.i32[octet_point + i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, b_.i32[octet_point + i]))
104         Записывает в r_.u16[halfway_point + i] значение (a_.i32[quarter_point + i] > UINT16_MAX) ? UINT16_MAX : ((a_.i32[quarter_point +i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, a_.i32[quarter_point + i]))
105         Записывает в r_.u16[halfway_point + i + octet_point] значение (b_.i32[quarter_point + i] > UINT16_MAX) ? UINT16_MAX : ((b_.i32[quarter_point + i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, b_.i32[quarter_point +i]))
106         Записывает в r_.u16[halfway_point + quarter_point + i] значение (a_.i32[quarter_point + octet_point + i] > UINT16_MAX) ? UINT16_MAX : ((a_.i32[quarter_point + octet_point + i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, a_.i32[quarter_point + octet_point + i]))
107         Записывает в r_.u16[halfway_point + quarter_point + i + octet_point] значение (b_.i32[quarter_point + octet_point + i] > UINT16_MAX) ? UINT16_MAX : ((b_.i32[quarter_point + octet_point + i] < 0) ? UINT16_C(0) : HEDLEY_STATIC_CAST(uint16_t, b_.i32[quarter_point + octet_point + i]))
111     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103968"></a>

## simde_mm256_permutex_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex.h, строка 38 · function

```
simde_mm256_permutex_epi64(simde__m256i a,const int imm8)
```

AST с фрагментами · строки 38–49

```
39 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), r_;
43 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
44 Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
44 Фрагмент с неоднозначным синтаксисом — i++)
45 Записывает в r_.i64[i] значение a_.i64[(imm8 >> (i*2)) & 3]
48 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103969"></a>

## simde_mm512_permutex_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutex_epi64(simde__m512i a,const int imm8)
```

AST с фрагментами · строки 60–72

```
61 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), r_;
65 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
66 Операция — i < (sizeof(r_.m256i_private[0].i64) / sizeof(r_.m256i_private[0].i64[0]))
66 Фрагмент с неоднозначным синтаксисом — i++)
67 Записывает в r_.m256i_private[0].i64[i] значение a_.m256i_private[0].i64[(imm8 >> (i*2)) & 3]
68 Записывает в r_.m256i_private[1].i64[i] значение a_.m256i_private[1].i64[(imm8 >> (i*2)) & 3]
71 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2103970"></a>

## simde_x_permutex2var128

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 60 · function

```
simde_x_permutex2var128(const simde__m128i * a,const simde__m128i idx,const simde__m128i * b,const unsigned int log2_index_size,const unsigned int log2_data_length)
```

AST с фрагментами · строки 60–268

```
61 Объявляет — const int idx_mask = (1 << (5 - log2_index_size + log2_data_length)) - 1;
63 Ветка препроцессора — #if defined(SIMDE_X86_SSE3_NATIVE)
64   Объявляет — __m128i ra, rb, t, test, select, index;
65   Объявляет — const __m128i sixteen = _mm_set1_epi8(16);
68   Выбор ветви — switch (log2_index_size)
69     Ветка default
70     Ветка 0
71       Записывает в index значение _mm_and_si128(idx, _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, idx_mask)))
72       Выходит из ближайшего цикла или switch — break;
73     Ветка 1
74       Записывает в index значение _mm_and_si128(idx, _mm_set1_epi16(HEDLEY_STATIC_CAST(int16_t, idx_mask)))
75       Записывает в index значение _mm_slli_epi32(index, 1)
76       Записывает в t значение _mm_slli_epi32(index, 8)
77       Записывает в index значение _mm_or_si128(index, t)
78       Записывает в index значение _mm_add_epi16(index, _mm_set1_epi16(0x0100))
79       Выходит из ближайшего цикла или switch — break;
80     Ветка 2
81       Записывает в index значение _mm_and_si128(idx, _mm_set1_epi32(HEDLEY_STATIC_CAST(int32_t, idx_mask)))
82       Записывает в index значение _mm_slli_epi32(index, 2)
83       Записывает в t значение _mm_slli_epi32(index, 8)
84       Записывает в index значение _mm_or_si128(index, t)
85       Записывает в t значение _mm_slli_epi32(index, 16)
86       Записывает в index значение _mm_or_si128(index, t)
87       Записывает в index значение _mm_add_epi32(index, _mm_set1_epi32(0x03020100))
88       Выходит из ближайшего цикла или switch — break;
91   Записывает в test значение index
92   Записывает в index значение _mm_and_si128(index, _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, (1 << (4 + log2_data_length)) - 1)))
93   Записывает в test значение _mm_cmpgt_epi8(test, index)
95   Записывает в ra значение _mm_shuffle_epi8(a[0], index)
96   Записывает в rb значение _mm_shuffle_epi8(b[0], index)
98   Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
99     Объявляет — SIMDE_VECTORIZE for (int i = 1 ;
100     Операция — i < (1 << log2_data_length)
100     Фрагмент с неоднозначным синтаксисом — i++)
101     Записывает в select значение _mm_cmplt_epi8(index, sixteen)
102     Записывает в index значение _mm_sub_epi8(index, sixteen)
103     Записывает в ra значение _mm_blendv_epi8(_mm_shuffle_epi8(a[i], index), ra, select)
104     Записывает в rb значение _mm_blendv_epi8(_mm_shuffle_epi8(b[i], index), rb, select)
107     Возвращает _mm_blendv_epi8(ra, rb, test)
108     Ветка препроцессора — #else
109       Объявляет — SIMDE_VECTORIZE for (int i = 1 ;
110       Операция — i < (1 << log2_data_length)
110       Фрагмент с неоднозначным синтаксисом — i++)
111       Записывает в select значение _mm_cmplt_epi8(index, sixteen)
112       Записывает в index значение _mm_sub_epi8(index, sixteen)
113       Записывает в ra значение _mm_or_si128(_mm_andnot_si128(select, _mm_shuffle_epi8(a[i], index)), _mm_and_si128(select, ra))
114       Записывает в rb значение _mm_or_si128(_mm_andnot_si128(select, _mm_shuffle_epi8(b[i], index)), _mm_and_si128(select, rb))
117       Возвращает _mm_or_si128(_mm_andnot_si128(test, ra), _mm_and_si128(test, rb))
119   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
120     Объявляет — uint8x16_t index, r;
121     Объявляет — uint16x8_t index16;
122     Объявляет — uint32x4_t index32;
123     Объявляет — uint8x16x2_t table2_a, table2_b;
124     Объявляет — uint8x16x4_t table4_a, table4_b;
126     Выбор ветви — switch (log2_index_size)
127       Ветка 0
128         Записывает в index значение vandq_u8(simde__m128i_to_neon_u8(idx), vdupq_n_u8(HEDLEY_STATIC_CAST(uint8_t, idx_mask)))
129         Выходит из ближайшего цикла или switch — break;
130       Ветка 1
131         Записывает в index16 значение vandq_u16(simde__m128i_to_neon_u16(idx), vdupq_n_u16(HEDLEY_STATIC_CAST(uint16_t, idx_mask)))
132         Записывает в index16 значение vmulq_n_u16(index16, 0x0202)
133         Записывает в index16 значение vaddq_u16(index16, vdupq_n_u16(0x0100))
134         Записывает в index значение vreinterpretq_u8_u16(index16)
135         Выходит из ближайшего цикла или switch — break;
136       Ветка 2
137         Записывает в index32 значение vandq_u32(simde__m128i_to_neon_u32(idx), vdupq_n_u32(HEDLEY_STATIC_CAST(uint32_t, idx_mask)))
138         Записывает в index32 значение vmulq_n_u32(index32, 0x04040404)
139         Записывает в index32 значение vaddq_u32(index32, vdupq_n_u32(0x03020100))
140         Записывает в index значение vreinterpretq_u8_u32(index32)
141         Выходит из ближайшего цикла или switch — break;
144     Объявляет — uint8x16_t mask = vdupq_n_u8(HEDLEY_STATIC_CAST(uint8_t, (1 << (4 + log2_data_length)) - 1));
146     Выбор ветви — switch (log2_data_length)
147       Ветка 0
148         Записывает в r значение vqtbx1q_u8(vqtbl1q_u8(simde__m128i_to_neon_u8(b[0]), vandq_u8(index, mask)), simde__m128i_to_neon_u8(a[0]), index)
149         Выходит из ближайшего цикла или switch — break;
150       Ветка 1
151         Записывает в table2_a.val[0] значение simde__m128i_to_neon_u8(a[0])
152         Записывает в table2_a.val[1] значение simde__m128i_to_neon_u8(a[1])
153         Записывает в table2_b.val[0] значение simde__m128i_to_neon_u8(b[0])
154         Записывает в table2_b.val[1] значение simde__m128i_to_neon_u8(b[1])
155         Записывает в r значение vqtbx2q_u8(vqtbl2q_u8(table2_b, vandq_u8(index, mask)), table2_a, index)
156         Выходит из ближайшего цикла или switch — break;
157       Ветка 2
158         Записывает в table4_a.val[0] значение simde__m128i_to_neon_u8(a[0])
159         Записывает в table4_a.val[1] значение simde__m128i_to_neon_u8(a[1])
160         Записывает в table4_a.val[2] значение simde__m128i_to_neon_u8(a[2])
161         Записывает в table4_a.val[3] значение simde__m128i_to_neon_u8(a[3])
162         Записывает в table4_b.val[0] значение simde__m128i_to_neon_u8(b[0])
163         Записывает в table4_b.val[1] значение simde__m128i_to_neon_u8(b[1])
164         Записывает в table4_b.val[2] значение simde__m128i_to_neon_u8(b[2])
165         Записывает в table4_b.val[3] значение simde__m128i_to_neon_u8(b[3])
166         Записывает в r значение vqtbx4q_u8(vqtbl4q_u8(table4_b, vandq_u8(index, mask)), table4_a, index)
167         Выходит из ближайшего цикла или switch — break;
170     Возвращает simde__m128i_from_neon_u8(r)
171     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
172       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
172       Операция — r, ra, rb, t, index, s, thirty_two = vec_splats(HEDLEY_STATIC_CAST(uint8_t, 32))
173       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
173       Операция — index16
174       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
174       Операция — temp32, index32
175       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL char)
175       Операция — select, test
177       Выбор ветви — switch (log2_index_size)
178         Ветка default
179         Ветка 0
180           Записывает в index значение vec_and(simde__m128i_to_altivec_u8(idx), vec_splats(HEDLEY_STATIC_CAST(uint8_t, idx_mask)))
181           Выходит из ближайшего цикла или switch — break;
182         Ветка 1
183           Записывает в index16 значение simde__m128i_to_altivec_u16(idx)
184           Записывает в index16 значение vec_and(index16, vec_splats(HEDLEY_STATIC_CAST(uint16_t, idx_mask)))
185           Записывает в index16 значение vec_mladd(index16, vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0202)), vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0100)))
186           Записывает в index значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), index16)
187           Выходит из ближайшего цикла или switch — break;
188         Ветка 2
189           Записывает в index32 значение simde__m128i_to_altivec_u32(idx)
190           Записывает в index32 значение vec_and(index32, vec_splats(HEDLEY_STATIC_CAST(uint32_t, idx_mask)))
193           Записывает в temp32 значение vec_sl(index32, vec_splats(HEDLEY_STATIC_CAST(unsigned int, 16)))
194           Записывает в index32 значение vec_add(index32, temp32)
195           Записывает в index32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_mladd(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), index32), vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0404)), vec_splat_u16(0)))
200           Записывает в index32 значение vec_add(index32, vec_splats(HEDLEY_STATIC_CAST(unsigned int, 0x03020100)))
201           Записывает в index значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), index32)
202           Выходит из ближайшего цикла или switch — break;
205       Если (log2_data_length == 0)
206         Записывает в r значение vec_perm(simde__m128i_to_altivec_u8(a[0]), simde__m128i_to_altivec_u8(b[0]), HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), index))
208       Иначе
209         Записывает в s значение index
210         Записывает в index значение vec_and(index, vec_splats(HEDLEY_STATIC_CAST(uint8_t, (1 << (4 + log2_data_length)) - 1)))
211         Записывает в test значение vec_cmpgt(s, index)
213         Записывает в ra значение vec_perm(simde__m128i_to_altivec_u8(a[0]), simde__m128i_to_altivec_u8(a[1]), index)
214         Записывает в rb значение vec_perm(simde__m128i_to_altivec_u8(b[0]), simde__m128i_to_altivec_u8(b[1]), index)
216         Объявляет — SIMDE_VECTORIZE for (int i = 2 ;
217         Операция — i < (1 << log2_data_length)
217         Фрагмент с неоднозначным синтаксисом — i += 2)
218         Записывает в select значение vec_cmplt(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), index), HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), thirty_two))
220         Записывает в index значение vec_sub(index, thirty_two)
221         Записывает в t значение vec_perm(simde__m128i_to_altivec_u8(a[i]), simde__m128i_to_altivec_u8(a[i + 1]), index)
222         Записывает в ra значение vec_sel(t, ra, select)
223         Записывает в t значение vec_perm(simde__m128i_to_altivec_u8(b[i]), simde__m128i_to_altivec_u8(b[i + 1]), index)
224         Записывает в rb значение vec_sel(t, rb, select)
227         Записывает в r значение vec_sel(ra, rb, test)
230       Возвращает simde__m128i_from_altivec_u8(r)
231       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
232         Объявляет — const v128_t sixteen = wasm_i8x16_splat(16);
234         Объявляет — v128_t index = simde__m128i_to_wasm_v128(idx);
236         Выбор ветви — switch (log2_index_size)
237           Ветка 0
238             Записывает в index значение wasm_v128_and(index, wasm_i8x16_splat(HEDLEY_STATIC_CAST(int8_t, idx_mask)))
239             Выходит из ближайшего цикла или switch — break;
240           Ветка 1
241             Записывает в index значение wasm_v128_and(index, wasm_i16x8_splat(HEDLEY_STATIC_CAST(int16_t, idx_mask)))
242             Записывает в index значение wasm_i16x8_mul(index, wasm_i16x8_splat(0x0202))
243             Записывает в index значение wasm_i16x8_add(index, wasm_i16x8_splat(0x0100))
244             Выходит из ближайшего цикла или switch — break;
245           Ветка 2
246             Записывает в index значение wasm_v128_and(index, wasm_i32x4_splat(HEDLEY_STATIC_CAST(int32_t, idx_mask)))
247             Записывает в index значение wasm_i32x4_mul(index, wasm_i32x4_splat(0x04040404))
248             Записывает в index значение wasm_i32x4_add(index, wasm_i32x4_splat(0x03020100))
249             Выходит из ближайшего цикла или switch — break;
252         Объявляет — v128_t r = wasm_i8x16_swizzle(simde__m128i_to_wasm_v128(a[0]), index);
254         Объявляет — SIMDE_VECTORIZE for (int i = 1 ;
255         Операция — i < (1 << log2_data_length)
255         Фрагмент с неоднозначным синтаксисом — i++)
256         Записывает в index значение wasm_i8x16_sub(index, sixteen)
257         Записывает в r значение wasm_v128_or(r, wasm_i8x16_swizzle(simde__m128i_to_wasm_v128(a[i]), index))
260         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
261         Операция — i < (1 << log2_data_length)
261         Фрагмент с неоднозначным синтаксисом — i++)
262         Записывает в index значение wasm_i8x16_sub(index, sixteen)
263         Записывает в r значение wasm_v128_or(r, wasm_i8x16_swizzle(simde__m128i_to_wasm_v128(b[i]), index))
266         Возвращает simde__m128i_from_wasm_v128(r)
```

<a id="sym-2103971"></a>

## simde_x_permutex2var

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 272 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_x_permutex2var(simde__m128i * r,const simde__m128i * a,const simde__m128i * idx,const simde__m128i * b,const unsigned int log2_index_size,const unsigned int log2_data_length)
```

AST с фрагментами · строки 272–277

```
273 Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
274 Операция — i < (1 << log2_data_length)
274 Фрагмент с неоднозначным синтаксисом — i++)
275 Записывает в r[i] значение simde_x_permutex2var128(a, idx[i], b, log2_index_size, log2_data_length)
```

<a id="sym-2103972"></a>

## simde_mm_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_permutex2var_epi16(simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST с фрагментами · строки 282–305

```
283 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
284   Возвращает _mm_permutex2var_epi16(a, idx, b)
285   Ветка препроцессора — #elif defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
286     Объявляет — simde__m128i r;
288     Вызывает simde_x_permutex2var(&r, &a, &idx, &b, 1, 0)
290     Возвращает r
291     Ветка препроцессора — #else
292       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), idx_ = simde__m128i_to_private(idx), b_ = simde__m128i_to_private(b), r_;
298       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
299       Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
299       Фрагмент с неоднозначным синтаксисом — i++)
300       Записывает в r_.i16[i] значение ((idx_.i16[i] & 8) ? b_ : a_).i16[idx_.i16[i] & 7]
303       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103973"></a>

## simde_mm_mask_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_permutex2var_epi16(simde__m128i a,simde__mmask8 k,simde__m128i idx,simde__m128i b)
```

AST · строки 313–319

```
314 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
315   Возвращает _mm_mask_permutex2var_epi16(a, k, idx, b)
316   Ветка препроцессора — #else
317     Возвращает simde_mm_mask_mov_epi16(a, k, simde_mm_permutex2var_epi16(a, idx, b))
```

<a id="sym-2103974"></a>

## simde_mm_mask2_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask2_permutex2var_epi16(simde__m128i a,simde__m128i idx,simde__mmask8 k,simde__m128i b)
```

AST · строки 327–333

```
328 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
329   Возвращает _mm_mask2_permutex2var_epi16(a, idx, k, b)
330   Ветка препроцессора — #else
331     Возвращает simde_mm_mask_mov_epi16(idx, k, simde_mm_permutex2var_epi16(a, idx, b))
```

<a id="sym-2103975"></a>

## simde_mm_maskz_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 341 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_permutex2var_epi16(simde__mmask8 k,simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST · строки 341–347

```
342 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
343   Возвращает _mm_maskz_permutex2var_epi16(k, a, idx, b)
344   Ветка препроцессора — #else
345     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_permutex2var_epi16(a, idx, b))
```

<a id="sym-2103976"></a>

## simde_mm_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 355 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_permutex2var_epi32(simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST с фрагментами · строки 355–378

```
356 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
357   Возвращает _mm_permutex2var_epi32(a, idx, b)
358   Ветка препроцессора — #elif defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC) /* This may not be faster than the portable version */
359     Объявляет — simde__m128i r;
361     Вызывает simde_x_permutex2var(&r, &a, &idx, &b, 2, 0)
363     Возвращает r
364     Ветка препроцессора — #else
365       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), idx_ = simde__m128i_to_private(idx), b_ = simde__m128i_to_private(b), r_;
371       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
372       Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
372       Фрагмент с неоднозначным синтаксисом — i++)
373       Записывает в r_.i32[i] значение ((idx_.i32[i] & 4) ? b_ : a_).i32[idx_.i32[i] & 3]
376       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103977"></a>

## simde_mm_mask_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 386 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_permutex2var_epi32(simde__m128i a,simde__mmask8 k,simde__m128i idx,simde__m128i b)
```

AST · строки 386–392

```
387 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
388   Возвращает _mm_mask_permutex2var_epi32(a, k, idx, b)
389   Ветка препроцессора — #else
390     Возвращает simde_mm_mask_mov_epi32(a, k, simde_mm_permutex2var_epi32(a, idx, b))
```

<a id="sym-2103978"></a>

## simde_mm_mask2_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 400 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask2_permutex2var_epi32(simde__m128i a,simde__m128i idx,simde__mmask8 k,simde__m128i b)
```

AST · строки 400–406

```
401 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
402   Возвращает _mm_mask2_permutex2var_epi32(a, idx, k, b)
403   Ветка препроцессора — #else
404     Возвращает simde_mm_mask_mov_epi32(idx, k, simde_mm_permutex2var_epi32(a, idx, b))
```

<a id="sym-2103979"></a>

## simde_mm_maskz_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 414 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_permutex2var_epi32(simde__mmask8 k,simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST · строки 414–420

```
415 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
416   Возвращает _mm_maskz_permutex2var_epi32(k, a, idx, b)
417   Ветка препроцессора — #else
418     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_permutex2var_epi32(a, idx, b))
```

<a id="sym-2103980"></a>

## simde_mm_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 428 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_permutex2var_epi64(simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST с фрагментами · строки 428–445

```
429 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
430   Возвращает _mm_permutex2var_epi64(a, idx, b)
431   Ветка препроцессора — #else
432     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), idx_ = simde__m128i_to_private(idx), b_ = simde__m128i_to_private(b), r_;
438     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
439     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
439     Фрагмент с неоднозначным синтаксисом — i++)
440     Записывает в r_.i64[i] значение ((idx_.i64[i] & 2) ? b_ : a_).i64[idx_.i64[i] & 1]
443     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103981"></a>

## simde_mm_mask_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 453 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_permutex2var_epi64(simde__m128i a,simde__mmask8 k,simde__m128i idx,simde__m128i b)
```

AST · строки 453–459

```
454 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
455   Возвращает _mm_mask_permutex2var_epi64(a, k, idx, b)
456   Ветка препроцессора — #else
457     Возвращает simde_mm_mask_mov_epi64(a, k, simde_mm_permutex2var_epi64(a, idx, b))
```

<a id="sym-2103982"></a>

## simde_mm_mask2_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 467 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask2_permutex2var_epi64(simde__m128i a,simde__m128i idx,simde__mmask8 k,simde__m128i b)
```

AST · строки 467–473

```
468 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
469   Возвращает _mm_mask2_permutex2var_epi64(a, idx, k, b)
470   Ветка препроцессора — #else
471     Возвращает simde_mm_mask_mov_epi64(idx, k, simde_mm_permutex2var_epi64(a, idx, b))
```

<a id="sym-2103983"></a>

## simde_mm_maskz_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 481 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_permutex2var_epi64(simde__mmask8 k,simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST · строки 481–487

```
482 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
483   Возвращает _mm_maskz_permutex2var_epi64(k, a, idx, b)
484   Ветка препроцессора — #else
485     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_permutex2var_epi64(a, idx, b))
```

<a id="sym-2103984"></a>

## simde_mm_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 495 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_permutex2var_epi8(simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST с фрагментами · строки 495–520

```
496 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
497   Возвращает _mm_permutex2var_epi8(a, idx, b)
498   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE)
499     Возвращает _mm512_cvtepi32_epi8(_mm512_permutex2var_epi32(_mm512_cvtepu8_epi32(a), _mm512_cvtepu8_epi32(idx), _mm512_cvtepu8_epi32(b)))
500     Ветка препроцессора — #elif defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
501       Объявляет — simde__m128i r;
503       Вызывает simde_x_permutex2var(&r, &a, &idx, &b, 0, 0)
505       Возвращает r
506       Ветка препроцессора — #else
507         Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), idx_ = simde__m128i_to_private(idx), b_ = simde__m128i_to_private(b), r_;
513         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
514         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
514         Фрагмент с неоднозначным синтаксисом — i++)
515         Записывает в r_.i8[i] значение ((idx_.i8[i] & 0x10) ? b_ : a_).i8[idx_.i8[i] & 0x0F]
518         Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2103985"></a>

## simde_mm_mask_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 528 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_permutex2var_epi8(simde__m128i a,simde__mmask16 k,simde__m128i idx,simde__m128i b)
```

AST · строки 528–534

```
529 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
530   Возвращает _mm_mask_permutex2var_epi8(a, k, idx, b)
531   Ветка препроцессора — #else
532     Возвращает simde_mm_mask_mov_epi8(a, k, simde_mm_permutex2var_epi8(a, idx, b))
```

<a id="sym-2103986"></a>

## simde_mm_mask2_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 542 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask2_permutex2var_epi8(simde__m128i a,simde__m128i idx,simde__mmask16 k,simde__m128i b)
```

AST · строки 542–548

```
543 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
544   Возвращает _mm_mask2_permutex2var_epi8(a, idx, k, b)
545   Ветка препроцессора — #else
546     Возвращает simde_mm_mask_mov_epi8(idx, k, simde_mm_permutex2var_epi8(a, idx, b))
```

<a id="sym-2103987"></a>

## simde_mm_maskz_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 556 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_permutex2var_epi8(simde__mmask16 k,simde__m128i a,simde__m128i idx,simde__m128i b)
```

AST · строки 556–562

```
557 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
558   Возвращает _mm_maskz_permutex2var_epi8(k, a, idx, b)
559   Ветка препроцессора — #else
560     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_permutex2var_epi8(a, idx, b))
```

<a id="sym-2103988"></a>

## simde_mm_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 570 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_permutex2var_pd(simde__m128d a,simde__m128i idx,simde__m128d b)
```

AST · строки 570–576

```
571 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
572   Возвращает _mm_permutex2var_pd(a, idx, b)
573   Ветка препроцессора — #else
574     Возвращает simde_mm_castsi128_pd(simde_mm_permutex2var_epi64(simde_mm_castpd_si128(a), idx, simde_mm_castpd_si128(b)))
```

<a id="sym-2103989"></a>

## simde_mm_mask_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 584 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_permutex2var_pd(simde__m128d a,simde__mmask8 k,simde__m128i idx,simde__m128d b)
```

AST · строки 584–590

```
585 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
586   Возвращает _mm_mask_permutex2var_pd(a, k, idx, b)
587   Ветка препроцессора — #else
588     Возвращает simde_mm_mask_mov_pd(a, k, simde_mm_permutex2var_pd(a, idx, b))
```

<a id="sym-2103990"></a>

## simde_mm_mask2_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 598 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask2_permutex2var_pd(simde__m128d a,simde__m128i idx,simde__mmask8 k,simde__m128d b)
```

AST · строки 598–604

```
599 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
600   Возвращает _mm_mask2_permutex2var_pd(a, idx, k, b)
601   Ветка препроцессора — #else
602     Возвращает simde_mm_mask_mov_pd(simde_mm_castsi128_pd(idx), k, simde_mm_permutex2var_pd(a, idx, b))
```

<a id="sym-2103991"></a>

## simde_mm_maskz_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 612 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_permutex2var_pd(simde__mmask8 k,simde__m128d a,simde__m128i idx,simde__m128d b)
```

AST · строки 612–618

```
613 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
614   Возвращает _mm_maskz_permutex2var_pd(k, a, idx, b)
615   Ветка препроцессора — #else
616     Возвращает simde_mm_maskz_mov_pd(k, simde_mm_permutex2var_pd(a, idx, b))
```

<a id="sym-2103992"></a>

## simde_mm_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 626 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_permutex2var_ps(simde__m128 a,simde__m128i idx,simde__m128 b)
```

AST · строки 626–632

```
627 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
628   Возвращает _mm_permutex2var_ps(a, idx, b)
629   Ветка препроцессора — #else
630     Возвращает simde_mm_castsi128_ps(simde_mm_permutex2var_epi32(simde_mm_castps_si128(a), idx, simde_mm_castps_si128(b)))
```

<a id="sym-2103993"></a>

## simde_mm_mask_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 640 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_permutex2var_ps(simde__m128 a,simde__mmask8 k,simde__m128i idx,simde__m128 b)
```

AST · строки 640–646

```
641 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
642   Возвращает _mm_mask_permutex2var_ps(a, k, idx, b)
643   Ветка препроцессора — #else
644     Возвращает simde_mm_mask_mov_ps(a, k, simde_mm_permutex2var_ps(a, idx, b))
```

<a id="sym-2103994"></a>

## simde_mm_mask2_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 654 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask2_permutex2var_ps(simde__m128 a,simde__m128i idx,simde__mmask8 k,simde__m128 b)
```

AST · строки 654–660

```
655 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
656   Возвращает _mm_mask2_permutex2var_ps(a, idx, k, b)
657   Ветка препроцессора — #else
658     Возвращает simde_mm_mask_mov_ps(simde_mm_castsi128_ps(idx), k, simde_mm_permutex2var_ps(a, idx, b))
```

<a id="sym-2103995"></a>

## simde_mm_maskz_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 668 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_permutex2var_ps(simde__mmask8 k,simde__m128 a,simde__m128i idx,simde__m128 b)
```

AST · строки 668–674

```
669 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
670   Возвращает _mm_maskz_permutex2var_ps(k, a, idx, b)
671   Ветка препроцессора — #else
672     Возвращает simde_mm_maskz_mov_ps(k, simde_mm_permutex2var_ps(a, idx, b))
```

<a id="sym-2103996"></a>

## simde_mm256_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 682 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutex2var_epi16(simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST с фрагментами · строки 682–729

```
683 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
684   Возвращает _mm256_permutex2var_epi16(a, idx, b)
685   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
686     Объявляет — __m256i hilo, hilo2, hi, lo, idx2, ta, tb, select;
687     Объявляет — const __m256i ones = _mm256_set1_epi16(1);
689     Записывает в idx2 значение _mm256_srli_epi32(idx, 1)
691     Записывает в ta значение _mm256_permutevar8x32_epi32(a, idx2)
692     Записывает в tb значение _mm256_permutevar8x32_epi32(b, idx2)
693     Записывает в select значение _mm256_slli_epi32(idx2, 28)
694     Записывает в hilo значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(ta), _mm256_castsi256_ps(tb), _mm256_castsi256_ps(select)))
697     Записывает в idx2 значение _mm256_srli_epi32(idx2, 16)
699     Записывает в ta значение _mm256_permutevar8x32_epi32(a, idx2)
700     Записывает в tb значение _mm256_permutevar8x32_epi32(b, idx2)
701     Записывает в select значение _mm256_slli_epi32(idx2, 28)
702     Записывает в hilo2 значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(ta), _mm256_castsi256_ps(tb), _mm256_castsi256_ps(select)))
706     Записывает в lo значение _mm256_blend_epi16(_mm256_slli_epi32(hilo2, 16), hilo, 0x55)
707     Записывает в hi значение _mm256_blend_epi16(hilo2, _mm256_srli_epi32(hilo, 16), 0x55)
709     Записывает в select значение _mm256_cmpeq_epi16(_mm256_and_si256(idx, ones), ones)
710     Возвращает _mm256_blendv_epi8(lo, hi, select)
711     Ветка препроцессора — #else
712       Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), idx_ = simde__m256i_to_private(idx), b_ = simde__m256i_to_private(b), r_;
718       Ветка препроцессора — #if defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
719         Вызывает simde_x_permutex2var(r_.m128i, a_.m128i, idx_.m128i, b_.m128i, 1, 1)
720         Ветка препроцессора — #else
721           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
722           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
722           Фрагмент с неоднозначным синтаксисом — i++)
723           Записывает в r_.i16[i] значение ((idx_.i16[i] & 0x10) ? b_ : a_).i16[idx_.i16[i] & 0x0F]
727       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2103997"></a>

## simde_mm256_mask_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 737 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutex2var_epi16(simde__m256i a,simde__mmask16 k,simde__m256i idx,simde__m256i b)
```

AST · строки 737–743

```
738 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
739   Возвращает _mm256_mask_permutex2var_epi16(a, k, idx, b)
740   Ветка препроцессора — #else
741     Возвращает simde_mm256_mask_mov_epi16(a, k, simde_mm256_permutex2var_epi16(a, idx, b))
```

<a id="sym-2103998"></a>

## simde_mm256_mask2_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 751 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask2_permutex2var_epi16(simde__m256i a,simde__m256i idx,simde__mmask16 k,simde__m256i b)
```

AST · строки 751–757

```
752 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
753   Возвращает _mm256_mask2_permutex2var_epi16(a, idx, k, b)
754   Ветка препроцессора — #else
755     Возвращает simde_mm256_mask_mov_epi16(idx, k, simde_mm256_permutex2var_epi16(a, idx, b))
```

<a id="sym-2103999"></a>

## simde_mm256_maskz_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 765 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutex2var_epi16(simde__mmask16 k,simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST · строки 765–771

```
766 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
767   Возвращает _mm256_maskz_permutex2var_epi16(k, a, idx, b)
768   Ветка препроцессора — #else
769     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_permutex2var_epi16(a, idx, b))
```

<a id="sym-2104000"></a>

## simde_mm256_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 779 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutex2var_epi32(simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST с фрагментами · строки 779–808

```
780 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
781   Возвращает _mm256_permutex2var_epi32(a, idx, b)
782   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
783     Объявляет — __m256i ta, tb, select;
784     Записывает в ta значение _mm256_permutevar8x32_epi32(a, idx)
785     Записывает в tb значение _mm256_permutevar8x32_epi32(b, idx)
786     Записывает в select значение _mm256_slli_epi32(idx, 28)
787     Возвращает _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(ta), _mm256_castsi256_ps(tb), _mm256_castsi256_ps(select)))
790     Ветка препроцессора — #else
791       Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), idx_ = simde__m256i_to_private(idx), b_ = simde__m256i_to_private(b), r_;
797       Ветка препроцессора — #if defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
798         Вызывает simde_x_permutex2var(r_.m128i, a_.m128i, idx_.m128i, b_.m128i, 2, 1)
799         Ветка препроцессора — #else
800           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
801           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
801           Фрагмент с неоднозначным синтаксисом — i++)
802           Записывает в r_.i32[i] значение ((idx_.i32[i] & 8) ? b_ : a_).i32[idx_.i32[i] & 7]
806       Возвращает simde__m256i_from_private(r_)
```

