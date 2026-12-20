# Записи 2104001–2105000

[По модулям](README.md) · [Предыдущий том](symbols-2104.md) · [Следующий том](symbols-2106.md)

<a id="sym-2104001"></a>

## simde_mm256_mask_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 816 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutex2var_epi32(simde__m256i a,simde__mmask8 k,simde__m256i idx,simde__m256i b)
```

AST · строки 816–822

```
817 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
818   Возвращает _mm256_mask_permutex2var_epi32(a, k, idx, b)
819   Ветка препроцессора — #else
820     Возвращает simde_mm256_mask_mov_epi32(a, k, simde_mm256_permutex2var_epi32(a, idx, b))
```

<a id="sym-2104002"></a>

## simde_mm256_mask2_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 830 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask2_permutex2var_epi32(simde__m256i a,simde__m256i idx,simde__mmask8 k,simde__m256i b)
```

AST · строки 830–836

```
831 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
832   Возвращает _mm256_mask2_permutex2var_epi32(a, idx, k, b)
833   Ветка препроцессора — #else
834     Возвращает simde_mm256_mask_mov_epi32(idx, k, simde_mm256_permutex2var_epi32(a, idx, b))
```

<a id="sym-2104003"></a>

## simde_mm256_maskz_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 844 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutex2var_epi32(simde__mmask8 k,simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST · строки 844–850

```
845 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
846   Возвращает _mm256_maskz_permutex2var_epi32(k, a, idx, b)
847   Ветка препроцессора — #else
848     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_permutex2var_epi32(a, idx, b))
```

<a id="sym-2104004"></a>

## simde_mm256_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 858 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutex2var_epi64(simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST с фрагментами · строки 858–875

```
859 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
860   Возвращает _mm256_permutex2var_epi64(a, idx, b)
861   Ветка препроцессора — #else
862     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), idx_ = simde__m256i_to_private(idx), b_ = simde__m256i_to_private(b), r_;
868     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
869     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
869     Фрагмент с неоднозначным синтаксисом — i++)
870     Записывает в r_.i64[i] значение ((idx_.i64[i] & 4) ? b_ : a_).i64[idx_.i64[i] & 3]
873     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104005"></a>

## simde_mm256_mask_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 883 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutex2var_epi64(simde__m256i a,simde__mmask8 k,simde__m256i idx,simde__m256i b)
```

AST · строки 883–889

```
884 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
885   Возвращает _mm256_mask_permutex2var_epi64(a, k, idx, b)
886   Ветка препроцессора — #else
887     Возвращает simde_mm256_mask_mov_epi64(a, k, simde_mm256_permutex2var_epi64(a, idx, b))
```

<a id="sym-2104006"></a>

## simde_mm256_mask2_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 897 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask2_permutex2var_epi64(simde__m256i a,simde__m256i idx,simde__mmask8 k,simde__m256i b)
```

AST · строки 897–903

```
898 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
899   Возвращает _mm256_mask2_permutex2var_epi64(a, idx, k, b)
900   Ветка препроцессора — #else
901     Возвращает simde_mm256_mask_mov_epi64(idx, k, simde_mm256_permutex2var_epi64(a, idx, b))
```

<a id="sym-2104007"></a>

## simde_mm256_maskz_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 911 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutex2var_epi64(simde__mmask8 k,simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST · строки 911–917

```
912 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
913   Возвращает _mm256_maskz_permutex2var_epi64(k, a, idx, b)
914   Ветка препроцессора — #else
915     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_permutex2var_epi64(a, idx, b))
```

<a id="sym-2104008"></a>

## simde_mm256_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 925 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutex2var_epi8(simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST с фрагментами · строки 925–966

```
926 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
927   Возвращает _mm256_permutex2var_epi8(a, idx, b)
928   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE)
929     Возвращает _mm512_cvtepi16_epi8(_mm512_permutex2var_epi16(_mm512_cvtepu8_epi16(a), _mm512_cvtepu8_epi16(idx), _mm512_cvtepu8_epi16(b)))
930     Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
931       Объявляет — __m256i t0, t1, index, select0x10, select0x20, a01, b01;
932       Объявляет — const __m256i mask = _mm256_set1_epi8(0x3F);
933       Объявляет — const __m256i a0 = _mm256_permute4x64_epi64(a, (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
934       Объявляет — const __m256i a1 = _mm256_permute4x64_epi64(a, (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
935       Объявляет — const __m256i b0 = _mm256_permute4x64_epi64(b, (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
936       Объявляет — const __m256i b1 = _mm256_permute4x64_epi64(b, (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
938       Записывает в index значение _mm256_and_si256(idx, mask)
939       Записывает в t0 значение _mm256_shuffle_epi8(a0, index)
940       Записывает в t1 значение _mm256_shuffle_epi8(a1, index)
941       Записывает в select0x10 значение _mm256_slli_epi64(index, 3)
942       Записывает в a01 значение _mm256_blendv_epi8(t0, t1, select0x10)
943       Записывает в t0 значение _mm256_shuffle_epi8(b0, index)
944       Записывает в t1 значение _mm256_shuffle_epi8(b1, index)
945       Записывает в b01 значение _mm256_blendv_epi8(t0, t1, select0x10)
946       Записывает в select0x20 значение _mm256_slli_epi64(index, 2)
947       Возвращает _mm256_blendv_epi8(a01, b01, select0x20)
948       Ветка препроцессора — #else
949         Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), idx_ = simde__m256i_to_private(idx), b_ = simde__m256i_to_private(b), r_;
955         Ветка препроцессора — #if defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
956           Вызывает simde_x_permutex2var(r_.m128i, a_.m128i, idx_.m128i, b_.m128i, 0, 1)
957           Ветка препроцессора — #else
958             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
959             Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
959             Фрагмент с неоднозначным синтаксисом — i++)
960             Записывает в r_.i8[i] значение ((idx_.i8[i] & 0x20) ? b_ : a_).i8[idx_.i8[i] & 0x1F]
964         Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104009"></a>

## simde_mm256_mask_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 974 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutex2var_epi8(simde__m256i a,simde__mmask32 k,simde__m256i idx,simde__m256i b)
```

AST · строки 974–980

```
975 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
976   Возвращает _mm256_mask_permutex2var_epi8(a, k, idx, b)
977   Ветка препроцессора — #else
978     Возвращает simde_mm256_mask_mov_epi8(a, k, simde_mm256_permutex2var_epi8(a, idx, b))
```

<a id="sym-2104010"></a>

## simde_mm256_mask2_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 988 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask2_permutex2var_epi8(simde__m256i a,simde__m256i idx,simde__mmask32 k,simde__m256i b)
```

AST · строки 988–994

```
989 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
990   Возвращает _mm256_mask2_permutex2var_epi8(a, idx, k, b)
991   Ветка препроцессора — #else
992     Возвращает simde_mm256_mask_mov_epi8(idx, k, simde_mm256_permutex2var_epi8(a, idx, b))
```

<a id="sym-2104011"></a>

## simde_mm256_maskz_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1002 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutex2var_epi8(simde__mmask32 k,simde__m256i a,simde__m256i idx,simde__m256i b)
```

AST · строки 1002–1008

```
1003 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1004   Возвращает _mm256_maskz_permutex2var_epi8(k, a, idx, b)
1005   Ветка препроцессора — #else
1006     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_permutex2var_epi8(a, idx, b))
```

<a id="sym-2104012"></a>

## simde_mm256_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1016 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_permutex2var_pd(simde__m256d a,simde__m256i idx,simde__m256d b)
```

AST · строки 1016–1022

```
1017 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1018   Возвращает _mm256_permutex2var_pd(a, idx, b)
1019   Ветка препроцессора — #else
1020     Возвращает simde_mm256_castsi256_pd(simde_mm256_permutex2var_epi64(simde_mm256_castpd_si256(a), idx, simde_mm256_castpd_si256(b)))
```

<a id="sym-2104013"></a>

## simde_mm256_mask_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1030 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_permutex2var_pd(simde__m256d a,simde__mmask8 k,simde__m256i idx,simde__m256d b)
```

AST · строки 1030–1036

```
1031 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1032   Возвращает _mm256_mask_permutex2var_pd(a, k, idx, b)
1033   Ветка препроцессора — #else
1034     Возвращает simde_mm256_mask_mov_pd(a, k, simde_mm256_permutex2var_pd(a, idx, b))
```

<a id="sym-2104014"></a>

## simde_mm256_mask2_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1044 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask2_permutex2var_pd(simde__m256d a,simde__m256i idx,simde__mmask8 k,simde__m256d b)
```

AST · строки 1044–1050

```
1045 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1046   Возвращает _mm256_mask2_permutex2var_pd(a, idx, k, b)
1047   Ветка препроцессора — #else
1048     Возвращает simde_mm256_mask_mov_pd(simde_mm256_castsi256_pd(idx), k, simde_mm256_permutex2var_pd(a, idx, b))
```

<a id="sym-2104015"></a>

## simde_mm256_maskz_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1058 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_permutex2var_pd(simde__mmask8 k,simde__m256d a,simde__m256i idx,simde__m256d b)
```

AST · строки 1058–1064

```
1059 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1060   Возвращает _mm256_maskz_permutex2var_pd(k, a, idx, b)
1061   Ветка препроцессора — #else
1062     Возвращает simde_mm256_maskz_mov_pd(k, simde_mm256_permutex2var_pd(a, idx, b))
```

<a id="sym-2104016"></a>

## simde_mm256_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1072 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_permutex2var_ps(simde__m256 a,simde__m256i idx,simde__m256 b)
```

AST · строки 1072–1078

```
1073 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1074   Возвращает _mm256_permutex2var_ps(a, idx, b)
1075   Ветка препроцессора — #else
1076     Возвращает simde_mm256_castsi256_ps(simde_mm256_permutex2var_epi32(simde_mm256_castps_si256(a), idx, simde_mm256_castps_si256(b)))
```

<a id="sym-2104017"></a>

## simde_mm256_mask_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1086 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_permutex2var_ps(simde__m256 a,simde__mmask8 k,simde__m256i idx,simde__m256 b)
```

AST · строки 1086–1092

```
1087 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1088   Возвращает _mm256_mask_permutex2var_ps(a, k, idx, b)
1089   Ветка препроцессора — #else
1090     Возвращает simde_mm256_mask_mov_ps(a, k, simde_mm256_permutex2var_ps(a, idx, b))
```

<a id="sym-2104018"></a>

## simde_mm256_mask2_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask2_permutex2var_ps(simde__m256 a,simde__m256i idx,simde__mmask8 k,simde__m256 b)
```

AST · строки 1100–1106

```
1101 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1102   Возвращает _mm256_mask2_permutex2var_ps(a, idx, k, b)
1103   Ветка препроцессора — #else
1104     Возвращает simde_mm256_mask_mov_ps(simde_mm256_castsi256_ps(idx), k, simde_mm256_permutex2var_ps(a, idx, b))
```

<a id="sym-2104019"></a>

## simde_mm256_maskz_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_permutex2var_ps(simde__mmask8 k,simde__m256 a,simde__m256i idx,simde__m256 b)
```

AST · строки 1114–1120

```
1115 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1116   Возвращает _mm256_maskz_permutex2var_ps(k, a, idx, b)
1117   Ветка препроцессора — #else
1118     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_permutex2var_ps(a, idx, b))
```

<a id="sym-2104020"></a>

## simde_mm512_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutex2var_epi16(simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST с фрагментами · строки 1128–1198

```
1129 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
1130   Возвращает _mm512_permutex2var_epi16(a, idx, b)
1131   Ветка препроцессора — #else
1132     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), idx_ = simde__m512i_to_private(idx), b_ = simde__m512i_to_private(b), r_;
1138     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
1139       Объявляет — __m256i hilo, hilo1, hilo2, hi, lo, idx1, idx2, ta, tb, select;
1140       Объявляет — const __m256i ones = _mm256_set1_epi16(1);
1142       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1143       Операция — i < (sizeof(r_.m256i_private) / sizeof(r_.m256i_private[0]))
1143       Фрагмент с неоднозначным синтаксисом — i++)
1144       Записывает в idx1 значение idx_.m256i[i]
1145       Записывает в idx2 значение _mm256_srli_epi32(idx1, 1)
1147       Записывает в select значение _mm256_slli_epi32(idx2, 27)
1148       Записывает в ta значение _mm256_permutevar8x32_epi32(a_.m256i[0], idx2)
1149       Записывает в tb значение _mm256_permutevar8x32_epi32(b_.m256i[0], idx2)
1150       Записывает в hilo значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(ta), _mm256_castsi256_ps(tb), _mm256_castsi256_ps(select)))
1153       Записывает в ta значение _mm256_permutevar8x32_epi32(a_.m256i[1], idx2)
1154       Записывает в tb значение _mm256_permutevar8x32_epi32(b_.m256i[1], idx2)
1155       Записывает в hilo1 значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(ta), _mm256_castsi256_ps(tb), _mm256_castsi256_ps(select)))
1158       Записывает в select значение _mm256_add_epi32(select, select)
1159       Записывает в hilo1 значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(hilo), _mm256_castsi256_ps(hilo1), _mm256_castsi256_ps(select)))
1163       Записывает в idx2 значение _mm256_srli_epi32(idx2, 16)
1165       Записывает в select значение _mm256_slli_epi32(idx2, 27)
1166       Записывает в ta значение _mm256_permutevar8x32_epi32(a_.m256i[0], idx2)
1167       Записывает в tb значение _mm256_permutevar8x32_epi32(b_.m256i[0], idx2)
1168       Записывает в hilo значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(ta), _mm256_castsi256_ps(tb), _mm256_castsi256_ps(select)))
1171       Записывает в ta значение _mm256_permutevar8x32_epi32(a_.m256i[1], idx2)
1172       Записывает в tb значение _mm256_permutevar8x32_epi32(b_.m256i[1], idx2)
1173       Записывает в hilo2 значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(ta), _mm256_castsi256_ps(tb), _mm256_castsi256_ps(select)))
1176       Записывает в select значение _mm256_add_epi32(select, select)
1177       Записывает в hilo2 значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(hilo), _mm256_castsi256_ps(hilo2), _mm256_castsi256_ps(select)))
1181       Записывает в lo значение _mm256_blend_epi16(_mm256_slli_epi32(hilo2, 16), hilo1, 0x55)
1182       Записывает в hi значение _mm256_blend_epi16(hilo2, _mm256_srli_epi32(hilo1, 16), 0x55)
1184       Записывает в select значение _mm256_cmpeq_epi16(_mm256_and_si256(idx1, ones), ones)
1185       Записывает в r_.m256i[i] значение _mm256_blendv_epi8(lo, hi, select)
1187       Ветка препроцессора — #elif defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
1188         Вызывает simde_x_permutex2var(r_.m128i, a_.m128i, idx_.m128i, b_.m128i, 1, 2)
1189         Ветка препроцессора — #else
1190           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1191           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1191           Фрагмент с неоднозначным синтаксисом — i++)
1192           Записывает в r_.i16[i] значение ((idx_.i16[i] & 0x20) ? b_ : a_).i16[idx_.i16[i] & 0x1F]
1196     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104021"></a>

## simde_mm512_mask_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutex2var_epi16(simde__m512i a,simde__mmask32 k,simde__m512i idx,simde__m512i b)
```

AST · строки 1206–1212

```
1207 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
1208   Возвращает _mm512_mask_permutex2var_epi16(a, k, idx, b)
1209   Ветка препроцессора — #else
1210     Возвращает simde_mm512_mask_mov_epi16(a, k, simde_mm512_permutex2var_epi16(a, idx, b))
```

<a id="sym-2104022"></a>

## simde_mm512_mask2_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1220 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask2_permutex2var_epi16(simde__m512i a,simde__m512i idx,simde__mmask32 k,simde__m512i b)
```

AST · строки 1220–1226

```
1221 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
1222   Возвращает _mm512_mask2_permutex2var_epi16(a, idx, k, b)
1223   Ветка препроцессора — #else
1224     Возвращает simde_mm512_mask_mov_epi16(idx, k, simde_mm512_permutex2var_epi16(a, idx, b))
```

<a id="sym-2104023"></a>

## simde_mm512_maskz_permutex2var_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutex2var_epi16(simde__mmask32 k,simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST · строки 1234–1240

```
1235 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
1236   Возвращает _mm512_maskz_permutex2var_epi16(k, a, idx, b)
1237   Ветка препроцессора — #else
1238     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_permutex2var_epi16(a, idx, b))
```

<a id="sym-2104024"></a>

## simde_mm512_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1248 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutex2var_epi32(simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST с фрагментами · строки 1248–1290

```
1249 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1250   Возвращает _mm512_permutex2var_epi32(a, idx, b)
1251   Ветка препроцессора — #else
1252     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), idx_ = simde__m512i_to_private(idx), b_ = simde__m512i_to_private(b), r_;
1258     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
1259       Объявляет — __m256i index, t0, t1, a01, b01, select;
1260       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1261       Операция — i < (sizeof(r_.m256i_private) / sizeof(r_.m256i_private[0]))
1261       Фрагмент с неоднозначным синтаксисом — i++)
1262       Записывает в index значение idx_.m256i[i]
1263       Записывает в t0 значение _mm256_permutevar8x32_epi32(a_.m256i[0], index)
1264       Записывает в t1 значение _mm256_permutevar8x32_epi32(a_.m256i[1], index)
1265       Записывает в select значение _mm256_slli_epi32(index, 28)
1266       Записывает в a01 значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(t0), _mm256_castsi256_ps(t1), _mm256_castsi256_ps(select)))
1269       Записывает в t0 значение _mm256_permutevar8x32_epi32(b_.m256i[0], index)
1270       Записывает в t1 значение _mm256_permutevar8x32_epi32(b_.m256i[1], index)
1271       Записывает в b01 значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(t0), _mm256_castsi256_ps(t1), _mm256_castsi256_ps(select)))
1274       Записывает в select значение _mm256_slli_epi32(index, 27)
1275       Записывает в r_.m256i[i] значение _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(a01), _mm256_castsi256_ps(b01), _mm256_castsi256_ps(select)))
1279       Ветка препроцессора — #elif defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
1280         Вызывает simde_x_permutex2var(r_.m128i, a_.m128i, idx_.m128i, b_.m128i, 2, 2)
1281         Ветка препроцессора — #else
1282           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1283           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1283           Фрагмент с неоднозначным синтаксисом — i++)
1284           Записывает в r_.i32[i] значение ((idx_.i32[i] & 0x10) ? b_ : a_).i32[idx_.i32[i] & 0x0F]
1288     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104025"></a>

## simde_mm512_mask_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1298 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutex2var_epi32(simde__m512i a,simde__mmask16 k,simde__m512i idx,simde__m512i b)
```

AST · строки 1298–1304

```
1299 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1300   Возвращает _mm512_mask_permutex2var_epi32(a, k, idx, b)
1301   Ветка препроцессора — #else
1302     Возвращает simde_mm512_mask_mov_epi32(a, k, simde_mm512_permutex2var_epi32(a, idx, b))
```

<a id="sym-2104026"></a>

## simde_mm512_mask2_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1312 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask2_permutex2var_epi32(simde__m512i a,simde__m512i idx,simde__mmask16 k,simde__m512i b)
```

AST · строки 1312–1318

```
1313 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1314   Возвращает _mm512_mask2_permutex2var_epi32(a, idx, k, b)
1315   Ветка препроцессора — #else
1316     Возвращает simde_mm512_mask_mov_epi32(idx, k, simde_mm512_permutex2var_epi32(a, idx, b))
```

<a id="sym-2104027"></a>

## simde_mm512_maskz_permutex2var_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1326 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutex2var_epi32(simde__mmask16 k,simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST · строки 1326–1332

```
1327 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1328   Возвращает _mm512_maskz_permutex2var_epi32(k, a, idx, b)
1329   Ветка препроцессора — #else
1330     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_permutex2var_epi32(a, idx, b))
```

<a id="sym-2104028"></a>

## simde_mm512_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1340 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutex2var_epi64(simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST с фрагментами · строки 1340–1357

```
1341 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1342   Возвращает _mm512_permutex2var_epi64(a, idx, b)
1343   Ветка препроцессора — #else
1344     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), idx_ = simde__m512i_to_private(idx), b_ = simde__m512i_to_private(b), r_;
1350     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1351     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
1351     Фрагмент с неоднозначным синтаксисом — i++)
1352     Записывает в r_.i64[i] значение ((idx_.i64[i] & 8) ? b_ : a_).i64[idx_.i64[i] & 7]
1355     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104029"></a>

## simde_mm512_mask_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1365 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutex2var_epi64(simde__m512i a,simde__mmask8 k,simde__m512i idx,simde__m512i b)
```

AST · строки 1365–1371

```
1366 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1367   Возвращает _mm512_mask_permutex2var_epi64(a, k, idx, b)
1368   Ветка препроцессора — #else
1369     Возвращает simde_mm512_mask_mov_epi64(a, k, simde_mm512_permutex2var_epi64(a, idx, b))
```

<a id="sym-2104030"></a>

## simde_mm512_mask2_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1379 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask2_permutex2var_epi64(simde__m512i a,simde__m512i idx,simde__mmask8 k,simde__m512i b)
```

AST · строки 1379–1385

```
1380 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1381   Возвращает _mm512_mask2_permutex2var_epi64(a, idx, k, b)
1382   Ветка препроцессора — #else
1383     Возвращает simde_mm512_mask_mov_epi64(idx, k, simde_mm512_permutex2var_epi64(a, idx, b))
```

<a id="sym-2104031"></a>

## simde_mm512_maskz_permutex2var_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1393 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutex2var_epi64(simde__mmask8 k,simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST · строки 1393–1399

```
1394 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1395   Возвращает _mm512_maskz_permutex2var_epi64(k, a, idx, b)
1396   Ветка препроцессора — #else
1397     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_permutex2var_epi64(a, idx, b))
```

<a id="sym-2104032"></a>

## simde_mm512_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1407 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutex2var_epi8(simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST с фрагментами · строки 1407–1482

```
1408 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
1409   Возвращает _mm512_permutex2var_epi8(a, idx, b)
1410   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1411     Объявляет — __m512i hilo, hi, lo, hi2, lo2, idx2;
1412     Объявляет — const __m512i ones = _mm512_set1_epi8(1);
1413     Объявляет — const __m512i low_bytes = _mm512_set1_epi16(0x00FF);
1415     Записывает в idx2 значение _mm512_srli_epi16(idx, 1)
1416     Записывает в hilo значение _mm512_permutex2var_epi16(a, idx2, b)
1417     Объявляет — __mmask64 mask = _mm512_test_epi8_mask(idx, ones);
1418     Записывает в lo значение _mm512_and_si512(hilo, low_bytes)
1419     Записывает в hi значение _mm512_srli_epi16(hilo, 8)
1421     Записывает в idx2 значение _mm512_srli_epi16(idx, 9)
1422     Записывает в hilo значение _mm512_permutex2var_epi16(a, idx2, b)
1423     Записывает в lo2 значение _mm512_slli_epi16(hilo, 8)
1424     Записывает в hi2 значение _mm512_andnot_si512(low_bytes, hilo)
1426     Записывает в lo значение _mm512_or_si512(lo, lo2)
1427     Записывает в hi значение _mm512_or_si512(hi, hi2)
1429     Возвращает _mm512_mask_blend_epi8(mask, lo, hi)
1430     Ветка препроцессора — #else
1431       Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), idx_ = simde__m512i_to_private(idx), b_ = simde__m512i_to_private(b), r_;
1437       Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
1438         Объявляет — __m256i t0, t1, index, select0x10, select0x20, select0x40, t01, t23, a0123, b0123;
1439         Объявляет — const __m256i mask = _mm256_set1_epi8(0x7F);
1440         Объявляет — const __m256i a0 = _mm256_permute4x64_epi64(a_.m256i[0], (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
1441         Объявляет — const __m256i a1 = _mm256_permute4x64_epi64(a_.m256i[0], (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
1442         Объявляет — const __m256i a2 = _mm256_permute4x64_epi64(a_.m256i[1], (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
1443         Объявляет — const __m256i a3 = _mm256_permute4x64_epi64(a_.m256i[1], (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
1444         Объявляет — const __m256i b0 = _mm256_permute4x64_epi64(b_.m256i[0], (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
1445         Объявляет — const __m256i b1 = _mm256_permute4x64_epi64(b_.m256i[0], (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
1446         Объявляет — const __m256i b2 = _mm256_permute4x64_epi64(b_.m256i[1], (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
1447         Объявляет — const __m256i b3 = _mm256_permute4x64_epi64(b_.m256i[1], (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
1449         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1450         Операция — i < (sizeof(r_.m256i_private) / sizeof(r_.m256i_private[0]))
1450         Фрагмент с неоднозначным синтаксисом — i++)
1451         Записывает в index значение _mm256_and_si256(idx_.m256i[i], mask)
1452         Записывает в t0 значение _mm256_shuffle_epi8(a0, index)
1453         Записывает в t1 значение _mm256_shuffle_epi8(a1, index)
1454         Записывает в select0x10 значение _mm256_slli_epi64(index, 3)
1455         Записывает в t01 значение _mm256_blendv_epi8(t0, t1, select0x10)
1456         Записывает в t0 значение _mm256_shuffle_epi8(a2, index)
1457         Записывает в t1 значение _mm256_shuffle_epi8(a3, index)
1458         Записывает в t23 значение _mm256_blendv_epi8(t0, t1, select0x10)
1459         Записывает в select0x20 значение _mm256_slli_epi64(index, 2)
1460         Записывает в a0123 значение _mm256_blendv_epi8(t01, t23, select0x20)
1461         Записывает в t0 значение _mm256_shuffle_epi8(b0, index)
1462         Записывает в t1 значение _mm256_shuffle_epi8(b1, index)
1463         Записывает в t01 значение _mm256_blendv_epi8(t0, t1, select0x10)
1464         Записывает в t0 значение _mm256_shuffle_epi8(b2, index)
1465         Записывает в t1 значение _mm256_shuffle_epi8(b3, index)
1466         Записывает в t23 значение _mm256_blendv_epi8(t0, t1, select0x10)
1467         Записывает в b0123 значение _mm256_blendv_epi8(t01, t23, select0x20)
1468         Записывает в select0x40 значение _mm256_slli_epi64(index, 1)
1469         Записывает в r_.m256i[i] значение _mm256_blendv_epi8(a0123, b0123, select0x40)
1471         Ветка препроцессора — #elif defined(SIMDE_X_PERMUTEX2VAR_USE_GENERIC)
1472           Вызывает simde_x_permutex2var(r_.m128i, a_.m128i, idx_.m128i, b_.m128i, 0, 2)
1473           Ветка препроцессора — #else
1474             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1475             Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
1475             Фрагмент с неоднозначным синтаксисом — i++)
1476             Записывает в r_.i8[i] значение ((idx_.i8[i] & 0x40) ? b_ : a_).i8[idx_.i8[i] & 0x3F]
1480       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104033"></a>

## simde_mm512_mask_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1490 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutex2var_epi8(simde__m512i a,simde__mmask64 k,simde__m512i idx,simde__m512i b)
```

AST · строки 1490–1496

```
1491 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
1492   Возвращает _mm512_mask_permutex2var_epi8(a, k, idx, b)
1493   Ветка препроцессора — #else
1494     Возвращает simde_mm512_mask_mov_epi8(a, k, simde_mm512_permutex2var_epi8(a, idx, b))
```

<a id="sym-2104034"></a>

## simde_mm512_mask2_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1504 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask2_permutex2var_epi8(simde__m512i a,simde__m512i idx,simde__mmask64 k,simde__m512i b)
```

AST · строки 1504–1510

```
1505 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
1506   Возвращает _mm512_mask2_permutex2var_epi8(a, idx, k, b)
1507   Ветка препроцессора — #else
1508     Возвращает simde_mm512_mask_mov_epi8(idx, k, simde_mm512_permutex2var_epi8(a, idx, b))
```

<a id="sym-2104035"></a>

## simde_mm512_maskz_permutex2var_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1518 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutex2var_epi8(simde__mmask64 k,simde__m512i a,simde__m512i idx,simde__m512i b)
```

AST · строки 1518–1524

```
1519 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
1520   Возвращает _mm512_maskz_permutex2var_epi8(k, a, idx, b)
1521   Ветка препроцессора — #else
1522     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_permutex2var_epi8(a, idx, b))
```

<a id="sym-2104036"></a>

## simde_mm512_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1532 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_permutex2var_pd(simde__m512d a,simde__m512i idx,simde__m512d b)
```

AST · строки 1532–1538

```
1533 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
1534   Возвращает _mm512_permutex2var_pd(a, idx, b)
1535   Ветка препроцессора — #else
1536     Возвращает simde_mm512_castsi512_pd(simde_mm512_permutex2var_epi64(simde_mm512_castpd_si512(a), idx, simde_mm512_castpd_si512(b)))
```

<a id="sym-2104037"></a>

## simde_mm512_mask_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1546 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_permutex2var_pd(simde__m512d a,simde__mmask8 k,simde__m512i idx,simde__m512d b)
```

AST · строки 1546–1552

```
1547 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1548   Возвращает _mm512_mask_permutex2var_pd(a, k, idx, b)
1549   Ветка препроцессора — #else
1550     Возвращает simde_mm512_mask_mov_pd(a, k, simde_mm512_permutex2var_pd(a, idx, b))
```

<a id="sym-2104038"></a>

## simde_mm512_mask2_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1560 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask2_permutex2var_pd(simde__m512d a,simde__m512i idx,simde__mmask8 k,simde__m512d b)
```

AST · строки 1560–1566

```
1561 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1562   Возвращает _mm512_mask2_permutex2var_pd(a, idx, k, b)
1563   Ветка препроцессора — #else
1564     Возвращает simde_mm512_mask_mov_pd(simde_mm512_castsi512_pd(idx), k, simde_mm512_permutex2var_pd(a, idx, b))
```

<a id="sym-2104039"></a>

## simde_mm512_maskz_permutex2var_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1574 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_permutex2var_pd(simde__mmask8 k,simde__m512d a,simde__m512i idx,simde__m512d b)
```

AST · строки 1574–1580

```
1575 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1576   Возвращает _mm512_maskz_permutex2var_pd(k, a, idx, b)
1577   Ветка препроцессора — #else
1578     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_permutex2var_pd(a, idx, b))
```

<a id="sym-2104040"></a>

## simde_mm512_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1588 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_permutex2var_ps(simde__m512 a,simde__m512i idx,simde__m512 b)
```

AST · строки 1588–1594

```
1589 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1590   Возвращает _mm512_permutex2var_ps(a, idx, b)
1591   Ветка препроцессора — #else
1592     Возвращает simde_mm512_castsi512_ps(simde_mm512_permutex2var_epi32(simde_mm512_castps_si512(a), idx, simde_mm512_castps_si512(b)))
```

<a id="sym-2104041"></a>

## simde_mm512_mask_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1602 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_permutex2var_ps(simde__m512 a,simde__mmask16 k,simde__m512i idx,simde__m512 b)
```

AST · строки 1602–1608

```
1603 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1604   Возвращает _mm512_mask_permutex2var_ps(a, k, idx, b)
1605   Ветка препроцессора — #else
1606     Возвращает simde_mm512_mask_mov_ps(a, k, simde_mm512_permutex2var_ps(a, idx, b))
```

<a id="sym-2104042"></a>

## simde_mm512_mask2_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1616 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask2_permutex2var_ps(simde__m512 a,simde__m512i idx,simde__mmask16 k,simde__m512 b)
```

AST · строки 1616–1622

```
1617 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1618   Возвращает _mm512_mask2_permutex2var_ps(a, idx, k, b)
1619   Ветка препроцессора — #else
1620     Возвращает simde_mm512_mask_mov_ps(simde_mm512_castsi512_ps(idx), k, simde_mm512_permutex2var_ps(a, idx, b))
```

<a id="sym-2104043"></a>

## simde_mm512_maskz_permutex2var_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutex2var.h, строка 1630 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_permutex2var_ps(simde__mmask16 k,simde__m512 a,simde__m512i idx,simde__m512 b)
```

AST · строки 1630–1636

```
1631 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1632   Возвращает _mm512_maskz_permutex2var_ps(k, a, idx, b)
1633   Ветка препроцессора — #else
1634     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_permutex2var_ps(a, idx, b))
```

<a id="sym-2104044"></a>

## simde_mm_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 48 · function

```
simde_mm_permutexvar_epi16(simde__m128i idx,simde__m128i a)
```

AST с фрагментами · строки 48–94

```
49 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
50   Возвращает _mm_permutexvar_epi16(idx, a)
51   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
52     Объявляет — simde__m128i mask16 = simde_mm_set1_epi16(0x0007);
53     Объявляет — simde__m128i shift16 = simde_mm_set1_epi16(0x0202);
54     Объявляет — simde__m128i byte_index16 = simde_mm_set1_epi16(0x0100);
55     Объявляет — simde__m128i index16 = simde_mm_and_si128(idx, mask16);
56     Записывает в index16 значение simde_mm_mullo_epi16(index16, shift16)
57     Записывает в index16 значение simde_mm_add_epi16(index16, byte_index16)
58     Возвращает simde_mm_shuffle_epi8(a, index16)
59     Ветка препроцессора — #else
60       Объявляет — simde__m128i_private idx_ = simde__m128i_to_private(idx), a_ = simde__m128i_to_private(a), r_;
65       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
66         Объявляет — uint16x8_t mask16 = vdupq_n_u16(0x0007);
67         Объявляет — uint16x8_t byte_index16 = vdupq_n_u16(0x0100);
68         Объявляет — uint16x8_t index16 = vandq_u16(idx_.neon_u16, mask16);
69         Записывает в index16 значение vmulq_n_u16(index16, 0x0202)
70         Записывает в index16 значение vaddq_u16(index16, byte_index16)
71         Записывает в r_.neon_u8 значение vqtbl1q_u8(a_.neon_u8, vreinterpretq_u8_u16(index16))
72         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
73           Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
73           Операция — index16
74           Записывает в index16 значение vec_and(idx_.altivec_u16, vec_splat_u16(7))
75           Записывает в index16 значение vec_mladd(index16, vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0202)), vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0100)))
76           Записывает в r_.altivec_u8 значение vec_perm(a_.altivec_u8, a_.altivec_u8, HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), index16))
77           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
78             Объявляет — const v128_t mask16 = wasm_i16x8_splat(0x0007);
79             Объявляет — const v128_t shift16 = wasm_i16x8_splat(0x0202);
80             Объявляет — const v128_t byte_index16 = wasm_i16x8_splat(0x0100);
81             Объявляет — v128_t index16 = wasm_v128_and(idx_.wasm_v128, mask16);
82             Записывает в index16 значение wasm_i16x8_mul(index16, shift16)
83             Записывает в index16 значение wasm_i16x8_add(index16, byte_index16)
84             Записывает в r_.wasm_v128 значение wasm_i8x16_swizzle(a_.wasm_v128, index16)
85             Ветка препроцессора — #else
86               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
87               Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
87               Фрагмент с неоднозначным синтаксисом — i++)
88               Записывает в r_.i16[i] значение a_.i16[idx_.i16[i] & 0x07]
92       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104045"></a>

## simde_mm_mask_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_permutexvar_epi16(simde__m128i src,simde__mmask8 k,simde__m128i idx,simde__m128i a)
```

AST · строки 102–108

```
103 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
104   Возвращает _mm_mask_permutexvar_epi16(src, k, idx, a)
105   Ветка препроцессора — #else
106     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_permutexvar_epi16(idx, a))
```

<a id="sym-2104046"></a>

## simde_mm_maskz_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_permutexvar_epi16(simde__mmask8 k,simde__m128i idx,simde__m128i a)
```

AST · строки 116–122

```
117 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
118   Возвращает _mm_maskz_permutexvar_epi16(k, idx, a)
119   Ветка препроцессора — #else
120     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_permutexvar_epi16(idx, a))
```

<a id="sym-2104047"></a>

## simde_mm_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_permutexvar_epi8(simde__m128i idx,simde__m128i a)
```

AST с фрагментами · строки 130–162

```
131 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
132   Возвращает _mm_permutexvar_epi8(idx, a)
133   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
134     Объявляет — simde__m128i mask = simde_mm_set1_epi8(0x0F);
135     Объявляет — simde__m128i index = simde_mm_and_si128(idx, mask);
136     Возвращает simde_mm_shuffle_epi8(a, index)
137     Ветка препроцессора — #else
138       Объявляет — simde__m128i_private idx_ = simde__m128i_to_private(idx), a_ = simde__m128i_to_private(a), r_;
143       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
144         Объявляет — uint8x16_t mask = vdupq_n_u8(0x0F);
145         Объявляет — uint8x16_t index = vandq_u8(idx_.neon_u8, mask);
146         Записывает в r_.neon_u8 значение vqtbl1q_u8(a_.neon_u8, index)
147         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
148           Записывает в r_.altivec_u8 значение vec_perm(a_.altivec_u8, a_.altivec_u8, idx_.altivec_u8)
149           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
150             Объявляет — const v128_t mask = wasm_i8x16_splat(0x0F);
151             Объявляет — v128_t index = wasm_v128_and(idx_.wasm_v128, mask);
152             Записывает в r_.wasm_v128 значение wasm_i8x16_swizzle(a_.wasm_v128, index)
153             Ветка препроцессора — #else
154               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
155               Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
155               Фрагмент с неоднозначным синтаксисом — i++)
156               Записывает в r_.i8[i] значение a_.i8[idx_.i8[i] & 0x0F]
160       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104048"></a>

## simde_mm_mask_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 170 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_permutexvar_epi8(simde__m128i src,simde__mmask16 k,simde__m128i idx,simde__m128i a)
```

AST · строки 170–176

```
171 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
172   Возвращает _mm_mask_permutexvar_epi8(src, k, idx, a)
173   Ветка препроцессора — #else
174     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_permutexvar_epi8(idx, a))
```

<a id="sym-2104049"></a>

## simde_mm_maskz_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_permutexvar_epi8(simde__mmask16 k,simde__m128i idx,simde__m128i a)
```

AST · строки 184–190

```
185 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
186   Возвращает _mm_maskz_permutexvar_epi8(k, idx, a)
187   Ветка препроцессора — #else
188     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_permutexvar_epi8(idx, a))
```

<a id="sym-2104050"></a>

## simde_mm256_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutexvar_epi16(simde__m256i idx,simde__m256i a)
```

AST с фрагментами · строки 198–276

```
199 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
200   Возвращает _mm256_permutexvar_epi16(idx, a)
201   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
202     Объявляет — simde__m256i mask16 = simde_mm256_set1_epi16(0x001F);
203     Объявляет — simde__m256i shift16 = simde_mm256_set1_epi16(0x0202);
204     Объявляет — simde__m256i byte_index16 = simde_mm256_set1_epi16(0x0100);
205     Объявляет — simde__m256i index16 = simde_mm256_and_si256(idx, mask16);
206     Записывает в index16 значение simde_mm256_mullo_epi16(index16, shift16)
207     Объявляет — simde__m256i lo = simde_mm256_permute4x64_epi64(a, (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
208     Объявляет — simde__m256i hi = simde_mm256_permute4x64_epi64(a, (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
209     Объявляет — simde__m256i select = simde_mm256_slli_epi64(index16, 3);
210     Записывает в index16 значение simde_mm256_add_epi16(index16, byte_index16)
211     Записывает в lo значение simde_mm256_shuffle_epi8(lo, index16)
212     Записывает в hi значение simde_mm256_shuffle_epi8(hi, index16)
213     Возвращает simde_mm256_blendv_epi8(lo, hi, select)
214     Ветка препроцессора — #else
215       Объявляет — simde__m256i_private idx_ = simde__m256i_to_private(idx), a_ = simde__m256i_to_private(a), r_;
220       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
221         Объявляет — uint8x16x2_t table = { { a_.m128i_private[0].neon_u8, a_.m128i_private[1].neon_u8 } };
223         Объявляет — uint16x8_t mask16 = vdupq_n_u16(0x000F);
224         Объявляет — uint16x8_t byte_index16 = vdupq_n_u16(0x0100);
226         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
227         Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
227         Фрагмент с неоднозначным синтаксисом — i++)
228         Объявляет — uint16x8_t index16 = vandq_u16(idx_.m128i_private[i].neon_u16, mask16);
229         Записывает в index16 значение vmulq_n_u16(index16, 0x0202)
230         Записывает в index16 значение vaddq_u16(index16, byte_index16)
231         Записывает в r_.m128i_private[i].neon_u8 значение vqtbl2q_u8(table, vreinterpretq_u8_u16(index16))
233         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
234           Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
234           Операция — index16, mask16, shift16, byte_index16
235           Записывает в mask16 значение vec_splat_u16(0x000F)
236           Записывает в shift16 значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0202))
237           Записывает в byte_index16 значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0100))
239           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
240           Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
240           Фрагмент с неоднозначным синтаксисом — i++)
241           Записывает в index16 значение vec_and(idx_.m128i_private[i].altivec_u16, mask16)
242           Записывает в index16 значение vec_mladd(index16, shift16, byte_index16)
243           Записывает в r_.m128i_private[i].altivec_u8 значение vec_perm(a_.m128i_private[0].altivec_u8, a_.m128i_private[1].altivec_u8, HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), index16))
247           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
248             Объявляет — v128_t index, index16, r, t;
249             Объявляет — const v128_t mask16 = wasm_i16x8_splat(0x000F);
250             Объявляет — const v128_t shift16 = wasm_i16x8_splat(0x0202);
251             Объявляет — const v128_t byte_index16 = wasm_i16x8_splat(0x0100);
252             Объявляет — const v128_t sixteen = wasm_i8x16_splat(16);
253             Объявляет — const v128_t a0 = a_.m128i_private[0].wasm_v128;
254             Объявляет — const v128_t a1 = a_.m128i_private[1].wasm_v128;
256             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
257             Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
257             Фрагмент с неоднозначным синтаксисом — i++)
258             Записывает в index16 значение wasm_v128_and(idx_.m128i_private[i].wasm_v128, mask16)
259             Записывает в index16 значение wasm_i16x8_mul(index16, shift16)
260             Записывает в index значение wasm_i16x8_add(index16, byte_index16)
261             Записывает в r значение wasm_i8x16_swizzle(a0, index)
263             Записывает в index значение wasm_i8x16_sub(index, sixteen)
264             Записывает в t значение wasm_i8x16_swizzle(a1, index)
265             Записывает в r_.m128i_private[i].wasm_v128 значение wasm_v128_or(r, t)
267             Ветка препроцессора — #else
268               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
269               Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
269               Фрагмент с неоднозначным синтаксисом — i++)
270               Записывает в r_.i16[i] значение a_.i16[idx_.i16[i] & 0x0F]
274       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104051"></a>

## simde_mm256_mask_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutexvar_epi16(simde__m256i src,simde__mmask16 k,simde__m256i idx,simde__m256i a)
```

AST · строки 284–290

```
285 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
286   Возвращает _mm256_mask_permutexvar_epi16(src, k, idx, a)
287   Ветка препроцессора — #else
288     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_permutexvar_epi16(idx, a))
```

<a id="sym-2104052"></a>

## simde_mm256_maskz_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 298 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutexvar_epi16(simde__mmask16 k,simde__m256i idx,simde__m256i a)
```

AST · строки 298–304

```
299 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
300   Возвращает _mm256_maskz_permutexvar_epi16(k, idx, a)
301   Ветка препроцессора — #else
302     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_permutexvar_epi16(idx, a))
```

<a id="sym-2104053"></a>

## simde_mm256_permutexvar_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 312 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutexvar_epi32(simde__m256i idx,simde__m256i a)
```

AST с фрагментами · строки 312–347

```
313 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
314   Возвращает _mm256_permutexvar_epi32(idx, a)
315   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
316     Возвращает simde_mm256_permutevar8x32_epi32(a, idx)
317     Ветка препроцессора — #else
318       Объявляет — simde__m256i_private idx_ = simde__m256i_to_private(idx), a_ = simde__m256i_to_private(a), r_;
323       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
324         Объявляет — uint8x16x2_t table = { { a_.m128i_private[0].neon_u8, a_.m128i_private[1].neon_u8 } };
326         Объявляет — uint32x4_t mask32 = vdupq_n_u32(0x00000007);
327         Объявляет — uint32x4_t byte_index32 = vdupq_n_u32(0x03020100);
329         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
330         Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
330         Фрагмент с неоднозначным синтаксисом — i++)
331         Объявляет — uint32x4_t index32 = vandq_u32(idx_.m128i_private[i].neon_u32, mask32);
332         Записывает в index32 значение vmulq_n_u32(index32, 0x04040404)
333         Записывает в index32 значение vaddq_u32(index32, byte_index32)
334         Записывает в r_.m128i_private[i].neon_u8 значение vqtbl2q_u8(table, vreinterpretq_u8_u32(index32))
336         Ветка препроцессора — #else
337           Ветка препроцессора — #if !defined(__INTEL_COMPILER)
338             Операция — SIMDE_VECTORIZE
340           Цикл — for (size_t i = 0 ; i < (sizeof(r_.i32) / sizeof(r_.i32[0])) ; i++)
341             Записывает в r_.i32[i] значение a_.i32[idx_.i32[i] & 0x07]
345       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104054"></a>

## simde_mm256_mask_permutexvar_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 355 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutexvar_epi32(simde__m256i src,simde__mmask8 k,simde__m256i idx,simde__m256i a)
```

AST · строки 355–361

```
356 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
357   Возвращает _mm256_mask_permutexvar_epi32(src, k, idx, a)
358   Ветка препроцессора — #else
359     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_permutexvar_epi32(idx, a))
```

<a id="sym-2104055"></a>

## simde_mm256_maskz_permutexvar_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 369 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutexvar_epi32(simde__mmask8 k,simde__m256i idx,simde__m256i a)
```

AST · строки 369–375

```
370 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
371   Возвращает _mm256_maskz_permutexvar_epi32(k, idx, a)
372   Ветка препроцессора — #else
373     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_permutexvar_epi32(idx, a))
```

<a id="sym-2104056"></a>

## simde_mm256_permutexvar_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 383 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutexvar_epi64(simde__m256i idx,simde__m256i a)
```

AST с фрагментами · строки 383–401

```
384 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
385   Возвращает _mm256_permutexvar_epi64(idx, a)
386   Ветка препроцессора — #else
387     Объявляет — simde__m256i_private idx_ = simde__m256i_to_private(idx), a_ = simde__m256i_to_private(a), r_;
392     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
393       Операция — SIMDE_VECTORIZE
395     Цикл — for (size_t i = 0 ; i < (sizeof(r_.i64) / sizeof(r_.i64[0])) ; i++)
396       Записывает в r_.i64[i] значение a_.i64[idx_.i64[i] & 3]
399     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104057"></a>

## simde_mm256_mask_permutexvar_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 409 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutexvar_epi64(simde__m256i src,simde__mmask8 k,simde__m256i idx,simde__m256i a)
```

AST · строки 409–415

```
410 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
411   Возвращает _mm256_mask_permutexvar_epi64(src, k, idx, a)
412   Ветка препроцессора — #else
413     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_permutexvar_epi64(idx, a))
```

<a id="sym-2104058"></a>

## simde_mm256_maskz_permutexvar_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 423 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutexvar_epi64(simde__mmask8 k,simde__m256i idx,simde__m256i a)
```

AST · строки 423–429

```
424 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
425   Возвращает _mm256_maskz_permutexvar_epi64(k, idx, a)
426   Ветка препроцессора — #else
427     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_permutexvar_epi64(idx, a))
```

<a id="sym-2104059"></a>

## simde_mm256_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 437 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_permutexvar_epi8(simde__m256i idx,simde__m256i a)
```

AST с фрагментами · строки 437–493

```
438 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
439   Возвращает _mm256_permutexvar_epi8(idx, a)
440   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
441     Объявляет — simde__m256i mask = simde_mm256_set1_epi8(0x0F);
442     Объявляет — simde__m256i lo = simde_mm256_permute4x64_epi64(a, (1 << 6) + (0 << 4) + (1 << 2) + (0 << 0));
443     Объявляет — simde__m256i hi = simde_mm256_permute4x64_epi64(a, (3 << 6) + (2 << 4) + (3 << 2) + (2 << 0));
444     Объявляет — simde__m256i index = simde_mm256_and_si256(idx, mask);
445     Объявляет — simde__m256i select = simde_mm256_slli_epi64(idx, 3);
446     Записывает в lo значение simde_mm256_shuffle_epi8(lo, index)
447     Записывает в hi значение simde_mm256_shuffle_epi8(hi, index)
448     Возвращает simde_mm256_blendv_epi8(lo, hi, select)
449     Ветка препроцессора — #else
450       Объявляет — simde__m256i_private idx_ = simde__m256i_to_private(idx), a_ = simde__m256i_to_private(a), r_;
455       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
456         Объявляет — uint8x16x2_t table = { { a_.m128i_private[0].neon_u8, a_.m128i_private[1].neon_u8 } };
458         Объявляет — uint8x16_t mask = vdupq_n_u8(0x1F);
460         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
461         Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
461         Фрагмент с неоднозначным синтаксисом — i++)
462         Записывает в r_.m128i_private[i].neon_u8 значение vqtbl2q_u8(table, vandq_u8(idx_.m128i_private[i].neon_u8, mask))
464         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
465           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
466           Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
466           Фрагмент с неоднозначным синтаксисом — i++)
467           Записывает в r_.m128i_private[i].altivec_u8 значение vec_perm(a_.m128i_private[0].altivec_u8, a_.m128i_private[1].altivec_u8, idx_.m128i_private[i].altivec_u8)
469           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
470             Объявляет — v128_t index, r, t;
471             Объявляет — const v128_t mask = wasm_i8x16_splat(0x1F);
472             Объявляет — const v128_t sixteen = wasm_i8x16_splat(16);
473             Объявляет — const v128_t a0 = a_.m128i_private[0].wasm_v128;
474             Объявляет — const v128_t a1 = a_.m128i_private[1].wasm_v128;
476             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
477             Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
477             Фрагмент с неоднозначным синтаксисом — i++)
478             Записывает в index значение wasm_v128_and(idx_.m128i_private[i].wasm_v128, mask)
479             Записывает в r значение wasm_i8x16_swizzle(a0, index)
480             Записывает в index значение wasm_i8x16_sub(index, sixteen)
481             Записывает в t значение wasm_i8x16_swizzle(a1, index)
482             Записывает в r_.m128i_private[i].wasm_v128 значение wasm_v128_or(r, t)
484             Ветка препроцессора — #else
485               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
486               Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
486               Фрагмент с неоднозначным синтаксисом — i++)
487               Записывает в r_.i8[i] значение a_.i8[idx_.i8[i] & 0x1F]
491       Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104060"></a>

## simde_mm256_mask_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 501 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_permutexvar_epi8(simde__m256i src,simde__mmask32 k,simde__m256i idx,simde__m256i a)
```

AST · строки 501–507

```
502 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
503   Возвращает _mm256_mask_permutexvar_epi8(src, k, idx, a)
504   Ветка препроцессора — #else
505     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_permutexvar_epi8(idx, a))
```

<a id="sym-2104061"></a>

## simde_mm256_maskz_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 515 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_permutexvar_epi8(simde__mmask32 k,simde__m256i idx,simde__m256i a)
```

AST · строки 515–521

```
516 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
517   Возвращает _mm256_maskz_permutexvar_epi8(k, idx, a)
518   Ветка препроцессора — #else
519     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_permutexvar_epi8(idx, a))
```

<a id="sym-2104062"></a>

## simde_mm256_permutexvar_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 529 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_permutexvar_pd(simde__m256i idx,simde__m256d a)
```

AST · строки 529–535

```
530 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
531   Возвращает _mm256_permutexvar_pd(idx, a)
532   Ветка препроцессора — #else
533     Возвращает simde_mm256_castsi256_pd(simde_mm256_permutexvar_epi64(idx, simde_mm256_castpd_si256(a)))
```

<a id="sym-2104063"></a>

## simde_mm256_mask_permutexvar_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 543 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_permutexvar_pd(simde__m256d src,simde__mmask8 k,simde__m256i idx,simde__m256d a)
```

AST · строки 543–549

```
544 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
545   Возвращает _mm256_mask_permutexvar_pd(src, k, idx, a)
546   Ветка препроцессора — #else
547     Возвращает simde_mm256_mask_mov_pd(src, k, simde_mm256_permutexvar_pd(idx, a))
```

<a id="sym-2104064"></a>

## simde_mm256_maskz_permutexvar_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 557 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_permutexvar_pd(simde__mmask8 k,simde__m256i idx,simde__m256d a)
```

AST · строки 557–563

```
558 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
559   Возвращает _mm256_maskz_permutexvar_pd(k, idx, a)
560   Ветка препроцессора — #else
561     Возвращает simde_mm256_maskz_mov_pd(k, simde_mm256_permutexvar_pd(idx, a))
```

<a id="sym-2104065"></a>

## simde_mm256_permutexvar_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 571 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_permutexvar_ps(simde__m256i idx,simde__m256 a)
```

AST · строки 571–579

```
572 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
573   Возвращает _mm256_permutexvar_ps(idx, a)
574   Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
575     Возвращает simde_mm256_permutevar8x32_ps(a, idx)
576     Ветка препроцессора — #else
577       Возвращает simde_mm256_castsi256_ps(simde_mm256_permutexvar_epi32(idx, simde_mm256_castps_si256(a)))
```

<a id="sym-2104066"></a>

## simde_mm256_mask_permutexvar_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 587 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_permutexvar_ps(simde__m256 src,simde__mmask8 k,simde__m256i idx,simde__m256 a)
```

AST · строки 587–593

```
588 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
589   Возвращает _mm256_mask_permutexvar_ps(src, k, idx, a)
590   Ветка препроцессора — #else
591     Возвращает simde_mm256_mask_mov_ps(src, k, simde_mm256_permutexvar_ps(idx, a))
```

<a id="sym-2104067"></a>

## simde_mm256_maskz_permutexvar_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 601 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_permutexvar_ps(simde__mmask8 k,simde__m256i idx,simde__m256 a)
```

AST · строки 601–607

```
602 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
603   Возвращает _mm256_maskz_permutexvar_ps(k, idx, a)
604   Ветка препроцессора — #else
605     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_permutexvar_ps(idx, a))
```

<a id="sym-2104068"></a>

## simde_mm512_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 615 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutexvar_epi16(simde__m512i idx,simde__m512i a)
```

AST с фрагментами · строки 615–721

```
616 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
617   Возвращает _mm512_permutexvar_epi16(idx, a)
618   Ветка препроцессора — #else
619     Объявляет — simde__m512i_private idx_ = simde__m512i_to_private(idx), a_ = simde__m512i_to_private(a), r_;
624     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
625       Объявляет — simde__m256i t0, t1, index, select, a01, a23;
626       Объявляет — simde__m256i mask = simde_mm256_set1_epi16(0x001F);
627       Объявляет — simde__m256i shift = simde_mm256_set1_epi16(0x0202);
628       Объявляет — simde__m256i byte_index = simde_mm256_set1_epi16(0x0100);
629       Объявляет — simde__m256i a0 = simde_mm256_broadcastsi128_si256(a_.m128i[0]);
630       Объявляет — simde__m256i a1 = simde_mm256_broadcastsi128_si256(a_.m128i[1]);
631       Объявляет — simde__m256i a2 = simde_mm256_broadcastsi128_si256(a_.m128i[2]);
632       Объявляет — simde__m256i a3 = simde_mm256_broadcastsi128_si256(a_.m128i[3]);
634       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
635       Операция — i < (sizeof(r_.m256i_private) / sizeof(r_.m256i_private[0]))
635       Фрагмент с неоднозначным синтаксисом — i++)
636       Записывает в index значение idx_.m256i[i]
637       Записывает в index значение simde_mm256_and_si256(index, mask)
638       Записывает в index значение simde_mm256_mullo_epi16(index, shift)
639       Записывает в index значение simde_mm256_add_epi16(index, byte_index)
640       Записывает в t0 значение simde_mm256_shuffle_epi8(a0, index)
641       Записывает в t1 значение simde_mm256_shuffle_epi8(a1, index)
642       Записывает в select значение simde_mm256_slli_epi64(index, 3)
643       Записывает в a01 значение simde_mm256_blendv_epi8(t0, t1, select)
644       Записывает в t0 значение simde_mm256_shuffle_epi8(a2, index)
645       Записывает в t1 значение simde_mm256_shuffle_epi8(a3, index)
646       Записывает в a23 значение simde_mm256_blendv_epi8(t0, t1, select)
647       Записывает в select значение simde_mm256_slli_epi64(index, 2)
648       Записывает в r_.m256i[i] значение simde_mm256_blendv_epi8(a01, a23, select)
650       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
651         Объявляет — uint8x16x4_t table = { { a_.m128i_private[0].neon_u8, a_.m128i_private[1].neon_u8, a_.m128i_private[2].neon_u8, a_.m128i_private[3].neon_u8 } };
655         Объявляет — uint16x8_t mask16 = vdupq_n_u16(0x001F);
656         Объявляет — uint16x8_t byte_index16 = vdupq_n_u16(0x0100);
658         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
659         Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
659         Фрагмент с неоднозначным синтаксисом — i++)
660         Объявляет — uint16x8_t index16 = vandq_u16(idx_.m128i_private[i].neon_u16, mask16);
661         Записывает в index16 значение vmulq_n_u16(index16, 0x0202)
662         Записывает в index16 значение vaddq_u16(index16, byte_index16)
663         Записывает в r_.m128i_private[i].neon_u8 значение vqtbl4q_u8(table, vreinterpretq_u8_u16(index16))
665         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
666           Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
666           Операция — index16, mask16, shift16, byte_index16
667           Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
667           Операция — index, test, r01, r23
668           Записывает в mask16 значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x001F))
669           Записывает в shift16 значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0202))
670           Записывает в byte_index16 значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0100))
671           Записывает в test значение vec_splats(HEDLEY_STATIC_CAST(unsigned char, 0x20))
673           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
674           Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
674           Фрагмент с неоднозначным синтаксисом — i++)
675           Записывает в index16 значение vec_and(idx_.m128i_private[i].altivec_u16, mask16)
676           Записывает в index16 значение vec_mladd(index16, shift16, byte_index16)
677           Записывает в index значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), index16)
678           Записывает в r01 значение vec_perm(a_.m128i_private[0].altivec_u8, a_.m128i_private[1].altivec_u8, index)
679           Записывает в r23 значение vec_perm(a_.m128i_private[2].altivec_u8, a_.m128i_private[3].altivec_u8, index)
680           Записывает в r_.m128i_private[i].altivec_u8 значение vec_sel(r01, r23, vec_cmpeq(vec_and(index, test), test))
682           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
683             Объявляет — v128_t index, r, t;
684             Объявляет — const v128_t mask = wasm_i16x8_splat(0x001F);
685             Объявляет — const v128_t shift = wasm_i16x8_splat(0x0202);
686             Объявляет — const v128_t byte_index = wasm_i16x8_splat(0x0100);
687             Объявляет — const v128_t sixteen = wasm_i8x16_splat(16);
688             Объявляет — const v128_t a0 = a_.m128i_private[0].wasm_v128;
689             Объявляет — const v128_t a1 = a_.m128i_private[1].wasm_v128;
690             Объявляет — const v128_t a2 = a_.m128i_private[2].wasm_v128;
691             Объявляет — const v128_t a3 = a_.m128i_private[3].wasm_v128;
693             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
694             Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
694             Фрагмент с неоднозначным синтаксисом — i++)
695             Записывает в index значение wasm_v128_and(idx_.m128i_private[i].wasm_v128, mask)
696             Записывает в index значение wasm_i16x8_mul(index, shift)
697             Записывает в index значение wasm_i16x8_add(index, byte_index)
698             Записывает в r значение wasm_i8x16_swizzle(a0, index)
700             Записывает в index значение wasm_i8x16_sub(index, sixteen)
701             Записывает в t значение wasm_i8x16_swizzle(a1, index)
702             Записывает в r значение wasm_v128_or(r, t)
704             Записывает в index значение wasm_i8x16_sub(index, sixteen)
705             Записывает в t значение wasm_i8x16_swizzle(a2, index)
706             Записывает в r значение wasm_v128_or(r, t)
708             Записывает в index значение wasm_i8x16_sub(index, sixteen)
709             Записывает в t значение wasm_i8x16_swizzle(a3, index)
710             Записывает в r_.m128i_private[i].wasm_v128 значение wasm_v128_or(r, t)
712             Ветка препроцессора — #else
713               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
714               Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
714               Фрагмент с неоднозначным синтаксисом — i++)
715               Записывает в r_.i16[i] значение a_.i16[idx_.i16[i] & 0x1F]
719     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104069"></a>

## simde_mm512_mask_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 729 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutexvar_epi16(simde__m512i src,simde__mmask32 k,simde__m512i idx,simde__m512i a)
```

AST · строки 729–735

```
730 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
731   Возвращает _mm512_mask_permutexvar_epi16(src, k, idx, a)
732   Ветка препроцессора — #else
733     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_permutexvar_epi16(idx, a))
```

<a id="sym-2104070"></a>

## simde_mm512_maskz_permutexvar_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 743 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutexvar_epi16(simde__mmask32 k,simde__m512i idx,simde__m512i a)
```

AST · строки 743–749

```
744 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
745   Возвращает _mm512_maskz_permutexvar_epi16(k, idx, a)
746   Ветка препроцессора — #else
747     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_permutexvar_epi16(idx, a))
```

<a id="sym-2104071"></a>

## simde_mm512_permutexvar_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 757 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutexvar_epi32(simde__m512i idx,simde__m512i a)
```

AST с фрагментами · строки 757–863

```
758 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
759   Возвращает _mm512_permutexvar_epi32(idx, a)
760   Ветка препроцессора — #else
761     Объявляет — simde__m512i_private idx_ = simde__m512i_to_private(idx), a_ = simde__m512i_to_private(a), r_;
766     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
767       Объявляет — simde__m256i index, r0, r1, select;
768       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
769       Операция — i < (sizeof(r_.m256i_private) / sizeof(r_.m256i_private[0]))
769       Фрагмент с неоднозначным синтаксисом — i++)
770       Записывает в index значение idx_.m256i[i]
771       Записывает в r0 значение simde_mm256_permutevar8x32_epi32(a_.m256i[0], index)
772       Записывает в r1 значение simde_mm256_permutevar8x32_epi32(a_.m256i[1], index)
773       Записывает в select значение simde_mm256_slli_epi32(index, 28)
774       Записывает в r_.m256i[i] значение simde_mm256_castps_si256(simde_mm256_blendv_ps(simde_mm256_castsi256_ps(r0), simde_mm256_castsi256_ps(r1), simde_mm256_castsi256_ps(select)))
778       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
779         Объявляет — uint8x16x4_t table = { { a_.m128i_private[0].neon_u8, a_.m128i_private[1].neon_u8, a_.m128i_private[2].neon_u8, a_.m128i_private[3].neon_u8 } };
783         Объявляет — uint32x4_t mask32 = vdupq_n_u32(0x0000000F);
784         Объявляет — uint32x4_t byte_index32 = vdupq_n_u32(0x03020100);
786         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
787         Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
787         Фрагмент с неоднозначным синтаксисом — i++)
788         Объявляет — uint32x4_t index32 = vandq_u32(idx_.m128i_private[i].neon_u32, mask32);
789         Записывает в index32 значение vmulq_n_u32(index32, 0x04040404)
790         Записывает в index32 значение vaddq_u32(index32, byte_index32)
791         Записывает в r_.m128i_private[i].neon_u8 значение vqtbl4q_u8(table, vreinterpretq_u8_u32(index32))
793         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
794           Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
794           Операция — index32, mask32, byte_index32, temp32, sixteen
795           Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
795           Операция — zero, shift
796           Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
796           Операция — index, test, r01, r23
797           Записывает в mask32 значение vec_splats(HEDLEY_STATIC_CAST(unsigned int, 0x0000000F))
798           Записывает в byte_index32 значение vec_splats(HEDLEY_STATIC_CAST(unsigned int, 0x03020100))
799           Записывает в zero значение vec_splat_u16(0)
800           Записывает в shift значение vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x0404))
801           Записывает в sixteen значение vec_splats(HEDLEY_STATIC_CAST(unsigned int, 16))
802           Записывает в test значение vec_splats(HEDLEY_STATIC_CAST(unsigned char, 0x20))
804           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
805           Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
805           Фрагмент с неоднозначным синтаксисом — i++)
806           Записывает в index32 значение vec_and(idx_.m128i_private[i].altivec_u32, mask32)
809           Записывает в temp32 значение vec_sl(index32, sixteen)
810           Записывает в index32 значение vec_add(index32, temp32)
811           Записывает в index32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_mladd(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), index32), shift, zero))
816           Записывает в index32 значение vec_add(index32, byte_index32)
817           Записывает в index значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), index32)
818           Записывает в r01 значение vec_perm(a_.m128i_private[0].altivec_u8, a_.m128i_private[1].altivec_u8, index)
819           Записывает в r23 значение vec_perm(a_.m128i_private[2].altivec_u8, a_.m128i_private[3].altivec_u8, index)
820           Записывает в r_.m128i_private[i].altivec_u8 значение vec_sel(r01, r23, vec_cmpeq(vec_and(index, test), test))
822           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
823             Объявляет — v128_t index, r, t;
824             Объявляет — const v128_t mask = wasm_i32x4_splat(0x0000000F);
825             Объявляет — const v128_t shift = wasm_i32x4_splat(0x04040404);
826             Объявляет — const v128_t byte_index = wasm_i32x4_splat(0x03020100);
827             Объявляет — const v128_t sixteen = wasm_i8x16_splat(16);
828             Объявляет — const v128_t a0 = a_.m128i_private[0].wasm_v128;
829             Объявляет — const v128_t a1 = a_.m128i_private[1].wasm_v128;
830             Объявляет — const v128_t a2 = a_.m128i_private[2].wasm_v128;
831             Объявляет — const v128_t a3 = a_.m128i_private[3].wasm_v128;
833             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
834             Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
834             Фрагмент с неоднозначным синтаксисом — i++)
835             Записывает в index значение wasm_v128_and(idx_.m128i_private[i].wasm_v128, mask)
836             Записывает в index значение wasm_i32x4_mul(index, shift)
837             Записывает в index значение wasm_i32x4_add(index, byte_index)
838             Записывает в r значение wasm_i8x16_swizzle(a0, index)
840             Записывает в index значение wasm_i8x16_sub(index, sixteen)
841             Записывает в t значение wasm_i8x16_swizzle(a1, index)
842             Записывает в r значение wasm_v128_or(r, t)
844             Записывает в index значение wasm_i8x16_sub(index, sixteen)
845             Записывает в t значение wasm_i8x16_swizzle(a2, index)
846             Записывает в r значение wasm_v128_or(r, t)
848             Записывает в index значение wasm_i8x16_sub(index, sixteen)
849             Записывает в t значение wasm_i8x16_swizzle(a3, index)
850             Записывает в r_.m128i_private[i].wasm_v128 значение wasm_v128_or(r, t)
852             Ветка препроцессора — #else
853               Ветка препроцессора — #if !defined(__INTEL_COMPILER)
854                 Операция — SIMDE_VECTORIZE
856               Цикл — for (size_t i = 0 ; i < (sizeof(r_.i32) / sizeof(r_.i32[0])) ; i++)
857                 Записывает в r_.i32[i] значение a_.i32[idx_.i32[i] & 0x0F]
861     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104072"></a>

## simde_mm512_mask_permutexvar_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 871 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutexvar_epi32(simde__m512i src,simde__mmask16 k,simde__m512i idx,simde__m512i a)
```

AST · строки 871–877

```
872 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
873   Возвращает _mm512_mask_permutexvar_epi32(src, k, idx, a)
874   Ветка препроцессора — #else
875     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_permutexvar_epi32(idx, a))
```

<a id="sym-2104073"></a>

## simde_mm512_maskz_permutexvar_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 885 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutexvar_epi32(simde__mmask16 k,simde__m512i idx,simde__m512i a)
```

AST · строки 885–891

```
886 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
887   Возвращает _mm512_maskz_permutexvar_epi32(k, idx, a)
888   Ветка препроцессора — #else
889     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_permutexvar_epi32(idx, a))
```

<a id="sym-2104074"></a>

## simde_mm512_permutexvar_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 899 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutexvar_epi64(simde__m512i idx,simde__m512i a)
```

AST с фрагментами · строки 899–917

```
900 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
901   Возвращает _mm512_permutexvar_epi64(idx, a)
902   Ветка препроцессора — #else
903     Объявляет — simde__m512i_private idx_ = simde__m512i_to_private(idx), a_ = simde__m512i_to_private(a), r_;
908     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
909       Операция — SIMDE_VECTORIZE
911     Цикл — for (size_t i = 0 ; i < (sizeof(r_.i64) / sizeof(r_.i64[0])) ; i++)
912       Записывает в r_.i64[i] значение a_.i64[idx_.i64[i] & 7]
915     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104075"></a>

## simde_mm512_mask_permutexvar_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 925 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutexvar_epi64(simde__m512i src,simde__mmask8 k,simde__m512i idx,simde__m512i a)
```

AST · строки 925–931

```
926 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
927   Возвращает _mm512_mask_permutexvar_epi64(src, k, idx, a)
928   Ветка препроцессора — #else
929     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_permutexvar_epi64(idx, a))
```

<a id="sym-2104076"></a>

## simde_mm512_maskz_permutexvar_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 939 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutexvar_epi64(simde__mmask8 k,simde__m512i idx,simde__m512i a)
```

AST · строки 939–945

```
940 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
941   Возвращает _mm512_maskz_permutexvar_epi64(k, idx, a)
942   Ветка препроцессора — #else
943     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_permutexvar_epi64(idx, a))
```

<a id="sym-2104077"></a>

## simde_mm512_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 953 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_permutexvar_epi8(simde__m512i idx,simde__m512i a)
```

AST с фрагментами · строки 953–1059

```
954 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
955   Возвращает _mm512_permutexvar_epi8(idx, a)
956   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
957     Объявляет — simde__m512i hilo, hi, lo, hi2, lo2, idx2;
958     Объявляет — simde__m512i ones = simde_mm512_set1_epi8(1);
959     Объявляет — simde__m512i low_bytes = simde_mm512_set1_epi16(0x00FF);
961     Записывает в idx2 значение simde_mm512_srli_epi16(idx, 1)
962     Записывает в hilo значение simde_mm512_permutexvar_epi16(idx2, a)
963     Объявляет — simde__mmask64 mask = simde_mm512_test_epi8_mask(idx, ones);
964     Записывает в lo значение simde_mm512_and_si512(hilo, low_bytes)
965     Записывает в hi значение simde_mm512_srli_epi16(hilo, 8)
967     Записывает в idx2 значение simde_mm512_srli_epi16(idx, 9)
968     Записывает в hilo значение simde_mm512_permutexvar_epi16(idx2, a)
969     Записывает в lo2 значение simde_mm512_slli_epi16(hilo, 8)
970     Записывает в hi2 значение simde_mm512_andnot_si512(low_bytes, hilo)
972     Записывает в lo значение simde_mm512_or_si512(lo, lo2)
973     Записывает в hi значение simde_mm512_or_si512(hi, hi2)
975     Возвращает simde_mm512_mask_blend_epi8(mask, lo, hi)
976     Ветка препроцессора — #else
977       Объявляет — simde__m512i_private idx_ = simde__m512i_to_private(idx), a_ = simde__m512i_to_private(a), r_;
982       Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
983         Объявляет — simde__m256i t0, t1, index, select, a01, a23;
984         Объявляет — simde__m256i mask = simde_mm256_set1_epi8(0x3F);
985         Объявляет — simde__m256i a0 = simde_mm256_broadcastsi128_si256(a_.m128i[0]);
986         Объявляет — simde__m256i a1 = simde_mm256_broadcastsi128_si256(a_.m128i[1]);
987         Объявляет — simde__m256i a2 = simde_mm256_broadcastsi128_si256(a_.m128i[2]);
988         Объявляет — simde__m256i a3 = simde_mm256_broadcastsi128_si256(a_.m128i[3]);
990         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
991         Операция — i < (sizeof(r_.m256i_private) / sizeof(r_.m256i_private[0]))
991         Фрагмент с неоднозначным синтаксисом — i++)
992         Записывает в index значение idx_.m256i[i]
993         Записывает в index значение simde_mm256_and_si256(index, mask)
994         Записывает в select значение simde_mm256_slli_epi64(index, 3)
995         Записывает в t0 значение simde_mm256_shuffle_epi8(a0, index)
996         Записывает в t1 значение simde_mm256_shuffle_epi8(a1, index)
997         Записывает в a01 значение simde_mm256_blendv_epi8(t0, t1, select)
998         Записывает в t0 значение simde_mm256_shuffle_epi8(a2, index)
999         Записывает в t1 значение simde_mm256_shuffle_epi8(a3, index)
1000         Записывает в a23 значение simde_mm256_blendv_epi8(t0, t1, select)
1001         Записывает в select значение simde_mm256_slli_epi64(index, 2)
1002         Записывает в r_.m256i[i] значение simde_mm256_blendv_epi8(a01, a23, select)
1004         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1005           Объявляет — uint8x16x4_t table = { { a_.m128i_private[0].neon_u8, a_.m128i_private[1].neon_u8, a_.m128i_private[2].neon_u8, a_.m128i_private[3].neon_u8 } };
1009           Объявляет — uint8x16_t mask = vdupq_n_u8(0x3F);
1011           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1012           Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
1012           Фрагмент с неоднозначным синтаксисом — i++)
1013           Записывает в r_.m128i_private[i].neon_u8 значение vqtbl4q_u8(table, vandq_u8(idx_.m128i_private[i].neon_u8, mask))
1015           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
1016             Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
1016             Операция — test, r01, r23
1017             Записывает в test значение vec_splats(HEDLEY_STATIC_CAST(unsigned char, 0x20))
1018             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1019             Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
1019             Фрагмент с неоднозначным синтаксисом — i++)
1020             Записывает в r01 значение vec_perm(a_.m128i_private[0].altivec_u8, a_.m128i_private[1].altivec_u8, idx_.m128i_private[i].altivec_u8)
1021             Записывает в r23 значение vec_perm(a_.m128i_private[2].altivec_u8, a_.m128i_private[3].altivec_u8, idx_.m128i_private[i].altivec_u8)
1022             Записывает в r_.m128i_private[i].altivec_u8 значение vec_sel(r01, r23, vec_cmpeq(vec_and(idx_.m128i_private[i].altivec_u8, test), test))
1024             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1025               Объявляет — v128_t index, r, t;
1026               Объявляет — const v128_t mask = wasm_i8x16_splat(0x3F);
1027               Объявляет — const v128_t sixteen = wasm_i8x16_splat(16);
1028               Объявляет — const v128_t a0 = a_.m128i_private[0].wasm_v128;
1029               Объявляет — const v128_t a1 = a_.m128i_private[1].wasm_v128;
1030               Объявляет — const v128_t a2 = a_.m128i_private[2].wasm_v128;
1031               Объявляет — const v128_t a3 = a_.m128i_private[3].wasm_v128;
1033               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1034               Операция — i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0]))
1034               Фрагмент с неоднозначным синтаксисом — i++)
1035               Записывает в index значение wasm_v128_and(idx_.m128i_private[i].wasm_v128, mask)
1036               Записывает в r значение wasm_i8x16_swizzle(a0, index)
1038               Записывает в index значение wasm_i8x16_sub(index, sixteen)
1039               Записывает в t значение wasm_i8x16_swizzle(a1, index)
1040               Записывает в r значение wasm_v128_or(r, t)
1042               Записывает в index значение wasm_i8x16_sub(index, sixteen)
1043               Записывает в t значение wasm_i8x16_swizzle(a2, index)
1044               Записывает в r значение wasm_v128_or(r, t)
1046               Записывает в index значение wasm_i8x16_sub(index, sixteen)
1047               Записывает в t значение wasm_i8x16_swizzle(a3, index)
1048               Записывает в r_.m128i_private[i].wasm_v128 значение wasm_v128_or(r, t)
1050               Ветка препроцессора — #else
1051                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1052                 Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
1052                 Фрагмент с неоднозначным синтаксисом — i++)
1053                 Записывает в r_.i8[i] значение a_.i8[idx_.i8[i] & 0x3F]
1057       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104078"></a>

## simde_mm512_mask_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1067 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_permutexvar_epi8(simde__m512i src,simde__mmask64 k,simde__m512i idx,simde__m512i a)
```

AST · строки 1067–1073

```
1068 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
1069   Возвращает _mm512_mask_permutexvar_epi8(src, k, idx, a)
1070   Ветка препроцессора — #else
1071     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_permutexvar_epi8(idx, a))
```

<a id="sym-2104079"></a>

## simde_mm512_maskz_permutexvar_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1081 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_permutexvar_epi8(simde__mmask64 k,simde__m512i idx,simde__m512i a)
```

AST · строки 1081–1087

```
1082 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI_NATIVE)
1083   Возвращает _mm512_maskz_permutexvar_epi8(k, idx, a)
1084   Ветка препроцессора — #else
1085     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_permutexvar_epi8(idx, a))
```

<a id="sym-2104080"></a>

## simde_mm512_permutexvar_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1095 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_permutexvar_pd(simde__m512i idx,simde__m512d a)
```

AST · строки 1095–1101

```
1096 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1097   Возвращает _mm512_permutexvar_pd(idx, a)
1098   Ветка препроцессора — #else
1099     Возвращает simde_mm512_castsi512_pd(simde_mm512_permutexvar_epi64(idx, simde_mm512_castpd_si512(a)))
```

<a id="sym-2104081"></a>

## simde_mm512_mask_permutexvar_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_permutexvar_pd(simde__m512d src,simde__mmask8 k,simde__m512i idx,simde__m512d a)
```

AST · строки 1109–1115

```
1110 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1111   Возвращает _mm512_mask_permutexvar_pd(src, k, idx, a)
1112   Ветка препроцессора — #else
1113     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_permutexvar_pd(idx, a))
```

<a id="sym-2104082"></a>

## simde_mm512_maskz_permutexvar_pd

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_permutexvar_pd(simde__mmask8 k,simde__m512i idx,simde__m512d a)
```

AST · строки 1123–1129

```
1124 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1125   Возвращает _mm512_maskz_permutexvar_pd(k, idx, a)
1126   Ветка препроцессора — #else
1127     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_permutexvar_pd(idx, a))
```

<a id="sym-2104083"></a>

## simde_mm512_permutexvar_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_permutexvar_ps(simde__m512i idx,simde__m512 a)
```

AST · строки 1137–1143

```
1138 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1139   Возвращает _mm512_permutexvar_ps(idx, a)
1140   Ветка препроцессора — #else
1141     Возвращает simde_mm512_castsi512_ps(simde_mm512_permutexvar_epi32(idx, simde_mm512_castps_si512(a)))
```

<a id="sym-2104084"></a>

## simde_mm512_permutexvar_ph

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_permutexvar_ph(simde__m512i idx,simde__m512h a)
```

AST · строки 1151–1157

```
1152 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
1153   Возвращает _mm512_permutexvar_ph(idx, a)
1154   Ветка препроцессора — #else
1155     Возвращает simde_mm512_castsi512_ph(simde_mm512_permutexvar_epi16(idx, simde_mm512_castph_si512(a)))
```

<a id="sym-2104085"></a>

## simde_mm512_mask_permutexvar_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_permutexvar_ps(simde__m512 src,simde__mmask16 k,simde__m512i idx,simde__m512 a)
```

AST · строки 1165–1171

```
1166 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1167   Возвращает _mm512_mask_permutexvar_ps(src, k, idx, a)
1168   Ветка препроцессора — #else
1169     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_permutexvar_ps(idx, a))
```

<a id="sym-2104086"></a>

## simde_mm512_maskz_permutexvar_ps

Source/ThirdParty/simde/include/simde/x86/avx512/permutexvar.h, строка 1179 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_permutexvar_ps(simde__mmask16 k,simde__m512i idx,simde__m512 a)
```

AST · строки 1179–1185

```
1180 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
1181   Возвращает _mm512_maskz_permutexvar_ps(k, idx, a)
1182   Ветка препроцессора — #else
1183     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_permutexvar_ps(idx, a))
```

<a id="sym-2104087"></a>

## simde_mm_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 13 · function

```
simde_mm_popcnt_epi8(simde__m128i a)
```

AST с фрагментами · строки 13–98

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
15   Возвращает _mm_popcnt_epi8(a)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
21     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
22       Записывает в r_.neon_i8 значение vcntq_s8(a_.neon_i8)
23       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
24         Записывает в r_.wasm_v128 значение wasm_i8x16_popcnt(a_.wasm_v128)
25         Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
26           Объявляет — const __m128i low_nibble_set = _mm_set1_epi8(0x0f);
27           Объявляет — const __m128i high_nibble_of_input = _mm_andnot_si128(low_nibble_set, a_.n);
28           Объявляет — const __m128i low_nibble_of_input = _mm_and_si128(low_nibble_set, a_.n);
29           Объявляет — const __m128i lut = _mm_set_epi8(4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0);
31           Записывает в r_.n значение _mm_add_epi8( _mm_shuffle_epi8( lut, low_nibble_of_input ), _mm_shuffle_epi8( lut, _mm_srli_epi16( high_nibble_of_input, 4 ) ) )
45           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
47             Записывает в r_.n значение _mm_sub_epi8( a_.n, _mm_and_si128( _mm_srli_epi16(a_.n, 1), _mm_set1_epi8(0x55) ) )
57             Записывает в r_.n значение _mm_add_epi8( _mm_and_si128( r_.n, _mm_set1_epi8(0x33) ), _mm_and_si128( _mm_srli_epi16(r_.n, 2), _mm_set1_epi8(0x33) ) )
70             Записывает в r_.n значение _mm_and_si128( _mm_add_epi8( r_.n, _mm_srli_epi16(r_.n, 4) ), _mm_set1_epi8(0x0f) )
78             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
79               Записывает в r_.altivec_i8 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_popcnt(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), a_.altivec_i8)))
80               Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
81                 Обновляет a_.u8 операцией -= с ((a_.u8 >> 1) & 0x55)
82                 Записывает в a_.u8 значение ((a_.u8 & 0x33) + ((a_.u8 >> 2) & 0x33))
83                 Записывает в a_.u8 значение (a_.u8 + (a_.u8 >> 4)) & 15
84                 Записывает в r_.u8 значение a_.u8 >> ((sizeof(uint8_t) - 1) * CHAR_BIT)
85                 Ветка препроцессора — #else
86                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
87                   Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
87                   Фрагмент с неоднозначным синтаксисом — i++)
88                   Объявляет — uint8_t v = HEDLEY_STATIC_CAST(uint8_t, a_.u8[i]);
89                   Обновляет v операцией -= с ((v >> 1) & 0x55)
90                   Записывает в v значение (v & 0x33) + ((v >> 2) & 0x33)
91                   Записывает в v значение (v + (v >> 4)) & 0xf
92                   Записывает в r_.u8[i] значение v >> (sizeof(uint8_t) - 1) * CHAR_BIT
96     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104088"></a>

## simde_mm_mask_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_popcnt_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a)
```

AST · строки 106–112

```
107 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
108   Возвращает _mm_mask_popcnt_epi8(src, k, a)
109   Ветка препроцессора — #else
110     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_popcnt_epi8(a))
```

<a id="sym-2104089"></a>

## simde_mm_maskz_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_popcnt_epi8(simde__mmask16 k,simde__m128i a)
```

AST · строки 120–126

```
121 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
122   Возвращает _mm_maskz_popcnt_epi8(k, a)
123   Ветка препроцессора — #else
124     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_popcnt_epi8(a))
```

<a id="sym-2104090"></a>

## simde_mm_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 134 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_popcnt_epi16(simde__m128i a)
```

AST с фрагментами · строки 134–224

```
135 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
136   Возвращает _mm_popcnt_epi16(a)
137   Ветка препроцессора — #else
138     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
142     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
143       Записывает в r_.neon_i16 значение vpaddlq_s8(vcntq_s8(a_.neon_i8))
144       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
145         Записывает в r_.wasm_v128 значение wasm_i16x8_extadd_pairwise_i8x16(wasm_i8x16_popcnt(a_.wasm_v128))
146         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
147           Записывает в r_.altivec_u16 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_popcnt(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), a_.altivec_u16)))
148           Ветка препроцессора — #elif defined(SIMDE_X86_XOP_NATIVE)
149             Объявляет — const __m128i low_nibble_set = _mm_set1_epi8(0x0f);
150             Объявляет — const __m128i high_nibble_of_input = _mm_andnot_si128(low_nibble_set, a_.n);
151             Объявляет — const __m128i low_nibble_of_input = _mm_and_si128(low_nibble_set, a_.n);
152             Объявляет — const __m128i lut = _mm_set_epi8(4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0);
154             Записывает в r_.n значение _mm_haddw_epi8( _mm_add_epi8( _mm_shuffle_epi8( lut, low_nibble_of_input ), _mm_shuffle_epi8( lut, _mm_srli_epi16(high_nibble_of_input, 4) ) ) )
167             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
168               Записывает в r_.n значение _mm_sub_epi16( a_.n, _mm_and_si128( _mm_srli_epi16(a_.n, 1), _mm_set1_epi16(0x5555) ) )
177               Записывает в r_.n значение _mm_add_epi16( _mm_and_si128( r_.n, _mm_set1_epi16(0x3333) ), _mm_and_si128( _mm_srli_epi16(r_.n, 2), _mm_set1_epi16(0x3333) ) )
189               Записывает в r_.n значение _mm_and_si128( _mm_add_epi16( r_.n, _mm_srli_epi16(r_.n, 4) ), _mm_set1_epi16(0x0f0f) )
198               Записывает в r_.n значение _mm_srli_epi16( _mm_mullo_epi16( r_.n, _mm_set1_epi16(0x0101) ), (sizeof(uint16_t) - 1) * CHAR_BIT )
206               Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
207                 Обновляет a_.u16 операцией -= с ((a_.u16 >> 1) & UINT16_C(0x5555))
208                 Записывает в a_.u16 значение ((a_.u16 & UINT16_C(0x3333)) + ((a_.u16 >> 2) & UINT16_C(0x3333)))
209                 Записывает в a_.u16 значение (a_.u16 + (a_.u16 >> 4)) & UINT16_C(0x0f0f)
210                 Записывает в r_.u16 значение (a_.u16 * UINT16_C(0x0101)) >> ((sizeof(uint16_t) - 1) * CHAR_BIT)
211                 Ветка препроцессора — #else
212                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
213                   Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
213                   Фрагмент с неоднозначным синтаксисом — i++)
214                   Объявляет — uint16_t v = HEDLEY_STATIC_CAST(uint16_t, a_.u16[i]);
215                   Обновляет v операцией -= с ((v >> 1) & UINT16_C(0x5555))
216                   Записывает в v значение ((v & UINT16_C(0x3333)) + ((v >> 2) & UINT16_C(0x3333)))
217                   Записывает в v значение (v + (v >> 4)) & UINT16_C(0x0f0f)
218                   Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, (v * UINT16_C(0x0101))) >> ((sizeof(uint16_t) - 1) * CHAR_BIT)
222     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104091"></a>

## simde_mm_mask_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_popcnt_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 232–238

```
233 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
234   Возвращает _mm_mask_popcnt_epi16(src, k, a)
235   Ветка препроцессора — #else
236     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_popcnt_epi16(a))
```

<a id="sym-2104092"></a>

## simde_mm_maskz_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 246 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_popcnt_epi16(simde__mmask8 k,simde__m128i a)
```

AST · строки 246–252

```
247 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
248   Возвращает _mm_maskz_popcnt_epi16(k, a)
249   Ветка препроцессора — #else
250     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_popcnt_epi16(a))
```

<a id="sym-2104093"></a>

## simde_mm_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 260 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_popcnt_epi32(simde__m128i a)
```

AST с фрагментами · строки 260–348

```
261 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
262   Возвращает _mm_popcnt_epi32(a)
263   Ветка препроцессора — #else
264     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
268     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
269       Записывает в r_.neon_i32 значение vpaddlq_s16(vpaddlq_s8(vcntq_s8(a_.neon_i8)))
270       Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
271         Записывает в r_.altivec_u32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_popcnt(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), a_.altivec_u32)))
272         Ветка препроцессора — #elif defined(SIMDE_X86_XOP_NATIVE)
273           Объявляет — const __m128i low_nibble_set = _mm_set1_epi8(0x0f);
274           Объявляет — const __m128i high_nibble_of_input = _mm_andnot_si128(low_nibble_set, a_.n);
275           Объявляет — const __m128i low_nibble_of_input = _mm_and_si128(low_nibble_set, a_.n);
276           Объявляет — const __m128i lut = _mm_set_epi8(4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0);
278           Записывает в r_.n значение _mm_haddd_epi8( _mm_add_epi8( _mm_shuffle_epi8( lut, low_nibble_of_input ), _mm_shuffle_epi8( lut, _mm_srli_epi16(high_nibble_of_input, 4) ) ) )
291           Ветка препроцессора — #elif defined(SIMDE_X86_SSE4_1_NATIVE)
292             Записывает в r_.n значение _mm_sub_epi32( a_.n, _mm_and_si128( _mm_srli_epi32(a_.n, 1), _mm_set1_epi32(0x55555555) ) )
301             Записывает в r_.n значение _mm_add_epi32( _mm_and_si128( r_.n, _mm_set1_epi32(0x33333333) ), _mm_and_si128( _mm_srli_epi32(r_.n, 2), _mm_set1_epi32(0x33333333) ) )
313             Записывает в r_.n значение _mm_and_si128( _mm_add_epi32( r_.n, _mm_srli_epi32(r_.n, 4) ), _mm_set1_epi32(0x0f0f0f0f) )
322             Записывает в r_.n значение _mm_srli_epi32( _mm_mullo_epi32( r_.n, _mm_set1_epi32(0x01010101) ), (sizeof(uint32_t) - 1) * CHAR_BIT )
330             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
331               Обновляет a_.u32 операцией -= с ((a_.u32 >> 1) & UINT32_C(0x55555555))
332               Записывает в a_.u32 значение ((a_.u32 & UINT32_C(0x33333333)) + ((a_.u32 >> 2) & UINT32_C(0x33333333)))
333               Записывает в a_.u32 значение (a_.u32 + (a_.u32 >> 4)) & UINT32_C(0x0f0f0f0f)
334               Записывает в r_.u32 значение (a_.u32 * UINT32_C(0x01010101)) >> ((sizeof(uint32_t) - 1) * CHAR_BIT)
335               Ветка препроцессора — #else
336                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
337                 Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
337                 Фрагмент с неоднозначным синтаксисом — i++)
338                 Объявляет — uint32_t v = HEDLEY_STATIC_CAST(uint32_t, a_.u32[i]);
339                 Обновляет v операцией -= с ((v >> 1) & UINT32_C(0x55555555))
340                 Записывает в v значение ((v & UINT32_C(0x33333333)) + ((v >> 2) & UINT32_C(0x33333333)))
341                 Записывает в v значение (v + (v >> 4)) & UINT32_C(0x0f0f0f0f)
342                 Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, (v * UINT32_C(0x01010101))) >> ((sizeof(uint32_t) - 1) * CHAR_BIT)
346     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104094"></a>

## simde_mm_mask_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 356 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_popcnt_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 356–362

```
357 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
358   Возвращает _mm_mask_popcnt_epi32(src, k, a)
359   Ветка препроцессора — #else
360     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_popcnt_epi32(a))
```

<a id="sym-2104095"></a>

## simde_mm_maskz_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 370 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_popcnt_epi32(simde__mmask8 k,simde__m128i a)
```

AST · строки 370–376

```
371 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
372   Возвращает _mm_maskz_popcnt_epi32(k, a)
373   Ветка препроцессора — #else
374     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_popcnt_epi32(a))
```

<a id="sym-2104096"></a>

## simde_mm_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 384 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_popcnt_epi64(simde__m128i a)
```

AST с фрагментами · строки 384–470

```
385 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
386   Возвращает _mm_popcnt_epi64(a)
387   Ветка препроцессора — #else
388     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
392     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
393       Записывает в r_.neon_i64 значение vpaddlq_s32(vpaddlq_s16(vpaddlq_s8(vcntq_s8(a_.neon_i8))))
394       Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
395         Записывает в r_.altivec_u64 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_popcnt(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), a_.altivec_u64)))
396         Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
397           Объявляет — const __m128i low_nibble_set = _mm_set1_epi8(0x0f);
398           Объявляет — const __m128i high_nibble_of_input = _mm_andnot_si128(low_nibble_set, a_.n);
399           Объявляет — const __m128i low_nibble_of_input = _mm_and_si128(low_nibble_set, a_.n);
400           Объявляет — const __m128i lut = _mm_set_epi8(4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0);
402           Записывает в r_.n значение _mm_sad_epu8( _mm_add_epi8( _mm_shuffle_epi8( lut, low_nibble_of_input ), _mm_shuffle_epi8( lut, _mm_srli_epi16(high_nibble_of_input, 4) ) ), _mm_setzero_si128() )
416           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
417             Записывает в r_.n значение _mm_sub_epi8( a_.n, _mm_and_si128( _mm_srli_epi16(a_.n, 1), _mm_set1_epi8(0x55) ) )
426             Записывает в r_.n значение _mm_add_epi8( _mm_and_si128( r_.n, _mm_set1_epi8(0x33) ), _mm_and_si128( _mm_srli_epi16(r_.n, 2), _mm_set1_epi8(0x33) ) )
438             Записывает в r_.n значение _mm_and_si128( _mm_add_epi8( r_.n, _mm_srli_epi16(r_.n, 4) ), _mm_set1_epi8(0x0f) )
447             Записывает в r_.n значение _mm_sad_epu8( r_.n, _mm_setzero_si128() )
452             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
453               Обновляет a_.u64 операцией -= с ((a_.u64 >> 1) & UINT64_C(0x5555555555555555))
454               Записывает в a_.u64 значение ((a_.u64 & UINT64_C(0x3333333333333333)) + ((a_.u64 >> 2) & UINT64_C(0x3333333333333333)))
455               Записывает в a_.u64 значение (a_.u64 + (a_.u64 >> 4)) & UINT64_C(0x0f0f0f0f0f0f0f0f)
456               Записывает в r_.u64 значение (a_.u64 * UINT64_C(0x0101010101010101)) >> ((sizeof(uint64_t) - 1) * CHAR_BIT)
457               Ветка препроцессора — #else
458                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
459                 Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
459                 Фрагмент с неоднозначным синтаксисом — i++)
460                 Объявляет — uint64_t v = HEDLEY_STATIC_CAST(uint64_t, a_.u64[i]);
461                 Обновляет v операцией -= с ((v >> 1) & UINT64_C(0x5555555555555555))
462                 Записывает в v значение ((v & UINT64_C(0x3333333333333333)) + ((v >> 2) & UINT64_C(0x3333333333333333)))
463                 Записывает в v значение (v + (v >> 4)) & UINT64_C(0x0f0f0f0f0f0f0f0f)
464                 Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, (v * UINT64_C(0x0101010101010101))) >> ((sizeof(uint64_t) - 1) * CHAR_BIT)
468     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104097"></a>

## simde_mm_mask_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 478 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_popcnt_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a)
```

AST · строки 478–484

```
479 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
480   Возвращает _mm_mask_popcnt_epi64(src, k, a)
481   Ветка препроцессора — #else
482     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_popcnt_epi64(a))
```

<a id="sym-2104098"></a>

## simde_mm_maskz_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 492 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_popcnt_epi64(simde__mmask8 k,simde__m128i a)
```

AST · строки 492–498

```
493 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
494   Возвращает _mm_maskz_popcnt_epi64(k, a)
495   Ветка препроцессора — #else
496     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_popcnt_epi64(a))
```

<a id="sym-2104099"></a>

## simde_mm256_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 506 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_popcnt_epi8(simde__m256i a)
```

AST с фрагментами · строки 506–560

```
507 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
508   Возвращает _mm256_popcnt_epi8(a)
509   Ветка препроцессора — #else
510     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
514     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
515       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
516         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi8(a_.m128i[i])
518       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
519         Объявляет — const __m256i low_nibble_set = _mm256_set1_epi8(0x0f);
520         Объявляет — const __m256i high_nibble_of_input = _mm256_andnot_si256(low_nibble_set, a_.n);
521         Объявляет — const __m256i low_nibble_of_input = _mm256_and_si256(low_nibble_set, a_.n);
522         Объявляет — const __m256i lut = _mm256_set_epi8( 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0 );
528         Записывает в r_.n значение _mm256_add_epi8( _mm256_shuffle_epi8( lut, low_nibble_of_input ), _mm256_shuffle_epi8( lut, _mm256_srli_epi16( high_nibble_of_input, 4 ) ) )
542         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
543           Обновляет a_.u8 операцией -= с ((a_.u8 >> 1) & 0x55)
544           Записывает в a_.u8 значение ((a_.u8 & 0x33) + ((a_.u8 >> 2) & 0x33))
545           Записывает в a_.u8 значение (a_.u8 + (a_.u8 >> 4)) & 15
546           Записывает в r_.u8 значение a_.u8 >> ((sizeof(uint8_t) - 1) * CHAR_BIT)
547           Ветка препроцессора — #else
548             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
549             Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
549             Фрагмент с неоднозначным синтаксисом — i++)
550             Объявляет — uint8_t v = HEDLEY_STATIC_CAST(uint8_t, a_.u8[i]);
551             Обновляет v операцией -= с ((v >> 1) & 0x55)
552             Записывает в v значение (v & 0x33) + ((v >> 2) & 0x33)
553             Записывает в v значение (v + (v >> 4)) & 0xf
554             Записывает в r_.u8[i] значение v >> (sizeof(uint8_t) - 1) * CHAR_BIT
558     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104100"></a>

## simde_mm256_mask_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 568 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_popcnt_epi8(simde__m256i src,simde__mmask32 k,simde__m256i a)
```

AST · строки 568–574

```
569 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
570   Возвращает _mm256_mask_popcnt_epi8(src, k, a)
571   Ветка препроцессора — #else
572     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_popcnt_epi8(a))
```

<a id="sym-2104101"></a>

## simde_mm256_maskz_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 582 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_popcnt_epi8(simde__mmask32 k,simde__m256i a)
```

AST · строки 582–588

```
583 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
584   Возвращает _mm256_maskz_popcnt_epi8(k, a)
585   Ветка препроцессора — #else
586     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_popcnt_epi8(a))
```

<a id="sym-2104102"></a>

## simde_mm256_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 596 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_popcnt_epi16(simde__m256i a)
```

AST с фрагментами · строки 596–665

```
597 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
598   Возвращает _mm256_popcnt_epi16(a)
599   Ветка препроцессора — #else
600     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
604     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
605       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
606         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi16(a_.m128i[i])
608       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
609         Записывает в r_.n значение _mm256_sub_epi16( a_.n, _mm256_and_si256( _mm256_srli_epi16(a_.n, 1), _mm256_set1_epi16(0x5555) ) )
618         Записывает в r_.n значение _mm256_add_epi16( _mm256_and_si256( r_.n, _mm256_set1_epi16(0x3333) ), _mm256_and_si256( _mm256_srli_epi16(r_.n, 2), _mm256_set1_epi16(0x3333) ) )
630         Записывает в r_.n значение _mm256_and_si256( _mm256_add_epi16( r_.n, _mm256_srli_epi16(r_.n, 4) ), _mm256_set1_epi16(0x0f0f) )
639         Записывает в r_.n значение _mm256_srli_epi16( _mm256_mullo_epi16( r_.n, _mm256_set1_epi16(0x0101) ), (sizeof(uint16_t) - 1) * CHAR_BIT )
647         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
648           Обновляет a_.u16 операцией -= с ((a_.u16 >> 1) & UINT16_C(0x5555))
649           Записывает в a_.u16 значение ((a_.u16 & UINT16_C(0x3333)) + ((a_.u16 >> 2) & UINT16_C(0x3333)))
650           Записывает в a_.u16 значение (a_.u16 + (a_.u16 >> 4)) & UINT16_C(0x0f0f)
651           Записывает в r_.u16 значение (a_.u16 * UINT16_C(0x0101)) >> ((sizeof(uint16_t) - 1) * CHAR_BIT)
652           Ветка препроцессора — #else
653             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
654             Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
654             Фрагмент с неоднозначным синтаксисом — i++)
655             Объявляет — uint16_t v = HEDLEY_STATIC_CAST(uint16_t, a_.u16[i]);
656             Обновляет v операцией -= с ((v >> 1) & UINT16_C(0x5555))
657             Записывает в v значение ((v & UINT16_C(0x3333)) + ((v >> 2) & UINT16_C(0x3333)))
658             Записывает в v значение (v + (v >> 4)) & UINT16_C(0x0f0f)
659             Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, (v * UINT16_C(0x0101))) >> ((sizeof(uint16_t) - 1) * CHAR_BIT)
663     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104103"></a>

## simde_mm256_mask_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 673 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_popcnt_epi16(simde__m256i src,simde__mmask16 k,simde__m256i a)
```

AST · строки 673–679

```
674 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
675   Возвращает _mm256_mask_popcnt_epi16(src, k, a)
676   Ветка препроцессора — #else
677     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_popcnt_epi16(a))
```

<a id="sym-2104104"></a>

## simde_mm256_maskz_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 687 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_popcnt_epi16(simde__mmask16 k,simde__m256i a)
```

AST · строки 687–693

```
688 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
689   Возвращает _mm256_maskz_popcnt_epi16(k, a)
690   Ветка препроцессора — #else
691     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_popcnt_epi16(a))
```

<a id="sym-2104105"></a>

## simde_mm256_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 701 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_popcnt_epi32(simde__m256i a)
```

AST с фрагментами · строки 701–770

```
702 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
703   Возвращает _mm256_popcnt_epi32(a)
704   Ветка препроцессора — #else
705     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
709     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
710       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
711         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi32(a_.m128i[i])
713       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
714         Записывает в r_.n значение _mm256_sub_epi32( a_.n, _mm256_and_si256( _mm256_srli_epi32(a_.n, 1), _mm256_set1_epi32(0x55555555) ) )
723         Записывает в r_.n значение _mm256_add_epi32( _mm256_and_si256( r_.n, _mm256_set1_epi32(0x33333333) ), _mm256_and_si256( _mm256_srli_epi32(r_.n, 2), _mm256_set1_epi32(0x33333333) ) )
735         Записывает в r_.n значение _mm256_and_si256( _mm256_add_epi32( r_.n, _mm256_srli_epi32(r_.n, 4) ), _mm256_set1_epi32(0x0f0f0f0f) )
744         Записывает в r_.n значение _mm256_srli_epi32( _mm256_mullo_epi32( r_.n, _mm256_set1_epi32(0x01010101) ), (sizeof(uint32_t) - 1) * CHAR_BIT )
752         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
753           Обновляет a_.u32 операцией -= с ((a_.u32 >> 1) & UINT32_C(0x55555555))
754           Записывает в a_.u32 значение ((a_.u32 & UINT32_C(0x33333333)) + ((a_.u32 >> 2) & UINT32_C(0x33333333)))
755           Записывает в a_.u32 значение (a_.u32 + (a_.u32 >> 4)) & UINT32_C(0x0f0f0f0f)
756           Записывает в r_.u32 значение (a_.u32 * UINT32_C(0x01010101)) >> ((sizeof(uint32_t) - 1) * CHAR_BIT)
757           Ветка препроцессора — #else
758             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
759             Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
759             Фрагмент с неоднозначным синтаксисом — i++)
760             Объявляет — uint32_t v = HEDLEY_STATIC_CAST(uint32_t, a_.u32[i]);
761             Обновляет v операцией -= с ((v >> 1) & UINT32_C(0x55555555))
762             Записывает в v значение ((v & UINT32_C(0x33333333)) + ((v >> 2) & UINT32_C(0x33333333)))
763             Записывает в v значение (v + (v >> 4)) & UINT32_C(0x0f0f0f0f)
764             Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, (v * UINT32_C(0x01010101))) >> ((sizeof(uint32_t) - 1) * CHAR_BIT)
768     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104106"></a>

## simde_mm256_mask_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 778 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_popcnt_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST · строки 778–784

```
779 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
780   Возвращает _mm256_mask_popcnt_epi32(src, k, a)
781   Ветка препроцессора — #else
782     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_popcnt_epi32(a))
```

<a id="sym-2104107"></a>

## simde_mm256_maskz_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 792 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_popcnt_epi32(simde__mmask8 k,simde__m256i a)
```

AST · строки 792–798

```
793 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
794   Возвращает _mm256_maskz_popcnt_epi32(k, a)
795   Ветка препроцессора — #else
796     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_popcnt_epi32(a))
```

<a id="sym-2104108"></a>

## simde_mm256_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 806 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_popcnt_epi64(simde__m256i a)
```

AST с фрагментами · строки 806–860

```
807 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
808   Возвращает _mm256_popcnt_epi64(a)
809   Ветка препроцессора — #else
810     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a);
814     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
815       Цикл — for (size_t i = 0 ; i < sizeof(r_.m128i) / sizeof(r_.m128i[0]) ; i++)
816         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi64(a_.m128i[i])
818       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
819         Объявляет — const __m256i low_nibble_set = _mm256_set1_epi8(0x0f);
820         Объявляет — const __m256i high_nibble_of_input = _mm256_andnot_si256(low_nibble_set, a_.n);
821         Объявляет — const __m256i low_nibble_of_input = _mm256_and_si256(low_nibble_set, a_.n);
822         Объявляет — const __m256i lut = _mm256_set_epi8( 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0 );
828         Записывает в r_.n значение _mm256_sad_epu8( _mm256_add_epi8( _mm256_shuffle_epi8( lut, low_nibble_of_input ), _mm256_shuffle_epi8( lut, _mm256_srli_epi16(high_nibble_of_input, 4) ) ), _mm256_setzero_si256() )
842         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
843           Обновляет a_.u64 операцией -= с ((a_.u64 >> 1) & UINT64_C(0x5555555555555555))
844           Записывает в a_.u64 значение ((a_.u64 & UINT64_C(0x3333333333333333)) + ((a_.u64 >> 2) & UINT64_C(0x3333333333333333)))
845           Записывает в a_.u64 значение (a_.u64 + (a_.u64 >> 4)) & UINT64_C(0x0f0f0f0f0f0f0f0f)
846           Записывает в r_.u64 значение (a_.u64 * UINT64_C(0x0101010101010101)) >> ((sizeof(uint64_t) - 1) * CHAR_BIT)
847           Ветка препроцессора — #else
848             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
849             Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
849             Фрагмент с неоднозначным синтаксисом — i++)
850             Объявляет — uint64_t v = HEDLEY_STATIC_CAST(uint64_t, a_.u64[i]);
851             Обновляет v операцией -= с ((v >> 1) & UINT64_C(0x5555555555555555))
852             Записывает в v значение ((v & UINT64_C(0x3333333333333333)) + ((v >> 2) & UINT64_C(0x3333333333333333)))
853             Записывает в v значение (v + (v >> 4)) & UINT64_C(0x0f0f0f0f0f0f0f0f)
854             Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, (v * UINT64_C(0x0101010101010101))) >> ((sizeof(uint64_t) - 1) * CHAR_BIT)
858     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104109"></a>

## simde_mm256_mask_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 868 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_popcnt_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a)
```

AST · строки 868–874

```
869 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
870   Возвращает _mm256_mask_popcnt_epi64(src, k, a)
871   Ветка препроцессора — #else
872     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_popcnt_epi64(a))
```

<a id="sym-2104110"></a>

## simde_mm256_maskz_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 882 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_popcnt_epi64(simde__mmask8 k,simde__m256i a)
```

AST · строки 882–888

```
883 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
884   Возвращает _mm256_maskz_popcnt_epi64(k, a)
885   Ветка препроцессора — #else
886     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_popcnt_epi64(a))
```

<a id="sym-2104111"></a>

## simde_mm512_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 896 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_popcnt_epi8(simde__m512i a)
```

AST с фрагментами · строки 896–956

```
897 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
898   Возвращает _mm512_popcnt_epi8(a)
899   Ветка препроцессора — #else
900     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
904     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
905       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
906         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi8(a_.m128i[i])
908       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
909         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
910           Записывает в r_.m256i[i] значение simde_mm256_popcnt_epi8(a_.m256i[i])
912         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
913           Объявляет — const __m512i low_nibble_set = _mm512_set1_epi8(0x0f);
914           Объявляет — const __m512i high_nibble_of_input = _mm512_andnot_si512(low_nibble_set, a_.n);
915           Объявляет — const __m512i low_nibble_of_input = _mm512_and_si512(low_nibble_set, a_.n);
916           Объявляет — const __m512i lut = simde_mm512_set_epi8( 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0 );
924           Записывает в r_.n значение _mm512_add_epi8( _mm512_shuffle_epi8( lut, low_nibble_of_input ), _mm512_shuffle_epi8( lut, _mm512_srli_epi16( high_nibble_of_input, 4 ) ) )
938           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
939             Обновляет a_.u8 операцией -= с ((a_.u8 >> 1) & 0x55)
940             Записывает в a_.u8 значение ((a_.u8 & 0x33) + ((a_.u8 >> 2) & 0x33))
941             Записывает в a_.u8 значение (a_.u8 + (a_.u8 >> 4)) & 15
942             Записывает в r_.u8 значение a_.u8 >> ((sizeof(uint8_t) - 1) * CHAR_BIT)
943             Ветка препроцессора — #else
944               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
945               Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
945               Фрагмент с неоднозначным синтаксисом — i++)
946               Объявляет — uint8_t v = HEDLEY_STATIC_CAST(uint8_t, a_.u8[i]);
947               Обновляет v операцией -= с ((v >> 1) & 0x55)
948               Записывает в v значение (v & 0x33) + ((v >> 2) & 0x33)
949               Записывает в v значение (v + (v >> 4)) & 0xf
950               Записывает в r_.u8[i] значение v >> (sizeof(uint8_t) - 1) * CHAR_BIT
954     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104112"></a>

## simde_mm512_mask_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 964 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_popcnt_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a)
```

AST · строки 964–970

```
965 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
966   Возвращает _mm512_mask_popcnt_epi8(src, k, a)
967   Ветка препроцессора — #else
968     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_popcnt_epi8(a))
```

<a id="sym-2104113"></a>

## simde_mm512_maskz_popcnt_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 978 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_popcnt_epi8(simde__mmask64 k,simde__m512i a)
```

AST · строки 978–984

```
979 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
980   Возвращает _mm512_maskz_popcnt_epi8(k, a)
981   Ветка препроцессора — #else
982     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_popcnt_epi8(a))
```

<a id="sym-2104114"></a>

## simde_mm512_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 992 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_popcnt_epi16(simde__m512i a)
```

AST с фрагментами · строки 992–1065

```
993 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
994   Возвращает _mm512_popcnt_epi16(a)
995   Ветка препроцессора — #else
996     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
1000     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1001       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1002         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi16(a_.m128i[i])
1004       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1005         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1006           Записывает в r_.m256i[i] значение simde_mm256_popcnt_epi16(a_.m256i[i])
1008         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
1009           Записывает в r_.n значение _mm512_sub_epi16( a_.n, _mm512_and_si512( _mm512_srli_epi16(a_.n, 1), _mm512_set1_epi16(0x5555) ) )
1018           Записывает в r_.n значение _mm512_add_epi16( _mm512_and_si512( r_.n, _mm512_set1_epi16(0x3333) ), _mm512_and_si512( _mm512_srli_epi16(r_.n, 2), _mm512_set1_epi16(0x3333) ) )
1030           Записывает в r_.n значение _mm512_and_si512( _mm512_add_epi16( r_.n, _mm512_srli_epi16(r_.n, 4) ), _mm512_set1_epi16(0x0f0f) )
1039           Записывает в r_.n значение _mm512_srli_epi16( _mm512_mullo_epi16( r_.n, _mm512_set1_epi16(0x0101) ), (sizeof(uint16_t) - 1) * CHAR_BIT )
1047           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1048             Обновляет a_.u16 операцией -= с ((a_.u16 >> 1) & UINT16_C(0x5555))
1049             Записывает в a_.u16 значение ((a_.u16 & UINT16_C(0x3333)) + ((a_.u16 >> 2) & UINT16_C(0x3333)))
1050             Записывает в a_.u16 значение (a_.u16 + (a_.u16 >> 4)) & UINT16_C(0x0f0f)
1051             Записывает в r_.u16 значение (a_.u16 * UINT16_C(0x0101)) >> ((sizeof(uint16_t) - 1) * CHAR_BIT)
1052             Ветка препроцессора — #else
1053               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1054               Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1054               Фрагмент с неоднозначным синтаксисом — i++)
1055               Объявляет — uint16_t v = HEDLEY_STATIC_CAST(uint16_t, a_.u16[i]);
1056               Обновляет v операцией -= с ((v >> 1) & UINT16_C(0x5555))
1057               Записывает в v значение ((v & UINT16_C(0x3333)) + ((v >> 2) & UINT16_C(0x3333)))
1058               Записывает в v значение (v + (v >> 4)) & UINT16_C(0x0f0f)
1059               Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, (v * UINT16_C(0x0101))) >> ((sizeof(uint16_t) - 1) * CHAR_BIT)
1063     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104115"></a>

## simde_mm512_mask_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1073 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_popcnt_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a)
```

AST · строки 1073–1079

```
1074 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
1075   Возвращает _mm512_mask_popcnt_epi16(src, k, a)
1076   Ветка препроцессора — #else
1077     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_popcnt_epi16(a))
```

<a id="sym-2104116"></a>

## simde_mm512_maskz_popcnt_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1087 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_popcnt_epi16(simde__mmask32 k,simde__m512i a)
```

AST · строки 1087–1093

```
1088 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BITALG_NATIVE)
1089   Возвращает _mm512_maskz_popcnt_epi16(k, a)
1090   Ветка препроцессора — #else
1091     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_popcnt_epi16(a))
```

<a id="sym-2104117"></a>

## simde_mm512_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_popcnt_epi32(simde__m512i a)
```

AST с фрагментами · строки 1101–1174

```
1102 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE)
1103   Возвращает _mm512_popcnt_epi32(a)
1104   Ветка препроцессора — #else
1105     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
1109     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1110       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1111         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi32(a_.m128i[i])
1113       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1114         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
1115           Записывает в r_.m256i[i] значение simde_mm256_popcnt_epi32(a_.m256i[i])
1117         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE)
1118           Записывает в r_.n значение _mm512_sub_epi32( a_.n, _mm512_and_si512( _mm512_srli_epi32(a_.n, 1), _mm512_set1_epi32(0x55555555) ) )
1127           Записывает в r_.n значение _mm512_add_epi32( _mm512_and_si512( r_.n, _mm512_set1_epi32(0x33333333) ), _mm512_and_si512( _mm512_srli_epi32(r_.n, 2), _mm512_set1_epi32(0x33333333) ) )
1139           Записывает в r_.n значение _mm512_and_si512( _mm512_add_epi32( r_.n, _mm512_srli_epi32(r_.n, 4) ), _mm512_set1_epi32(0x0f0f0f0f) )
1148           Записывает в r_.n значение _mm512_srli_epi32( _mm512_mullo_epi32( r_.n, _mm512_set1_epi32(0x01010101) ), (sizeof(uint32_t) - 1) * CHAR_BIT )
1156           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1157             Обновляет a_.u32 операцией -= с ((a_.u32 >> 1) & UINT32_C(0x55555555))
1158             Записывает в a_.u32 значение ((a_.u32 & UINT32_C(0x33333333)) + ((a_.u32 >> 2) & UINT32_C(0x33333333)))
1159             Записывает в a_.u32 значение (a_.u32 + (a_.u32 >> 4)) & UINT32_C(0x0f0f0f0f)
1160             Записывает в r_.u32 значение (a_.u32 * UINT32_C(0x01010101)) >> ((sizeof(uint32_t) - 1) * CHAR_BIT)
1161             Ветка препроцессора — #else
1162               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1163               Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1163               Фрагмент с неоднозначным синтаксисом — i++)
1164               Объявляет — uint32_t v = HEDLEY_STATIC_CAST(uint32_t, a_.u32[i]);
1165               Обновляет v операцией -= с ((v >> 1) & UINT32_C(0x55555555))
1166               Записывает в v значение ((v & UINT32_C(0x33333333)) + ((v >> 2) & UINT32_C(0x33333333)))
1167               Записывает в v значение (v + (v >> 4)) & UINT32_C(0x0f0f0f0f)
1168               Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, (v * UINT32_C(0x01010101))) >> ((sizeof(uint32_t) - 1) * CHAR_BIT)
1172     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104118"></a>

## simde_mm512_mask_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_popcnt_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a)
```

AST · строки 1182–1188

```
1183 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE)
1184   Возвращает _mm512_mask_popcnt_epi32(src, k, a)
1185   Ветка препроцессора — #else
1186     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_popcnt_epi32(a))
```

<a id="sym-2104119"></a>

## simde_mm512_maskz_popcnt_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_popcnt_epi32(simde__mmask16 k,simde__m512i a)
```

AST · строки 1196–1202

```
1197 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE)
1198   Возвращает _mm512_maskz_popcnt_epi32(k, a)
1199   Ветка препроцессора — #else
1200     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_popcnt_epi32(a))
```

<a id="sym-2104120"></a>

## simde_mm512_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_popcnt_epi64(simde__m512i a)
```

AST с фрагментами · строки 1210–1309

```
1211 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE)
1212   Возвращает _mm512_popcnt_epi64(a)
1213   Ветка препроцессора — #else
1214     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
1218     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
1219       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1220         Записывает в r_.m128i[i] значение simde_mm_popcnt_epi64(a_.m128i[i])
1222       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
1223         Цикл — for (size_t i = 0 ; i < sizeof(r_.m256i) / sizeof(r_.m256i[0]) ; i++)
1224           Записывает в r_.m256i[i] значение simde_mm256_popcnt_epi64(a_.m256i[i])
1226         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
1227           Объявляет — const __m512i low_nibble_set = _mm512_set1_epi8(0x0f);
1228           Объявляет — const __m512i high_nibble_of_input = _mm512_andnot_si512(low_nibble_set, a_.n);
1229           Объявляет — const __m512i low_nibble_of_input = _mm512_and_si512(low_nibble_set, a_.n);
1230           Объявляет — const __m512i lut = simde_mm512_set_epi8( 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0 );
1238           Записывает в r_.n значение _mm512_sad_epu8( _mm512_add_epi8( _mm512_shuffle_epi8( lut, low_nibble_of_input ), _mm512_shuffle_epi8( lut, _mm512_srli_epi16(high_nibble_of_input, 4) ) ), _mm512_setzero_si512() )
1252           Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
1253             Записывает в r_.n значение _mm512_sub_epi64( a_.n, _mm512_and_si512( _mm512_srli_epi64(a_.n, 1), _mm512_set1_epi64(0x5555555555555555) ) )
1262             Записывает в r_.n значение _mm512_add_epi64( _mm512_and_si512( r_.n, _mm512_set1_epi64(0x3333333333333333) ), _mm512_and_si512( _mm512_srli_epi64(r_.n, 2), _mm512_set1_epi64(0x3333333333333333) ) )
1274             Записывает в r_.n значение _mm512_and_si512( _mm512_add_epi64( r_.n, _mm512_srli_epi64(r_.n, 4) ), _mm512_set1_epi64(0x0f0f0f0f0f0f0f0f) )
1283             Записывает в r_.n значение _mm512_srli_epi64( _mm512_mullo_epi64( r_.n, _mm512_set1_epi64(0x0101010101010101) ), (sizeof(uint64_t) - 1) * CHAR_BIT )
1291             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1292               Обновляет a_.u64 операцией -= с ((a_.u64 >> 1) & UINT64_C(0x5555555555555555))
1293               Записывает в a_.u64 значение ((a_.u64 & UINT64_C(0x3333333333333333)) + ((a_.u64 >> 2) & UINT64_C(0x3333333333333333)))
1294               Записывает в a_.u64 значение (a_.u64 + (a_.u64 >> 4)) & UINT64_C(0x0f0f0f0f0f0f0f0f)
1295               Записывает в r_.u64 значение (a_.u64 * UINT64_C(0x0101010101010101)) >> ((sizeof(uint64_t) - 1) * CHAR_BIT)
1296               Ветка препроцессора — #else
1297                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1298                 Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
1298                 Фрагмент с неоднозначным синтаксисом — i++)
1299                 Объявляет — uint64_t v = HEDLEY_STATIC_CAST(uint64_t, a_.u64[i]);
1300                 Обновляет v операцией -= с ((v >> 1) & UINT64_C(0x5555555555555555))
1301                 Записывает в v значение ((v & UINT64_C(0x3333333333333333)) + ((v >> 2) & UINT64_C(0x3333333333333333)))
1302                 Записывает в v значение (v + (v >> 4)) & UINT64_C(0x0f0f0f0f0f0f0f0f)
1303                 Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, (v * UINT64_C(0x0101010101010101))) >> ((sizeof(uint64_t) - 1) * CHAR_BIT)
1307     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104121"></a>

## simde_mm512_mask_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_popcnt_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a)
```

AST · строки 1317–1323

```
1318 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE)
1319   Возвращает _mm512_mask_popcnt_epi64(src, k, a)
1320   Ветка препроцессора — #else
1321     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_popcnt_epi64(a))
```

<a id="sym-2104122"></a>

## simde_mm512_maskz_popcnt_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/popcnt.h, строка 1331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_popcnt_epi64(simde__mmask8 k,simde__m512i a)
```

AST · строки 1331–1337

```
1332 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VPOPCNTDQ_NATIVE)
1333   Возвращает _mm512_maskz_popcnt_epi64(k, a)
1334   Ветка препроцессора — #else
1335     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_popcnt_epi64(a))
```

<a id="sym-2104123"></a>

## simde_mm_range_ps

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 22 · function

```
simde_mm_range_ps(simde__m128 a,simde__m128 b,int imm8)
```

Границы Ctags · строки 22–58

```
24 Объявляет — simde__m128 r;
26 Выбор ветви — switch (imm8 & 3)
27   Ветка 0
28     Записывает в r значение simde_mm_min_ps(a, b)
29     Выходит из ближайшего цикла или switch — break;
30   Ветка 1
31     Записывает в r значение simde_mm_max_ps(a, b)
32     Выходит из ближайшего цикла или switch — break;
33   Ветка 2
34     Записывает в r значение simde_x_mm_select_ps(b, a, simde_mm_cmple_ps(simde_x_mm_abs_ps(a), simde_x_mm_abs_ps(b)))
35     Выходит из ближайшего цикла или switch — break;
36   Ветка 3
37     Записывает в r значение simde_x_mm_select_ps(b, a, simde_mm_cmpge_ps(simde_x_mm_abs_ps(a), simde_x_mm_abs_ps(b)))
38     Выходит из ближайшего цикла или switch — break;
39   Ветка default
40     Выходит из ближайшего цикла или switch — break;
43 Выбор ветви — switch (imm8 & 12)
44   Ветка 0
45     Записывает в r значение simde_x_mm_copysign_ps(r, a)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка 8
48     Записывает в r значение simde_mm_andnot_ps(simde_mm_set1_ps(SIMDE_FLOAT32_C(-0.0)), r)
49     Выходит из ближайшего цикла или switch — break;
50   Ветка 12
51     Записывает в r значение simde_mm_or_ps(simde_mm_set1_ps(SIMDE_FLOAT32_C(-0.0)), r)
52     Выходит из ближайшего цикла или switch — break;
53   Ветка default
54     Выходит из ближайшего цикла или switch — break;
57 Возвращает r
```

<a id="sym-2104124"></a>

## simde_mm256_range_ps

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_range_ps(simde__m256 a,simde__m256 b,int imm8)
```

Границы Ctags · строки 89–125

```
91 Объявляет — simde__m256 r;
93 Выбор ветви — switch (imm8 & 3)
94   Ветка 0
95     Записывает в r значение simde_mm256_min_ps(a, b)
96     Выходит из ближайшего цикла или switch — break;
97   Ветка 1
98     Записывает в r значение simde_mm256_max_ps(a, b)
99     Выходит из ближайшего цикла или switch — break;
100   Ветка 2
101     Записывает в r значение simde_x_mm256_select_ps(b, a, simde_mm256_cmp_ps(simde_x_mm256_abs_ps(a), simde_x_mm256_abs_ps(b), SIMDE_CMP_LE_OQ))
102     Выходит из ближайшего цикла или switch — break;
103   Ветка 3
104     Записывает в r значение simde_x_mm256_select_ps(b, a, simde_mm256_cmp_ps(simde_x_mm256_abs_ps(a), simde_x_mm256_abs_ps(b), SIMDE_CMP_GE_OQ))
105     Выходит из ближайшего цикла или switch — break;
106   Ветка default
107     Выходит из ближайшего цикла или switch — break;
110 Выбор ветви — switch (imm8 & 12)
111   Ветка 0
112     Записывает в r значение simde_x_mm256_copysign_ps(r, a)
113     Выходит из ближайшего цикла или switch — break;
114   Ветка 8
115     Записывает в r значение simde_mm256_andnot_ps(simde_mm256_set1_ps(SIMDE_FLOAT32_C(-0.0)), r)
116     Выходит из ближайшего цикла или switch — break;
117   Ветка 12
118     Записывает в r значение simde_mm256_or_ps(simde_mm256_set1_ps(SIMDE_FLOAT32_C(-0.0)), r)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка default
121     Выходит из ближайшего цикла или switch — break;
124 Возвращает r
```

<a id="sym-2104125"></a>

## simde_mm512_range_ps

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 169 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_range_ps(simde__m512 a,simde__m512 b,int imm8)
```

Границы Ctags · строки 169–205

```
171 Объявляет — simde__m512 r;
173 Выбор ветви — switch (imm8 & 3)
174   Ветка 0
175     Записывает в r значение simde_mm512_min_ps(a, b)
176     Выходит из ближайшего цикла или switch — break;
177   Ветка 1
178     Записывает в r значение simde_mm512_max_ps(a, b)
179     Выходит из ближайшего цикла или switch — break;
180   Ветка 2
181     Записывает в r значение simde_mm512_mask_mov_ps(b, simde_mm512_cmp_ps_mask(simde_mm512_abs_ps(a), simde_mm512_abs_ps(b), SIMDE_CMP_LE_OS), a)
182     Выходит из ближайшего цикла или switch — break;
183   Ветка 3
184     Записывает в r значение simde_mm512_mask_mov_ps(a, simde_mm512_cmp_ps_mask(simde_mm512_abs_ps(b), simde_mm512_abs_ps(a), SIMDE_CMP_GE_OS), b)
185     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Выходит из ближайшего цикла или switch — break;
190 Выбор ветви — switch (imm8 & 12)
191   Ветка 0
192     Записывает в r значение simde_x_mm512_copysign_ps(r, a)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка 8
195     Записывает в r значение simde_mm512_andnot_ps(simde_mm512_set1_ps(SIMDE_FLOAT32_C(-0.0)), r)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка 12
198     Записывает в r значение simde_mm512_or_ps(simde_mm512_set1_ps(SIMDE_FLOAT32_C(-0.0)), r)
199     Выходит из ближайшего цикла или switch — break;
200   Ветка default
201     Выходит из ближайшего цикла или switch — break;
204 Возвращает r
```

<a id="sym-2104126"></a>

## simde_mm_range_pd

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_range_pd(simde__m128d a,simde__m128d b,int imm8)
```

Границы Ctags · строки 262–298

```
264 Объявляет — simde__m128d r;
266 Выбор ветви — switch (imm8 & 3)
267   Ветка 0
268     Записывает в r значение simde_mm_min_pd(a, b)
269     Выходит из ближайшего цикла или switch — break;
270   Ветка 1
271     Записывает в r значение simde_mm_max_pd(a, b)
272     Выходит из ближайшего цикла или switch — break;
273   Ветка 2
274     Записывает в r значение simde_x_mm_select_pd(b, a, simde_mm_cmple_pd(simde_x_mm_abs_pd(a), simde_x_mm_abs_pd(b)))
275     Выходит из ближайшего цикла или switch — break;
276   Ветка 3
277     Записывает в r значение simde_x_mm_select_pd(b, a, simde_mm_cmpge_pd(simde_x_mm_abs_pd(a), simde_x_mm_abs_pd(b)))
278     Выходит из ближайшего цикла или switch — break;
279   Ветка default
280     Выходит из ближайшего цикла или switch — break;
283 Выбор ветви — switch (imm8 & 12)
284   Ветка 0
285     Записывает в r значение simde_x_mm_copysign_pd(r, a)
286     Выходит из ближайшего цикла или switch — break;
287   Ветка 8
288     Записывает в r значение simde_mm_andnot_pd(simde_mm_set1_pd(SIMDE_FLOAT64_C(-0.0)), r)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка 12
291     Записывает в r значение simde_mm_or_pd(simde_mm_set1_pd(SIMDE_FLOAT64_C(-0.0)), r)
292     Выходит из ближайшего цикла или switch — break;
293   Ветка default
294     Выходит из ближайшего цикла или switch — break;
297 Возвращает r
```

<a id="sym-2104127"></a>

## simde_mm256_range_pd

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_range_pd(simde__m256d a,simde__m256d b,int imm8)
```

Границы Ctags · строки 329–365

```
331 Объявляет — simde__m256d r;
333 Выбор ветви — switch (imm8 & 3)
334   Ветка 0
335     Записывает в r значение simde_mm256_min_pd(a, b)
336     Выходит из ближайшего цикла или switch — break;
337   Ветка 1
338     Записывает в r значение simde_mm256_max_pd(a, b)
339     Выходит из ближайшего цикла или switch — break;
340   Ветка 2
341     Записывает в r значение simde_x_mm256_select_pd(b, a, simde_mm256_cmp_pd(simde_x_mm256_abs_pd(a), simde_x_mm256_abs_pd(b), SIMDE_CMP_LE_OQ))
342     Выходит из ближайшего цикла или switch — break;
343   Ветка 3
344     Записывает в r значение simde_x_mm256_select_pd(b, a, simde_mm256_cmp_pd(simde_x_mm256_abs_pd(a), simde_x_mm256_abs_pd(b), SIMDE_CMP_GE_OQ))
345     Выходит из ближайшего цикла или switch — break;
346   Ветка default
347     Выходит из ближайшего цикла или switch — break;
350 Выбор ветви — switch (imm8 & 12)
351   Ветка 0
352     Записывает в r значение simde_x_mm256_copysign_pd(r, a)
353     Выходит из ближайшего цикла или switch — break;
354   Ветка 8
355     Записывает в r значение simde_mm256_andnot_pd(simde_mm256_set1_pd(SIMDE_FLOAT64_C(-0.0)), r)
356     Выходит из ближайшего цикла или switch — break;
357   Ветка 12
358     Записывает в r значение simde_mm256_or_pd(simde_mm256_set1_pd(SIMDE_FLOAT64_C(-0.0)), r)
359     Выходит из ближайшего цикла или switch — break;
360   Ветка default
361     Выходит из ближайшего цикла или switch — break;
364 Возвращает r
```

<a id="sym-2104128"></a>

## simde_mm512_range_pd

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 409 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_range_pd(simde__m512d a,simde__m512d b,int imm8)
```

Границы Ctags · строки 409–445

```
411 Объявляет — simde__m512d r;
413 Выбор ветви — switch (imm8 & 3)
414   Ветка 0
415     Записывает в r значение simde_mm512_min_pd(a, b)
416     Выходит из ближайшего цикла или switch — break;
417   Ветка 1
418     Записывает в r значение simde_mm512_max_pd(a, b)
419     Выходит из ближайшего цикла или switch — break;
420   Ветка 2
421     Записывает в r значение simde_mm512_mask_mov_pd(b, simde_mm512_cmp_pd_mask(simde_mm512_abs_pd(a), simde_mm512_abs_pd(b), SIMDE_CMP_LE_OS), a)
422     Выходит из ближайшего цикла или switch — break;
423   Ветка 3
424     Записывает в r значение simde_mm512_mask_mov_pd(a, simde_mm512_cmp_pd_mask(simde_mm512_abs_pd(b), simde_mm512_abs_pd(a), SIMDE_CMP_GE_OS), b)
425     Выходит из ближайшего цикла или switch — break;
426   Ветка default
427     Выходит из ближайшего цикла или switch — break;
430 Выбор ветви — switch (imm8 & 12)
431   Ветка 0
432     Записывает в r значение simde_x_mm512_copysign_pd(r, a)
433     Выходит из ближайшего цикла или switch — break;
434   Ветка 8
435     Записывает в r значение simde_mm512_andnot_pd(simde_mm512_set1_pd(SIMDE_FLOAT64_C(-0.0)), r)
436     Выходит из ближайшего цикла или switch — break;
437   Ветка 12
438     Записывает в r значение simde_mm512_or_pd(simde_mm512_set1_pd(SIMDE_FLOAT64_C(-0.0)), r)
439     Выходит из ближайшего цикла или switch — break;
440   Ветка default
441     Выходит из ближайшего цикла или switch — break;
444 Возвращает r
```

<a id="sym-2104129"></a>

## simde_x_mm_range_ss

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 507 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_x_mm_range_ss(simde__m128 a,simde__m128 b,int imm8)
```

Границы Ctags · строки 507–548

```
509 Объявляет — simde__m128_private r_ = simde__m128_to_private(a), a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
513 Объявляет — simde_float32 abs_a = simde_uint32_as_float32(a_.u32[0] & UINT32_C(2147483647));
514 Объявляет — simde_float32 abs_b = simde_uint32_as_float32(b_.u32[0] & UINT32_C(2147483647));
516 Выбор ветви — switch (imm8 & 3)
517   Ветка 0
518     Записывает в r_ значение simde__m128_to_private(simde_mm_min_ss(a, b))
519     Выходит из ближайшего цикла или switch — break;
520   Ветка 1
521     Записывает в r_ значение simde__m128_to_private(simde_mm_max_ss(a, b))
522     Выходит из ближайшего цикла или switch — break;
523   Ветка 2
524     Записывает в r_.f32[0] значение abs_a <= abs_b ? a_.f32[0] : b_.f32[0]
525     Выходит из ближайшего цикла или switch — break;
526   Ветка 3
527     Записывает в r_.f32[0] значение abs_b >= abs_a ? b_.f32[0] : a_.f32[0]
528     Выходит из ближайшего цикла или switch — break;
529   Ветка default
530     Выходит из ближайшего цикла или switch — break;
533 Выбор ветви — switch (imm8 & 12)
534   Ветка 0
535     Записывает в r_.f32[0] значение simde_uint32_as_float32((a_.u32[0] & UINT32_C(2147483648)) ^ (r_.u32[0] & UINT32_C(2147483647)))
536     Выходит из ближайшего цикла или switch — break;
537   Ветка 8
538     Записывает в r_.f32[0] значение simde_uint32_as_float32(r_.u32[0] & UINT32_C(2147483647))
539     Выходит из ближайшего цикла или switch — break;
540   Ветка 12
541     Записывает в r_.f32[0] значение simde_uint32_as_float32(r_.u32[0] | UINT32_C(2147483648))
542     Выходит из ближайшего цикла или switch — break;
543   Ветка default
544     Выходит из ближайшего цикла или switch — break;
547 Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104130"></a>

## simde_mm_mask_range_ss

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 569 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_range_ss(simde__m128 src,simde__mmask8 k,simde__m128 a,simde__m128 b,int imm8)
```

Границы Ctags · строки 569–581

```
571 Объявляет — simde__m128_private r_ = simde__m128_to_private(a), src_ = simde__m128_to_private(src);
575 Если (k & 1)
576   Записывает в r_ значение simde__m128_to_private(simde_x_mm_range_ss(a, b, imm8))
577 Иначе
578   Записывает в r_.f32[0] значение src_.f32[0]
580 Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104131"></a>

## simde_mm_maskz_range_ss

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 604 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_range_ss(simde__mmask8 k,simde__m128 a,simde__m128 b,int imm8)
```

Границы Ctags · строки 604–614

```
606 Объявляет — simde__m128_private r_ = simde__m128_to_private(a);
608 Если (k & 1)
609   Записывает в r_ значение simde__m128_to_private(simde_x_mm_range_ss(a, b, imm8))
610 Иначе
611   Записывает в r_.f32[0] значение SIMDE_FLOAT32_C(0.0)
613 Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104132"></a>

## simde_x_mm_range_sd

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 628 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_x_mm_range_sd(simde__m128d a,simde__m128d b,int imm8)
```

Границы Ctags · строки 628–669

```
630 Объявляет — simde__m128d_private r_ = simde__m128d_to_private(a), a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b);
634 Объявляет — simde_float64 abs_a = simde_uint64_as_float64(a_.u64[0] & UINT64_C(9223372036854775807));
635 Объявляет — simde_float64 abs_b = simde_uint64_as_float64(b_.u64[0] & UINT64_C(9223372036854775807));
637 Выбор ветви — switch (imm8 & 3)
638   Ветка 0
639     Записывает в r_ значение simde__m128d_to_private(simde_mm_min_sd(a, b))
640     Выходит из ближайшего цикла или switch — break;
641   Ветка 1
642     Записывает в r_ значение simde__m128d_to_private(simde_mm_max_sd(a, b))
643     Выходит из ближайшего цикла или switch — break;
644   Ветка 2
645     Записывает в r_.f64[0] значение abs_a <= abs_b ? a_.f64[0] : b_.f64[0]
646     Выходит из ближайшего цикла или switch — break;
647   Ветка 3
648     Записывает в r_.f64[0] значение abs_b >= abs_a ? b_.f64[0] : a_.f64[0]
649     Выходит из ближайшего цикла или switch — break;
650   Ветка default
651     Выходит из ближайшего цикла или switch — break;
654 Выбор ветви — switch (imm8 & 12)
655   Ветка 0
656     Записывает в r_.f64[0] значение simde_uint64_as_float64((a_.u64[0] & UINT64_C(9223372036854775808)) ^ (r_.u64[0] & UINT64_C(9223372036854775807)))
657     Выходит из ближайшего цикла или switch — break;
658   Ветка 8
659     Записывает в r_.f64[0] значение simde_uint64_as_float64(r_.u64[0] & UINT64_C(9223372036854775807))
660     Выходит из ближайшего цикла или switch — break;
661   Ветка 12
662     Записывает в r_.f64[0] значение simde_uint64_as_float64(r_.u64[0] | UINT64_C(9223372036854775808))
663     Выходит из ближайшего цикла или switch — break;
664   Ветка default
665     Выходит из ближайшего цикла или switch — break;
668 Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104133"></a>

## simde_mm_mask_range_sd

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 690 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_range_sd(simde__m128d src,simde__mmask8 k,simde__m128d a,simde__m128d b,int imm8)
```

Границы Ctags · строки 690–702

```
692 Объявляет — simde__m128d_private r_ = simde__m128d_to_private(a), src_ = simde__m128d_to_private(src);
696 Если (k & 1)
697   Записывает в r_ значение simde__m128d_to_private(simde_x_mm_range_sd(a, b, imm8))
698 Иначе
699   Записывает в r_.f64[0] значение src_.f64[0]
701 Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104134"></a>

## simde_mm_maskz_range_sd

Source/ThirdParty/simde/include/simde/x86/avx512/range.h, строка 725 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_range_sd(simde__mmask8 k,simde__m128d a,simde__m128d b,int imm8)
```

Границы Ctags · строки 725–735

```
727 Объявляет — simde__m128d_private r_ = simde__m128d_to_private(a);
729 Если (k & 1)
730   Записывает в r_ значение simde__m128d_to_private(simde_x_mm_range_sd(a, b, imm8))
731 Иначе
732   Записывает в r_.f64[0] значение SIMDE_FLOAT64_C(0.0)
734 Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104135"></a>

## simde_mm512_rcp14_ps

Source/ThirdParty/simde/include/simde/x86/avx512/rcp.h, строка 41 · function

```
simde_mm512_rcp14_ps(simde__m512 a)
```

AST с фрагментами · строки 41–56

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
43   Возвращает _mm512_rcp14_ps(a)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a);
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Записывает в r_.f32[i] значение SIMDE_FLOAT32_C(1.0) / a_.f32[i]
54     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104136"></a>

## simde_mm512_reduce_max_ph

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 38 · function

```
simde_mm512_reduce_max_ph(simde__m512h a)
```

AST с фрагментами · строки 38–55

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
40   Возвращает _mm512_reduce_max_ph(a)
41   Ветка препроцессора — #else
42     Объявляет — simde__m512h_private a_;
43     Объявляет — simde_float16 r;
44     Записывает в a_ значение simde__m512h_to_private(a)
46     Записывает в r значение SIMDE_NINFINITYHF
47     Ветка препроцессора — #if defined(SIMDE_FLOAT16_VECTOR)
48       Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
50     Цикл — for (size_t i = 0 ; i < (sizeof(a_.f16) / sizeof(a_.f16[0])) ; i++)
51       Записывает в r значение simde_float16_to_float32(a_.f16[i]) > simde_float16_to_float32(r) ? a_.f16[i] : r
53     Возвращает r
```

<a id="sym-2104137"></a>

## simde_mm512_reduce_min_ph

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 62 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16 simde_mm512_reduce_min_ph(simde__m512h a)
```

AST с фрагментами · строки 62–79

```
63 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
64   Возвращает _mm512_reduce_min_ph(a)
65   Ветка препроцессора — #else
66     Объявляет — simde__m512h_private a_;
67     Объявляет — simde_float16 r;
68     Записывает в a_ значение simde__m512h_to_private(a)
70     Записывает в r значение SIMDE_INFINITYHF
71     Ветка препроцессора — #if defined(SIMDE_FLOAT16_VECTOR)
72       Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
74     Цикл — for (size_t i = 0 ; i < (sizeof(a_.f16) / sizeof(a_.f16[0])) ; i++)
75       Записывает в r значение simde_float16_to_float32(a_.f16[i]) < simde_float16_to_float32(r) ? a_.f16[i] : r
77     Возвращает r
```

<a id="sym-2104138"></a>

## simde_mm512_reduce_max_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_mm512_reduce_max_epi32(simde__m512i a)
```

AST с фрагментами · строки 86–101

```
87 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
88   Возвращает _mm512_reduce_max_epi32(a)
89   Ветка препроцессора — #else
90     Объявляет — simde__m512i_private a_;
91     Объявляет — int32_t r;
92     Записывает в a_ значение simde__m512i_to_private(a)
94     Записывает в r значение -INT32_MAX
95     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
96     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; i++)
97       Записывает в r значение a_.i32[i] > r ? a_.i32[i] : r
99     Возвращает r
```

<a id="sym-2104139"></a>

## simde_mm512_reduce_max_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_mm512_reduce_max_epi64(simde__m512i a)
```

AST с фрагментами · строки 108–123

```
109 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
110   Возвращает _mm512_reduce_max_epi64(a)
111   Ветка препроцессора — #else
112     Объявляет — simde__m512i_private a_;
113     Объявляет — int64_t r;
114     Записывает в a_ значение simde__m512i_to_private(a)
116     Записывает в r значение -INT64_MAX
117     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
118     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; i++)
119       Записывает в r значение a_.i64[i] > r ? a_.i64[i] : r
121     Возвращает r
```

<a id="sym-2104140"></a>

## simde_mm512_reduce_max_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_mm512_reduce_max_epu32(simde__m512i a)
```

AST с фрагментами · строки 130–145

```
131 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
132   Возвращает _mm512_reduce_max_epu32(a)
133   Ветка препроцессора — #else
134     Объявляет — simde__m512i_private a_;
135     Объявляет — uint32_t r;
136     Записывает в a_ значение simde__m512i_to_private(a)
138     Записывает в r значение 0
139     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
140     Цикл — for (size_t i = 0 ; i < (sizeof(a_.u32) / sizeof(a_.u32[0])) ; i++)
141       Записывает в r значение a_.u32[i] > r ? a_.u32[i] : r
143     Возвращает r
```

<a id="sym-2104141"></a>

## simde_mm512_reduce_max_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_mm512_reduce_max_epu64(simde__m512i a)
```

AST с фрагментами · строки 152–167

```
153 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
154   Возвращает _mm512_reduce_max_epu64(a)
155   Ветка препроцессора — #else
156     Объявляет — simde__m512i_private a_;
157     Объявляет — uint64_t r;
158     Записывает в a_ значение simde__m512i_to_private(a)
160     Записывает в r значение 0
161     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
162     Цикл — for (size_t i = 0 ; i < (sizeof(a_.u64) / sizeof(a_.u64[0])) ; i++)
163       Записывает в r значение a_.u64[i] > r ? a_.u64[i] : r
165     Возвращает r
```

<a id="sym-2104142"></a>

## simde_mm512_reduce_max_pd

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64 simde_mm512_reduce_max_pd(simde__m512d a)
```

AST с фрагментами · строки 174–189

```
175 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
176   Возвращает _mm512_reduce_max_pd(a)
177   Ветка препроцессора — #else
178     Объявляет — simde__m512d_private a_;
179     Объявляет — simde_float64 r;
180     Записывает в a_ значение simde__m512d_to_private(a)
182     Записывает в r значение -SIMDE_MATH_INFINITY
183     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
184     Цикл — for (size_t i = 0 ; i < (sizeof(a_.f64) / sizeof(a_.f64[0])) ; i++)
185       Записывает в r значение a_.f64[i] > r ? a_.f64[i] : r
187     Возвращает r
```

<a id="sym-2104143"></a>

## simde_mm512_reduce_max_ps

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32 simde_mm512_reduce_max_ps(simde__m512 a)
```

AST с фрагментами · строки 196–211

```
197 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
198   Возвращает _mm512_reduce_max_ps(a)
199   Ветка препроцессора — #else
200     Объявляет — simde__m512_private a_;
201     Объявляет — simde_float32 r;
202     Записывает в a_ значение simde__m512_to_private(a)
204     Записывает в r значение -SIMDE_MATH_INFINITYF
205     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
206     Цикл — for (size_t i = 0 ; i < (sizeof(a_.f32) / sizeof(a_.f32[0])) ; i++)
207       Записывает в r значение a_.f32[i] > r ? a_.f32[i] : r
209     Возвращает r
```

<a id="sym-2104144"></a>

## simde_mm512_reduce_min_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 218 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_mm512_reduce_min_epi32(simde__m512i a)
```

AST с фрагментами · строки 218–233

```
219 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
220   Возвращает _mm512_reduce_min_epi32(a)
221   Ветка препроцессора — #else
222     Объявляет — simde__m512i_private a_;
223     Объявляет — int32_t r;
224     Записывает в a_ значение simde__m512i_to_private(a)
226     Записывает в r значение INT32_MAX
227     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
228     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; i++)
229       Записывает в r значение a_.i32[i] < r ? a_.i32[i] : r
231     Возвращает r
```

<a id="sym-2104145"></a>

## simde_mm512_reduce_min_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 240 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_mm512_reduce_min_epi64(simde__m512i a)
```

AST с фрагментами · строки 240–255

```
241 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
242   Возвращает _mm512_reduce_min_epi64(a)
243   Ветка препроцессора — #else
244     Объявляет — simde__m512i_private a_;
245     Объявляет — int64_t r;
246     Записывает в a_ значение simde__m512i_to_private(a)
248     Записывает в r значение INT64_MAX
249     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
250     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; i++)
251       Записывает в r значение a_.i64[i] < r ? a_.i64[i] : r
253     Возвращает r
```

<a id="sym-2104146"></a>

## simde_mm512_reduce_min_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_mm512_reduce_min_epu32(simde__m512i a)
```

AST с фрагментами · строки 262–277

```
263 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
264   Возвращает _mm512_reduce_min_epu32(a)
265   Ветка препроцессора — #else
266     Объявляет — simde__m512i_private a_;
267     Объявляет — uint32_t r;
268     Записывает в a_ значение simde__m512i_to_private(a)
270     Записывает в r значение UINT32_MAX
271     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
272     Цикл — for (size_t i = 0 ; i < (sizeof(a_.u32) / sizeof(a_.u32[0])) ; i++)
273       Записывает в r значение a_.u32[i] < r ? a_.u32[i] : r
275     Возвращает r
```

<a id="sym-2104147"></a>

## simde_mm512_reduce_min_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_mm512_reduce_min_epu64(simde__m512i a)
```

AST с фрагментами · строки 284–299

```
285 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
286   Возвращает _mm512_reduce_min_epu64(a)
287   Ветка препроцессора — #else
288     Объявляет — simde__m512i_private a_;
289     Объявляет — uint64_t r;
290     Записывает в a_ значение simde__m512i_to_private(a)
292     Записывает в r значение UINT64_MAX
293     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
294     Цикл — for (size_t i = 0 ; i < (sizeof(a_.u64) / sizeof(a_.u64[0])) ; i++)
295       Записывает в r значение a_.u64[i] < r ? a_.u64[i] : r
297     Возвращает r
```

<a id="sym-2104148"></a>

## simde_mm512_reduce_min_pd

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 306 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64 simde_mm512_reduce_min_pd(simde__m512d a)
```

AST с фрагментами · строки 306–321

```
307 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
308   Возвращает _mm512_reduce_min_pd(a)
309   Ветка препроцессора — #else
310     Объявляет — simde__m512d_private a_;
311     Объявляет — simde_float64 r;
312     Записывает в a_ значение simde__m512d_to_private(a)
314     Записывает в r значение SIMDE_MATH_INFINITY
315     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
316     Цикл — for (size_t i = 0 ; i < (sizeof(a_.f64) / sizeof(a_.f64[0])) ; i++)
317       Записывает в r значение a_.f64[i] < r ? a_.f64[i] : r
319     Возвращает r
```

<a id="sym-2104149"></a>

## simde_mm512_reduce_min_ps

Source/ThirdParty/simde/include/simde/x86/avx512/reduce.h, строка 328 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32 simde_mm512_reduce_min_ps(simde__m512 a)
```

AST с фрагментами · строки 328–343

```
329 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
330   Возвращает _mm512_reduce_min_ps(a)
331   Ветка препроцессора — #else
332     Объявляет — simde__m512_private a_;
333     Объявляет — simde_float32 r;
334     Записывает в a_ значение simde__m512_to_private(a)
336     Записывает в r значение SIMDE_MATH_INFINITYF
337     Вызывает SIMDE_VECTORIZE_REDUCTION(min:r)
338     Цикл — for (size_t i = 0 ; i < (sizeof(a_.f32) / sizeof(a_.f32[0])) ; i++)
339       Записывает в r значение a_.f32[i] < r ? a_.f32[i] : r
341     Возвращает r
```

<a id="sym-2104150"></a>

## simde_mm_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 20 · function

```
simde_mm_rolv_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 20–45

```
21 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
22   Возвращает _mm_rolv_epi32(a, b)
23   Ветка препроцессора — #else
24     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
29     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
30       Записывает в r_.altivec_u32 значение vec_rl(a_.altivec_u32, b_.altivec_u32)
32       Возвращает simde__m128i_from_private(r_)
33       Ветка препроцессора — #else
34         Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, r_)
34         Операция — ;
35         Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a_)
35         Операция — ;
36         Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b_)
36         Операция — ;
38         Объявляет — simde__m128i count1 = simde_mm_and_si128(b, simde_mm_set1_epi32(31)), count2 = simde_mm_sub_epi32(simde_mm_set1_epi32(32), count1);
42         Возвращает simde_mm_or_si128(simde_mm_sllv_epi32(a, count1), simde_mm_srlv_epi32(a, count2))
```

<a id="sym-2104151"></a>

## simde_mm_mask_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_rolv_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
55   Возвращает _mm_mask_rolv_epi32(src, k, a, b)
56   Ветка препроцессора — #else
57     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_rolv_epi32(a, b))
```

<a id="sym-2104152"></a>

## simde_mm_maskz_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_rolv_epi32(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 67–73

```
68 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
69   Возвращает _mm_maskz_rolv_epi32(k, a, b)
70   Ветка препроцессора — #else
71     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_rolv_epi32(a, b))
```

<a id="sym-2104153"></a>

## simde_mm256_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_rolv_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 81–113

```
82 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
83   Возвращает _mm256_rolv_epi32(a, b)
84   Ветка препроцессора — #else
85     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
90     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
91       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
92         Записывает в r_.m128i_private[i].altivec_u32 значение vec_rl(a_.m128i_private[i].altivec_u32, b_.m128i_private[i].altivec_u32)
95       Возвращает simde__m256i_from_private(r_)
96       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
97         Записывает в r_.m128i[0] значение simde_mm_rolv_epi32(a_.m128i[0], b_.m128i[0])
98         Записывает в r_.m128i[1] значение simde_mm_rolv_epi32(a_.m128i[1], b_.m128i[1])
100         Возвращает simde__m256i_from_private(r_)
101         Ветка препроцессора — #else
102           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, r_)
102           Операция — ;
103           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a_)
103           Операция — ;
104           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b_)
104           Операция — ;
106           Объявляет — simde__m256i count1 = simde_mm256_and_si256(b, simde_mm256_set1_epi32(31)), count2 = simde_mm256_sub_epi32(simde_mm256_set1_epi32(32), count1);
110           Возвращает simde_mm256_or_si256(simde_mm256_sllv_epi32(a, count1), simde_mm256_srlv_epi32(a, count2))
```

<a id="sym-2104154"></a>

## simde_mm256_mask_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_rolv_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 121–127

```
122 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
123   Возвращает _mm256_mask_rolv_epi32(src, k, a, b)
124   Ветка препроцессора — #else
125     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_rolv_epi32(a, b))
```

<a id="sym-2104155"></a>

## simde_mm256_maskz_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 135 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_rolv_epi32(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 135–141

```
136 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
137   Возвращает _mm256_maskz_rolv_epi32(k, a, b)
138   Ветка препроцессора — #else
139     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_rolv_epi32(a, b))
```

<a id="sym-2104156"></a>

## simde_mm512_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 149 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_rolv_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 149–181

```
150 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
151   Возвращает _mm512_rolv_epi32(a, b)
152   Ветка препроцессора — #else
153     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
158     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
159       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
160         Записывает в r_.m128i_private[i].altivec_u32 значение vec_rl(a_.m128i_private[i].altivec_u32, b_.m128i_private[i].altivec_u32)
163       Возвращает simde__m512i_from_private(r_)
164       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
165         Записывает в r_.m256i[0] значение simde_mm256_rolv_epi32(a_.m256i[0], b_.m256i[0])
166         Записывает в r_.m256i[1] значение simde_mm256_rolv_epi32(a_.m256i[1], b_.m256i[1])
168         Возвращает simde__m512i_from_private(r_)
169         Ветка препроцессора — #else
170           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, r_)
170           Операция — ;
171           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a_)
171           Операция — ;
172           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b_)
172           Операция — ;
174           Объявляет — simde__m512i count1 = simde_mm512_and_si512(b, simde_mm512_set1_epi32(31)), count2 = simde_mm512_sub_epi32(simde_mm512_set1_epi32(32), count1);
178           Возвращает simde_mm512_or_si512(simde_mm512_sllv_epi32(a, count1), simde_mm512_srlv_epi32(a, count2))
```

<a id="sym-2104157"></a>

## simde_mm512_mask_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_rolv_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 189–195

```
190 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
191   Возвращает _mm512_mask_rolv_epi32(src, k, a, b)
192   Ветка препроцессора — #else
193     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_rolv_epi32(a, b))
```

<a id="sym-2104158"></a>

## simde_mm512_maskz_rolv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_rolv_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 203–209

```
204 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
205   Возвращает _mm512_maskz_rolv_epi32(k, a, b)
206   Ветка препроцессора — #else
207     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_rolv_epi32(a, b))
```

<a id="sym-2104159"></a>

## simde_mm_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_rolv_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 217–242

```
218 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
219   Возвращает _mm_rolv_epi64(a, b)
220   Ветка препроцессора — #else
221     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
226     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
227       Записывает в r_.altivec_u64 значение vec_rl(a_.altivec_u64, b_.altivec_u64)
229       Возвращает simde__m128i_from_private(r_)
230       Ветка препроцессора — #else
231         Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, r_)
231         Операция — ;
232         Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a_)
232         Операция — ;
233         Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b_)
233         Операция — ;
235         Объявляет — simde__m128i count1 = simde_mm_and_si128(b, simde_mm_set1_epi64x(63)), count2 = simde_mm_sub_epi64(simde_mm_set1_epi64x(64), count1);
239         Возвращает simde_mm_or_si128(simde_mm_sllv_epi64(a, count1), simde_mm_srlv_epi64(a, count2))
```

<a id="sym-2104160"></a>

## simde_mm_mask_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_rolv_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 250–256

```
251 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
252   Возвращает _mm_mask_rolv_epi64(src, k, a, b)
253   Ветка препроцессора — #else
254     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_rolv_epi64(a, b))
```

<a id="sym-2104161"></a>

## simde_mm_maskz_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 264 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_rolv_epi64(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 264–270

```
265 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
266   Возвращает _mm_maskz_rolv_epi64(k, a, b)
267   Ветка препроцессора — #else
268     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_rolv_epi64(a, b))
```

<a id="sym-2104162"></a>

## simde_mm256_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 278 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_rolv_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 278–310

```
279 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
280   Возвращает _mm256_rolv_epi64(a, b)
281   Ветка препроцессора — #else
282     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
287     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
288       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
289         Записывает в r_.m128i_private[i].altivec_u64 значение vec_rl(a_.m128i_private[i].altivec_u64, b_.m128i_private[i].altivec_u64)
292       Возвращает simde__m256i_from_private(r_)
293       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
294         Записывает в r_.m128i[0] значение simde_mm_rolv_epi64(a_.m128i[0], b_.m128i[0])
295         Записывает в r_.m128i[1] значение simde_mm_rolv_epi64(a_.m128i[1], b_.m128i[1])
297         Возвращает simde__m256i_from_private(r_)
298         Ветка препроцессора — #else
299           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, r_)
299           Операция — ;
300           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a_)
300           Операция — ;
301           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b_)
301           Операция — ;
303           Объявляет — simde__m256i count1 = simde_mm256_and_si256(b, simde_mm256_set1_epi64x(63)), count2 = simde_mm256_sub_epi64(simde_mm256_set1_epi64x(64), count1);
307           Возвращает simde_mm256_or_si256(simde_mm256_sllv_epi64(a, count1), simde_mm256_srlv_epi64(a, count2))
```

<a id="sym-2104163"></a>

## simde_mm256_mask_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 318 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_rolv_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 318–324

```
319 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
320   Возвращает _mm256_mask_rolv_epi64(src, k, a, b)
321   Ветка препроцессора — #else
322     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_rolv_epi64(a, b))
```

<a id="sym-2104164"></a>

## simde_mm256_maskz_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 332 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_rolv_epi64(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 332–338

```
333 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
334   Возвращает _mm256_maskz_rolv_epi64(k, a, b)
335   Ветка препроцессора — #else
336     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_rolv_epi64(a, b))
```

<a id="sym-2104165"></a>

## simde_mm512_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 346 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_rolv_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 346–378

```
347 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
348   Возвращает _mm512_rolv_epi64(a, b)
349   Ветка препроцессора — #else
350     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
355     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
356       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
357         Записывает в r_.m128i_private[i].altivec_u64 значение vec_rl(a_.m128i_private[i].altivec_u64, b_.m128i_private[i].altivec_u64)
360       Возвращает simde__m512i_from_private(r_)
361       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
362         Записывает в r_.m256i[0] значение simde_mm256_rolv_epi64(a_.m256i[0], b_.m256i[0])
363         Записывает в r_.m256i[1] значение simde_mm256_rolv_epi64(a_.m256i[1], b_.m256i[1])
365         Возвращает simde__m512i_from_private(r_)
366         Ветка препроцессора — #else
367           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, r_)
367           Операция — ;
368           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a_)
368           Операция — ;
369           Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b_)
369           Операция — ;
371           Объявляет — simde__m512i count1 = simde_mm512_and_si512(b, simde_mm512_set1_epi64(63)), count2 = simde_mm512_sub_epi64(simde_mm512_set1_epi64(64), count1);
375           Возвращает simde_mm512_or_si512(simde_mm512_sllv_epi64(a, count1), simde_mm512_srlv_epi64(a, count2))
```

<a id="sym-2104166"></a>

## simde_mm512_mask_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 386 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_rolv_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 386–392

```
387 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
388   Возвращает _mm512_mask_rolv_epi64(src, k, a, b)
389   Ветка препроцессора — #else
390     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_rolv_epi64(a, b))
```

<a id="sym-2104167"></a>

## simde_mm512_maskz_rolv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rolv.h, строка 400 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_rolv_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 400–406

```
401 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
402   Возвращает _mm512_maskz_rolv_epi64(k, a, b)
403   Ветка препроцессора — #else
404     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_rolv_epi64(a, b))
```

<a id="sym-2104168"></a>

## simde_mm_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 20 · function

```
simde_mm_rorv_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 20–37

```
21 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
22   Возвращает _mm_rorv_epi32(a, b)
23   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
24     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
29     Записывает в r_.altivec_i32 значение vec_rl(a_.altivec_i32, vec_sub(vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32)), b_.altivec_u32))
30     Возвращает simde__m128i_from_private(r_)
31     Ветка препроцессора — #else
32       Объявляет — simde__m128i count1 = simde_mm_and_si128(b, simde_mm_set1_epi32(31)), count2 = simde_mm_sub_epi32(simde_mm_set1_epi32(32), count1);
35       Возвращает simde_mm_or_si128(simde_mm_srlv_epi32(a, count1), simde_mm_sllv_epi32(a, count2))
```

<a id="sym-2104169"></a>

## simde_mm_mask_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 45 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_rorv_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 45–51

```
46 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
47   Возвращает _mm_mask_rorv_epi32(src, k, a, b)
48   Ветка препроцессора — #else
49     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_rorv_epi32(a, b))
```

<a id="sym-2104170"></a>

## simde_mm_maskz_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 59 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_rorv_epi32(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 59–65

```
60 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
61   Возвращает _mm_maskz_rorv_epi32(k, a, b)
62   Ветка препроцессора — #else
63     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_rorv_epi32(a, b))
```

<a id="sym-2104171"></a>

## simde_mm256_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_rorv_epi32(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 73–103

```
74 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
75   Возвращает _mm256_rorv_epi32(a, b)
76   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
77     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
82     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
83       Записывает в r_.m128i_private[i].altivec_i32 значение vec_rl(a_.m128i_private[i].altivec_i32, vec_sub(vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32)), b_.m128i_private[i].altivec_u32))
86     Возвращает simde__m256i_from_private(r_)
87     Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
88       Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
93       Записывает в r_.m128i[0] значение simde_mm_rorv_epi32(a_.m128i[0], b_.m128i[0])
94       Записывает в r_.m128i[1] значение simde_mm_rorv_epi32(a_.m128i[1], b_.m128i[1])
96       Возвращает simde__m256i_from_private(r_)
97       Ветка препроцессора — #else
98         Объявляет — simde__m256i count1 = simde_mm256_and_si256(b, simde_mm256_set1_epi32(31)), count2 = simde_mm256_sub_epi32(simde_mm256_set1_epi32(32), count1);
101         Возвращает simde_mm256_or_si256(simde_mm256_srlv_epi32(a, count1), simde_mm256_sllv_epi32(a, count2))
```

<a id="sym-2104172"></a>

## simde_mm256_mask_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_rorv_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
113   Возвращает _mm256_mask_rorv_epi32(src, k, a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_rorv_epi32(a, b))
```

<a id="sym-2104173"></a>

## simde_mm256_maskz_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_rorv_epi32(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
127   Возвращает _mm256_maskz_rorv_epi32(k, a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_rorv_epi32(a, b))
```

<a id="sym-2104174"></a>

## simde_mm512_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_rorv_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 139–169

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
141   Возвращает _mm512_rorv_epi32(a, b)
142   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
143     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
148     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
149       Записывает в r_.m128i_private[i].altivec_i32 значение vec_rl(a_.m128i_private[i].altivec_i32, vec_sub(vec_splats(HEDLEY_STATIC_CAST(unsigned int, 32)), b_.m128i_private[i].altivec_u32))
152     Возвращает simde__m512i_from_private(r_)
153     Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
154       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
159       Записывает в r_.m256i[0] значение simde_mm256_rorv_epi32(a_.m256i[0], b_.m256i[0])
160       Записывает в r_.m256i[1] значение simde_mm256_rorv_epi32(a_.m256i[1], b_.m256i[1])
162       Возвращает simde__m512i_from_private(r_)
163       Ветка препроцессора — #else
164         Объявляет — simde__m512i count1 = simde_mm512_and_si512(b, simde_mm512_set1_epi32(31)), count2 = simde_mm512_sub_epi32(simde_mm512_set1_epi32(32), count1);
167         Возвращает simde_mm512_or_si512(simde_mm512_srlv_epi32(a, count1), simde_mm512_sllv_epi32(a, count2))
```

<a id="sym-2104175"></a>

## simde_mm512_mask_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 177 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_rorv_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 177–183

```
178 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
179   Возвращает _mm512_mask_rorv_epi32(src, k, a, b)
180   Ветка препроцессора — #else
181     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_rorv_epi32(a, b))
```

<a id="sym-2104176"></a>

## simde_mm512_maskz_rorv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_rorv_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 191–197

```
192 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
193   Возвращает _mm512_maskz_rorv_epi32(k, a, b)
194   Ветка препроцессора — #else
195     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_rorv_epi32(a, b))
```

<a id="sym-2104177"></a>

## simde_mm_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 205 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_rorv_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 205–222

```
206 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
207   Возвращает _mm_rorv_epi64(a, b)
208   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
209     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
214     Записывает в r_.altivec_i64 значение vec_rl(a_.altivec_i64, vec_sub(vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 64)), b_.altivec_u64))
215     Возвращает simde__m128i_from_private(r_)
216     Ветка препроцессора — #else
217       Объявляет — simde__m128i count1 = simde_mm_and_si128(b, simde_mm_set1_epi64x(63)), count2 = simde_mm_sub_epi64(simde_mm_set1_epi64x(64), count1);
220       Возвращает simde_mm_or_si128(simde_mm_srlv_epi64(a, count1), simde_mm_sllv_epi64(a, count2))
```

<a id="sym-2104178"></a>

## simde_mm_mask_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 230 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_rorv_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 230–236

```
231 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
232   Возвращает _mm_mask_rorv_epi64(src, k, a, b)
233   Ветка препроцессора — #else
234     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_rorv_epi64(a, b))
```

<a id="sym-2104179"></a>

## simde_mm_maskz_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 244 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_rorv_epi64(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 244–250

```
245 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
246   Возвращает _mm_maskz_rorv_epi64(k, a, b)
247   Ветка препроцессора — #else
248     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_rorv_epi64(a, b))
```

<a id="sym-2104180"></a>

## simde_mm256_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 258 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_rorv_epi64(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 258–288

```
259 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
260   Возвращает _mm256_rorv_epi64(a, b)
261   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
262     Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
267     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
268       Записывает в r_.m128i_private[i].altivec_i64 значение vec_rl(a_.m128i_private[i].altivec_i64, vec_sub(vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 64)), b_.m128i_private[i].altivec_u64))
271     Возвращает simde__m256i_from_private(r_)
272     Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
273       Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
278       Записывает в r_.m128i[0] значение simde_mm_rorv_epi64(a_.m128i[0], b_.m128i[0])
279       Записывает в r_.m128i[1] значение simde_mm_rorv_epi64(a_.m128i[1], b_.m128i[1])
281       Возвращает simde__m256i_from_private(r_)
282       Ветка препроцессора — #else
283         Объявляет — simde__m256i count1 = simde_mm256_and_si256(b, simde_mm256_set1_epi64x(63)), count2 = simde_mm256_sub_epi64(simde_mm256_set1_epi64x(64), count1);
286         Возвращает simde_mm256_or_si256(simde_mm256_srlv_epi64(a, count1), simde_mm256_sllv_epi64(a, count2))
```

<a id="sym-2104181"></a>

## simde_mm256_mask_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_rorv_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 296–302

```
297 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
298   Возвращает _mm256_mask_rorv_epi64(src, k, a, b)
299   Ветка препроцессора — #else
300     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_rorv_epi64(a, b))
```

<a id="sym-2104182"></a>

## simde_mm256_maskz_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_rorv_epi64(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 310–316

```
311 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
312   Возвращает _mm256_maskz_rorv_epi64(k, a, b)
313   Ветка препроцессора — #else
314     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_rorv_epi64(a, b))
```

<a id="sym-2104183"></a>

## simde_mm512_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 324 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_rorv_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 324–354

```
325 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
326   Возвращает _mm512_rorv_epi64(a, b)
327   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
328     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
333     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i_private) / sizeof(r_.m128i_private[0])) ; i++)
334       Записывает в r_.m128i_private[i].altivec_i64 значение vec_rl(a_.m128i_private[i].altivec_i64, vec_sub(vec_splats(HEDLEY_STATIC_CAST(unsigned long long, 64)), b_.m128i_private[i].altivec_u64))
337     Возвращает simde__m512i_from_private(r_)
338     Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
339       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
344       Записывает в r_.m256i[0] значение simde_mm256_rorv_epi64(a_.m256i[0], b_.m256i[0])
345       Записывает в r_.m256i[1] значение simde_mm256_rorv_epi64(a_.m256i[1], b_.m256i[1])
347       Возвращает simde__m512i_from_private(r_)
348       Ветка препроцессора — #else
349         Объявляет — simde__m512i count1 = simde_mm512_and_si512(b, simde_mm512_set1_epi64(63)), count2 = simde_mm512_sub_epi64(simde_mm512_set1_epi64(64), count1);
352         Возвращает simde_mm512_or_si512(simde_mm512_srlv_epi64(a, count1), simde_mm512_sllv_epi64(a, count2))
```

<a id="sym-2104184"></a>

## simde_mm512_mask_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 362 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_rorv_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 362–368

```
363 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
364   Возвращает _mm512_mask_rorv_epi64(src, k, a, b)
365   Ветка препроцессора — #else
366     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_rorv_epi64(a, b))
```

<a id="sym-2104185"></a>

## simde_mm512_maskz_rorv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/rorv.h, строка 376 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_rorv_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 376–382

```
377 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
378   Возвращает _mm512_maskz_rorv_epi64(k, a, b)
379   Ветка препроцессора — #else
380     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_rorv_epi64(a, b))
```

<a id="sym-2104186"></a>

## simde_mm512_sad_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/sad.h, строка 41 · function

```
simde_mm512_sad_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–68

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_sad_epu8(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
51       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
52         Записывает в r_.m256i[i] значение simde_mm256_sad_epu8(a_.m256i[i], b_.m256i[i])
54       Ветка препроцессора — #else
55         Цикл — for (size_t i = 0 ; i < (sizeof(r_.i64) / sizeof(r_.i64[0])) ; i++)
56           Объявляет — uint16_t tmp = 0;
57           Вызывает SIMDE_VECTORIZE_REDUCTION(+:tmp)
58           Цикл — for (size_t j = 0 ; j < ((sizeof(r_.u8) / sizeof(r_.u8[0])) / 8) ; j++)
59             Объявляет — const size_t e = j + (i * 8);
60             Обновляет tmp операцией += с (a_.u8[e] > b_.u8[e]) ? (a_.u8[e] - b_.u8[e]) : (b_.u8[e] - a_.u8[e])
62           Записывает в r_.i64[i] значение tmp
66     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104187"></a>

## simde_mm_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 14 · function

```
simde_mm_scalef_ps(simde__m128 a,simde__m128 b)
```

AST · строки 14–20

```
15 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
16   Возвращает _mm_scalef_ps(a, b)
17   Ветка препроцессора — #else
18     Возвращает simde_mm_mul_ps(simde_x_mm_flushsubnormal_ps(a), simde_mm_exp2_ps(simde_mm_floor_ps(simde_x_mm_flushsubnormal_ps(b))))
```

<a id="sym-2104188"></a>

## simde_mm_mask_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 28 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_scalef_ps(simde__m128 src,simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 28–34

```
29 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
30   Возвращает _mm_mask_scalef_ps(src, k, a, b)
31   Ветка препроцессора — #else
32     Возвращает simde_mm_mask_mov_ps(src, k, simde_mm_scalef_ps(a, b))
```

<a id="sym-2104189"></a>

## simde_mm_maskz_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 42 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_scalef_ps(simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
44   Возвращает _mm_maskz_scalef_ps(k, a, b)
45   Ветка препроцессора — #else
46     Возвращает simde_mm_maskz_mov_ps(k, simde_mm_scalef_ps(a, b))
```

<a id="sym-2104190"></a>

## simde_mm256_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_scalef_ps(simde__m256 a,simde__m256 b)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
58   Возвращает _mm256_scalef_ps(a, b)
59   Ветка препроцессора — #else
60     Возвращает simde_mm256_mul_ps(simde_x_mm256_flushsubnormal_ps(a), simde_mm256_exp2_ps(simde_mm256_floor_ps(simde_x_mm256_flushsubnormal_ps(b))))
```

<a id="sym-2104191"></a>

## simde_mm256_mask_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_scalef_ps(simde__m256 src,simde__mmask8 k,simde__m256 a,simde__m256 b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
72   Возвращает _mm256_mask_scalef_ps(src, k, a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_mm256_mask_mov_ps(src, k, simde_mm256_scalef_ps(a, b))
```

<a id="sym-2104192"></a>

## simde_mm256_maskz_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_scalef_ps(simde__mmask8 k,simde__m256 a,simde__m256 b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
86   Возвращает _mm256_maskz_scalef_ps(k, a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_scalef_ps(a, b))
```

<a id="sym-2104193"></a>

## simde_mm512_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_scalef_ps(simde__m512 a,simde__m512 b)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
100   Возвращает _mm512_scalef_ps(a, b)
101   Ветка препроцессора — #else
102     Возвращает simde_mm512_mul_ps(simde_x_mm512_flushsubnormal_ps(a), simde_mm512_exp2_ps(simde_mm512_floor_ps(simde_x_mm512_flushsubnormal_ps(b))))
```

<a id="sym-2104194"></a>

## simde_mm512_mask_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_scalef_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
114   Возвращает _mm512_mask_scalef_ps(src, k, a, b)
115   Ветка препроцессора — #else
116     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_scalef_ps(a, b))
```

<a id="sym-2104195"></a>

## simde_mm512_maskz_scalef_ps

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_scalef_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 126–132

```
127 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
128   Возвращает _mm512_maskz_scalef_ps(k, a, b)
129   Ветка препроцессора — #else
130     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_scalef_ps(a, b))
```

<a id="sym-2104196"></a>

## simde_mm_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_scalef_pd(simde__m128d a,simde__m128d b)
```

AST · строки 140–146

```
141 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
142   Возвращает _mm_scalef_pd(a, b)
143   Ветка препроцессора — #else
144     Возвращает simde_mm_mul_pd(simde_x_mm_flushsubnormal_pd(a), simde_mm_exp2_pd(simde_mm_floor_pd(simde_x_mm_flushsubnormal_pd(b))))
```

<a id="sym-2104197"></a>

## simde_mm_mask_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_scalef_pd(simde__m128d src,simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 154–160

```
155 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
156   Возвращает _mm_mask_scalef_pd(src, k, a, b)
157   Ветка препроцессора — #else
158     Возвращает simde_mm_mask_mov_pd(src, k, simde_mm_scalef_pd(a, b))
```

<a id="sym-2104198"></a>

## simde_mm_maskz_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_scalef_pd(simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 168–174

```
169 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
170   Возвращает _mm_maskz_scalef_pd(k, a, b)
171   Ветка препроцессора — #else
172     Возвращает simde_mm_maskz_mov_pd(k, simde_mm_scalef_pd(a, b))
```

<a id="sym-2104199"></a>

## simde_mm256_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_scalef_pd(simde__m256d a,simde__m256d b)
```

AST · строки 182–188

```
183 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
184   Возвращает _mm256_scalef_pd(a, b)
185   Ветка препроцессора — #else
186     Возвращает simde_mm256_mul_pd(simde_x_mm256_flushsubnormal_pd(a), simde_mm256_exp2_pd(simde_mm256_floor_pd(simde_x_mm256_flushsubnormal_pd(b))))
```

<a id="sym-2104200"></a>

## simde_mm256_mask_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_scalef_pd(simde__m256d src,simde__mmask8 k,simde__m256d a,simde__m256d b)
```

AST · строки 196–202

```
197 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
198   Возвращает _mm256_mask_scalef_pd(src, k, a, b)
199   Ветка препроцессора — #else
200     Возвращает simde_mm256_mask_mov_pd(src, k, simde_mm256_scalef_pd(a, b))
```

<a id="sym-2104201"></a>

## simde_mm256_maskz_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_scalef_pd(simde__mmask8 k,simde__m256d a,simde__m256d b)
```

AST · строки 210–216

```
211 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
212   Возвращает _mm256_maskz_scalef_pd(k, a, b)
213   Ветка препроцессора — #else
214     Возвращает simde_mm256_maskz_mov_pd(k, simde_mm256_scalef_pd(a, b))
```

<a id="sym-2104202"></a>

## simde_mm512_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_scalef_pd(simde__m512d a,simde__m512d b)
```

AST · строки 224–230

```
225 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
226   Возвращает _mm512_scalef_pd(a, b)
227   Ветка препроцессора — #else
228     Возвращает simde_mm512_mul_pd(simde_x_mm512_flushsubnormal_pd(a), simde_mm512_exp2_pd(simde_mm512_floor_pd(simde_x_mm512_flushsubnormal_pd(b))))
```

<a id="sym-2104203"></a>

## simde_mm512_mask_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 238 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_scalef_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 238–244

```
239 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
240   Возвращает _mm512_mask_scalef_pd(src, k, a, b)
241   Ветка препроцессора — #else
242     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_scalef_pd(a, b))
```

<a id="sym-2104204"></a>

## simde_mm512_maskz_scalef_pd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_scalef_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 252–258

```
253 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
254   Возвращает _mm512_maskz_scalef_pd(k, a, b)
255   Ветка препроцессора — #else
256     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_scalef_pd(a, b))
```

<a id="sym-2104205"></a>

## simde_mm_scalef_ss

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 266 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_scalef_ss(simde__m128 a,simde__m128 b)
```

AST · строки 266–278

```
267 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
268   Возвращает _mm_scalef_ss(a, b)
269   Ветка препроцессора — #else
270     Объявляет — simde__m128_private a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
274     Записывает в a_.f32[0] значение (simde_math_issubnormalf(a_.f32[0]) ? 0 : a_.f32[0]) * simde_math_exp2f(simde_math_floorf((simde_math_issubnormalf(b_.f32[0]) ? 0 : b_.f32[0])))
276     Возвращает simde__m128_from_private(a_)
```

<a id="sym-2104206"></a>

## simde_mm_mask_scalef_ss

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 286 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_scalef_ss(simde__m128 src,simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 286–299

```
287 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && !defined(HEDLEY_GCC_VERSION)
288   Возвращает _mm_mask_scalef_round_ss(src, k, a, b, _MM_FROUND_CUR_DIRECTION)
289   Ветка препроцессора — #else
290     Объявляет — simde__m128_private src_ = simde__m128_to_private(src), a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
295     Записывает в a_.f32[0] значение ((k & 1) ? ((simde_math_issubnormalf(a_.f32[0]) ? 0 : a_.f32[0]) * simde_math_exp2f(simde_math_floorf((simde_math_issubnormalf(b_.f32[0]) ? 0 : b_.f32[0])))) : src_.f32[0])
297     Возвращает simde__m128_from_private(a_)
```

<a id="sym-2104207"></a>

## simde_mm_maskz_scalef_ss

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_scalef_ss(simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 307–319

```
308 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && !defined(SIMDE_BUG_GCC_95483) && !defined(SIMDE_BUG_GCC_105339)
309   Возвращает _mm_maskz_scalef_ss(k, a, b)
310   Ветка препроцессора — #else
311     Объявляет — simde__m128_private a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
315     Записывает в a_.f32[0] значение ((k & 1) ? ((simde_math_issubnormalf(a_.f32[0]) ? 0 : a_.f32[0]) * simde_math_exp2f(simde_math_floorf((simde_math_issubnormalf(b_.f32[0]) ? 0 : b_.f32[0])))) : SIMDE_FLOAT32_C(0.0))
317     Возвращает simde__m128_from_private(a_)
```

<a id="sym-2104208"></a>

## simde_mm_scalef_sd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_scalef_sd(simde__m128d a,simde__m128d b)
```

AST · строки 327–339

```
328 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
329   Возвращает _mm_scalef_sd(a, b)
330   Ветка препроцессора — #else
331     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b);
335     Записывает в a_.f64[0] значение (simde_math_issubnormal(a_.f64[0]) ? 0 : a_.f64[0]) * simde_math_exp2(simde_math_floor((simde_math_issubnormal(b_.f64[0]) ? 0 : b_.f64[0])))
337     Возвращает simde__m128d_from_private(a_)
```

<a id="sym-2104209"></a>

## simde_mm_mask_scalef_sd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_scalef_sd(simde__m128d src,simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 347–360

```
348 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && !defined(SIMDE_BUG_GCC_95483) && !defined(SIMDE_BUG_GCC_105339)
349   Возвращает _mm_mask_scalef_sd(src, k, a, b)
350   Ветка препроцессора — #else
351     Объявляет — simde__m128d_private src_ = simde__m128d_to_private(src), a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b);
356     Записывает в a_.f64[0] значение ((k & 1) ? ((simde_math_issubnormal(a_.f64[0]) ? 0 : a_.f64[0]) * simde_math_exp2(simde_math_floor((simde_math_issubnormal(b_.f64[0]) ? 0 : b_.f64[0])))) : src_.f64[0])
358     Возвращает simde__m128d_from_private(a_)
```

<a id="sym-2104210"></a>

## simde_mm_maskz_scalef_sd

Source/ThirdParty/simde/include/simde/x86/avx512/scalef.h, строка 368 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_scalef_sd(simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 368–380

```
369 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && !defined(SIMDE_BUG_GCC_95483) && !defined(SIMDE_BUG_GCC_105339)
370   Возвращает _mm_maskz_scalef_sd(k, a, b)
371   Ветка препроцессора — #else
372     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b);
376     Записывает в a_.f64[0] значение ((k & 1) ? ((simde_math_issubnormal(a_.f64[0]) ? 0 : a_.f64[0]) * simde_math_exp2(simde_math_floor(simde_math_issubnormal(b_.f64[0]) ? 0 : b_.f64[0]))) : SIMDE_FLOAT64_C(0.0))
378     Возвращает simde__m128d_from_private(a_)
```

<a id="sym-2104211"></a>

## simde_mm512_set_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 39 · function

```
simde_mm512_set_epi16(int16_t e31,int16_t e30,int16_t e29,int16_t e28,int16_t e27,int16_t e26,int16_t e25,int16_t e24,int16_t e23,int16_t e22,int16_t e21,int16_t e20,int16_t e19,int16_t e18,int16_t e17,int16_t e16,int16_t e15,int16_t e14,int16_t e13,int16_t e12,int16_t e11,int16_t e10,int16_t e9,int16_t e8,int16_t e7,int16_t e6,int16_t e5,int16_t e4,int16_t e3,int16_t e2,int16_t e1,int16_t e0)
```

AST · строки 39–79

```
43 Объявляет — simde__m512i_private r_;
45 Записывает в r_.i16[ 0] значение e0
46 Записывает в r_.i16[ 1] значение e1
47 Записывает в r_.i16[ 2] значение e2
48 Записывает в r_.i16[ 3] значение e3
49 Записывает в r_.i16[ 4] значение e4
50 Записывает в r_.i16[ 5] значение e5
51 Записывает в r_.i16[ 6] значение e6
52 Записывает в r_.i16[ 7] значение e7
53 Записывает в r_.i16[ 8] значение e8
54 Записывает в r_.i16[ 9] значение e9
55 Записывает в r_.i16[10] значение e10
56 Записывает в r_.i16[11] значение e11
57 Записывает в r_.i16[12] значение e12
58 Записывает в r_.i16[13] значение e13
59 Записывает в r_.i16[14] значение e14
60 Записывает в r_.i16[15] значение e15
61 Записывает в r_.i16[16] значение e16
62 Записывает в r_.i16[17] значение e17
63 Записывает в r_.i16[18] значение e18
64 Записывает в r_.i16[19] значение e19
65 Записывает в r_.i16[20] значение e20
66 Записывает в r_.i16[21] значение e21
67 Записывает в r_.i16[22] значение e22
68 Записывает в r_.i16[23] значение e23
69 Записывает в r_.i16[24] значение e24
70 Записывает в r_.i16[25] значение e25
71 Записывает в r_.i16[26] значение e26
72 Записывает в r_.i16[27] значение e27
73 Записывает в r_.i16[28] значение e28
74 Записывает в r_.i16[29] значение e29
75 Записывает в r_.i16[30] значение e30
76 Записывает в r_.i16[31] значение e31
78 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104212"></a>

## simde_mm512_set_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_set_epi32(int32_t e15,int32_t e14,int32_t e13,int32_t e12,int32_t e11,int32_t e10,int32_t e9,int32_t e8,int32_t e7,int32_t e6,int32_t e5,int32_t e4,int32_t e3,int32_t e2,int32_t e1,int32_t e0)
```

AST · строки 87–109

```
89 Объявляет — simde__m512i_private r_;
91 Записывает в r_.i32[ 0] значение e0
92 Записывает в r_.i32[ 1] значение e1
93 Записывает в r_.i32[ 2] значение e2
94 Записывает в r_.i32[ 3] значение e3
95 Записывает в r_.i32[ 4] значение e4
96 Записывает в r_.i32[ 5] значение e5
97 Записывает в r_.i32[ 6] значение e6
98 Записывает в r_.i32[ 7] значение e7
99 Записывает в r_.i32[ 8] значение e8
100 Записывает в r_.i32[ 9] значение e9
101 Записывает в r_.i32[10] значение e10
102 Записывает в r_.i32[11] значение e11
103 Записывает в r_.i32[12] значение e12
104 Записывает в r_.i32[13] значение e13
105 Записывает в r_.i32[14] значение e14
106 Записывает в r_.i32[15] значение e15
108 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104213"></a>

## simde_mm512_set_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_set_epi64(int64_t e7,int64_t e6,int64_t e5,int64_t e4,int64_t e3,int64_t e2,int64_t e1,int64_t e0)
```

AST · строки 117–130

```
118 Объявляет — simde__m512i_private r_;
120 Записывает в r_.i64[0] значение e0
121 Записывает в r_.i64[1] значение e1
122 Записывает в r_.i64[2] значение e2
123 Записывает в r_.i64[3] значение e3
124 Записывает в r_.i64[4] значение e4
125 Записывает в r_.i64[5] значение e5
126 Записывает в r_.i64[6] значение e6
127 Записывает в r_.i64[7] значение e7
129 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104214"></a>

## simde_x_mm512_set_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set_epu8(uint8_t e63,uint8_t e62,uint8_t e61,uint8_t e60,uint8_t e59,uint8_t e58,uint8_t e57,uint8_t e56,uint8_t e55,uint8_t e54,uint8_t e53,uint8_t e52,uint8_t e51,uint8_t e50,uint8_t e49,uint8_t e48,uint8_t e47,uint8_t e46,uint8_t e45,uint8_t e44,uint8_t e43,uint8_t e42,uint8_t e41,uint8_t e40,uint8_t e39,uint8_t e38,uint8_t e37,uint8_t e36,uint8_t e35,uint8_t e34,uint8_t e33,uint8_t e32,uint8_t e31,uint8_t e30,uint8_t e29,uint8_t e28,uint8_t e27,uint8_t e26,uint8_t e25,uint8_t e24,uint8_t e23,uint8_t e22,uint8_t e21,uint8_t e20,uint8_t e19,uint8_t e18,uint8_t e17,uint8_t e16,uint8_t e15,uint8_t e14,uint8_t e13,uint8_t e12,uint8_t e11,uint8_t e10,uint8_t e9,uint8_t e8,uint8_t e7,uint8_t e6,uint8_t e5,uint8_t e4,uint8_t e3,uint8_t e2,uint8_t e1,uint8_t e0)
```

AST · строки 138–214

```
146 Объявляет — simde__m512i_private r_;
148 Записывает в r_.u8[ 0] значение e0
149 Записывает в r_.u8[ 1] значение e1
150 Записывает в r_.u8[ 2] значение e2
151 Записывает в r_.u8[ 3] значение e3
152 Записывает в r_.u8[ 4] значение e4
153 Записывает в r_.u8[ 5] значение e5
154 Записывает в r_.u8[ 6] значение e6
155 Записывает в r_.u8[ 7] значение e7
156 Записывает в r_.u8[ 8] значение e8
157 Записывает в r_.u8[ 9] значение e9
158 Записывает в r_.u8[10] значение e10
159 Записывает в r_.u8[11] значение e11
160 Записывает в r_.u8[12] значение e12
161 Записывает в r_.u8[13] значение e13
162 Записывает в r_.u8[14] значение e14
163 Записывает в r_.u8[15] значение e15
164 Записывает в r_.u8[16] значение e16
165 Записывает в r_.u8[17] значение e17
166 Записывает в r_.u8[18] значение e18
167 Записывает в r_.u8[19] значение e19
168 Записывает в r_.u8[20] значение e20
169 Записывает в r_.u8[21] значение e21
170 Записывает в r_.u8[22] значение e22
171 Записывает в r_.u8[23] значение e23
172 Записывает в r_.u8[24] значение e24
173 Записывает в r_.u8[25] значение e25
174 Записывает в r_.u8[26] значение e26
175 Записывает в r_.u8[27] значение e27
176 Записывает в r_.u8[28] значение e28
177 Записывает в r_.u8[29] значение e29
178 Записывает в r_.u8[30] значение e30
179 Записывает в r_.u8[31] значение e31
180 Записывает в r_.u8[32] значение e32
181 Записывает в r_.u8[33] значение e33
182 Записывает в r_.u8[34] значение e34
183 Записывает в r_.u8[35] значение e35
184 Записывает в r_.u8[36] значение e36
185 Записывает в r_.u8[37] значение e37
186 Записывает в r_.u8[38] значение e38
187 Записывает в r_.u8[39] значение e39
188 Записывает в r_.u8[40] значение e40
189 Записывает в r_.u8[41] значение e41
190 Записывает в r_.u8[42] значение e42
191 Записывает в r_.u8[43] значение e43
192 Записывает в r_.u8[44] значение e44
193 Записывает в r_.u8[45] значение e45
194 Записывает в r_.u8[46] значение e46
195 Записывает в r_.u8[47] значение e47
196 Записывает в r_.u8[48] значение e48
197 Записывает в r_.u8[49] значение e49
198 Записывает в r_.u8[50] значение e50
199 Записывает в r_.u8[51] значение e51
200 Записывает в r_.u8[52] значение e52
201 Записывает в r_.u8[53] значение e53
202 Записывает в r_.u8[54] значение e54
203 Записывает в r_.u8[55] значение e55
204 Записывает в r_.u8[56] значение e56
205 Записывает в r_.u8[57] значение e57
206 Записывает в r_.u8[58] значение e58
207 Записывает в r_.u8[59] значение e59
208 Записывает в r_.u8[60] значение e60
209 Записывает в r_.u8[61] значение e61
210 Записывает в r_.u8[62] значение e62
211 Записывает в r_.u8[63] значение e63
213 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104215"></a>

## simde_x_mm512_set_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 218 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set_epu16(uint16_t e31,uint16_t e30,uint16_t e29,uint16_t e28,uint16_t e27,uint16_t e26,uint16_t e25,uint16_t e24,uint16_t e23,uint16_t e22,uint16_t e21,uint16_t e20,uint16_t e19,uint16_t e18,uint16_t e17,uint16_t e16,uint16_t e15,uint16_t e14,uint16_t e13,uint16_t e12,uint16_t e11,uint16_t e10,uint16_t e9,uint16_t e8,uint16_t e7,uint16_t e6,uint16_t e5,uint16_t e4,uint16_t e3,uint16_t e2,uint16_t e1,uint16_t e0)
```

AST · строки 218–258

```
222 Объявляет — simde__m512i_private r_;
224 Записывает в r_.u16[ 0] значение e0
225 Записывает в r_.u16[ 1] значение e1
226 Записывает в r_.u16[ 2] значение e2
227 Записывает в r_.u16[ 3] значение e3
228 Записывает в r_.u16[ 4] значение e4
229 Записывает в r_.u16[ 5] значение e5
230 Записывает в r_.u16[ 6] значение e6
231 Записывает в r_.u16[ 7] значение e7
232 Записывает в r_.u16[ 8] значение e8
233 Записывает в r_.u16[ 9] значение e9
234 Записывает в r_.u16[10] значение e10
235 Записывает в r_.u16[11] значение e11
236 Записывает в r_.u16[12] значение e12
237 Записывает в r_.u16[13] значение e13
238 Записывает в r_.u16[14] значение e14
239 Записывает в r_.u16[15] значение e15
240 Записывает в r_.u16[16] значение e16
241 Записывает в r_.u16[17] значение e17
242 Записывает в r_.u16[18] значение e18
243 Записывает в r_.u16[19] значение e19
244 Записывает в r_.u16[20] значение e20
245 Записывает в r_.u16[21] значение e21
246 Записывает в r_.u16[22] значение e22
247 Записывает в r_.u16[23] значение e23
248 Записывает в r_.u16[24] значение e24
249 Записывает в r_.u16[25] значение e25
250 Записывает в r_.u16[26] значение e26
251 Записывает в r_.u16[27] значение e27
252 Записывает в r_.u16[28] значение e28
253 Записывает в r_.u16[29] значение e29
254 Записывает в r_.u16[30] значение e30
255 Записывает в r_.u16[31] значение e31
257 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104216"></a>

## simde_x_mm512_set_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set_epu32(uint32_t e15,uint32_t e14,uint32_t e13,uint32_t e12,uint32_t e11,uint32_t e10,uint32_t e9,uint32_t e8,uint32_t e7,uint32_t e6,uint32_t e5,uint32_t e4,uint32_t e3,uint32_t e2,uint32_t e1,uint32_t e0)
```

AST · строки 262–284

```
264 Объявляет — simde__m512i_private r_;
266 Записывает в r_.u32[ 0] значение e0
267 Записывает в r_.u32[ 1] значение e1
268 Записывает в r_.u32[ 2] значение e2
269 Записывает в r_.u32[ 3] значение e3
270 Записывает в r_.u32[ 4] значение e4
271 Записывает в r_.u32[ 5] значение e5
272 Записывает в r_.u32[ 6] значение e6
273 Записывает в r_.u32[ 7] значение e7
274 Записывает в r_.u32[ 8] значение e8
275 Записывает в r_.u32[ 9] значение e9
276 Записывает в r_.u32[10] значение e10
277 Записывает в r_.u32[11] значение e11
278 Записывает в r_.u32[12] значение e12
279 Записывает в r_.u32[13] значение e13
280 Записывает в r_.u32[14] значение e14
281 Записывает в r_.u32[15] значение e15
283 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104217"></a>

## simde_x_mm512_set_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set_epu64(uint64_t e7,uint64_t e6,uint64_t e5,uint64_t e4,uint64_t e3,uint64_t e2,uint64_t e1,uint64_t e0)
```

AST · строки 288–301

```
289 Объявляет — simde__m512i_private r_;
291 Записывает в r_.u64[ 0] значение e0
292 Записывает в r_.u64[ 1] значение e1
293 Записывает в r_.u64[ 2] значение e2
294 Записывает в r_.u64[ 3] значение e3
295 Записывает в r_.u64[ 4] значение e4
296 Записывает в r_.u64[ 5] значение e5
297 Записывает в r_.u64[ 6] значение e6
298 Записывает в r_.u64[ 7] значение e7
300 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104218"></a>

## simde_mm512_set_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 305 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_set_epi8(int8_t e63,int8_t e62,int8_t e61,int8_t e60,int8_t e59,int8_t e58,int8_t e57,int8_t e56,int8_t e55,int8_t e54,int8_t e53,int8_t e52,int8_t e51,int8_t e50,int8_t e49,int8_t e48,int8_t e47,int8_t e46,int8_t e45,int8_t e44,int8_t e43,int8_t e42,int8_t e41,int8_t e40,int8_t e39,int8_t e38,int8_t e37,int8_t e36,int8_t e35,int8_t e34,int8_t e33,int8_t e32,int8_t e31,int8_t e30,int8_t e29,int8_t e28,int8_t e27,int8_t e26,int8_t e25,int8_t e24,int8_t e23,int8_t e22,int8_t e21,int8_t e20,int8_t e19,int8_t e18,int8_t e17,int8_t e16,int8_t e15,int8_t e14,int8_t e13,int8_t e12,int8_t e11,int8_t e10,int8_t e9,int8_t e8,int8_t e7,int8_t e6,int8_t e5,int8_t e4,int8_t e3,int8_t e2,int8_t e1,int8_t e0)
```

AST · строки 305–394

```
313 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (HEDLEY_GCC_VERSION_CHECK(10,0,0) || SIMDE_DETECT_CLANG_VERSION_CHECK(5,0,0))
314   Возвращает _mm512_set_epi8( e63, e62, e61, e60, e59, e58, e57, e56, e55, e54, e53, e52, e51, e50, e49, e48, e47, e46, e45, e44, e43, e42, e41, e40, e39, e38, e37, e36, e35, e34, e33, e32, e31, e30, e29, e28, e27, e26, e25, e24, e23, e22, e21, e20, e19, e18, e17, e16, e15, e14, e13, e12, e11, e10, e9, e8, e7, e6, e5, e4, e3, e2, e1, e0 )
324   Ветка препроцессора — #else
325     Объявляет — simde__m512i_private r_;
327     Записывает в r_.i8[ 0] значение e0
328     Записывает в r_.i8[ 1] значение e1
329     Записывает в r_.i8[ 2] значение e2
330     Записывает в r_.i8[ 3] значение e3
331     Записывает в r_.i8[ 4] значение e4
332     Записывает в r_.i8[ 5] значение e5
333     Записывает в r_.i8[ 6] значение e6
334     Записывает в r_.i8[ 7] значение e7
335     Записывает в r_.i8[ 8] значение e8
336     Записывает в r_.i8[ 9] значение e9
337     Записывает в r_.i8[10] значение e10
338     Записывает в r_.i8[11] значение e11
339     Записывает в r_.i8[12] значение e12
340     Записывает в r_.i8[13] значение e13
341     Записывает в r_.i8[14] значение e14
342     Записывает в r_.i8[15] значение e15
343     Записывает в r_.i8[16] значение e16
344     Записывает в r_.i8[17] значение e17
345     Записывает в r_.i8[18] значение e18
346     Записывает в r_.i8[19] значение e19
347     Записывает в r_.i8[20] значение e20
348     Записывает в r_.i8[21] значение e21
349     Записывает в r_.i8[22] значение e22
350     Записывает в r_.i8[23] значение e23
351     Записывает в r_.i8[24] значение e24
352     Записывает в r_.i8[25] значение e25
353     Записывает в r_.i8[26] значение e26
354     Записывает в r_.i8[27] значение e27
355     Записывает в r_.i8[28] значение e28
356     Записывает в r_.i8[29] значение e29
357     Записывает в r_.i8[30] значение e30
358     Записывает в r_.i8[31] значение e31
359     Записывает в r_.i8[32] значение e32
360     Записывает в r_.i8[33] значение e33
361     Записывает в r_.i8[34] значение e34
362     Записывает в r_.i8[35] значение e35
363     Записывает в r_.i8[36] значение e36
364     Записывает в r_.i8[37] значение e37
365     Записывает в r_.i8[38] значение e38
366     Записывает в r_.i8[39] значение e39
367     Записывает в r_.i8[40] значение e40
368     Записывает в r_.i8[41] значение e41
369     Записывает в r_.i8[42] значение e42
370     Записывает в r_.i8[43] значение e43
371     Записывает в r_.i8[44] значение e44
372     Записывает в r_.i8[45] значение e45
373     Записывает в r_.i8[46] значение e46
374     Записывает в r_.i8[47] значение e47
375     Записывает в r_.i8[48] значение e48
376     Записывает в r_.i8[49] значение e49
377     Записывает в r_.i8[50] значение e50
378     Записывает в r_.i8[51] значение e51
379     Записывает в r_.i8[52] значение e52
380     Записывает в r_.i8[53] значение e53
381     Записывает в r_.i8[54] значение e54
382     Записывает в r_.i8[55] значение e55
383     Записывает в r_.i8[56] значение e56
384     Записывает в r_.i8[57] значение e57
385     Записывает в r_.i8[58] значение e58
386     Записывает в r_.i8[59] значение e59
387     Записывает в r_.i8[60] значение e60
388     Записывает в r_.i8[61] значение e61
389     Записывает в r_.i8[62] значение e62
390     Записывает в r_.i8[63] значение e63
392     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104219"></a>

## simde_x_mm512_set_m128i

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 402 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set_m128i(simde__m128i a,simde__m128i b,simde__m128i c,simde__m128i d)
```

AST с фрагментами · строки 402–416

```
403 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
404   Объявляет — SIMDE_ALIGN_TO_64 simde__m128i v[] = { d, c, b, a };
405   Возвращает simde_mm512_load_si512(HEDLEY_STATIC_CAST(__m512i *, HEDLEY_STATIC_CAST(void *, v)))
406   Ветка препроцессора — #else
407     Объявляет — simde__m512i_private r_;
409     Записывает в r_.m128i[0] значение d
410     Записывает в r_.m128i[1] значение c
411     Записывает в r_.m128i[2] значение b
412     Записывает в r_.m128i[3] значение a
414     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104220"></a>

## simde_x_mm512_set_m256i

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 420 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set_m256i(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 420–432

```
421 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
422   Вызывает SIMDE_ALIGN_LIKE_32(simde__m256i)
422   Объявляет — simde__m256i v[] = { b, a };
423   Возвращает simde_mm512_load_si512(HEDLEY_STATIC_CAST(__m512i *, HEDLEY_STATIC_CAST(void *, v)))
424   Ветка препроцессора — #else
425     Объявляет — simde__m512i_private r_;
427     Записывает в r_.m256i[0] значение b
428     Записывает в r_.m256i[1] значение a
430     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104221"></a>

## simde_mm512_set_ps

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 436 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_set_ps(simde_float32 e15,simde_float32 e14,simde_float32 e13,simde_float32 e12,simde_float32 e11,simde_float32 e10,simde_float32 e9,simde_float32 e8,simde_float32 e7,simde_float32 e6,simde_float32 e5,simde_float32 e4,simde_float32 e3,simde_float32 e2,simde_float32 e1,simde_float32 e0)
```

AST · строки 436–460

```
440 Объявляет — simde__m512_private r_;
442 Записывает в r_.f32[ 0] значение e0
443 Записывает в r_.f32[ 1] значение e1
444 Записывает в r_.f32[ 2] значение e2
445 Записывает в r_.f32[ 3] значение e3
446 Записывает в r_.f32[ 4] значение e4
447 Записывает в r_.f32[ 5] значение e5
448 Записывает в r_.f32[ 6] значение e6
449 Записывает в r_.f32[ 7] значение e7
450 Записывает в r_.f32[ 8] значение e8
451 Записывает в r_.f32[ 9] значение e9
452 Записывает в r_.f32[10] значение e10
453 Записывает в r_.f32[11] значение e11
454 Записывает в r_.f32[12] значение e12
455 Записывает в r_.f32[13] значение e13
456 Записывает в r_.f32[14] значение e14
457 Записывает в r_.f32[15] значение e15
459 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104222"></a>

## simde_mm512_set_pd

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 468 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_set_pd(simde_float64 e7,simde_float64 e6,simde_float64 e5,simde_float64 e4,simde_float64 e3,simde_float64 e2,simde_float64 e1,simde_float64 e0)
```

AST · строки 468–481

```
469 Объявляет — simde__m512d_private r_;
471 Записывает в r_.f64[0] значение e0
472 Записывает в r_.f64[1] значение e1
473 Записывает в r_.f64[2] значение e2
474 Записывает в r_.f64[3] значение e3
475 Записывает в r_.f64[4] значение e4
476 Записывает в r_.f64[5] значение e5
477 Записывает в r_.f64[6] значение e6
478 Записывает в r_.f64[7] значение e7
480 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104223"></a>

## simde_mm512_set_ph

Source/ThirdParty/simde/include/simde/x86/avx512/set.h, строка 489 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_set_ph(simde_float16 e31,simde_float16 e30,simde_float16 e29,simde_float16 e28,simde_float16 e27,simde_float16 e26,simde_float16 e25,simde_float16 e24,simde_float16 e23,simde_float16 e22,simde_float16 e21,simde_float16 e20,simde_float16 e19,simde_float16 e18,simde_float16 e17,simde_float16 e16,simde_float16 e15,simde_float16 e14,simde_float16 e13,simde_float16 e12,simde_float16 e11,simde_float16 e10,simde_float16 e9,simde_float16 e8,simde_float16 e7,simde_float16 e6,simde_float16 e5,simde_float16 e4,simde_float16 e3,simde_float16 e2,simde_float16 e1,simde_float16 e0)
```

AST · строки 489–529

```
493 Объявляет — simde__m512h_private r_;
495 Записывает в r_.f16[0] значение e0
496 Записывает в r_.f16[1] значение e1
497 Записывает в r_.f16[2] значение e2
498 Записывает в r_.f16[3] значение e3
499 Записывает в r_.f16[4] значение e4
500 Записывает в r_.f16[5] значение e5
501 Записывает в r_.f16[6] значение e6
502 Записывает в r_.f16[7] значение e7
503 Записывает в r_.f16[8] значение e8
504 Записывает в r_.f16[9] значение e9
505 Записывает в r_.f16[10] значение e10
506 Записывает в r_.f16[11] значение e11
507 Записывает в r_.f16[12] значение e12
508 Записывает в r_.f16[13] значение e13
509 Записывает в r_.f16[14] значение e14
510 Записывает в r_.f16[15] значение e15
511 Записывает в r_.f16[16] значение e16
512 Записывает в r_.f16[17] значение e17
513 Записывает в r_.f16[18] значение e18
514 Записывает в r_.f16[19] значение e19
515 Записывает в r_.f16[20] значение e20
516 Записывает в r_.f16[21] значение e21
517 Записывает в r_.f16[22] значение e22
518 Записывает в r_.f16[23] значение e23
519 Записывает в r_.f16[24] значение e24
520 Записывает в r_.f16[25] значение e25
521 Записывает в r_.f16[26] значение e26
522 Записывает в r_.f16[27] значение e27
523 Записывает в r_.f16[28] значение e28
524 Записывает в r_.f16[29] значение e29
525 Записывает в r_.f16[30] значение e30
526 Записывает в r_.f16[31] значение e31
528 Возвращает simde__m512h_from_private(r_)
```

<a id="sym-2104224"></a>

## simde_mm512_set1_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 40 · function

```
simde_mm512_set1_epi8(int8_t a)
```

AST с фрагментами · строки 40–53

```
41 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
42   Возвращает _mm512_set1_epi8(a)
43   Ветка препроцессора — #else
44     Объявляет — simde__m512i_private r_;
46     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
47     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
47     Фрагмент с неоднозначным синтаксисом — i++)
48     Записывает в r_.i8[i] значение a
51     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104225"></a>

## simde_mm512_mask_set1_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_set1_epi8(simde__m512i src,simde__mmask64 k,int8_t a)
```

AST · строки 61–67

```
62 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
63   Возвращает _mm512_mask_set1_epi8(src, k, a)
64   Ветка препроцессора — #else
65     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_set1_epi8(a))
```

<a id="sym-2104226"></a>

## simde_mm512_maskz_set1_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_set1_epi8(simde__mmask64 k,int8_t a)
```

AST · строки 75–81

```
76 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
77   Возвращает _mm512_maskz_set1_epi8(k, a)
78   Ветка препроцессора — #else
79     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_set1_epi8(a))
```

<a id="sym-2104227"></a>

## simde_mm512_set1_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_set1_epi16(int16_t a)
```

AST с фрагментами · строки 89–102

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
91   Возвращает _mm512_set1_epi16(a)
92   Ветка препроцессора — #else
93     Объявляет — simde__m512i_private r_;
95     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
96     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
96     Фрагмент с неоднозначным синтаксисом — i++)
97     Записывает в r_.i16[i] значение a
100     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104228"></a>

## simde_mm512_mask_set1_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_set1_epi16(simde__m512i src,simde__mmask32 k,int16_t a)
```

AST · строки 110–116

```
111 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
112   Возвращает _mm512_mask_set1_epi16(src, k, a)
113   Ветка препроцессора — #else
114     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_set1_epi16(a))
```

<a id="sym-2104229"></a>

## simde_mm512_maskz_set1_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_set1_epi16(simde__mmask32 k,int16_t a)
```

AST · строки 124–130

```
125 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
126   Возвращает _mm512_maskz_set1_epi16(k, a)
127   Ветка препроцессора — #else
128     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_set1_epi16(a))
```

<a id="sym-2104230"></a>

## simde_mm512_set1_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_set1_epi32(int32_t a)
```

AST с фрагментами · строки 138–151

```
139 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
140   Возвращает _mm512_set1_epi32(a)
141   Ветка препроцессора — #else
142     Объявляет — simde__m512i_private r_;
144     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
145     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
145     Фрагмент с неоднозначным синтаксисом — i++)
146     Записывает в r_.i32[i] значение a
149     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104231"></a>

## simde_mm512_mask_set1_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_set1_epi32(simde__m512i src,simde__mmask16 k,int32_t a)
```

AST · строки 159–165

```
160 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
161   Возвращает _mm512_mask_set1_epi32(src, k, a)
162   Ветка препроцессора — #else
163     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_set1_epi32(a))
```

<a id="sym-2104232"></a>

## simde_mm512_maskz_set1_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_set1_epi32(simde__mmask16 k,int32_t a)
```

AST · строки 173–179

```
174 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
175   Возвращает _mm512_maskz_set1_epi32(k, a)
176   Ветка препроцессора — #else
177     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_set1_epi32(a))
```

<a id="sym-2104233"></a>

## simde_mm512_set1_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_set1_epi64(int64_t a)
```

AST с фрагментами · строки 187–200

```
188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
189   Возвращает _mm512_set1_epi64(a)
190   Ветка препроцессора — #else
191     Объявляет — simde__m512i_private r_;
193     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
194     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
194     Фрагмент с неоднозначным синтаксисом — i++)
195     Записывает в r_.i64[i] значение a
198     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104234"></a>

## simde_mm512_mask_set1_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 208 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_set1_epi64(simde__m512i src,simde__mmask8 k,int64_t a)
```

AST · строки 208–214

```
209 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
210   Возвращает _mm512_mask_set1_epi64(src, k, a)
211   Ветка препроцессора — #else
212     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_set1_epi64(a))
```

<a id="sym-2104235"></a>

## simde_mm512_maskz_set1_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_set1_epi64(simde__mmask8 k,int64_t a)
```

AST · строки 222–228

```
223 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
224   Возвращает _mm512_maskz_set1_epi64(k, a)
225   Ветка препроцессора — #else
226     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_set1_epi64(a))
```

<a id="sym-2104236"></a>

## simde_x_mm512_set1_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set1_epu8(uint8_t a)
```

AST с фрагментами · строки 236–245

```
237 Объявляет — simde__m512i_private r_;
239 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
240 Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
240 Фрагмент с неоднозначным синтаксисом — i++)
241 Записывает в r_.u8[i] значение a
244 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104237"></a>

## simde_x_mm512_set1_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 249 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set1_epu16(uint16_t a)
```

AST с фрагментами · строки 249–258

```
250 Объявляет — simde__m512i_private r_;
252 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
253 Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
253 Фрагмент с неоднозначным синтаксисом — i++)
254 Записывает в r_.u16[i] значение a
257 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104238"></a>

## simde_x_mm512_set1_epu32

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set1_epu32(uint32_t a)
```

AST с фрагментами · строки 262–271

```
263 Объявляет — simde__m512i_private r_;
265 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266 Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
266 Фрагмент с неоднозначным синтаксисом — i++)
267 Записывает в r_.u32[i] значение a
270 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104239"></a>

## simde_x_mm512_set1_epu64

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 275 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_set1_epu64(uint64_t a)
```

AST с фрагментами · строки 275–284

```
276 Объявляет — simde__m512i_private r_;
278 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
279 Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
279 Фрагмент с неоднозначным синтаксисом — i++)
280 Записывает в r_.u64[i] значение a
283 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104240"></a>

## simde_mm512_set1_ps

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_set1_ps(simde_float32 a)
```

AST с фрагментами · строки 288–301

```
289 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
290   Возвращает _mm512_set1_ps(a)
291   Ветка препроцессора — #else
292     Объявляет — simde__m512_private r_;
294     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
295     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
295     Фрагмент с неоднозначным синтаксисом — i++)
296     Записывает в r_.f32[i] значение a
299     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104241"></a>

## simde_mm512_set1_pd

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_set1_pd(simde_float64 a)
```

AST с фрагментами · строки 309–322

```
310 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
311   Возвращает _mm512_set1_pd(a)
312   Ветка препроцессора — #else
313     Объявляет — simde__m512d_private r_;
315     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
316     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
316     Фрагмент с неоднозначным синтаксисом — i++)
317     Записывает в r_.f64[i] значение a
320     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104242"></a>

## simde_mm512_set1_ph

Source/ThirdParty/simde/include/simde/x86/avx512/set1.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_set1_ph(simde_float16 a)
```

AST с фрагментами · строки 330–343

```
331 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
332   Возвращает _mm512_set1_ph(a)
333   Ветка препроцессора — #else
334     Объявляет — simde__m512h_private r_;
336     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
337     Операция — i < (sizeof(r_.f16) / sizeof(r_.f16[0]))
337     Фрагмент с неоднозначным синтаксисом — i++)
338     Записывает в r_.f16[i] значение a
341     Возвращает simde__m512h_from_private(r_)
```

<a id="sym-2104243"></a>

## simde_mm512_set4_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/set4.h, строка 39 · function

```
simde_mm512_set4_epi32(int32_t d,int32_t c,int32_t b,int32_t a)
```

AST · строки 39–60

```
40 Объявляет — simde__m512i_private r_;
42 Записывает в r_.i32[ 0] значение a
43 Записывает в r_.i32[ 1] значение b
44 Записывает в r_.i32[ 2] значение c
45 Записывает в r_.i32[ 3] значение d
46 Записывает в r_.i32[ 4] значение a
47 Записывает в r_.i32[ 5] значение b
48 Записывает в r_.i32[ 6] значение c
49 Записывает в r_.i32[ 7] значение d
50 Записывает в r_.i32[ 8] значение a
51 Записывает в r_.i32[ 9] значение b
52 Записывает в r_.i32[10] значение c
53 Записывает в r_.i32[11] значение d
54 Записывает в r_.i32[12] значение a
55 Записывает в r_.i32[13] значение b
56 Записывает в r_.i32[14] значение c
57 Записывает в r_.i32[15] значение d
59 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104244"></a>

## simde_mm512_set4_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/set4.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_set4_epi64(int64_t d,int64_t c,int64_t b,int64_t a)
```

AST · строки 68–81

```
69 Объявляет — simde__m512i_private r_;
71 Записывает в r_.i64[0] значение a
72 Записывает в r_.i64[1] значение b
73 Записывает в r_.i64[2] значение c
74 Записывает в r_.i64[3] значение d
75 Записывает в r_.i64[4] значение a
76 Записывает в r_.i64[5] значение b
77 Записывает в r_.i64[6] значение c
78 Записывает в r_.i64[7] значение d
80 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104245"></a>

## simde_mm512_set4_ps

Source/ThirdParty/simde/include/simde/x86/avx512/set4.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_set4_ps(simde_float32 d,simde_float32 c,simde_float32 b,simde_float32 a)
```

AST · строки 89–110

```
90 Объявляет — simde__m512_private r_;
92 Записывает в r_.f32[ 0] значение a
93 Записывает в r_.f32[ 1] значение b
94 Записывает в r_.f32[ 2] значение c
95 Записывает в r_.f32[ 3] значение d
96 Записывает в r_.f32[ 4] значение a
97 Записывает в r_.f32[ 5] значение b
98 Записывает в r_.f32[ 6] значение c
99 Записывает в r_.f32[ 7] значение d
100 Записывает в r_.f32[ 8] значение a
101 Записывает в r_.f32[ 9] значение b
102 Записывает в r_.f32[10] значение c
103 Записывает в r_.f32[11] значение d
104 Записывает в r_.f32[12] значение a
105 Записывает в r_.f32[13] значение b
106 Записывает в r_.f32[14] значение c
107 Записывает в r_.f32[15] значение d
109 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104246"></a>

## simde_mm512_set4_pd

Source/ThirdParty/simde/include/simde/x86/avx512/set4.h, строка 118 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_set4_pd(simde_float64 d,simde_float64 c,simde_float64 b,simde_float64 a)
```

AST · строки 118–131

```
119 Объявляет — simde__m512d_private r_;
121 Записывает в r_.f64[0] значение a
122 Записывает в r_.f64[1] значение b
123 Записывает в r_.f64[2] значение c
124 Записывает в r_.f64[3] значение d
125 Записывает в r_.f64[4] значение a
126 Записывает в r_.f64[5] значение b
127 Записывает в r_.f64[6] значение c
128 Записывает в r_.f64[7] значение d
130 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104247"></a>

## simde_x_mm512_setone_si512

Source/ThirdParty/simde/include/simde/x86/avx512/setone.h, строка 39 · function

```
simde_x_mm512_setone_si512(void)
```

AST с фрагментами · строки 39–48

```
40 Объявляет — simde__m512i_private r_;
42 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
43 Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
43 Фрагмент с неоднозначным синтаксисом — i++)
44 Записывает в r_.i32f[i] значение ~HEDLEY_STATIC_CAST(int_fast32_t, 0)
47 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104248"></a>

## simde_x_mm512_setone_ps

Source/ThirdParty/simde/include/simde/x86/avx512/setone.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_x_mm512_setone_ps(void)
```

AST · строки 53–55

```
54 Возвращает simde_mm512_castsi512_ps(simde_x_mm512_setone_si512())
```

<a id="sym-2104249"></a>

## simde_x_mm512_setone_pd

Source/ThirdParty/simde/include/simde/x86/avx512/setone.h, строка 59 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_x_mm512_setone_pd(void)
```

AST · строки 59–61

```
60 Возвращает simde_mm512_castsi512_pd(simde_x_mm512_setone_si512())
```

<a id="sym-2104250"></a>

## simde_x_mm512_setone_ph

Source/ThirdParty/simde/include/simde/x86/avx512/setone.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_x_mm512_setone_ph(void)
```

AST · строки 65–67

```
66 Возвращает simde_mm512_castsi512_ph(simde_x_mm512_setone_si512())
```

<a id="sym-2104251"></a>

## simde_mm512_setr_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/setr.h, строка 39 · function

```
simde_mm512_setr_epi32(int32_t e15,int32_t e14,int32_t e13,int32_t e12,int32_t e11,int32_t e10,int32_t e9,int32_t e8,int32_t e7,int32_t e6,int32_t e5,int32_t e4,int32_t e3,int32_t e2,int32_t e1,int32_t e0)
```

AST · строки 39–61

```
41 Объявляет — simde__m512i_private r_;
43 Записывает в r_.i32[ 0] значение e15
44 Записывает в r_.i32[ 1] значение e14
45 Записывает в r_.i32[ 2] значение e13
46 Записывает в r_.i32[ 3] значение e12
47 Записывает в r_.i32[ 4] значение e11
48 Записывает в r_.i32[ 5] значение e10
49 Записывает в r_.i32[ 6] значение e9
50 Записывает в r_.i32[ 7] значение e8
51 Записывает в r_.i32[ 8] значение e7
52 Записывает в r_.i32[ 9] значение e6
53 Записывает в r_.i32[10] значение e5
54 Записывает в r_.i32[11] значение e4
55 Записывает в r_.i32[12] значение e3
56 Записывает в r_.i32[13] значение e2
57 Записывает в r_.i32[14] значение e1
58 Записывает в r_.i32[15] значение e0
60 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104252"></a>

## simde_mm512_setr_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/setr.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_setr_epi64(int64_t e7,int64_t e6,int64_t e5,int64_t e4,int64_t e3,int64_t e2,int64_t e1,int64_t e0)
```

AST · строки 69–82

```
70 Объявляет — simde__m512i_private r_;
72 Записывает в r_.i64[0] значение e7
73 Записывает в r_.i64[1] значение e6
74 Записывает в r_.i64[2] значение e5
75 Записывает в r_.i64[3] значение e4
76 Записывает в r_.i64[4] значение e3
77 Записывает в r_.i64[5] значение e2
78 Записывает в r_.i64[6] значение e1
79 Записывает в r_.i64[7] значение e0
81 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104253"></a>

## simde_mm512_setr_ps

Source/ThirdParty/simde/include/simde/x86/avx512/setr.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_setr_ps(simde_float32 e15,simde_float32 e14,simde_float32 e13,simde_float32 e12,simde_float32 e11,simde_float32 e10,simde_float32 e9,simde_float32 e8,simde_float32 e7,simde_float32 e6,simde_float32 e5,simde_float32 e4,simde_float32 e3,simde_float32 e2,simde_float32 e1,simde_float32 e0)
```

AST · строки 90–114

```
94 Объявляет — simde__m512_private r_;
96 Записывает в r_.f32[ 0] значение e15
97 Записывает в r_.f32[ 1] значение e14
98 Записывает в r_.f32[ 2] значение e13
99 Записывает в r_.f32[ 3] значение e12
100 Записывает в r_.f32[ 4] значение e11
101 Записывает в r_.f32[ 5] значение e10
102 Записывает в r_.f32[ 6] значение e9
103 Записывает в r_.f32[ 7] значение e8
104 Записывает в r_.f32[ 8] значение e7
105 Записывает в r_.f32[ 9] значение e6
106 Записывает в r_.f32[10] значение e5
107 Записывает в r_.f32[11] значение e4
108 Записывает в r_.f32[12] значение e3
109 Записывает в r_.f32[13] значение e2
110 Записывает в r_.f32[14] значение e1
111 Записывает в r_.f32[15] значение e0
113 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104254"></a>

## simde_mm512_setr_pd

Source/ThirdParty/simde/include/simde/x86/avx512/setr.h, строка 122 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_setr_pd(simde_float64 e7,simde_float64 e6,simde_float64 e5,simde_float64 e4,simde_float64 e3,simde_float64 e2,simde_float64 e1,simde_float64 e0)
```

AST · строки 122–135

```
123 Объявляет — simde__m512d_private r_;
125 Записывает в r_.f64[0] значение e7
126 Записывает в r_.f64[1] значение e6
127 Записывает в r_.f64[2] значение e5
128 Записывает в r_.f64[3] значение e4
129 Записывает в r_.f64[4] значение e3
130 Записывает в r_.f64[5] значение e2
131 Записывает в r_.f64[6] значение e1
132 Записывает в r_.f64[7] значение e0
134 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104255"></a>

## simde_mm512_setr4_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/setr4.h, строка 39 · function

```
simde_mm512_setr4_epi32(int32_t d,int32_t c,int32_t b,int32_t a)
```

AST · строки 39–60

```
40 Объявляет — simde__m512i_private r_;
42 Записывает в r_.i32[ 0] значение d
43 Записывает в r_.i32[ 1] значение c
44 Записывает в r_.i32[ 2] значение b
45 Записывает в r_.i32[ 3] значение a
46 Записывает в r_.i32[ 4] значение d
47 Записывает в r_.i32[ 5] значение c
48 Записывает в r_.i32[ 6] значение b
49 Записывает в r_.i32[ 7] значение a
50 Записывает в r_.i32[ 8] значение d
51 Записывает в r_.i32[ 9] значение c
52 Записывает в r_.i32[10] значение b
53 Записывает в r_.i32[11] значение a
54 Записывает в r_.i32[12] значение d
55 Записывает в r_.i32[13] значение c
56 Записывает в r_.i32[14] значение b
57 Записывает в r_.i32[15] значение a
59 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104256"></a>

## simde_mm512_setr4_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/setr4.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_setr4_epi64(int64_t d,int64_t c,int64_t b,int64_t a)
```

AST · строки 68–81

```
69 Объявляет — simde__m512i_private r_;
71 Записывает в r_.i64[0] значение d
72 Записывает в r_.i64[1] значение c
73 Записывает в r_.i64[2] значение b
74 Записывает в r_.i64[3] значение a
75 Записывает в r_.i64[4] значение d
76 Записывает в r_.i64[5] значение c
77 Записывает в r_.i64[6] значение b
78 Записывает в r_.i64[7] значение a
80 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104257"></a>

## simde_mm512_setr4_ps

Source/ThirdParty/simde/include/simde/x86/avx512/setr4.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_setr4_ps(simde_float32 d,simde_float32 c,simde_float32 b,simde_float32 a)
```

AST · строки 89–110

```
90 Объявляет — simde__m512_private r_;
92 Записывает в r_.f32[ 0] значение d
93 Записывает в r_.f32[ 1] значение c
94 Записывает в r_.f32[ 2] значение b
95 Записывает в r_.f32[ 3] значение a
96 Записывает в r_.f32[ 4] значение d
97 Записывает в r_.f32[ 5] значение c
98 Записывает в r_.f32[ 6] значение b
99 Записывает в r_.f32[ 7] значение a
100 Записывает в r_.f32[ 8] значение d
101 Записывает в r_.f32[ 9] значение c
102 Записывает в r_.f32[10] значение b
103 Записывает в r_.f32[11] значение a
104 Записывает в r_.f32[12] значение d
105 Записывает в r_.f32[13] значение c
106 Записывает в r_.f32[14] значение b
107 Записывает в r_.f32[15] значение a
109 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104258"></a>

## simde_mm512_setr4_pd

Source/ThirdParty/simde/include/simde/x86/avx512/setr4.h, строка 118 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_setr4_pd(simde_float64 d,simde_float64 c,simde_float64 b,simde_float64 a)
```

AST · строки 118–131

```
119 Объявляет — simde__m512d_private r_;
121 Записывает в r_.f64[0] значение d
122 Записывает в r_.f64[1] значение c
123 Записывает в r_.f64[2] значение b
124 Записывает в r_.f64[3] значение a
125 Записывает в r_.f64[4] значение d
126 Записывает в r_.f64[5] значение c
127 Записывает в r_.f64[6] значение b
128 Записывает в r_.f64[7] значение a
130 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104259"></a>

## simde_mm512_setzero_si512

Source/ThirdParty/simde/include/simde/x86/avx512/setzero.h, строка 42 · function

```
simde_mm512_setzero_si512(void)
```

AST · строки 42–50

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
44   Возвращает _mm512_setzero_si512()
45   Ветка препроцессора — #else
46     Объявляет — simde__m512i r;
47     Вызывает simde_memset(&r, 0, sizeof(r))
48     Возвращает r
```

<a id="sym-2104260"></a>

## simde_mm512_setzero_ps

Source/ThirdParty/simde/include/simde/x86/avx512/setzero.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_setzero_ps(void)
```

AST · строки 61–67

```
62 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
63   Возвращает _mm512_setzero_ps()
64   Ветка препроцессора — #else
65     Возвращает simde_mm512_castsi512_ps(simde_mm512_setzero_si512())
```

<a id="sym-2104261"></a>

## simde_mm512_setzero_pd

Source/ThirdParty/simde/include/simde/x86/avx512/setzero.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_setzero_pd(void)
```

AST · строки 75–81

```
76 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
77   Возвращает _mm512_setzero_pd()
78   Ветка препроцессора — #else
79     Возвращает simde_mm512_castsi512_pd(simde_mm512_setzero_si512())
```

<a id="sym-2104262"></a>

## simde_mm512_setzero_ph

Source/ThirdParty/simde/include/simde/x86/avx512/setzero.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde_mm512_setzero_ph(void)
```

AST · строки 89–95

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
91   Возвращает _mm512_setzero_ph()
92   Ветка препроцессора — #else
93     Возвращает simde_mm512_castsi512_ph(simde_mm512_setzero_si512())
```

<a id="sym-2104263"></a>

## simde_mm_shldv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/shldv.h, строка 13 · function

```
simde_mm_shldv_epi32(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 13–148

```
14 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VBMI2_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
15   Возвращает _mm_shldv_epi32(a, b, c)
16   Ветка препроцессора — #else
17     Объявляет — simde__m128i_private r_;
19     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
20       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
25       Объявляет — uint64x2_t values_lo = vreinterpretq_u64_u32(vzip1q_u32(b_.neon_u32, a_.neon_u32)), values_hi = vreinterpretq_u64_u32(vzip2q_u32(b_.neon_u32, a_.neon_u32));
29       Объявляет — int32x4_t count = vandq_s32(c_.neon_i32, vdupq_n_s32(31));
31       Записывает в values_lo значение vshlq_u64(values_lo, vmovl_s32(vget_low_s32(count)))
32       Записывает в values_hi значение vshlq_u64(values_hi, vmovl_high_s32(count))
34       Записывает в r_.neon_u32 значение vuzp2q_u32( vreinterpretq_u32_u64(values_lo), vreinterpretq_u32_u64(values_hi) )
39       Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
40         Объявляет — simde__m256i tmp1, lo = simde_mm256_castps_si256( simde_mm256_unpacklo_ps( simde_mm256_castsi256_ps(simde_mm256_castsi128_si256(b)), simde_mm256_castsi256_ps(simde_mm256_castsi128_si256(a)) ) ), hi = simde_mm256_castps_si256( simde_mm256_unpackhi_ps( simde_mm256_castsi256_ps(simde_mm256_castsi128_si256(b)), simde_mm256_castsi256_ps(simde_mm256_castsi128_si256(a)) ) ), tmp2 = simde_mm256_castpd_si256( simde_mm256_permute2f128_pd( simde_mm256_castsi256_pd(lo), simde_mm256_castsi256_pd(hi), 32 ) );
65         Записывает в tmp2 значение simde_mm256_sllv_epi64( tmp2, simde_mm256_cvtepi32_epi64( simde_mm_and_si128( c, simde_mm_set1_epi32(31) ) ) )
76         Записывает в tmp1 значение simde_mm256_castpd_si256( simde_mm256_permute2f128_pd( simde_mm256_castsi256_pd(tmp2), simde_mm256_castsi256_pd(tmp2), 1 ) )
85         Записывает в r_ значение simde__m128i_to_private( simde_mm256_castsi256_si128( simde_mm256_castps_si256( simde_mm256_shuffle_ps( simde_mm256_castsi256_ps(tmp2), simde_mm256_castsi256_ps(tmp1), 221 ) ) ) )
97         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
98           Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c), lo = simde__m128i_to_private(simde_mm_unpacklo_epi32(b, a)), hi = simde__m128i_to_private(simde_mm_unpackhi_epi32(b, a));
103           Объявляет — size_t halfway = (sizeof(r_.u32) / sizeof(r_.u32[0]) / 2);
104           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
105           Операция — i < halfway
105           Фрагмент с неоднозначным синтаксисом — i++)
106           Обновляет lo.u64[i] операцией <<= с (c_.u32[i] & 31)
107           Обновляет hi.u64[i] операцией <<= с (c_.u32[halfway + i] & 31)
110           Записывает в r_ значение simde__m128i_to_private( simde_mm_castps_si128( simde_mm_shuffle_ps( simde_mm_castsi128_ps(simde__m128i_from_private(lo)), simde_mm_castsi128_ps(simde__m128i_from_private(hi)), 221) ) )
119           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_SHUFFLE_VECTOR_) && defined(SIMDE_CONVERT_VECTOR_) && (SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE)
120             Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c);
122             Объявляет — simde__m256i_private a_ = simde__m256i_to_private(simde_mm256_castsi128_si256(a)), b_ = simde__m256i_to_private(simde_mm256_castsi128_si256(b)), tmp1, tmp2;
128             Записывает в tmp1.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(tmp1.u64), SIMDE_SHUFFLE_VECTOR_(32, 32, b_.i32, a_.i32, 0, 8, 1, 9, 2, 10, 3, 11))
129             Вызывает SIMDE_CONVERT_VECTOR_(tmp2.u64, c_.u32)
131             Обновляет tmp1.u64 операцией <<= с (tmp2.u64 & 31)
133             Записывает в r_.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 16, tmp1.m128i_private[0].i32, tmp1.m128i_private[1].i32, 1, 3, 5, 7)
134             Ветка препроцессора — #else
135               Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
140               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
141               Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
141               Фрагмент с неоднозначным синтаксисом — i++)
142               Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, (((HEDLEY_STATIC_CAST(uint64_t, a_.u32[i]) << 32) | b_.u32[i]) << (c_.u32[i] & 31)) >> 32)
146     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104264"></a>

## simde_mm512_shuffle_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/shuffle.h, строка 43 · function

```
simde_mm512_shuffle_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 43–65

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
45   Возвращает _mm512_shuffle_epi8(a, b)
46   Ветка препроцессора — #else
47     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
52     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
53       Цикл — for (size_t i = 0 ; i < (sizeof(a_.m256i) / sizeof(a_.m256i[0])) ; i++)
54         Записывает в r_.m256i[i] значение simde_mm256_shuffle_epi8(a_.m256i[i], b_.m256i[i])
56       Ветка препроцессора — #else
57         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
58         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
58         Фрагмент с неоднозначным синтаксисом — i++)
59         Записывает в r_.i8[i] значение (b_.i8[i] & 0x80) ? 0 : a_.i8[(b_.i8[i] & 0x0f) + (i & 0x30)]
63     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104265"></a>

## simde_mm512_mask_shuffle_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/shuffle.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_shuffle_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 73–79

```
74 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
75   Возвращает _mm512_mask_shuffle_epi8(src, k, a, b)
76   Ветка препроцессора — #else
77     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_shuffle_epi8(a, b))
```

<a id="sym-2104266"></a>

## simde_mm512_maskz_shuffle_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/shuffle.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_shuffle_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 87–93

```
88 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
89   Возвращает _mm512_maskz_shuffle_epi8(k, a, b)
90   Ветка препроцессора — #else
91     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_shuffle_epi8(a, b))
```

<a id="sym-2104267"></a>

## simde_mm256_shuffle_i32x4

Source/ThirdParty/simde/include/simde/x86/avx512/shuffle.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_shuffle_i32x4(simde__m256i a,simde__m256i b,const int imm8)
```

Границы Ctags · строки 130–141

```
132 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
137 Записывает в r_.m128i[0] значение a_.m128i[ imm8 & 1]
138 Записывает в r_.m128i[1] значение b_.m128i[(imm8 >> 1) & 1]
140 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104268"></a>

## simde_mm512_shuffle_i32x4

Source/ThirdParty/simde/include/simde/x86/avx512/shuffle.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_shuffle_i32x4(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags · строки 167–180

```
169 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
174 Записывает в r_.m128i[0] значение a_.m128i[ imm8 & 3]
175 Записывает в r_.m128i[1] значение a_.m128i[(imm8 >> 2) & 3]
176 Записывает в r_.m128i[2] значение b_.m128i[(imm8 >> 4) & 3]
177 Записывает в r_.m128i[3] значение b_.m128i[(imm8 >> 6) & 3]
179 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104269"></a>

## simde_mm512_shuffle_ps

Source/ThirdParty/simde/include/simde/x86/avx512/shuffle.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_shuffle_ps(simde__m512 a,simde__m512 b,int imm8)
```

Границы Ctags с фрагментами · строки 251–268

```
253 Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
258 Объявляет — const size_t halfway = (sizeof(r_.m128_private[0].f32) / sizeof(r_.m128_private[0].f32[0]) / 2);
259 Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128_private) / sizeof(r_.m128_private[0])) ; i++)
260   Объявляет — SIMDE_VECTORIZE for (size_t j = 0 ;
261   Операция — j < halfway
261   Фрагмент с неоднозначным синтаксисом — j++)
262   Записывает в r_.m128_private[i].f32[j] значение a_.m128_private[i].f32[(imm8 >> (j * 2)) & 3]
263   Записывает в r_.m128_private[i].f32[halfway + j] значение b_.m128_private[i].f32[(imm8 >> ((halfway + j) * 2)) & 3]
267 Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104270"></a>

## simde_mm512_shuffle_pd

Source/ThirdParty/simde/include/simde/x86/avx512/shuffle.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_shuffle_pd(simde__m512d a,simde__m512d b,int imm8)
```

Границы Ctags с фрагментами · строки 277–291

```
279 Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
284 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
285 Операция — i < ((sizeof(r_.f64) / sizeof(r_.f64[0])) / 2)
285 Фрагмент с неоднозначным синтаксисом — i++)
286 Записывает в r_.f64[i * 2] значение (imm8 & ( 1 << (i*2) )) ? a_.f64[i * 2 + 1]: a_.f64[i * 2]
287 Записывает в r_.f64[i * 2 + 1] значение (imm8 & ( 1 << (i*2+1) )) ? b_.f64[i * 2 + 1]: b_.f64[i * 2]
290 Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104271"></a>

## simde_mm512_sll_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 42 · function

```
simde_mm512_sll_epi16(simde__m512i a,simde__m128i count)
```

AST с фрагментами · строки 42–74

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
44   Возвращает _mm512_sll_epi16(a, count)
45   Ветка препроцессора — #else
46     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
50     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
51       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
52         Записывает в r_.m256i[i] значение simde_mm256_sll_epi16(a_.m256i[i], count)
54       Ветка препроцессора — #else
55         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
58         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
59         Если (shift > 15)
60           Возвращает simde_mm512_setzero_si512()
62         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
63           Записывает в r_.i16 значение a_.i16 << HEDLEY_STATIC_CAST(int16_t, shift)
64           Ветка препроцессора — #else
65             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
66             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
66             Фрагмент с неоднозначным синтаксисом — i++)
67             Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i16[i] << (shift))
72     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104272"></a>

## simde_mm512_mask_sll_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_sll_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m128i count)
```

AST · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_X86_AVX51BW_NATIVE)
84   Возвращает _mm512_mask_sll_epi16(src, k, a, count)
85   Ветка препроцессора — #else
86     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_sll_epi16(a, count))
```

<a id="sym-2104273"></a>

## simde_mm512_maskz_sll_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_sll_epi16(simde__mmask32 k,simde__m512i a,simde__m128i count)
```

AST · строки 96–102

```
97 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
98   Возвращает _mm512_maskz_sll_epi16(k, a, count)
99   Ветка препроцессора — #else
100     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_sll_epi16(a, count))
```

<a id="sym-2104274"></a>

## simde_mm512_sll_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_sll_epi32(simde__m512i a,simde__m128i count)
```

AST с фрагментами · строки 110–142

```
111 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
112   Возвращает _mm512_sll_epi32(a, count)
113   Ветка препроцессора — #else
114     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
118     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
119       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
120         Записывает в r_.m256i[i] значение simde_mm256_sll_epi32(a_.m256i[i], count)
122       Ветка препроцессора — #else
123         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
126         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
127         Если (shift > 31)
128           Возвращает simde_mm512_setzero_si512()
130         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
131           Записывает в r_.i32 значение a_.i32 << HEDLEY_STATIC_CAST(int32_t, shift)
132           Ветка препроцессора — #else
133             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
134             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
134             Фрагмент с неоднозначным синтаксисом — i++)
135             Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i32[i] << (shift))
140     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104275"></a>

## simde_mm512_mask_sll_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 150 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_sll_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m128i b)
```

AST · строки 150–156

```
151 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
152   Возвращает _mm512_mask_sll_epi32(src, k, a, b)
153   Ветка препроцессора — #else
154     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_sll_epi32(a, b))
```

<a id="sym-2104276"></a>

## simde_mm512_maskz_sll_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_sll_epi32(simde__mmask16 k,simde__m512i a,simde__m128i b)
```

AST · строки 164–170

```
165 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
166   Возвращает _mm512_maskz_sll_epi32(k, a, b)
167   Ветка препроцессора — #else
168     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_sll_epi32(a, b))
```

<a id="sym-2104277"></a>

## simde_mm512_sll_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 178 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_sll_epi64(simde__m512i a,simde__m128i count)
```

AST с фрагментами · строки 178–210

```
179 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
180   Возвращает _mm512_sll_epi64(a, count)
181   Ветка препроцессора — #else
182     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
186     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
187       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
188         Записывает в r_.m256i[i] значение simde_mm256_sll_epi64(a_.m256i[i], count)
190       Ветка препроцессора — #else
191         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
194         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
195         Если (shift > 63)
196           Возвращает simde_mm512_setzero_si512()
198         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
199           Записывает в r_.i64 значение a_.i64 << HEDLEY_STATIC_CAST(int64_t, shift)
200           Ветка препроцессора — #else
201             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
202             Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
202             Фрагмент с неоднозначным синтаксисом — i++)
203             Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i64[i] << (shift))
208     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104278"></a>

## simde_mm512_mask_sll_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 218 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_sll_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m128i b)
```

AST · строки 218–224

```
219 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
220   Возвращает _mm512_mask_sll_epi64(src, k, a, b)
221   Ветка препроцессора — #else
222     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_sll_epi64(a, b))
```

<a id="sym-2104279"></a>

## simde_mm512_maskz_sll_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/sll.h, строка 232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_sll_epi64(simde__mmask8 k,simde__m512i a,simde__m128i b)
```

AST · строки 232–238

```
233 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
234   Возвращает _mm512_maskz_sll_epi64(k, a, b)
235   Ветка препроцессора — #else
236     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_sll_epi64(a, b))
```

<a id="sym-2104280"></a>

## simde_mm512_slli_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/slli.h, строка 43 · function

```
simde_mm512_slli_epi16(simde__m512i a,const unsigned int imm8)
```

Границы Ctags с фрагментами · строки 43–72

```
45 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (defined(HEDLEY_GCC_VERSION) && ((__GNUC__ == 5 && __GNUC_MINOR__ == 5) || (__GNUC__ == 6 && __GNUC_MINOR__ >= 4)))
46   Объявляет — simde__m512i r;
48   Вызывает SIMDE_CONSTIFY_16_(_mm512_slli_epi16, r, simde_mm512_setzero_si512(), imm8, a)
50   Возвращает r
51   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE)
52     Возвращает SIMDE_BUG_IGNORE_SIGN_CONVERSION(_mm512_slli_epi16(a, imm8))
53     Ветка препроцессора — #else
54       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
58       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
59         Если (imm8 < 16)
60           Записывает в r_.i16 значение HEDLEY_STATIC_CAST(__typeof__(r_.i16), (a_.i16 << HEDLEY_STATIC_CAST(int16_t, imm8)))
61         Иначе
62           Возвращает simde_mm512_setzero_si512()
63         Ветка препроцессора — #else
64           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
65           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
65           Фрагмент с неоднозначным синтаксисом — i++)
66           Записывает в r_.i16[i] значение (imm8 < 16) ? HEDLEY_STATIC_CAST(int16_t, a_.i16[i] << (imm8 & 0xff)) : 0
70       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104281"></a>

## simde_mm512_slli_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/slli.h, строка 80 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_slli_epi32(simde__m512i a,unsigned int imm8)
```

AST с фрагментами · строки 80–122

```
83 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (defined(HEDLEY_GCC_VERSION) && ((__GNUC__ == 5 && __GNUC_MINOR__ == 5) || (__GNUC__ == 6 && __GNUC_MINOR__ >= 4)))
84   Объявляет — simde__m512i r;
86   Вызывает SIMDE_CONSTIFY_32_(_mm512_slli_epi32, r, simde_mm512_setzero_si512(), imm8, a)
88   Возвращает r
89   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE)
90     Возвращает SIMDE_BUG_IGNORE_SIGN_CONVERSION(_mm512_slli_epi32(a, imm8))
91     Ветка препроцессора — #else
92       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
99       Если (imm8 > 31)
100         Вызывает simde_memset(&r_, 0, sizeof(r_))
101       Иначе
102         Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
103           Записывает в r_.m256i[0] значение simde_mm256_slli_epi32(a_.m256i[0], HEDLEY_STATIC_CAST(int, imm8))
104           Записывает в r_.m256i[1] значение simde_mm256_slli_epi32(a_.m256i[1], HEDLEY_STATIC_CAST(int, imm8))
105           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
106             Записывает в r_.m128i[0] значение simde_mm_slli_epi32(a_.m128i[0], HEDLEY_STATIC_CAST(int, imm8))
107             Записывает в r_.m128i[1] значение simde_mm_slli_epi32(a_.m128i[1], HEDLEY_STATIC_CAST(int, imm8))
108             Записывает в r_.m128i[2] значение simde_mm_slli_epi32(a_.m128i[2], HEDLEY_STATIC_CAST(int, imm8))
109             Записывает в r_.m128i[3] значение simde_mm_slli_epi32(a_.m128i[3], HEDLEY_STATIC_CAST(int, imm8))
110             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
111               Записывает в r_.u32 значение a_.u32 << imm8
112               Ветка препроцессора — #else
113                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114                 Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
114                 Фрагмент с неоднозначным синтаксисом — i++)
115                 Записывает в r_.u32[i] значение a_.u32[i] << imm8
120       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104282"></a>

## simde_mm512_slli_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/slli.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_slli_epi64(simde__m512i a,unsigned int imm8)
```

AST с фрагментами · строки 130–170

```
131 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (defined(HEDLEY_GCC_VERSION) && ((__GNUC__ == 5 && __GNUC_MINOR__ == 5) || (__GNUC__ == 6 && __GNUC_MINOR__ >= 4)))
132   Объявляет — simde__m512i r;
134   Вызывает SIMDE_CONSTIFY_64_(_mm512_slli_epi64, r, simde_mm512_setzero_si512(), imm8, a)
136   Возвращает r
137   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE)
138     Возвращает SIMDE_BUG_IGNORE_SIGN_CONVERSION(_mm512_slli_epi64(a, imm8))
139     Ветка препроцессора — #else
140       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
147       Если (imm8 > 63)
148         Вызывает simde_memset(&r_, 0, sizeof(r_))
149       Иначе
150         Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
151           Записывает в r_.m256i[0] значение simde_mm256_slli_epi64(a_.m256i[0], HEDLEY_STATIC_CAST(int, imm8))
152           Записывает в r_.m256i[1] значение simde_mm256_slli_epi64(a_.m256i[1], HEDLEY_STATIC_CAST(int, imm8))
153           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
154             Записывает в r_.m128i[0] значение simde_mm_slli_epi64(a_.m128i[0], HEDLEY_STATIC_CAST(int, imm8))
155             Записывает в r_.m128i[1] значение simde_mm_slli_epi64(a_.m128i[1], HEDLEY_STATIC_CAST(int, imm8))
156             Записывает в r_.m128i[2] значение simde_mm_slli_epi64(a_.m128i[2], HEDLEY_STATIC_CAST(int, imm8))
157             Записывает в r_.m128i[3] значение simde_mm_slli_epi64(a_.m128i[3], HEDLEY_STATIC_CAST(int, imm8))
158             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_97248)
159               Записывает в r_.u64 значение a_.u64 << imm8
160               Ветка препроцессора — #else
161                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
162                 Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
162                 Фрагмент с неоднозначным синтаксисом — i++)
163                 Записывает в r_.u64[i] значение a_.u64[i] << imm8
168       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104283"></a>

## simde_mm512_sllv_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/sllv.h, строка 40 · function

```
simde_mm512_sllv_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 40–56

```
41 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
46 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
47   Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (b_.u16 < 16)) & (a_.u16 << b_.u16)
48   Ветка препроцессора — #else
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Записывает в r_.u16[i] значение (b_.u16[i] < 16) ? HEDLEY_STATIC_CAST(uint16_t, (a_.u16[i] << b_.u16[i])) : 0
55 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104284"></a>

## simde_mm512_sllv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/sllv.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_sllv_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 67–83

```
68 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
73 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
74   Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (b_.u32 < 32)) & (a_.u32 << b_.u32)
75   Ветка препроцессора — #else
76     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
77     Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
77     Фрагмент с неоднозначным синтаксисом — i++)
78     Записывает в r_.u32[i] значение (b_.u32[i] < 32) ? HEDLEY_STATIC_CAST(uint32_t, (a_.u32[i] << b_.u32[i])) : 0
82 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104285"></a>

## simde_mm512_sllv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/sllv.h, строка 94 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_sllv_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 94–110

```
95 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
100 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
101   Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (b_.u64 < 64)) & (a_.u64 << b_.u64)
102   Ветка препроцессора — #else
103     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
104     Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
104     Фрагмент с неоднозначным синтаксисом — i++)
105     Записывает в r_.u64[i] значение (b_.u64[i] < 64) ? HEDLEY_STATIC_CAST(uint64_t, (a_.u64[i] << b_.u64[i])) : 0
109 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104286"></a>

## simde_mm512_sqrt_ps

Source/ThirdParty/simde/include/simde/x86/avx512/sqrt.h, строка 40 · function

```
simde_mm512_sqrt_ps(simde__m512 a)
```

AST с фрагментами · строки 40–62

```
41 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
42   Возвращает _mm512_sqrt_ps(a)
43   Ветка препроцессора — #else
44     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a);
48     Ветка препроцессора — #if defined(SIMDE_X86_AVX_NATIVE)
49       Записывает в r_.m256[0] значение simde_mm256_sqrt_ps(a_.m256[0])
50       Записывает в r_.m256[1] значение simde_mm256_sqrt_ps(a_.m256[1])
51       Ветка препроцессора — #elif defined(simde_math_sqrtf)
52         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
53         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
53         Фрагмент с неоднозначным синтаксисом — i++)
54         Записывает в r_.f32[i] значение simde_math_sqrtf(a_.f32[i])
56         Ветка препроцессора — #else
57           Вызывает HEDLEY_UNREACHABLE()
60     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104287"></a>

## simde_mm512_mask_sqrt_ps

Source/ThirdParty/simde/include/simde/x86/avx512/sqrt.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_sqrt_ps(simde__m512 src,simde__mmask16 k,simde__m512 a)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
71   Возвращает _mm512_mask_sqrt_ps(src, k, a)
72   Ветка препроцессора — #else
73     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_sqrt_ps(a))
```

<a id="sym-2104288"></a>

## simde_mm512_sqrt_pd

Source/ThirdParty/simde/include/simde/x86/avx512/sqrt.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_sqrt_pd(simde__m512d a)
```

AST с фрагментами · строки 83–105

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
85   Возвращает _mm512_sqrt_pd(a)
86   Ветка препроцессора — #else
87     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a);
91     Ветка препроцессора — #if defined(SIMDE_X86_AVX_NATIVE)
92       Записывает в r_.m256d[0] значение simde_mm256_sqrt_pd(a_.m256d[0])
93       Записывает в r_.m256d[1] значение simde_mm256_sqrt_pd(a_.m256d[1])
94       Ветка препроцессора — #elif defined(simde_math_sqrt)
95         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
96         Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
96         Фрагмент с неоднозначным синтаксисом — i++)
97         Записывает в r_.f64[i] значение simde_math_sqrt(a_.f64[i])
99         Ветка препроцессора — #else
100           Вызывает HEDLEY_UNREACHABLE()
103     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104289"></a>

## simde_mm512_mask_sqrt_pd

Source/ThirdParty/simde/include/simde/x86/avx512/sqrt.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_sqrt_pd(simde__m512d src,simde__mmask8 k,simde__m512d a)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
114   Возвращает _mm512_mask_sqrt_pd(src, k, a)
115   Ветка препроцессора — #else
116     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_sqrt_pd(a))
```

<a id="sym-2104290"></a>

## simde_mm512_sra_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/sra.h, строка 41 · function

```
simde_mm512_sra_epi16(simde__m512i a,simde__m128i count)
```

AST с фрагментами · строки 41–72

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_sra_epi16(a, count)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
49     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
50       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
51         Записывает в r_.m256i[i] значение simde_mm256_sra_epi16(a_.m256i[i], count)
53       Ветка препроцессора — #else
54         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
56         Объявляет — uint64_t shift = HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]);
58         Если (shift > 15)
58           Записывает в shift значение 15
60         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
61           Записывает в r_.i16 значение a_.i16 >> HEDLEY_STATIC_CAST(int16_t, shift)
62           Ветка препроцессора — #else
63             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
64             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
64             Фрагмент с неоднозначным синтаксисом — i++)
65             Записывает в r_.i16[i] значение a_.i16[i] >> shift
70     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104291"></a>

## simde_mm512_srai_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srai.h, строка 40 · function

```
simde_mm512_srai_epi16(simde__m512i a,const int imm8)
```

AST с фрагментами · строки 40–58

```
41 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
44 Объявляет — unsigned int shift = HEDLEY_STATIC_CAST(unsigned int, imm8);
46 Если (shift > 15)
46   Записывает в shift значение 15
48 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
49   Записывает в r_.i16 значение a_.i16 >> HEDLEY_STATIC_CAST(int16_t, shift)
50   Ветка препроцессора — #else
51     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
52     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
52     Фрагмент с неоднозначным синтаксисом — i++)
53     Записывает в r_.i16[i] значение a_.i16[i] >> shift
57 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104292"></a>

## simde_mm512_srai_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srai.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srai_epi32(simde__m512i a,const unsigned int imm8)
```

AST с фрагментами · строки 69–84

```
70 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
74 Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
75   Записывает в r_.i32 значение a_.i32 >> HEDLEY_STATIC_CAST(int32_t, imm8)
76   Ветка препроцессора — #else
77     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
78     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
78     Фрагмент с неоднозначным синтаксисом — i++)
79     Записывает в r_.i32[i] значение a_.i32[i] >> imm8
83 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104293"></a>

## simde_mm512_srav_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srav.h, строка 40 · function

```
simde_mm512_srav_epi16(simde__m512i a,simde__m512i count)
```

AST с фрагментами · строки 40–58

```
41 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
42   Возвращает _mm512_srav_epi16(a, count)
43   Ветка препроцессора — #else
44     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), count_ = simde__m512i_to_private(count);
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Объявляет — uint32_t shift = HEDLEY_STATIC_CAST(uint32_t, count_.i16[i]);
52     Если (shift > 16)
52       Записывает в shift значение 15
53     Записывает в r_.i16[i] значение a_.i16[i] >> shift
56     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104294"></a>

## simde_mm512_srl_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srl.h, строка 42 · function

```
simde_mm512_srl_epi16(simde__m512i a,simde__m128i count)
```

AST с фрагментами · строки 42–73

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
44   Возвращает _mm512_srl_epi16(a, count)
45   Ветка препроцессора — #else
46     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
50     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
51       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
52         Записывает в r_.m256i[i] значение simde_mm256_srl_epi16(a_.m256i[i], count)
54       Ветка препроцессора — #else
55         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
58         Если (HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]) > 15)
59           Возвращает simde_mm512_setzero_si512()
61         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
62           Записывает в r_.u16 значение a_.u16 >> count_.i64[0]
63           Ветка препроцессора — #else
64             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
65             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
65             Фрагмент с неоднозначным синтаксисом — i++)
66             Записывает в r_.u16[i] значение a_.u16[i] >> count_.i64[0]
71     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104295"></a>

## simde_mm512_srl_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srl.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srl_epi32(simde__m512i a,simde__m128i count)
```

AST с фрагментами · строки 81–112

```
82 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
83   Возвращает _mm512_srl_epi32(a, count)
84   Ветка препроцессора — #else
85     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
89     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
90       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
91         Записывает в r_.m256i[i] значение simde_mm256_srl_epi32(a_.m256i[i], count)
93       Ветка препроцессора — #else
94         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
97         Если (HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]) > 31)
98           Возвращает simde_mm512_setzero_si512()
100         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
101           Записывает в r_.u32 значение a_.u32 >> count_.i64[0]
102           Ветка препроцессора — #else
103             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
104             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
104             Фрагмент с неоднозначным синтаксисом — i++)
105             Записывает в r_.u32[i] значение a_.u32[i] >> count_.i64[0]
110     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104296"></a>

## simde_mm512_mask_srl_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srl.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_srl_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m128i b)
```

AST · строки 120–126

```
121 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
122   Возвращает _mm512_mask_srl_epi32(src, k, a, b)
123   Ветка препроцессора — #else
124     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_srl_epi32(a, b))
```

<a id="sym-2104297"></a>

## simde_mm512_maskz_srl_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srl.h, строка 134 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_srl_epi32(simde__mmask16 k,simde__m512i a,simde__m128i b)
```

AST · строки 134–140

```
135 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
136   Возвращает _mm512_maskz_srl_epi32(k, a, b)
137   Ветка препроцессора — #else
138     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_srl_epi32(a, b))
```

<a id="sym-2104298"></a>

## simde_mm512_srl_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/srl.h, строка 148 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srl_epi64(simde__m512i a,simde__m128i count)
```

AST с фрагментами · строки 148–179

```
149 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
150   Возвращает _mm512_srl_epi64(a, count)
151   Ветка препроцессора — #else
152     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
156     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
157       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
158         Записывает в r_.m256i[i] значение simde_mm256_srl_epi64(a_.m256i[i], count)
160       Ветка препроцессора — #else
161         Объявляет — simde__m128i_private count_ = simde__m128i_to_private(count);
164         Если (HEDLEY_STATIC_CAST(uint64_t, count_.i64[0]) > 63)
165           Возвращает simde_mm512_setzero_si512()
167         Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
168           Записывает в r_.u64 значение a_.u64 >> count_.i64[0]
169           Ветка препроцессора — #else
170             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
171             Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
171             Фрагмент с неоднозначным синтаксисом — i++)
172             Записывает в r_.u64[i] значение a_.u64[i] >> count_.i64[0]
177     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104299"></a>

## simde_mm512_mask_srl_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/srl.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_srl_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m128i b)
```

AST · строки 187–193

```
188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
189   Возвращает _mm512_mask_srl_epi64(src, k, a, b)
190   Ветка препроцессора — #else
191     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_srl_epi64(a, b))
```

<a id="sym-2104300"></a>

## simde_mm512_maskz_srl_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/srl.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_srl_epi64(simde__mmask8 k,simde__m512i a,simde__m128i b)
```

AST · строки 201–207

```
202 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
203   Возвращает _mm512_maskz_srl_epi64(k, a, b)
204   Ветка препроцессора — #else
205     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_srl_epi64(a, b))
```

<a id="sym-2104301"></a>

## simde_mm512_srli_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srli.h, строка 42 · function

```
simde_mm512_srli_epi16(simde__m512i a,const unsigned int imm8)
```

Границы Ctags с фрагментами · строки 42–71

```
44 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (defined(HEDLEY_GCC_VERSION) && ((__GNUC__ == 5 && __GNUC_MINOR__ == 5) || (__GNUC__ == 6 && __GNUC_MINOR__ >= 4)))
45   Объявляет — simde__m512i r;
47   Вызывает SIMDE_CONSTIFY_16_(_mm512_srli_epi16, r, simde_mm512_setzero_si512(), imm8, a)
49   Возвращает r
50   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE)
51     Возвращает SIMDE_BUG_IGNORE_SIGN_CONVERSION(_mm512_srli_epi16(a, imm8))
52     Ветка препроцессора — #else
53       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
57       Если (HEDLEY_STATIC_CAST(unsigned int, imm8) > 15)
58         Возвращает simde_mm512_setzero_si512()
60       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
61         Записывает в r_.u16 значение a_.u16 >> SIMDE_CAST_VECTOR_SHIFT_COUNT(16, imm8)
62         Ветка препроцессора — #else
63           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
64           Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
64           Фрагмент с неоднозначным синтаксисом — i++)
65           Записывает в r_.u16[i] значение a_.u16[i] >> imm8
69       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104302"></a>

## simde_mm512_srli_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srli.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srli_epi32(simde__m512i a,unsigned int imm8)
```

AST с фрагментами · строки 82–121

```
83 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (defined(HEDLEY_GCC_VERSION) && ((__GNUC__ == 5 && __GNUC_MINOR__ == 5) || (__GNUC__ == 6 && __GNUC_MINOR__ >= 4)))
84   Объявляет — simde__m512i r;
86   Вызывает SIMDE_CONSTIFY_32_(_mm512_srli_epi32, r, simde_mm512_setzero_si512(), imm8, a)
88   Возвращает r
89   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE)
90     Возвращает SIMDE_BUG_IGNORE_SIGN_CONVERSION(_mm512_srli_epi32(a, imm8))
91     Ветка препроцессора — #else
92       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
96       Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
97         Записывает в r_.m256i[0] значение simde_mm256_srli_epi32(a_.m256i[0], HEDLEY_STATIC_CAST(int, imm8))
98         Записывает в r_.m256i[1] значение simde_mm256_srli_epi32(a_.m256i[1], HEDLEY_STATIC_CAST(int, imm8))
99         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
100           Записывает в r_.m128i[0] значение simde_mm_srli_epi32(a_.m128i[0], HEDLEY_STATIC_CAST(int, imm8))
101           Записывает в r_.m128i[1] значение simde_mm_srli_epi32(a_.m128i[1], HEDLEY_STATIC_CAST(int, imm8))
102           Записывает в r_.m128i[2] значение simde_mm_srli_epi32(a_.m128i[2], HEDLEY_STATIC_CAST(int, imm8))
103           Записывает в r_.m128i[3] значение simde_mm_srli_epi32(a_.m128i[3], HEDLEY_STATIC_CAST(int, imm8))
104           Ветка препроцессора — #else
105             Если (imm8 > 31)
106               Вызывает simde_memset(&r_, 0, sizeof(r_))
107             Иначе
108               Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
109                 Записывает в r_.u32 значение a_.u32 >> imm8
110                 Ветка препроцессора — #else
111                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
112                   Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
112                   Фрагмент с неоднозначным синтаксисом — i++)
113                   Записывает в r_.u32[i] значение a_.u32[i] >> imm8
119       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104303"></a>

## simde_mm512_srli_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/srli.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srli_epi64(simde__m512i a,unsigned int imm8)
```

AST с фрагментами · строки 129–171

```
130 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && (defined(HEDLEY_GCC_VERSION) && ((__GNUC__ == 5 && __GNUC_MINOR__ == 5) || (__GNUC__ == 6 && __GNUC_MINOR__ >= 4)))
131   Объявляет — simde__m512i r;
133   Вызывает SIMDE_CONSTIFY_64_(_mm512_srli_epi64, r, simde_mm512_setzero_si512(), imm8, a)
135   Возвращает r
136   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512F_NATIVE)
137     Возвращает SIMDE_BUG_IGNORE_SIGN_CONVERSION(_mm512_srli_epi64(a, imm8))
138     Ветка препроцессора — #else
139       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a);
143       Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
144         Записывает в r_.m256i[0] значение simde_mm256_srli_epi64(a_.m256i[0], HEDLEY_STATIC_CAST(int, imm8))
145         Записывает в r_.m256i[1] значение simde_mm256_srli_epi64(a_.m256i[1], HEDLEY_STATIC_CAST(int, imm8))
146         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
147           Записывает в r_.m128i[0] значение simde_mm_srli_epi64(a_.m128i[0], HEDLEY_STATIC_CAST(int, imm8))
148           Записывает в r_.m128i[1] значение simde_mm_srli_epi64(a_.m128i[1], HEDLEY_STATIC_CAST(int, imm8))
149           Записывает в r_.m128i[2] значение simde_mm_srli_epi64(a_.m128i[2], HEDLEY_STATIC_CAST(int, imm8))
150           Записывает в r_.m128i[3] значение simde_mm_srli_epi64(a_.m128i[3], HEDLEY_STATIC_CAST(int, imm8))
151           Ветка препроцессора — #else
155             Если (imm8 > 63)
156               Вызывает simde_memset(&r_, 0, sizeof(r_))
157             Иначе
158               Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_97248)
159                 Записывает в r_.u64 значение a_.u64 >> imm8
160                 Ветка препроцессора — #else
161                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
162                   Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
162                   Фрагмент с неоднозначным синтаксисом — i++)
163                   Записывает в r_.u64[i] значение a_.u64[i] >> imm8
169       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104304"></a>

## simde_mm_srlv_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 41 · function

```
simde_mm_srlv_epi16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 41–61

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm_srlv_epi16(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), r_;
50     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
51       Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (b_.u16 < 16)) & (a_.u16 >> b_.u16)
52       Ветка препроцессора — #else
53         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
54         Фрагмент с неоднозначным синтаксисом — i++)
55         Записывает в r_.u16[i] значение (b_.u16[i] < 16) ? (a_.u16[i] >> b_.u16[i]) : 0
59     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104305"></a>

## simde_mm_mask_srlv_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_srlv_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
71   Возвращает _mm_mask_srlv_epi16(src, k, a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_srlv_epi16(a, b))
```

<a id="sym-2104306"></a>

## simde_mm_maskz_srlv_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_srlv_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
85   Возвращает _mm_maskz_srlv_epi16(k, a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_srlv_epi16(a, b))
```

<a id="sym-2104307"></a>

## simde_mm_mask_srlv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_srlv_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
99   Возвращает _mm_mask_srlv_epi32(src, k, a, b)
100   Ветка препроцессора — #else
101     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_srlv_epi32(a, b))
```

<a id="sym-2104308"></a>

## simde_mm_maskz_srlv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_srlv_epi32(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
113   Возвращает _mm_maskz_srlv_epi32(k, a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_srlv_epi32(a, b))
```

<a id="sym-2104309"></a>

## simde_mm_mask_srlv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_srlv_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
127   Возвращает _mm_mask_srlv_epi64(src, k, a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_srlv_epi64(a, b))
```

<a id="sym-2104310"></a>

## simde_mm_maskz_srlv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_srlv_epi64(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
141   Возвращает _mm_maskz_srlv_epi64(k, a, b)
142   Ветка препроцессора — #else
143     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_srlv_epi64(a, b))
```

<a id="sym-2104311"></a>

## simde_mm256_srlv_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 153 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_srlv_epi16(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 153–177

```
154 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
155   Возвращает _mm256_srlv_epi16(a, b)
156   Ветка препроцессора — #else
157     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
162     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
163       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
164         Записывает в r_.m128i[i] значение simde_mm_srlv_epi16(a_.m128i[i], b_.m128i[i])
166       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
167         Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (b_.u16 < 16)) & (a_.u16 >> b_.u16)
168         Ветка препроцессора — #else
169           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
170           Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
170           Фрагмент с неоднозначным синтаксисом — i++)
171           Записывает в r_.u16[i] значение (b_.u16[i] < 16) ? (a_.u16[i] >> b_.u16[i]) : 0
175     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104312"></a>

## simde_mm512_srlv_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srlv_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 185–209

```
186 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
187   Возвращает _mm512_srlv_epi16(a, b)
188   Ветка препроцессора — #else
189     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
194     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
195       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
196         Записывает в r_.m256i[i] значение simde_mm256_srlv_epi16(a_.m256i[i], b_.m256i[i])
198       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
199         Записывает в r_.u16 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u16), (b_.u16 < 16)) & (a_.u16 >> b_.u16)
200         Ветка препроцессора — #else
201           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
202           Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
202           Фрагмент с неоднозначным синтаксисом — i++)
203           Записывает в r_.u16[i] значение (b_.u16[i] < 16) ? (a_.u16[i] >> b_.u16[i]) : 0
207     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104313"></a>

## simde_mm512_srlv_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srlv_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 217–241

```
218 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
219   Возвращает _mm512_srlv_epi32(a, b)
220   Ветка препроцессора — #else
221     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
226     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
227       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
228         Записывает в r_.m256i[i] значение simde_mm256_srlv_epi32(a_.m256i[i], b_.m256i[i])
230       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
231         Записывает в r_.u32 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u32), (b_.u32 < 32)) & (a_.u32 >> b_.u32)
232         Ветка препроцессора — #else
233           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
234           Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
234           Фрагмент с неоднозначным синтаксисом — i++)
235           Записывает в r_.u32[i] значение (b_.u32[i] < 32) ? (a_.u32[i] >> b_.u32[i]) : 0
239     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104314"></a>

## simde_mm512_srlv_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/srlv.h, строка 249 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_srlv_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 249–273

```
250 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
251   Возвращает _mm512_srlv_epi64(a, b)
252   Ветка препроцессора — #else
253     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
258     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
259       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
260         Записывает в r_.m256i[i] значение simde_mm256_srlv_epi64(a_.m256i[i], b_.m256i[i])
262       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
263         Записывает в r_.u64 значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.u64), (b_.u64 < 64)) & (a_.u64 >> b_.u64)
264         Ветка препроцессора — #else
265           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266           Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
266           Фрагмент с неоднозначным синтаксисом — i++)
267           Записывает в r_.u64[i] значение (b_.u64[i] < 64) ? (a_.u64[i] >> b_.u64[i]) : 0
271     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104315"></a>

## simde_mm512_store_ps

Source/ThirdParty/simde/include/simde/x86/avx512/store.h, строка 38 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_store_ps(void * mem_addr,simde__m512 a)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
40   Вызывает _mm512_store_ps(mem_addr, a)
41   Ветка препроцессора — #else
42     Вызывает simde_memcpy(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512), &a, sizeof(a))
```

<a id="sym-2104316"></a>

## simde_mm512_store_pd

Source/ThirdParty/simde/include/simde/x86/avx512/store.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_store_pd(void * mem_addr,simde__m512d a)
```

AST · строки 52–58

```
53 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
54   Вызывает _mm512_store_pd(mem_addr, a)
55   Ветка препроцессора — #else
56     Вызывает simde_memcpy(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512d), &a, sizeof(a))
```

<a id="sym-2104317"></a>

## simde_mm512_store_si512

Source/ThirdParty/simde/include/simde/x86/avx512/store.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_store_si512(void * mem_addr,simde__m512i a)
```

AST с фрагментами · строки 66–72

```
67 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
68   Фрагмент с неоднозначным синтаксисом — _mm512_store_si512(HEDLEY_REINTERPRET_CAST(void*, mem_addr), a)
68   Операция — ;
69   Ветка препроцессора — #else
70     Вызывает simde_memcpy(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m512i), &a, sizeof(a))
```

<a id="sym-2104318"></a>

## simde_mm256_mask_storeu_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 57 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_mm256_mask_storeu_epi16(void * mem_addr,simde__mmask16 k,simde__m256i a)
```

AST с фрагментами · строки 57–64

```
58 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
59   Фрагмент с неоднозначным синтаксисом — _mm256_mask_storeu_epi16(HEDLEY_REINTERPRET_CAST(void*, mem_addr), k, a)
59   Операция — ;
60   Ветка препроцессора — #else
61     Объявляет — const simde__m256i zero = simde_mm256_setzero_si256();
62     Вызывает simde_mm256_storeu_epi16(mem_addr, simde_mm256_mask_mov_epi16(zero, k, a))
```

<a id="sym-2104319"></a>

## simde_mm512_storeu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_storeu_ps(void * mem_addr,simde__m512 a)
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
74   Вызывает _mm512_storeu_ps(mem_addr, a)
75   Ветка препроцессора — #else
76     Вызывает simde_memcpy(mem_addr, &a, sizeof(a))
```

<a id="sym-2104320"></a>

## simde_mm512_storeu_pd

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_storeu_pd(void * mem_addr,simde__m512d a)
```

AST · строки 86–92

```
87 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
88   Вызывает _mm512_storeu_pd(mem_addr, a)
89   Ветка препроцессора — #else
90     Вызывает simde_memcpy(mem_addr, &a, sizeof(a))
```

<a id="sym-2104321"></a>

## simde_mm512_storeu_ph

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_storeu_ph(void * mem_addr,simde__m512h a)
```

AST · строки 100–106

```
101 Ветка препроцессора — #if defined(SIMDE_X86_AVX512FP16_NATIVE)
102   Вызывает _mm512_storeu_ph(mem_addr, a)
103   Ветка препроцессора — #else
104     Вызывает simde_memcpy(mem_addr, &a, sizeof(a))
```

<a id="sym-2104322"></a>

## simde_mm512_storeu_si512

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_storeu_si512(void * mem_addr,simde__m512i a)
```

AST с фрагментами · строки 114–120

```
115 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
116   Фрагмент с неоднозначным синтаксисом — _mm512_storeu_si512(HEDLEY_REINTERPRET_CAST(void*, mem_addr), a)
116   Операция — ;
117   Ветка препроцессора — #else
118     Вызывает simde_memcpy(mem_addr, &a, sizeof(a))
```

<a id="sym-2104323"></a>

## simde_mm512_mask_storeu_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_storeu_epi16(void * mem_addr,simde__mmask32 k,simde__m512i a)
```

AST с фрагментами · строки 142–149

```
143 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
144   Фрагмент с неоднозначным синтаксисом — _mm512_mask_storeu_epi16(HEDLEY_REINTERPRET_CAST(void*, mem_addr), k, a)
144   Операция — ;
145   Ветка препроцессора — #else
146     Объявляет — const simde__m512i zero = simde_mm512_setzero_si512();
147     Вызывает simde_mm512_storeu_epi16(mem_addr, simde_mm512_mask_mov_epi16(zero, k, a))
```

<a id="sym-2104324"></a>

## simde_mm512_mask_storeu_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 157 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_storeu_epi32(void * mem_addr,simde__mmask16 k,simde__m512i a)
```

AST с фрагментами · строки 157–164

```
158 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
159   Фрагмент с неоднозначным синтаксисом — _mm512_mask_storeu_epi32(HEDLEY_REINTERPRET_CAST(void*, mem_addr), k, a)
159   Операция — ;
160   Ветка препроцессора — #else
161     Объявляет — const simde__m512i zero = simde_mm512_setzero_si512();
162     Вызывает simde_mm512_storeu_epi32(mem_addr, simde_mm512_mask_mov_epi32(zero, k, a))
```

<a id="sym-2104325"></a>

## simde_mm512_mask_storeu_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 172 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_storeu_epi64(void * mem_addr,simde__mmask8 k,simde__m512i a)
```

AST с фрагментами · строки 172–179

```
173 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
174   Фрагмент с неоднозначным синтаксисом — _mm512_mask_storeu_epi64(HEDLEY_REINTERPRET_CAST(void*, mem_addr), k, a)
174   Операция — ;
175   Ветка препроцессора — #else
176     Объявляет — const simde__m512i zero = simde_mm512_setzero_si512();
177     Вызывает simde_mm512_storeu_epi64(mem_addr, simde_mm512_mask_mov_epi64(zero, k, a))
```

<a id="sym-2104326"></a>

## simde_mm512_mask_storeu_ps

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_storeu_ps(void * mem_addr,simde__mmask16 k,simde__m512 a)
```

AST с фрагментами · строки 187–194

```
188 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
189   Фрагмент с неоднозначным синтаксисом — _mm512_mask_storeu_ps(HEDLEY_REINTERPRET_CAST(void*, mem_addr), k, a)
189   Операция — ;
190   Ветка препроцессора — #else
191     Объявляет — const simde__m512 zero = simde_mm512_setzero_ps();
192     Вызывает simde_mm512_storeu_ps(mem_addr, simde_mm512_mask_mov_ps(zero, k, a))
```

<a id="sym-2104327"></a>

## simde_mm512_mask_storeu_pd

Source/ThirdParty/simde/include/simde/x86/avx512/storeu.h, строка 202 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm512_mask_storeu_pd(void * mem_addr,simde__mmask8 k,simde__m512d a)
```

AST с фрагментами · строки 202–209

```
203 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
204   Фрагмент с неоднозначным синтаксисом — _mm512_mask_storeu_pd(HEDLEY_REINTERPRET_CAST(void*, mem_addr), k, a)
204   Операция — ;
205   Ветка препроцессора — #else
206     Объявляет — const simde__m512d zero = simde_mm512_setzero_pd();
207     Вызывает simde_mm512_storeu_pd(mem_addr, simde_mm512_mask_mov_pd(zero, k, a))
```

<a id="sym-2104328"></a>

## simde_mm512_sub_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 42 · function

```
simde_mm512_sub_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 42–62

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
44   Возвращает _mm512_sub_epi8(a, b)
45   Ветка препроцессора — #else
46     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
51     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
52       Записывает в r_.i8 значение a_.i8 - b_.i8
53       Ветка препроцессора — #else
54         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55         Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
55         Фрагмент с неоднозначным синтаксисом — i++)
56         Записывает в r_.m256i[i] значение simde_mm256_sub_epi8(a_.m256i[i], b_.m256i[i])
60     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104329"></a>

## simde_mm512_mask_sub_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_sub_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
72   Возвращает _mm512_mask_sub_epi8(src, k, a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_sub_epi8(a, b))
```

<a id="sym-2104330"></a>

## simde_mm512_maskz_sub_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_sub_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
86   Возвращает _mm512_maskz_sub_epi8(k, a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_sub_epi8(a, b))
```

<a id="sym-2104331"></a>

## simde_mm512_sub_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_sub_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 98–118

```
99 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
100   Возвращает _mm512_sub_epi16(a, b)
101   Ветка препроцессора — #else
102     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
107     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
108       Записывает в r_.i16 значение a_.i16 - b_.i16
109       Ветка препроцессора — #else
110         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111         Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
111         Фрагмент с неоднозначным синтаксисом — i++)
112         Записывает в r_.m256i[i] значение simde_mm256_sub_epi16(a_.m256i[i], b_.m256i[i])
116     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104332"></a>

## simde_mm512_sub_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_sub_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 126–146

```
127 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
128   Возвращает _mm512_sub_epi32(a, b)
129   Ветка препроцессора — #else
130     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
135     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
136       Записывает в r_.i32 значение a_.i32 - b_.i32
137       Ветка препроцессора — #else
138         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
139         Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
139         Фрагмент с неоднозначным синтаксисом — i++)
140         Записывает в r_.m256i[i] значение simde_mm256_sub_epi32(a_.m256i[i], b_.m256i[i])
144     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104333"></a>

## simde_mm512_mask_sub_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_sub_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 154–160

```
155 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
156   Возвращает _mm512_mask_sub_epi32(src, k, a, b)
157   Ветка препроцессора — #else
158     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_sub_epi32(a, b))
```

<a id="sym-2104334"></a>

## simde_mm512_maskz_sub_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_sub_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 168–174

```
169 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
170   Возвращает _mm512_maskz_sub_epi32(k, a, b)
171   Ветка препроцессора — #else
172     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_sub_epi32(a, b))
```

<a id="sym-2104335"></a>

## simde_mm512_sub_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_sub_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 182–202

```
183 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
184   Возвращает _mm512_sub_epi64(a, b)
185   Ветка препроцессора — #else
186     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
191     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
192       Записывает в r_.i64 значение a_.i64 - b_.i64
193       Ветка препроцессора — #else
194         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
195         Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
195         Фрагмент с неоднозначным синтаксисом — i++)
196         Записывает в r_.m256i[i] значение simde_mm256_sub_epi64(a_.m256i[i], b_.m256i[i])
200     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104336"></a>

## simde_mm512_mask_sub_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_sub_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 210–216

```
211 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
212   Возвращает _mm512_mask_sub_epi64(src, k, a, b)
213   Ветка препроцессора — #else
214     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_sub_epi64(a, b))
```

<a id="sym-2104337"></a>

## simde_mm512_maskz_sub_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_sub_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 224–230

```
225 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
226   Возвращает _mm512_maskz_sub_epi64(k, a, b)
227   Ветка препроцессора — #else
228     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_sub_epi64(a, b))
```

<a id="sym-2104338"></a>

## simde_mm512_sub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 238 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_sub_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 238–258

```
239 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
240   Возвращает _mm512_sub_ps(a, b)
241   Ветка препроцессора — #else
242     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
247     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
248       Записывает в r_.f32 значение a_.f32 - b_.f32
249       Ветка препроцессора — #else
250         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
251         Операция — i < (sizeof(r_.m256) / sizeof(r_.m256[0]))
251         Фрагмент с неоднозначным синтаксисом — i++)
252         Записывает в r_.m256[i] значение simde_mm256_sub_ps(a_.m256[i], b_.m256[i])
256     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104339"></a>

## simde_mm512_mask_sub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 266 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_sub_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 266–272

```
267 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
268   Возвращает _mm512_mask_sub_ps(src, k, a, b)
269   Ветка препроцессора — #else
270     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_sub_ps(a, b))
```

<a id="sym-2104340"></a>

## simde_mm512_maskz_sub_ps

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_sub_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 280–286

```
281 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
282   Возвращает _mm512_maskz_sub_ps(k, a, b)
283   Ветка препроцессора — #else
284     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_sub_ps(a, b))
```

<a id="sym-2104341"></a>

## simde_mm512_sub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 294 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_sub_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 294–314

```
295 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
296   Возвращает _mm512_sub_pd(a, b)
297   Ветка препроцессора — #else
298     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
303     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
304       Записывает в r_.f64 значение a_.f64 - b_.f64
305       Ветка препроцессора — #else
306         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
307         Операция — i < (sizeof(r_.m256d) / sizeof(r_.m256d[0]))
307         Фрагмент с неоднозначным синтаксисом — i++)
308         Записывает в r_.m256d[i] значение simde_mm256_sub_pd(a_.m256d[i], b_.m256d[i])
312     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104342"></a>

## simde_mm512_mask_sub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 322 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_sub_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 322–328

```
323 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
324   Возвращает _mm512_mask_sub_pd(src, k, a, b)
325   Ветка препроцессора — #else
326     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_sub_pd(a, b))
```

<a id="sym-2104343"></a>

## simde_mm512_maskz_sub_pd

Source/ThirdParty/simde/include/simde/x86/avx512/sub.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_sub_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 336–342

```
337 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
338   Возвращает _mm512_maskz_sub_pd(k, a, b)
339   Ветка препроцессора — #else
340     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_sub_pd(a, b))
```

<a id="sym-2104344"></a>

## simde_mm512_subs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 41 · function

```
simde_mm512_subs_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–64

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_subs_epi8(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
51       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
52       Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
52       Фрагмент с неоднозначным синтаксисом — i++)
53       Записывает в r_.m256i[i] значение simde_mm256_subs_epi8(a_.m256i[i], b_.m256i[i])
55       Ветка препроцессора — #else
56         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
57         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
57         Фрагмент с неоднозначным синтаксисом — i++)
58         Записывает в r_.i8[i] значение simde_math_subs_i8(a_.i8[i], b_.i8[i])
62     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104345"></a>

## simde_mm512_mask_subs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_subs_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
74   Возвращает _mm512_mask_subs_epi8(src, k, a, b)
75   Ветка препроцессора — #else
76     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_subs_epi8(a, b))
```

<a id="sym-2104346"></a>

## simde_mm512_maskz_subs_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_subs_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 86–92

```
87 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
88   Возвращает _mm512_maskz_subs_epi8(k, a, b)
89   Ветка препроцессора — #else
90     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_subs_epi8(a, b))
```

<a id="sym-2104347"></a>

## simde_mm512_subs_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_subs_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 100–123

```
101 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
102   Возвращает _mm512_subs_epi16(a, b)
103   Ветка препроцессора — #else
104     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
109     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
110       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111       Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
111       Фрагмент с неоднозначным синтаксисом — i++)
112       Записывает в r_.m256i[i] значение simde_mm256_subs_epi16(a_.m256i[i], b_.m256i[i])
114       Ветка препроцессора — #else
115         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
116         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
116         Фрагмент с неоднозначным синтаксисом — i++)
117         Записывает в r_.i16[i] значение simde_math_subs_i16(a_.i16[i], b_.i16[i])
121     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104348"></a>

## simde_mm512_subs_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_subs_epu8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 131–154

```
132 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
133   Возвращает _mm512_subs_epu8(a, b)
134   Ветка препроцессора — #else
135     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
140     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
141       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
142       Операция — i < (sizeof(r_.m128i) / sizeof(r_.m128i[0]))
142       Фрагмент с неоднозначным синтаксисом — i++)
143       Записывает в r_.m128i[i] значение simde_mm_subs_epu8(a_.m128i[i], b_.m128i[i])
145       Ветка препроцессора — #else
146         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
147         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
147         Фрагмент с неоднозначным синтаксисом — i++)
148         Записывает в r_.u8[i] значение simde_math_subs_u8(a_.u8[i], b_.u8[i])
152     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104349"></a>

## simde_mm512_mask_subs_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_subs_epu8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 162–168

```
163 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
164   Возвращает _mm512_mask_subs_epu8(src, k, a, b)
165   Ветка препроцессора — #else
166     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_subs_epu8(a, b))
```

<a id="sym-2104350"></a>

## simde_mm512_maskz_subs_epu8

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 176 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_subs_epu8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 176–182

```
177 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
178   Возвращает _mm512_maskz_subs_epu8(k, a, b)
179   Ветка препроцессора — #else
180     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_subs_epu8(a, b))
```

<a id="sym-2104351"></a>

## simde_mm512_subs_epu16

Source/ThirdParty/simde/include/simde/x86/avx512/subs.h, строка 190 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_subs_epu16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 190–213

```
191 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
192   Возвращает _mm512_subs_epu16(a, b)
193   Ветка препроцессора — #else
194     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
199     Ветка препроцессора — #if !defined(HEDLEY_INTEL_VERSION)
200       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
201       Операция — i < (sizeof(r_.m256i) / sizeof(r_.m256i[0]))
201       Фрагмент с неоднозначным синтаксисом — i++)
202       Записывает в r_.m256i[i] значение simde_mm256_subs_epu16(a_.m256i[i], b_.m256i[i])
204       Ветка препроцессора — #else
205         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
206         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
206         Фрагмент с неоднозначным синтаксисом — i++)
207         Записывает в r_.u16[i] значение simde_math_subs_u16(a_.u16[i], b_.u16[i])
211     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104352"></a>

## simde_x_ternarylogic_0x00_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 44 · function

```
simde_x_ternarylogic_0x00_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 44–50

```
45 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
45 Операция — ;
46 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
46 Операция — ;
47 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
47 Операция — ;
48 Объявляет — const uint_fast32_t c0 = 0;
49 Возвращает c0
```

<a id="sym-2104353"></a>

## simde_x_ternarylogic_0x01_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x01_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 54–59

```
55 Объявляет — const uint_fast32_t t0 = b | c;
56 Объявляет — const uint_fast32_t t1 = a | t0;
57 Объявляет — const uint_fast32_t t2 = ~t1;
58 Возвращает t2
```

<a id="sym-2104354"></a>

## simde_x_ternarylogic_0x02_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 63 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x02_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 63–68

```
64 Объявляет — const uint_fast32_t t0 = b | a;
65 Объявляет — const uint_fast32_t t1 = ~t0;
66 Объявляет — const uint_fast32_t t2 = c & t1;
67 Возвращает t2
```

<a id="sym-2104355"></a>

## simde_x_ternarylogic_0x03_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x03_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 72–77

```
73 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
73 Операция — ;
74 Объявляет — const uint_fast32_t t0 = b | a;
75 Объявляет — const uint_fast32_t t1 = ~t0;
76 Возвращает t1
```

<a id="sym-2104356"></a>

## simde_x_ternarylogic_0x04_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x04_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 81–86

```
82 Объявляет — const uint_fast32_t t0 = a | c;
83 Объявляет — const uint_fast32_t t1 = ~t0;
84 Объявляет — const uint_fast32_t t2 = b & t1;
85 Возвращает t2
```

<a id="sym-2104357"></a>

## simde_x_ternarylogic_0x05_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x05_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 90–95

```
91 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
91 Операция — ;
92 Объявляет — const uint_fast32_t t0 = c | a;
93 Объявляет — const uint_fast32_t t1 = ~t0;
94 Возвращает t1
```

<a id="sym-2104358"></a>

## simde_x_ternarylogic_0x06_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x06_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 99–104

```
100 Объявляет — const uint_fast32_t t0 = ~a;
101 Объявляет — const uint_fast32_t t1 = b ^ c;
102 Объявляет — const uint_fast32_t t2 = t0 & t1;
103 Возвращает t2
```

<a id="sym-2104359"></a>

## simde_x_ternarylogic_0x07_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x07_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 108–113

```
109 Объявляет — const uint_fast32_t t0 = b & c;
110 Объявляет — const uint_fast32_t t1 = a | t0;
111 Объявляет — const uint_fast32_t t2 = ~t1;
112 Возвращает t2
```

<a id="sym-2104360"></a>

## simde_x_ternarylogic_0x08_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x08_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 117–122

```
118 Объявляет — const uint_fast32_t t0 = ~a;
119 Объявляет — const uint_fast32_t t1 = t0 & b;
120 Объявляет — const uint_fast32_t t2 = t1 & c;
121 Возвращает t2
```

<a id="sym-2104361"></a>

## simde_x_ternarylogic_0x09_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x09_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 126–131

```
127 Объявляет — const uint_fast32_t t0 = b ^ c;
128 Объявляет — const uint_fast32_t t1 = a | t0;
129 Объявляет — const uint_fast32_t t2 = ~t1;
130 Возвращает t2
```

<a id="sym-2104362"></a>

## simde_x_ternarylogic_0x0a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 135 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x0a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 135–140

```
136 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
136 Операция — ;
137 Объявляет — const uint_fast32_t t0 = ~a;
138 Объявляет — const uint_fast32_t t1 = c & t0;
139 Возвращает t1
```

<a id="sym-2104363"></a>

## simde_x_ternarylogic_0x0b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x0b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 144–150

```
145 Объявляет — const uint_fast32_t t0 = ~a;
146 Объявляет — const uint_fast32_t t1 = ~b;
147 Объявляет — const uint_fast32_t t2 = t1 | c;
148 Объявляет — const uint_fast32_t t3 = t0 & t2;
149 Возвращает t3
```

<a id="sym-2104364"></a>

## simde_x_ternarylogic_0x0c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x0c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 154–159

```
155 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
155 Операция — ;
156 Объявляет — const uint_fast32_t t0 = ~a;
157 Объявляет — const uint_fast32_t t1 = b & t0;
158 Возвращает t1
```

<a id="sym-2104365"></a>

## simde_x_ternarylogic_0x0d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 163 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x0d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 163–169

```
164 Объявляет — const uint_fast32_t t0 = ~a;
165 Объявляет — const uint_fast32_t t1 = ~c;
166 Объявляет — const uint_fast32_t t2 = t1 | b;
167 Объявляет — const uint_fast32_t t3 = t0 & t2;
168 Возвращает t3
```

<a id="sym-2104366"></a>

## simde_x_ternarylogic_0x0e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x0e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 173–178

```
174 Объявляет — const uint_fast32_t t0 = ~a;
175 Объявляет — const uint_fast32_t t1 = b | c;
176 Объявляет — const uint_fast32_t t2 = t0 & t1;
177 Возвращает t2
```

<a id="sym-2104367"></a>

## simde_x_ternarylogic_0x0f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x0f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 182–187

```
183 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
183 Операция — ;
184 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
184 Операция — ;
185 Объявляет — const uint_fast32_t t0 = ~a;
186 Возвращает t0
```

<a id="sym-2104368"></a>

## simde_x_ternarylogic_0x10_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x10_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 191–196

```
192 Объявляет — const uint_fast32_t t0 = b | c;
193 Объявляет — const uint_fast32_t t1 = ~t0;
194 Объявляет — const uint_fast32_t t2 = a & t1;
195 Возвращает t2
```

<a id="sym-2104369"></a>

## simde_x_ternarylogic_0x11_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 200 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x11_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 200–205

```
201 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
201 Операция — ;
202 Объявляет — const uint_fast32_t t0 = c | b;
203 Объявляет — const uint_fast32_t t1 = ~t0;
204 Возвращает t1
```

<a id="sym-2104370"></a>

## simde_x_ternarylogic_0x12_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x12_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 209–214

```
210 Объявляет — const uint_fast32_t t0 = ~b;
211 Объявляет — const uint_fast32_t t1 = a ^ c;
212 Объявляет — const uint_fast32_t t2 = t0 & t1;
213 Возвращает t2
```

<a id="sym-2104371"></a>

## simde_x_ternarylogic_0x13_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 218 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x13_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 218–223

```
219 Объявляет — const uint_fast32_t t0 = a & c;
220 Объявляет — const uint_fast32_t t1 = b | t0;
221 Объявляет — const uint_fast32_t t2 = ~t1;
222 Возвращает t2
```

<a id="sym-2104372"></a>

## simde_x_ternarylogic_0x14_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 227 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x14_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 227–232

```
228 Объявляет — const uint_fast32_t t0 = ~c;
229 Объявляет — const uint_fast32_t t1 = a ^ b;
230 Объявляет — const uint_fast32_t t2 = t0 & t1;
231 Возвращает t2
```

<a id="sym-2104373"></a>

## simde_x_ternarylogic_0x15_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x15_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 236–241

```
237 Объявляет — const uint_fast32_t t0 = b & a;
238 Объявляет — const uint_fast32_t t1 = c | t0;
239 Объявляет — const uint_fast32_t t2 = ~t1;
240 Возвращает t2
```

<a id="sym-2104374"></a>

## simde_x_ternarylogic_0x16_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x16_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 245–254

```
246 Объявляет — const uint_fast32_t t0 = b | c;
247 Объявляет — const uint_fast32_t t1 = ~t0;
248 Объявляет — const uint_fast32_t t2 = a & t1;
249 Объявляет — const uint_fast32_t t3 = ~a;
250 Объявляет — const uint_fast32_t t4 = b ^ c;
251 Объявляет — const uint_fast32_t t5 = t3 & t4;
252 Объявляет — const uint_fast32_t t6 = t2 | t5;
253 Возвращает t6
```

<a id="sym-2104375"></a>

## simde_x_ternarylogic_0x17_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 258 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x17_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 258–264

```
259 Объявляет — const uint_fast32_t t0 = b | c;
260 Объявляет — const uint_fast32_t t1 = b & c;
261 Объявляет — const uint_fast32_t t2 = (a & t0) | (~a & t1);
262 Объявляет — const uint_fast32_t t3 = ~t2;
263 Возвращает t3
```

<a id="sym-2104376"></a>

## simde_x_ternarylogic_0x18_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 268 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x18_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 268–273

```
269 Объявляет — const uint_fast32_t t0 = a ^ b;
270 Объявляет — const uint_fast32_t t1 = a ^ c;
271 Объявляет — const uint_fast32_t t2 = t0 & t1;
272 Возвращает t2
```

<a id="sym-2104377"></a>

## simde_x_ternarylogic_0x19_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x19_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 277–284

```
278 Объявляет — const uint_fast32_t t0 = b ^ c;
279 Объявляет — const uint_fast32_t t1 = b & c;
280 Объявляет — const uint_fast32_t t2 = a & t1;
281 Объявляет — const uint_fast32_t t3 = t0 ^ t2;
282 Объявляет — const uint_fast32_t t4 = ~t3;
283 Возвращает t4
```

<a id="sym-2104378"></a>

## simde_x_ternarylogic_0x1a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x1a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 288–294

```
289 Объявляет — const uint_fast32_t t0 = a & b;
290 Объявляет — const uint_fast32_t t1 = ~t0;
291 Объявляет — const uint_fast32_t t2 = a ^ c;
292 Объявляет — const uint_fast32_t t3 = t1 & t2;
293 Возвращает t3
```

<a id="sym-2104379"></a>

## simde_x_ternarylogic_0x1b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 298 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x1b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 298–304

```
299 Объявляет — const uint_fast32_t t0 = a & c;
300 Объявляет — const uint_fast32_t t1 = ~b;
301 Объявляет — const uint_fast32_t t2 = t1 | c;
302 Объявляет — const uint_fast32_t t3 = t0 ^ t2;
303 Возвращает t3
```

<a id="sym-2104380"></a>

## simde_x_ternarylogic_0x1c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 308 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x1c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 308–314

```
309 Объявляет — const uint_fast32_t t0 = a & c;
310 Объявляет — const uint_fast32_t t1 = ~t0;
311 Объявляет — const uint_fast32_t t2 = a ^ b;
312 Объявляет — const uint_fast32_t t3 = t1 & t2;
313 Возвращает t3
```

<a id="sym-2104381"></a>

## simde_x_ternarylogic_0x1d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 318 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x1d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 318–324

```
319 Объявляет — const uint_fast32_t t0 = a & b;
320 Объявляет — const uint_fast32_t t1 = ~c;
321 Объявляет — const uint_fast32_t t2 = t1 | b;
322 Объявляет — const uint_fast32_t t3 = t0 ^ t2;
323 Возвращает t3
```

<a id="sym-2104382"></a>

## simde_x_ternarylogic_0x1e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 328 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x1e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 328–332

```
329 Объявляет — const uint_fast32_t t0 = b | c;
330 Объявляет — const uint_fast32_t t1 = a ^ t0;
331 Возвращает t1
```

<a id="sym-2104383"></a>

## simde_x_ternarylogic_0x1f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x1f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 336–341

```
337 Объявляет — const uint_fast32_t t0 = b | c;
338 Объявляет — const uint_fast32_t t1 = a & t0;
339 Объявляет — const uint_fast32_t t2 = ~t1;
340 Возвращает t2
```

<a id="sym-2104384"></a>

## simde_x_ternarylogic_0x20_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x20_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 345–350

```
346 Объявляет — const uint_fast32_t t0 = ~b;
347 Объявляет — const uint_fast32_t t1 = t0 & a;
348 Объявляет — const uint_fast32_t t2 = t1 & c;
349 Возвращает t2
```

<a id="sym-2104385"></a>

## simde_x_ternarylogic_0x21_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 354 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x21_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 354–359

```
355 Объявляет — const uint_fast32_t t0 = a ^ c;
356 Объявляет — const uint_fast32_t t1 = b | t0;
357 Объявляет — const uint_fast32_t t2 = ~t1;
358 Возвращает t2
```

<a id="sym-2104386"></a>

## simde_x_ternarylogic_0x22_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x22_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 363–368

```
364 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
364 Операция — ;
365 Объявляет — const uint_fast32_t t0 = ~b;
366 Объявляет — const uint_fast32_t t1 = c & t0;
367 Возвращает t1
```

<a id="sym-2104387"></a>

## simde_x_ternarylogic_0x23_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 372 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x23_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 372–378

```
373 Объявляет — const uint_fast32_t t0 = ~b;
374 Объявляет — const uint_fast32_t t1 = ~a;
375 Объявляет — const uint_fast32_t t2 = t1 | c;
376 Объявляет — const uint_fast32_t t3 = t0 & t2;
377 Возвращает t3
```

<a id="sym-2104388"></a>

## simde_x_ternarylogic_0x24_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 382 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x24_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 382–387

```
383 Объявляет — const uint_fast32_t t0 = a ^ b;
384 Объявляет — const uint_fast32_t t1 = b ^ c;
385 Объявляет — const uint_fast32_t t2 = t0 & t1;
386 Возвращает t2
```

<a id="sym-2104389"></a>

## simde_x_ternarylogic_0x25_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x25_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 391–398

```
392 Объявляет — const uint_fast32_t t0 = a & b;
393 Объявляет — const uint_fast32_t t1 = ~t0;
394 Объявляет — const uint_fast32_t t2 = ~c;
395 Объявляет — const uint_fast32_t t3 = a ^ t2;
396 Объявляет — const uint_fast32_t t4 = t1 & t3;
397 Возвращает t4
```

<a id="sym-2104390"></a>

## simde_x_ternarylogic_0x26_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 402 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x26_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 402–408

```
403 Объявляет — const uint_fast32_t t0 = a & b;
404 Объявляет — const uint_fast32_t t1 = ~t0;
405 Объявляет — const uint_fast32_t t2 = b ^ c;
406 Объявляет — const uint_fast32_t t3 = t1 & t2;
407 Возвращает t3
```

<a id="sym-2104391"></a>

## simde_x_ternarylogic_0x27_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 412 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x27_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 412–418

```
413 Объявляет — const uint_fast32_t t0 = b & c;
414 Объявляет — const uint_fast32_t t1 = ~a;
415 Объявляет — const uint_fast32_t t2 = t1 | c;
416 Объявляет — const uint_fast32_t t3 = t0 ^ t2;
417 Возвращает t3
```

<a id="sym-2104392"></a>

## simde_x_ternarylogic_0x28_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 422 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x28_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 422–426

```
423 Объявляет — const uint_fast32_t t0 = b ^ a;
424 Объявляет — const uint_fast32_t t1 = c & t0;
425 Возвращает t1
```

<a id="sym-2104393"></a>

## simde_x_ternarylogic_0x29_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 430 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x29_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 430–438

```
431 Объявляет — const uint_fast32_t t0 = ~a;
432 Объявляет — const uint_fast32_t t1 = t0 | c;
433 Объявляет — const uint_fast32_t t2 = ~a;
434 Объявляет — const uint_fast32_t t3 = b ^ c;
435 Объявляет — const uint_fast32_t t4 = t2 ^ t3;
436 Объявляет — const uint_fast32_t t5 = t1 & t4;
437 Возвращает t5
```

<a id="sym-2104394"></a>

## simde_x_ternarylogic_0x2a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 442 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x2a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 442–447

```
443 Объявляет — const uint_fast32_t t0 = b & a;
444 Объявляет — const uint_fast32_t t1 = ~t0;
445 Объявляет — const uint_fast32_t t2 = c & t1;
446 Возвращает t2
```

<a id="sym-2104395"></a>

## simde_x_ternarylogic_0x2b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 451 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x2b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 451–461

```
452 Объявляет — const uint_fast32_t t0 = b & a;
453 Объявляет — const uint_fast32_t t1 = ~t0;
454 Объявляет — const uint_fast32_t t2 = c & t1;
455 Объявляет — const uint_fast32_t t3 = ~c;
456 Объявляет — const uint_fast32_t t4 = b | a;
457 Объявляет — const uint_fast32_t t5 = ~t4;
458 Объявляет — const uint_fast32_t t6 = t3 & t5;
459 Объявляет — const uint_fast32_t t7 = t2 | t6;
460 Возвращает t7
```

<a id="sym-2104396"></a>

## simde_x_ternarylogic_0x2c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 465 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x2c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 465–470

```
466 Объявляет — const uint_fast32_t t0 = b | c;
467 Объявляет — const uint_fast32_t t1 = a ^ b;
468 Объявляет — const uint_fast32_t t2 = t0 & t1;
469 Возвращает t2
```

<a id="sym-2104397"></a>

## simde_x_ternarylogic_0x2d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 474 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x2d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 474–479

```
475 Объявляет — const uint_fast32_t t0 = ~c;
476 Объявляет — const uint_fast32_t t1 = b | t0;
477 Объявляет — const uint_fast32_t t2 = a ^ t1;
478 Возвращает t2
```

<a id="sym-2104398"></a>

## simde_x_ternarylogic_0x2e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 483 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x2e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 483–488

```
484 Объявляет — const uint_fast32_t t0 = b | c;
485 Объявляет — const uint_fast32_t t1 = a & b;
486 Объявляет — const uint_fast32_t t2 = t0 ^ t1;
487 Возвращает t2
```

<a id="sym-2104399"></a>

## simde_x_ternarylogic_0x2f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 492 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x2f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 492–498

```
493 Объявляет — const uint_fast32_t t0 = ~a;
494 Объявляет — const uint_fast32_t t1 = ~b;
495 Объявляет — const uint_fast32_t t2 = t1 & c;
496 Объявляет — const uint_fast32_t t3 = t0 | t2;
497 Возвращает t3
```

<a id="sym-2104400"></a>

## simde_x_ternarylogic_0x30_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 502 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x30_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 502–507

```
503 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
503 Операция — ;
504 Объявляет — const uint_fast32_t t0 = ~b;
505 Объявляет — const uint_fast32_t t1 = a & t0;
506 Возвращает t1
```

<a id="sym-2104401"></a>

## simde_x_ternarylogic_0x31_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 511 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x31_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 511–517

```
512 Объявляет — const uint_fast32_t t0 = ~b;
513 Объявляет — const uint_fast32_t t1 = ~c;
514 Объявляет — const uint_fast32_t t2 = t1 | a;
515 Объявляет — const uint_fast32_t t3 = t0 & t2;
516 Возвращает t3
```

<a id="sym-2104402"></a>

## simde_x_ternarylogic_0x32_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 521 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x32_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 521–526

```
522 Объявляет — const uint_fast32_t t0 = ~b;
523 Объявляет — const uint_fast32_t t1 = a | c;
524 Объявляет — const uint_fast32_t t2 = t0 & t1;
525 Возвращает t2
```

<a id="sym-2104403"></a>

## simde_x_ternarylogic_0x33_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 530 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x33_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 530–535

```
531 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
531 Операция — ;
532 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
532 Операция — ;
533 Объявляет — const uint_fast32_t t0 = ~b;
534 Возвращает t0
```

<a id="sym-2104404"></a>

## simde_x_ternarylogic_0x34_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 539 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x34_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 539–545

```
540 Объявляет — const uint_fast32_t t0 = b & c;
541 Объявляет — const uint_fast32_t t1 = ~t0;
542 Объявляет — const uint_fast32_t t2 = a ^ b;
543 Объявляет — const uint_fast32_t t3 = t1 & t2;
544 Возвращает t3
```

<a id="sym-2104405"></a>

## simde_x_ternarylogic_0x35_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 549 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x35_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 549–555

```
550 Объявляет — const uint_fast32_t t0 = a & b;
551 Объявляет — const uint_fast32_t t1 = ~c;
552 Объявляет — const uint_fast32_t t2 = t1 | a;
553 Объявляет — const uint_fast32_t t3 = t0 ^ t2;
554 Возвращает t3
```

<a id="sym-2104406"></a>

## simde_x_ternarylogic_0x36_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 559 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x36_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 559–563

```
560 Объявляет — const uint_fast32_t t0 = a | c;
561 Объявляет — const uint_fast32_t t1 = b ^ t0;
562 Возвращает t1
```

<a id="sym-2104407"></a>

## simde_x_ternarylogic_0x37_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 567 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x37_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 567–572

```
568 Объявляет — const uint_fast32_t t0 = a | c;
569 Объявляет — const uint_fast32_t t1 = b & t0;
570 Объявляет — const uint_fast32_t t2 = ~t1;
571 Возвращает t2
```

<a id="sym-2104408"></a>

## simde_x_ternarylogic_0x38_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 576 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x38_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 576–581

```
577 Объявляет — const uint_fast32_t t0 = a | c;
578 Объявляет — const uint_fast32_t t1 = a ^ b;
579 Объявляет — const uint_fast32_t t2 = t0 & t1;
580 Возвращает t2
```

<a id="sym-2104409"></a>

## simde_x_ternarylogic_0x39_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 585 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x39_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 585–590

```
586 Объявляет — const uint_fast32_t t0 = ~c;
587 Объявляет — const uint_fast32_t t1 = t0 | a;
588 Объявляет — const uint_fast32_t t2 = b ^ t1;
589 Возвращает t2
```

<a id="sym-2104410"></a>

## simde_x_ternarylogic_0x3a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 594 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x3a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 594–601

```
595 Объявляет — const uint_fast32_t t0 = ~b;
596 Объявляет — const uint_fast32_t t1 = a & t0;
597 Объявляет — const uint_fast32_t t2 = ~a;
598 Объявляет — const uint_fast32_t t3 = t2 & c;
599 Объявляет — const uint_fast32_t t4 = t1 | t3;
600 Возвращает t4
```

<a id="sym-2104411"></a>

## simde_x_ternarylogic_0x3b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 605 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x3b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 605–611

```
606 Объявляет — const uint_fast32_t t0 = ~b;
607 Объявляет — const uint_fast32_t t1 = ~a;
608 Объявляет — const uint_fast32_t t2 = t1 & c;
609 Объявляет — const uint_fast32_t t3 = t0 | t2;
610 Возвращает t3
```

<a id="sym-2104412"></a>

## simde_x_ternarylogic_0x3c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 615 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x3c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 615–619

```
616 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
616 Операция — ;
617 Объявляет — const uint_fast32_t t0 = b ^ a;
618 Возвращает t0
```

<a id="sym-2104413"></a>

## simde_x_ternarylogic_0x3d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 623 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x3d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 623–629

```
624 Объявляет — const uint_fast32_t t0 = a ^ b;
625 Объявляет — const uint_fast32_t t1 = a | c;
626 Объявляет — const uint_fast32_t t2 = ~t1;
627 Объявляет — const uint_fast32_t t3 = t0 | t2;
628 Возвращает t3
```

<a id="sym-2104414"></a>

## simde_x_ternarylogic_0x3e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 633 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x3e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 633–639

```
634 Объявляет — const uint_fast32_t t0 = ~a;
635 Объявляет — const uint_fast32_t t1 = t0 & c;
636 Объявляет — const uint_fast32_t t2 = a ^ b;
637 Объявляет — const uint_fast32_t t3 = t1 | t2;
638 Возвращает t3
```

<a id="sym-2104415"></a>

## simde_x_ternarylogic_0x3f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 643 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x3f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 643–648

```
644 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
644 Операция — ;
645 Объявляет — const uint_fast32_t t0 = b & a;
646 Объявляет — const uint_fast32_t t1 = ~t0;
647 Возвращает t1
```

<a id="sym-2104416"></a>

## simde_x_ternarylogic_0x40_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 652 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x40_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 652–657

```
653 Объявляет — const uint_fast32_t t0 = ~c;
654 Объявляет — const uint_fast32_t t1 = t0 & a;
655 Объявляет — const uint_fast32_t t2 = t1 & b;
656 Возвращает t2
```

<a id="sym-2104417"></a>

## simde_x_ternarylogic_0x41_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 661 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x41_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 661–666

```
662 Объявляет — const uint_fast32_t t0 = b ^ a;
663 Объявляет — const uint_fast32_t t1 = c | t0;
664 Объявляет — const uint_fast32_t t2 = ~t1;
665 Возвращает t2
```

<a id="sym-2104418"></a>

## simde_x_ternarylogic_0x42_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 670 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x42_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 670–675

```
671 Объявляет — const uint_fast32_t t0 = a ^ c;
672 Объявляет — const uint_fast32_t t1 = b ^ c;
673 Объявляет — const uint_fast32_t t2 = t0 & t1;
674 Возвращает t2
```

<a id="sym-2104419"></a>

## simde_x_ternarylogic_0x43_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 679 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x43_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 679–686

```
680 Объявляет — const uint_fast32_t t0 = a & c;
681 Объявляет — const uint_fast32_t t1 = ~t0;
682 Объявляет — const uint_fast32_t t2 = ~b;
683 Объявляет — const uint_fast32_t t3 = a ^ t2;
684 Объявляет — const uint_fast32_t t4 = t1 & t3;
685 Возвращает t4
```

<a id="sym-2104420"></a>

## simde_x_ternarylogic_0x44_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 690 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x44_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 690–695

```
691 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
691 Операция — ;
692 Объявляет — const uint_fast32_t t0 = ~c;
693 Объявляет — const uint_fast32_t t1 = b & t0;
694 Возвращает t1
```

<a id="sym-2104421"></a>

## simde_x_ternarylogic_0x45_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 699 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x45_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 699–705

```
700 Объявляет — const uint_fast32_t t0 = ~c;
701 Объявляет — const uint_fast32_t t1 = ~a;
702 Объявляет — const uint_fast32_t t2 = t1 | b;
703 Объявляет — const uint_fast32_t t3 = t0 & t2;
704 Возвращает t3
```

<a id="sym-2104422"></a>

## simde_x_ternarylogic_0x46_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 709 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x46_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 709–715

```
710 Объявляет — const uint_fast32_t t0 = a & c;
711 Объявляет — const uint_fast32_t t1 = ~t0;
712 Объявляет — const uint_fast32_t t2 = b ^ c;
713 Объявляет — const uint_fast32_t t3 = t1 & t2;
714 Возвращает t3
```

<a id="sym-2104423"></a>

## simde_x_ternarylogic_0x47_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 719 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x47_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 719–725

```
720 Объявляет — const uint_fast32_t t0 = b & c;
721 Объявляет — const uint_fast32_t t1 = ~a;
722 Объявляет — const uint_fast32_t t2 = t1 | b;
723 Объявляет — const uint_fast32_t t3 = t0 ^ t2;
724 Возвращает t3
```

<a id="sym-2104424"></a>

## simde_x_ternarylogic_0x48_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 729 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x48_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 729–733

```
730 Объявляет — const uint_fast32_t t0 = a ^ c;
731 Объявляет — const uint_fast32_t t1 = b & t0;
732 Возвращает t1
```

<a id="sym-2104425"></a>

## simde_x_ternarylogic_0x49_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 737 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x49_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 737–745

```
738 Объявляет — const uint_fast32_t t0 = ~a;
739 Объявляет — const uint_fast32_t t1 = t0 | b;
740 Объявляет — const uint_fast32_t t2 = ~a;
741 Объявляет — const uint_fast32_t t3 = b ^ c;
742 Объявляет — const uint_fast32_t t4 = t2 ^ t3;
743 Объявляет — const uint_fast32_t t5 = t1 & t4;
744 Возвращает t5
```

<a id="sym-2104426"></a>

## simde_x_ternarylogic_0x4a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 749 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x4a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 749–754

```
750 Объявляет — const uint_fast32_t t0 = b | c;
751 Объявляет — const uint_fast32_t t1 = a ^ c;
752 Объявляет — const uint_fast32_t t2 = t0 & t1;
753 Возвращает t2
```

<a id="sym-2104427"></a>

## simde_x_ternarylogic_0x4b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 758 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x4b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 758–763

```
759 Объявляет — const uint_fast32_t t0 = ~b;
760 Объявляет — const uint_fast32_t t1 = t0 | c;
761 Объявляет — const uint_fast32_t t2 = a ^ t1;
762 Возвращает t2
```

<a id="sym-2104428"></a>

## simde_x_ternarylogic_0x4c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 767 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x4c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 767–772

```
768 Объявляет — const uint_fast32_t t0 = a & c;
769 Объявляет — const uint_fast32_t t1 = ~t0;
770 Объявляет — const uint_fast32_t t2 = b & t1;
771 Возвращает t2
```

<a id="sym-2104429"></a>

## simde_x_ternarylogic_0x4d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 776 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x4d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 776–786

```
777 Объявляет — const uint_fast32_t t0 = a & c;
778 Объявляет — const uint_fast32_t t1 = ~t0;
779 Объявляет — const uint_fast32_t t2 = b & t1;
780 Объявляет — const uint_fast32_t t3 = ~b;
781 Объявляет — const uint_fast32_t t4 = a | c;
782 Объявляет — const uint_fast32_t t5 = ~t4;
783 Объявляет — const uint_fast32_t t6 = t3 & t5;
784 Объявляет — const uint_fast32_t t7 = t2 | t6;
785 Возвращает t7
```

<a id="sym-2104430"></a>

## simde_x_ternarylogic_0x4e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 790 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x4e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 790–797

```
791 Объявляет — const uint_fast32_t t0 = ~a;
792 Объявляет — const uint_fast32_t t1 = c & t0;
793 Объявляет — const uint_fast32_t t2 = ~c;
794 Объявляет — const uint_fast32_t t3 = t2 & b;
795 Объявляет — const uint_fast32_t t4 = t1 | t3;
796 Возвращает t4
```

<a id="sym-2104431"></a>

## simde_x_ternarylogic_0x4f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 801 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x4f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 801–807

```
802 Объявляет — const uint_fast32_t t0 = ~a;
803 Объявляет — const uint_fast32_t t1 = ~c;
804 Объявляет — const uint_fast32_t t2 = b & t1;
805 Объявляет — const uint_fast32_t t3 = t0 | t2;
806 Возвращает t3
```

<a id="sym-2104432"></a>

## simde_x_ternarylogic_0x50_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 811 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x50_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 811–816

```
812 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
812 Операция — ;
813 Объявляет — const uint_fast32_t t0 = ~c;
814 Объявляет — const uint_fast32_t t1 = a & t0;
815 Возвращает t1
```

<a id="sym-2104433"></a>

## simde_x_ternarylogic_0x51_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 820 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x51_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 820–826

```
821 Объявляет — const uint_fast32_t t0 = ~c;
822 Объявляет — const uint_fast32_t t1 = ~b;
823 Объявляет — const uint_fast32_t t2 = t1 | a;
824 Объявляет — const uint_fast32_t t3 = t0 & t2;
825 Возвращает t3
```

<a id="sym-2104434"></a>

## simde_x_ternarylogic_0x52_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 830 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x52_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 830–836

```
831 Объявляет — const uint_fast32_t t0 = b & c;
832 Объявляет — const uint_fast32_t t1 = ~t0;
833 Объявляет — const uint_fast32_t t2 = a ^ c;
834 Объявляет — const uint_fast32_t t3 = t1 & t2;
835 Возвращает t3
```

<a id="sym-2104435"></a>

## simde_x_ternarylogic_0x53_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 840 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x53_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 840–846

```
841 Объявляет — const uint_fast32_t t0 = a & c;
842 Объявляет — const uint_fast32_t t1 = ~b;
843 Объявляет — const uint_fast32_t t2 = t1 | a;
844 Объявляет — const uint_fast32_t t3 = t0 ^ t2;
845 Возвращает t3
```

<a id="sym-2104436"></a>

## simde_x_ternarylogic_0x54_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 850 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x54_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 850–855

```
851 Объявляет — const uint_fast32_t t0 = ~c;
852 Объявляет — const uint_fast32_t t1 = a | b;
853 Объявляет — const uint_fast32_t t2 = t0 & t1;
854 Возвращает t2
```

<a id="sym-2104437"></a>

## simde_x_ternarylogic_0x55_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 859 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x55_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 859–864

```
860 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
860 Операция — ;
861 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
861 Операция — ;
862 Объявляет — const uint_fast32_t t0 = ~c;
863 Возвращает t0
```

<a id="sym-2104438"></a>

## simde_x_ternarylogic_0x56_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 868 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x56_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 868–872

```
869 Объявляет — const uint_fast32_t t0 = b | a;
870 Объявляет — const uint_fast32_t t1 = c ^ t0;
871 Возвращает t1
```

<a id="sym-2104439"></a>

## simde_x_ternarylogic_0x57_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 876 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x57_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 876–881

```
877 Объявляет — const uint_fast32_t t0 = b | a;
878 Объявляет — const uint_fast32_t t1 = c & t0;
879 Объявляет — const uint_fast32_t t2 = ~t1;
880 Возвращает t2
```

<a id="sym-2104440"></a>

## simde_x_ternarylogic_0x58_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 885 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x58_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 885–890

```
886 Объявляет — const uint_fast32_t t0 = a | b;
887 Объявляет — const uint_fast32_t t1 = a ^ c;
888 Объявляет — const uint_fast32_t t2 = t0 & t1;
889 Возвращает t2
```

<a id="sym-2104441"></a>

## simde_x_ternarylogic_0x59_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 894 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x59_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 894–899

```
895 Объявляет — const uint_fast32_t t0 = ~b;
896 Объявляет — const uint_fast32_t t1 = t0 | a;
897 Объявляет — const uint_fast32_t t2 = c ^ t1;
898 Возвращает t2
```

<a id="sym-2104442"></a>

## simde_x_ternarylogic_0x5a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 903 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x5a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 903–907

```
904 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
904 Операция — ;
905 Объявляет — const uint_fast32_t t0 = c ^ a;
906 Возвращает t0
```

<a id="sym-2104443"></a>

## simde_x_ternarylogic_0x5b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 911 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x5b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 911–917

```
912 Объявляет — const uint_fast32_t t0 = a | b;
913 Объявляет — const uint_fast32_t t1 = ~t0;
914 Объявляет — const uint_fast32_t t2 = a ^ c;
915 Объявляет — const uint_fast32_t t3 = t1 | t2;
916 Возвращает t3
```

<a id="sym-2104444"></a>

## simde_x_ternarylogic_0x5c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 921 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x5c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 921–928

```
922 Объявляет — const uint_fast32_t t0 = ~c;
923 Объявляет — const uint_fast32_t t1 = a & t0;
924 Объявляет — const uint_fast32_t t2 = ~a;
925 Объявляет — const uint_fast32_t t3 = t2 & b;
926 Объявляет — const uint_fast32_t t4 = t1 | t3;
927 Возвращает t4
```

<a id="sym-2104445"></a>

## simde_x_ternarylogic_0x5d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 932 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x5d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 932–938

```
933 Объявляет — const uint_fast32_t t0 = ~c;
934 Объявляет — const uint_fast32_t t1 = ~a;
935 Объявляет — const uint_fast32_t t2 = t1 & b;
936 Объявляет — const uint_fast32_t t3 = t0 | t2;
937 Возвращает t3
```

<a id="sym-2104446"></a>

## simde_x_ternarylogic_0x5e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 942 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x5e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 942–948

```
943 Объявляет — const uint_fast32_t t0 = ~c;
944 Объявляет — const uint_fast32_t t1 = t0 & b;
945 Объявляет — const uint_fast32_t t2 = a ^ c;
946 Объявляет — const uint_fast32_t t3 = t1 | t2;
947 Возвращает t3
```

<a id="sym-2104447"></a>

## simde_x_ternarylogic_0x5f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 952 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x5f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 952–957

```
953 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
953 Операция — ;
954 Объявляет — const uint_fast32_t t0 = c & a;
955 Объявляет — const uint_fast32_t t1 = ~t0;
956 Возвращает t1
```

<a id="sym-2104448"></a>

## simde_x_ternarylogic_0x60_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 961 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x60_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 961–965

```
962 Объявляет — const uint_fast32_t t0 = b ^ c;
963 Объявляет — const uint_fast32_t t1 = a & t0;
964 Возвращает t1
```

<a id="sym-2104449"></a>

## simde_x_ternarylogic_0x61_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 969 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x61_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 969–977

```
970 Объявляет — const uint_fast32_t t0 = ~b;
971 Объявляет — const uint_fast32_t t1 = t0 | a;
972 Объявляет — const uint_fast32_t t2 = ~b;
973 Объявляет — const uint_fast32_t t3 = a ^ c;
974 Объявляет — const uint_fast32_t t4 = t2 ^ t3;
975 Объявляет — const uint_fast32_t t5 = t1 & t4;
976 Возвращает t5
```

<a id="sym-2104450"></a>

## simde_x_ternarylogic_0x62_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 981 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x62_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 981–986

```
982 Объявляет — const uint_fast32_t t0 = a | c;
983 Объявляет — const uint_fast32_t t1 = b ^ c;
984 Объявляет — const uint_fast32_t t2 = t0 & t1;
985 Возвращает t2
```

<a id="sym-2104451"></a>

## simde_x_ternarylogic_0x63_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 990 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x63_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 990–995

```
991 Объявляет — const uint_fast32_t t0 = ~a;
992 Объявляет — const uint_fast32_t t1 = t0 | c;
993 Объявляет — const uint_fast32_t t2 = b ^ t1;
994 Возвращает t2
```

<a id="sym-2104452"></a>

## simde_x_ternarylogic_0x64_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 999 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x64_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 999–1004

```
1000 Объявляет — const uint_fast32_t t0 = a | b;
1001 Объявляет — const uint_fast32_t t1 = b ^ c;
1002 Объявляет — const uint_fast32_t t2 = t0 & t1;
1003 Возвращает t2
```

<a id="sym-2104453"></a>

## simde_x_ternarylogic_0x65_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1008 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x65_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1008–1013

```
1009 Объявляет — const uint_fast32_t t0 = ~a;
1010 Объявляет — const uint_fast32_t t1 = t0 | b;
1011 Объявляет — const uint_fast32_t t2 = c ^ t1;
1012 Возвращает t2
```

<a id="sym-2104454"></a>

## simde_x_ternarylogic_0x66_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1017 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x66_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1017–1021

```
1018 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
1018 Операция — ;
1019 Объявляет — const uint_fast32_t t0 = c ^ b;
1020 Возвращает t0
```

<a id="sym-2104455"></a>

## simde_x_ternarylogic_0x67_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1025 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x67_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1025–1031

```
1026 Объявляет — const uint_fast32_t t0 = b ^ c;
1027 Объявляет — const uint_fast32_t t1 = a | b;
1028 Объявляет — const uint_fast32_t t2 = ~t1;
1029 Объявляет — const uint_fast32_t t3 = t0 | t2;
1030 Возвращает t3
```

<a id="sym-2104456"></a>

## simde_x_ternarylogic_0x68_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1035 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x68_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1035–1043

```
1036 Объявляет — const uint_fast32_t t0 = b ^ c;
1037 Объявляет — const uint_fast32_t t1 = a & t0;
1038 Объявляет — const uint_fast32_t t2 = ~a;
1039 Объявляет — const uint_fast32_t t3 = b & c;
1040 Объявляет — const uint_fast32_t t4 = t2 & t3;
1041 Объявляет — const uint_fast32_t t5 = t1 | t4;
1042 Возвращает t5
```

<a id="sym-2104457"></a>

## simde_x_ternarylogic_0x69_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1047 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x69_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1047–1052

```
1048 Объявляет — const uint_fast32_t t0 = b ^ c;
1049 Объявляет — const uint_fast32_t t1 = a ^ t0;
1050 Объявляет — const uint_fast32_t t2 = ~t1;
1051 Возвращает t2
```

<a id="sym-2104458"></a>

## simde_x_ternarylogic_0x6a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1056 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x6a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1056–1060

```
1057 Объявляет — const uint_fast32_t t0 = b & a;
1058 Объявляет — const uint_fast32_t t1 = c ^ t0;
1059 Возвращает t1
```

<a id="sym-2104459"></a>

## simde_x_ternarylogic_0x6b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1064 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x6b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1064–1073

```
1065 Объявляет — const uint_fast32_t t0 = ~a;
1066 Объявляет — const uint_fast32_t t1 = t0 & c;
1067 Объявляет — const uint_fast32_t c1 = ~HEDLEY_STATIC_CAST(uint_fast32_t, 0);
1068 Объявляет — const uint_fast32_t t2 = a ^ c1;
1069 Объявляет — const uint_fast32_t t3 = b ^ c;
1070 Объявляет — const uint_fast32_t t4 = t2 ^ t3;
1071 Объявляет — const uint_fast32_t t5 = t1 | t4;
1072 Возвращает t5
```

<a id="sym-2104460"></a>

## simde_x_ternarylogic_0x6c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1077 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x6c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1077–1081

```
1078 Объявляет — const uint_fast32_t t0 = a & c;
1079 Объявляет — const uint_fast32_t t1 = b ^ t0;
1080 Возвращает t1
```

<a id="sym-2104461"></a>

## simde_x_ternarylogic_0x6d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1085 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x6d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1085–1094

```
1086 Объявляет — const uint_fast32_t t0 = ~a;
1087 Объявляет — const uint_fast32_t t1 = t0 & b;
1088 Объявляет — const uint_fast32_t c1 = ~HEDLEY_STATIC_CAST(uint_fast32_t, 0);
1089 Объявляет — const uint_fast32_t t2 = a ^ c1;
1090 Объявляет — const uint_fast32_t t3 = b ^ c;
1091 Объявляет — const uint_fast32_t t4 = t2 ^ t3;
1092 Объявляет — const uint_fast32_t t5 = t1 | t4;
1093 Возвращает t5
```

<a id="sym-2104462"></a>

## simde_x_ternarylogic_0x6e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1098 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x6e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1098–1104

```
1099 Объявляет — const uint_fast32_t t0 = ~a;
1100 Объявляет — const uint_fast32_t t1 = t0 & b;
1101 Объявляет — const uint_fast32_t t2 = b ^ c;
1102 Объявляет — const uint_fast32_t t3 = t1 | t2;
1103 Возвращает t3
```

<a id="sym-2104463"></a>

## simde_x_ternarylogic_0x6f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1108 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x6f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1108–1113

```
1109 Объявляет — const uint_fast32_t t0 = ~a;
1110 Объявляет — const uint_fast32_t t1 = b ^ c;
1111 Объявляет — const uint_fast32_t t2 = t0 | t1;
1112 Возвращает t2
```

<a id="sym-2104464"></a>

## simde_x_ternarylogic_0x70_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1117 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x70_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1117–1122

```
1118 Объявляет — const uint_fast32_t t0 = b & c;
1119 Объявляет — const uint_fast32_t t1 = ~t0;
1120 Объявляет — const uint_fast32_t t2 = a & t1;
1121 Возвращает t2
```

<a id="sym-2104465"></a>

## simde_x_ternarylogic_0x71_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1126 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x71_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1126–1133

```
1127 Объявляет — const uint_fast32_t t0 = b | c;
1128 Объявляет — const uint_fast32_t t1 = ~t0;
1129 Объявляет — const uint_fast32_t t2 = b ^ c;
1130 Объявляет — const uint_fast32_t t3 = a & t2;
1131 Объявляет — const uint_fast32_t t4 = t1 | t3;
1132 Возвращает t4
```

<a id="sym-2104466"></a>

## simde_x_ternarylogic_0x72_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1137 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x72_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1137–1144

```
1138 Объявляет — const uint_fast32_t t0 = ~b;
1139 Объявляет — const uint_fast32_t t1 = c & t0;
1140 Объявляет — const uint_fast32_t t2 = ~c;
1141 Объявляет — const uint_fast32_t t3 = t2 & a;
1142 Объявляет — const uint_fast32_t t4 = t1 | t3;
1143 Возвращает t4
```

<a id="sym-2104467"></a>

## simde_x_ternarylogic_0x73_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1148 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x73_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1148–1154

```
1149 Объявляет — const uint_fast32_t t0 = ~b;
1150 Объявляет — const uint_fast32_t t1 = ~c;
1151 Объявляет — const uint_fast32_t t2 = a & t1;
1152 Объявляет — const uint_fast32_t t3 = t0 | t2;
1153 Возвращает t3
```

<a id="sym-2104468"></a>

## simde_x_ternarylogic_0x74_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1158 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x74_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1158–1165

```
1159 Объявляет — const uint_fast32_t t0 = ~c;
1160 Объявляет — const uint_fast32_t t1 = b & t0;
1161 Объявляет — const uint_fast32_t t2 = ~b;
1162 Объявляет — const uint_fast32_t t3 = t2 & a;
1163 Объявляет — const uint_fast32_t t4 = t1 | t3;
1164 Возвращает t4
```

<a id="sym-2104469"></a>

## simde_x_ternarylogic_0x75_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1169 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x75_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1169–1175

```
1170 Объявляет — const uint_fast32_t t0 = ~c;
1171 Объявляет — const uint_fast32_t t1 = ~b;
1172 Объявляет — const uint_fast32_t t2 = a & t1;
1173 Объявляет — const uint_fast32_t t3 = t0 | t2;
1174 Возвращает t3
```

<a id="sym-2104470"></a>

## simde_x_ternarylogic_0x76_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1179 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x76_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1179–1185

```
1180 Объявляет — const uint_fast32_t t0 = ~b;
1181 Объявляет — const uint_fast32_t t1 = t0 & a;
1182 Объявляет — const uint_fast32_t t2 = b ^ c;
1183 Объявляет — const uint_fast32_t t3 = t1 | t2;
1184 Возвращает t3
```

<a id="sym-2104471"></a>

## simde_x_ternarylogic_0x77_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1189 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x77_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1189–1194

```
1190 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
1190 Операция — ;
1191 Объявляет — const uint_fast32_t t0 = c & b;
1192 Объявляет — const uint_fast32_t t1 = ~t0;
1193 Возвращает t1
```

<a id="sym-2104472"></a>

## simde_x_ternarylogic_0x78_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1198 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x78_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1198–1202

```
1199 Объявляет — const uint_fast32_t t0 = b & c;
1200 Объявляет — const uint_fast32_t t1 = a ^ t0;
1201 Возвращает t1
```

<a id="sym-2104473"></a>

## simde_x_ternarylogic_0x79_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1206 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x79_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1206–1215

```
1207 Объявляет — const uint_fast32_t t0 = ~b;
1208 Объявляет — const uint_fast32_t t1 = t0 & a;
1209 Объявляет — const uint_fast32_t c1 = ~HEDLEY_STATIC_CAST(uint_fast32_t, 0);
1210 Объявляет — const uint_fast32_t t2 = b ^ c1;
1211 Объявляет — const uint_fast32_t t3 = a ^ c;
1212 Объявляет — const uint_fast32_t t4 = t2 ^ t3;
1213 Объявляет — const uint_fast32_t t5 = t1 | t4;
1214 Возвращает t5
```

<a id="sym-2104474"></a>

## simde_x_ternarylogic_0x7a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1219 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x7a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1219–1225

```
1220 Объявляет — const uint_fast32_t t0 = ~b;
1221 Объявляет — const uint_fast32_t t1 = t0 & a;
1222 Объявляет — const uint_fast32_t t2 = a ^ c;
1223 Объявляет — const uint_fast32_t t3 = t1 | t2;
1224 Возвращает t3
```

<a id="sym-2104475"></a>

## simde_x_ternarylogic_0x7b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1229 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x7b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1229–1234

```
1230 Объявляет — const uint_fast32_t t0 = ~b;
1231 Объявляет — const uint_fast32_t t1 = a ^ c;
1232 Объявляет — const uint_fast32_t t2 = t0 | t1;
1233 Возвращает t2
```

<a id="sym-2104476"></a>

## simde_x_ternarylogic_0x7c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1238 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x7c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1238–1244

```
1239 Объявляет — const uint_fast32_t t0 = ~c;
1240 Объявляет — const uint_fast32_t t1 = t0 & a;
1241 Объявляет — const uint_fast32_t t2 = a ^ b;
1242 Объявляет — const uint_fast32_t t3 = t1 | t2;
1243 Возвращает t3
```

<a id="sym-2104477"></a>

## simde_x_ternarylogic_0x7d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1248 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x7d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1248–1253

```
1249 Объявляет — const uint_fast32_t t0 = ~c;
1250 Объявляет — const uint_fast32_t t1 = a ^ b;
1251 Объявляет — const uint_fast32_t t2 = t0 | t1;
1252 Возвращает t2
```

<a id="sym-2104478"></a>

## simde_x_ternarylogic_0x7e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1257 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x7e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1257–1262

```
1258 Объявляет — const uint_fast32_t t0 = a ^ b;
1259 Объявляет — const uint_fast32_t t1 = a ^ c;
1260 Объявляет — const uint_fast32_t t2 = t0 | t1;
1261 Возвращает t2
```

<a id="sym-2104479"></a>

## simde_x_ternarylogic_0x7f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1266 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x7f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1266–1272

```
1267 Объявляет — const uint_fast32_t t0 = a & b;
1268 Объявляет — const uint_fast32_t t1 = t0 & c;
1269 Объявляет — const uint_fast32_t c1 = ~HEDLEY_STATIC_CAST(uint_fast32_t, 0);
1270 Объявляет — const uint_fast32_t t2 = t1 ^ c1;
1271 Возвращает t2
```

<a id="sym-2104480"></a>

## simde_x_ternarylogic_0x80_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1276 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x80_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1276–1280

```
1277 Объявляет — const uint_fast32_t t0 = b & c;
1278 Объявляет — const uint_fast32_t t1 = a & t0;
1279 Возвращает t1
```

<a id="sym-2104481"></a>

## simde_x_ternarylogic_0x81_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1284 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x81_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1284–1291

```
1285 Объявляет — const uint_fast32_t t0 = a ^ c;
1286 Объявляет — const uint_fast32_t t1 = ~t0;
1287 Объявляет — const uint_fast32_t t2 = ~b;
1288 Объявляет — const uint_fast32_t t3 = a ^ t2;
1289 Объявляет — const uint_fast32_t t4 = t1 & t3;
1290 Возвращает t4
```

<a id="sym-2104482"></a>

## simde_x_ternarylogic_0x82_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1295 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x82_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1295–1300

```
1296 Объявляет — const uint_fast32_t t0 = b ^ a;
1297 Объявляет — const uint_fast32_t t1 = ~t0;
1298 Объявляет — const uint_fast32_t t2 = c & t1;
1299 Возвращает t2
```

<a id="sym-2104483"></a>

## simde_x_ternarylogic_0x83_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1304 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x83_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1304–1311

```
1305 Объявляет — const uint_fast32_t t0 = a ^ b;
1306 Объявляет — const uint_fast32_t t1 = ~t0;
1307 Объявляет — const uint_fast32_t t2 = ~a;
1308 Объявляет — const uint_fast32_t t3 = t2 | c;
1309 Объявляет — const uint_fast32_t t4 = t1 & t3;
1310 Возвращает t4
```

<a id="sym-2104484"></a>

## simde_x_ternarylogic_0x84_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1315 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x84_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1315–1320

```
1316 Объявляет — const uint_fast32_t t0 = a ^ c;
1317 Объявляет — const uint_fast32_t t1 = ~t0;
1318 Объявляет — const uint_fast32_t t2 = b & t1;
1319 Возвращает t2
```

<a id="sym-2104485"></a>

## simde_x_ternarylogic_0x85_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1324 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x85_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1324–1331

```
1325 Объявляет — const uint_fast32_t t0 = a ^ c;
1326 Объявляет — const uint_fast32_t t1 = ~t0;
1327 Объявляет — const uint_fast32_t t2 = ~c;
1328 Объявляет — const uint_fast32_t t3 = t2 | b;
1329 Объявляет — const uint_fast32_t t4 = t1 & t3;
1330 Возвращает t4
```

<a id="sym-2104486"></a>

## simde_x_ternarylogic_0x86_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1335 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x86_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1335–1341

```
1336 Объявляет — const uint_fast32_t t0 = b | c;
1337 Объявляет — const uint_fast32_t t1 = a ^ b;
1338 Объявляет — const uint_fast32_t t2 = c ^ t1;
1339 Объявляет — const uint_fast32_t t3 = t0 & t2;
1340 Возвращает t3
```

<a id="sym-2104487"></a>

## simde_x_ternarylogic_0x87_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1345 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x87_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1345–1350

```
1346 Объявляет — const uint_fast32_t t0 = b & c;
1347 Объявляет — const uint_fast32_t t1 = a ^ t0;
1348 Объявляет — const uint_fast32_t t2 = ~t1;
1349 Возвращает t2
```

<a id="sym-2104488"></a>

## simde_x_ternarylogic_0x88_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1354 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x88_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1354–1358

```
1355 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
1355 Операция — ;
1356 Объявляет — const uint_fast32_t t0 = c & b;
1357 Возвращает t0
```

<a id="sym-2104489"></a>

## simde_x_ternarylogic_0x89_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1362 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x89_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1362–1369

```
1363 Объявляет — const uint_fast32_t t0 = b ^ c;
1364 Объявляет — const uint_fast32_t t1 = ~t0;
1365 Объявляет — const uint_fast32_t t2 = ~a;
1366 Объявляет — const uint_fast32_t t3 = t2 | b;
1367 Объявляет — const uint_fast32_t t4 = t1 & t3;
1368 Возвращает t4
```

<a id="sym-2104490"></a>

## simde_x_ternarylogic_0x8a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1373 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x8a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1373–1378

```
1374 Объявляет — const uint_fast32_t t0 = ~a;
1375 Объявляет — const uint_fast32_t t1 = t0 | b;
1376 Объявляет — const uint_fast32_t t2 = c & t1;
1377 Возвращает t2
```

<a id="sym-2104491"></a>

## simde_x_ternarylogic_0x8b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1382 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x8b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1382–1389

```
1383 Объявляет — const uint_fast32_t t0 = ~a;
1384 Объявляет — const uint_fast32_t t1 = t0 | b;
1385 Объявляет — const uint_fast32_t t2 = ~b;
1386 Объявляет — const uint_fast32_t t3 = t2 | c;
1387 Объявляет — const uint_fast32_t t4 = t1 & t3;
1388 Возвращает t4
```

<a id="sym-2104492"></a>

## simde_x_ternarylogic_0x8c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1393 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x8c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1393–1398

```
1394 Объявляет — const uint_fast32_t t0 = ~a;
1395 Объявляет — const uint_fast32_t t1 = t0 | c;
1396 Объявляет — const uint_fast32_t t2 = b & t1;
1397 Возвращает t2
```

<a id="sym-2104493"></a>

## simde_x_ternarylogic_0x8d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1402 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x8d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1402–1409

```
1403 Объявляет — const uint_fast32_t t0 = ~c;
1404 Объявляет — const uint_fast32_t t1 = t0 | b;
1405 Объявляет — const uint_fast32_t t2 = ~a;
1406 Объявляет — const uint_fast32_t t3 = t2 | c;
1407 Объявляет — const uint_fast32_t t4 = t1 & t3;
1408 Возвращает t4
```

<a id="sym-2104494"></a>

## simde_x_ternarylogic_0x8e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1413 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x8e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1413–1420

```
1414 Объявляет — const uint_fast32_t t0 = b & c;
1415 Объявляет — const uint_fast32_t t1 = ~a;
1416 Объявляет — const uint_fast32_t t2 = b ^ c;
1417 Объявляет — const uint_fast32_t t3 = t1 & t2;
1418 Объявляет — const uint_fast32_t t4 = t0 | t3;
1419 Возвращает t4
```

<a id="sym-2104495"></a>

## simde_x_ternarylogic_0x8f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1424 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x8f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1424–1429

```
1425 Объявляет — const uint_fast32_t t0 = ~a;
1426 Объявляет — const uint_fast32_t t1 = b & c;
1427 Объявляет — const uint_fast32_t t2 = t0 | t1;
1428 Возвращает t2
```

<a id="sym-2104496"></a>

## simde_x_ternarylogic_0x90_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1433 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x90_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1433–1438

```
1434 Объявляет — const uint_fast32_t t0 = b ^ c;
1435 Объявляет — const uint_fast32_t t1 = ~t0;
1436 Объявляет — const uint_fast32_t t2 = a & t1;
1437 Возвращает t2
```

<a id="sym-2104497"></a>

## simde_x_ternarylogic_0x91_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1442 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x91_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1442–1449

```
1443 Объявляет — const uint_fast32_t t0 = b ^ c;
1444 Объявляет — const uint_fast32_t t1 = ~t0;
1445 Объявляет — const uint_fast32_t t2 = ~b;
1446 Объявляет — const uint_fast32_t t3 = t2 | a;
1447 Объявляет — const uint_fast32_t t4 = t1 & t3;
1448 Возвращает t4
```

<a id="sym-2104498"></a>

## simde_x_ternarylogic_0x92_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1453 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x92_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1453–1459

```
1454 Объявляет — const uint_fast32_t t0 = a | c;
1455 Объявляет — const uint_fast32_t t1 = a ^ b;
1456 Объявляет — const uint_fast32_t t2 = c ^ t1;
1457 Объявляет — const uint_fast32_t t3 = t0 & t2;
1458 Возвращает t3
```

<a id="sym-2104499"></a>

## simde_x_ternarylogic_0x93_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1463 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x93_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1463–1468

```
1464 Объявляет — const uint_fast32_t t0 = a & c;
1465 Объявляет — const uint_fast32_t t1 = b ^ t0;
1466 Объявляет — const uint_fast32_t t2 = ~t1;
1467 Возвращает t2
```

<a id="sym-2104500"></a>

## simde_x_ternarylogic_0x94_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1472 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x94_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1472–1478

```
1473 Объявляет — const uint_fast32_t t0 = a | b;
1474 Объявляет — const uint_fast32_t t1 = a ^ c;
1475 Объявляет — const uint_fast32_t t2 = b ^ t1;
1476 Объявляет — const uint_fast32_t t3 = t0 & t2;
1477 Возвращает t3
```

<a id="sym-2104501"></a>

## simde_x_ternarylogic_0x95_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1482 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x95_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1482–1487

```
1483 Объявляет — const uint_fast32_t t0 = b & a;
1484 Объявляет — const uint_fast32_t t1 = c ^ t0;
1485 Объявляет — const uint_fast32_t t2 = ~t1;
1486 Возвращает t2
```

<a id="sym-2104502"></a>

## simde_x_ternarylogic_0x96_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1491 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x96_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1491–1495

```
1492 Объявляет — const uint_fast32_t t0 = b ^ c;
1493 Объявляет — const uint_fast32_t t1 = a ^ t0;
1494 Возвращает t1
```

<a id="sym-2104503"></a>

## simde_x_ternarylogic_0x97_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1499 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x97_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1499–1507

```
1500 Объявляет — const uint_fast32_t t0 = ~b;
1501 Объявляет — const uint_fast32_t t1 = t0 | a;
1502 Объявляет — const uint_fast32_t t2 = t1 ^ a;
1503 Объявляет — const uint_fast32_t t3 = b ^ c;
1504 Объявляет — const uint_fast32_t t4 = a ^ t3;
1505 Объявляет — const uint_fast32_t t5 = t2 | t4;
1506 Возвращает t5
```

<a id="sym-2104504"></a>

## simde_x_ternarylogic_0x98_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1511 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x98_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1511–1517

```
1512 Объявляет — const uint_fast32_t t0 = b ^ c;
1513 Объявляет — const uint_fast32_t t1 = ~t0;
1514 Объявляет — const uint_fast32_t t2 = a | b;
1515 Объявляет — const uint_fast32_t t3 = t1 & t2;
1516 Возвращает t3
```

<a id="sym-2104505"></a>

## simde_x_ternarylogic_0x99_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1521 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x99_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1521–1526

```
1522 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
1522 Операция — ;
1523 Объявляет — const uint_fast32_t t0 = c ^ b;
1524 Объявляет — const uint_fast32_t t1 = ~t0;
1525 Возвращает t1
```

<a id="sym-2104506"></a>

## simde_x_ternarylogic_0x9a_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1530 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x9a_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1530–1535

```
1531 Объявляет — const uint_fast32_t t0 = ~b;
1532 Объявляет — const uint_fast32_t t1 = t0 & a;
1533 Объявляет — const uint_fast32_t t2 = t1 ^ c;
1534 Возвращает t2
```

<a id="sym-2104507"></a>

## simde_x_ternarylogic_0x9b_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1539 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x9b_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1539–1546

```
1540 Объявляет — const uint_fast32_t t0 = b ^ c;
1541 Объявляет — const uint_fast32_t t1 = ~t0;
1542 Объявляет — const uint_fast32_t t2 = ~a;
1543 Объявляет — const uint_fast32_t t3 = t2 & c;
1544 Объявляет — const uint_fast32_t t4 = t1 | t3;
1545 Возвращает t4
```

<a id="sym-2104508"></a>

## simde_x_ternarylogic_0x9c_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1550 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x9c_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1550–1555

```
1551 Объявляет — const uint_fast32_t t0 = ~c;
1552 Объявляет — const uint_fast32_t t1 = t0 & a;
1553 Объявляет — const uint_fast32_t t2 = t1 ^ b;
1554 Возвращает t2
```

<a id="sym-2104509"></a>

## simde_x_ternarylogic_0x9d_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1559 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x9d_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1559–1566

```
1560 Объявляет — const uint_fast32_t t0 = b ^ c;
1561 Объявляет — const uint_fast32_t t1 = ~t0;
1562 Объявляет — const uint_fast32_t t2 = ~a;
1563 Объявляет — const uint_fast32_t t3 = t2 & b;
1564 Объявляет — const uint_fast32_t t4 = t1 | t3;
1565 Возвращает t4
```

<a id="sym-2104510"></a>

## simde_x_ternarylogic_0x9e_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1570 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x9e_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1570–1576

```
1571 Объявляет — const uint_fast32_t t0 = b & c;
1572 Объявляет — const uint_fast32_t t1 = a ^ b;
1573 Объявляет — const uint_fast32_t t2 = c ^ t1;
1574 Объявляет — const uint_fast32_t t3 = t0 | t2;
1575 Возвращает t3
```

<a id="sym-2104511"></a>

## simde_x_ternarylogic_0x9f_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1580 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0x9f_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1580–1585

```
1581 Объявляет — const uint_fast32_t t0 = b ^ c;
1582 Объявляет — const uint_fast32_t t1 = a & t0;
1583 Объявляет — const uint_fast32_t t2 = ~t1;
1584 Возвращает t2
```

<a id="sym-2104512"></a>

## simde_x_ternarylogic_0xa0_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1589 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa0_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1589–1593

```
1590 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
1590 Операция — ;
1591 Объявляет — const uint_fast32_t t0 = c & a;
1592 Возвращает t0
```

<a id="sym-2104513"></a>

## simde_x_ternarylogic_0xa1_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1597 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa1_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1597–1604

```
1598 Объявляет — const uint_fast32_t t0 = a ^ c;
1599 Объявляет — const uint_fast32_t t1 = ~t0;
1600 Объявляет — const uint_fast32_t t2 = ~b;
1601 Объявляет — const uint_fast32_t t3 = t2 | a;
1602 Объявляет — const uint_fast32_t t4 = t1 & t3;
1603 Возвращает t4
```

<a id="sym-2104514"></a>

## simde_x_ternarylogic_0xa2_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1608 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa2_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1608–1613

```
1609 Объявляет — const uint_fast32_t t0 = ~b;
1610 Объявляет — const uint_fast32_t t1 = a | t0;
1611 Объявляет — const uint_fast32_t t2 = c & t1;
1612 Возвращает t2
```

<a id="sym-2104515"></a>

## simde_x_ternarylogic_0xa3_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1617 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa3_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1617–1624

```
1618 Объявляет — const uint_fast32_t t0 = ~b;
1619 Объявляет — const uint_fast32_t t1 = t0 | a;
1620 Объявляет — const uint_fast32_t t2 = ~a;
1621 Объявляет — const uint_fast32_t t3 = t2 | c;
1622 Объявляет — const uint_fast32_t t4 = t1 & t3;
1623 Возвращает t4
```

<a id="sym-2104516"></a>

## simde_x_ternarylogic_0xa4_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1628 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa4_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1628–1634

```
1629 Объявляет — const uint_fast32_t t0 = a ^ c;
1630 Объявляет — const uint_fast32_t t1 = ~t0;
1631 Объявляет — const uint_fast32_t t2 = a | b;
1632 Объявляет — const uint_fast32_t t3 = t1 & t2;
1633 Возвращает t3
```

<a id="sym-2104517"></a>

## simde_x_ternarylogic_0xa5_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1638 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa5_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1638–1643

```
1639 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
1639 Операция — ;
1640 Объявляет — const uint_fast32_t t0 = c ^ a;
1641 Объявляет — const uint_fast32_t t1 = ~t0;
1642 Возвращает t1
```

<a id="sym-2104518"></a>

## simde_x_ternarylogic_0xa6_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1647 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa6_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1647–1652

```
1648 Объявляет — const uint_fast32_t t0 = ~a;
1649 Объявляет — const uint_fast32_t t1 = t0 & b;
1650 Объявляет — const uint_fast32_t t2 = t1 ^ c;
1651 Возвращает t2
```

<a id="sym-2104519"></a>

## simde_x_ternarylogic_0xa7_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1656 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa7_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1656–1663

```
1657 Объявляет — const uint_fast32_t t0 = a ^ c;
1658 Объявляет — const uint_fast32_t t1 = ~t0;
1659 Объявляет — const uint_fast32_t t2 = ~b;
1660 Объявляет — const uint_fast32_t t3 = t2 & c;
1661 Объявляет — const uint_fast32_t t4 = t1 | t3;
1662 Возвращает t4
```

<a id="sym-2104520"></a>

## simde_x_ternarylogic_0xa8_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1667 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa8_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1667–1671

```
1668 Объявляет — const uint_fast32_t t0 = a | b;
1669 Объявляет — const uint_fast32_t t1 = c & t0;
1670 Возвращает t1
```

<a id="sym-2104521"></a>

## simde_x_ternarylogic_0xa9_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1675 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xa9_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1675–1680

```
1676 Объявляет — const uint_fast32_t t0 = b | a;
1677 Объявляет — const uint_fast32_t t1 = c ^ t0;
1678 Объявляет — const uint_fast32_t t2 = ~t1;
1679 Возвращает t2
```

<a id="sym-2104522"></a>

## simde_x_ternarylogic_0xaa_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1684 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xaa_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1684–1688

```
1685 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
1685 Операция — ;
1686 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
1686 Операция — ;
1687 Возвращает c
```

<a id="sym-2104523"></a>

## simde_x_ternarylogic_0xab_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1692 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xab_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1692–1697

```
1693 Объявляет — const uint_fast32_t t0 = b | a;
1694 Объявляет — const uint_fast32_t t1 = ~t0;
1695 Объявляет — const uint_fast32_t t2 = c | t1;
1696 Возвращает t2
```

<a id="sym-2104524"></a>

## simde_x_ternarylogic_0xac_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1701 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xac_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1701–1707

```
1702 Объявляет — const uint_fast32_t t0 = a & c;
1703 Объявляет — const uint_fast32_t t1 = ~a;
1704 Объявляет — const uint_fast32_t t2 = t1 & b;
1705 Объявляет — const uint_fast32_t t3 = t0 | t2;
1706 Возвращает t3
```

<a id="sym-2104525"></a>

## simde_x_ternarylogic_0xad_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1711 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xad_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1711–1717

```
1712 Объявляет — const uint_fast32_t t0 = a ^ c;
1713 Объявляет — const uint_fast32_t t1 = ~t0;
1714 Объявляет — const uint_fast32_t t2 = b & c;
1715 Объявляет — const uint_fast32_t t3 = t1 | t2;
1716 Возвращает t3
```

<a id="sym-2104526"></a>

## simde_x_ternarylogic_0xae_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1721 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xae_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1721–1726

```
1722 Объявляет — const uint_fast32_t t0 = ~a;
1723 Объявляет — const uint_fast32_t t1 = t0 & b;
1724 Объявляет — const uint_fast32_t t2 = t1 | c;
1725 Возвращает t2
```

<a id="sym-2104527"></a>

## simde_x_ternarylogic_0xaf_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1730 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xaf_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1730–1735

```
1731 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
1731 Операция — ;
1732 Объявляет — const uint_fast32_t t0 = ~a;
1733 Объявляет — const uint_fast32_t t1 = c | t0;
1734 Возвращает t1
```

<a id="sym-2104528"></a>

## simde_x_ternarylogic_0xb0_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1739 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb0_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1739–1744

```
1740 Объявляет — const uint_fast32_t t0 = ~b;
1741 Объявляет — const uint_fast32_t t1 = t0 | c;
1742 Объявляет — const uint_fast32_t t2 = a & t1;
1743 Возвращает t2
```

<a id="sym-2104529"></a>

## simde_x_ternarylogic_0xb1_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1748 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb1_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1748–1755

```
1749 Объявляет — const uint_fast32_t t0 = ~c;
1750 Объявляет — const uint_fast32_t t1 = t0 | a;
1751 Объявляет — const uint_fast32_t t2 = ~b;
1752 Объявляет — const uint_fast32_t t3 = t2 | c;
1753 Объявляет — const uint_fast32_t t4 = t1 & t3;
1754 Возвращает t4
```

<a id="sym-2104530"></a>

## simde_x_ternarylogic_0xb2_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1759 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb2_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1759–1767

```
1760 Объявляет — const uint_fast32_t t0 = a & c;
1761 Объявляет — const uint_fast32_t t1 = b & t0;
1762 Объявляет — const uint_fast32_t t2 = ~b;
1763 Объявляет — const uint_fast32_t t3 = a | c;
1764 Объявляет — const uint_fast32_t t4 = t2 & t3;
1765 Объявляет — const uint_fast32_t t5 = t1 | t4;
1766 Возвращает t5
```

<a id="sym-2104531"></a>

## simde_x_ternarylogic_0xb3_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1771 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb3_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1771–1776

```
1772 Объявляет — const uint_fast32_t t0 = ~b;
1773 Объявляет — const uint_fast32_t t1 = a & c;
1774 Объявляет — const uint_fast32_t t2 = t0 | t1;
1775 Возвращает t2
```

<a id="sym-2104532"></a>

## simde_x_ternarylogic_0xb4_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1780 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb4_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1780–1785

```
1781 Объявляет — const uint_fast32_t t0 = ~c;
1782 Объявляет — const uint_fast32_t t1 = t0 & b;
1783 Объявляет — const uint_fast32_t t2 = t1 ^ a;
1784 Возвращает t2
```

<a id="sym-2104533"></a>

## simde_x_ternarylogic_0xb5_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1789 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb5_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1789–1796

```
1790 Объявляет — const uint_fast32_t t0 = a ^ c;
1791 Объявляет — const uint_fast32_t t1 = ~t0;
1792 Объявляет — const uint_fast32_t t2 = ~b;
1793 Объявляет — const uint_fast32_t t3 = t2 & a;
1794 Объявляет — const uint_fast32_t t4 = t1 | t3;
1795 Возвращает t4
```

<a id="sym-2104534"></a>

## simde_x_ternarylogic_0xb6_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1800 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb6_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1800–1806

```
1801 Объявляет — const uint_fast32_t t0 = a & c;
1802 Объявляет — const uint_fast32_t t1 = a ^ b;
1803 Объявляет — const uint_fast32_t t2 = c ^ t1;
1804 Объявляет — const uint_fast32_t t3 = t0 | t2;
1805 Возвращает t3
```

<a id="sym-2104535"></a>

## simde_x_ternarylogic_0xb7_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1810 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb7_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1810–1815

```
1811 Объявляет — const uint_fast32_t t0 = a ^ c;
1812 Объявляет — const uint_fast32_t t1 = b & t0;
1813 Объявляет — const uint_fast32_t t2 = ~t1;
1814 Возвращает t2
```

<a id="sym-2104536"></a>

## simde_x_ternarylogic_0xb8_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1819 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb8_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1819–1825

```
1820 Объявляет — const uint_fast32_t t0 = b & c;
1821 Объявляет — const uint_fast32_t t1 = ~b;
1822 Объявляет — const uint_fast32_t t2 = t1 & a;
1823 Объявляет — const uint_fast32_t t3 = t0 | t2;
1824 Возвращает t3
```

<a id="sym-2104537"></a>

## simde_x_ternarylogic_0xb9_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1829 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xb9_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1829–1835

```
1830 Объявляет — const uint_fast32_t t0 = b ^ c;
1831 Объявляет — const uint_fast32_t t1 = ~t0;
1832 Объявляет — const uint_fast32_t t2 = a & c;
1833 Объявляет — const uint_fast32_t t3 = t1 | t2;
1834 Возвращает t3
```

<a id="sym-2104538"></a>

## simde_x_ternarylogic_0xba_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1839 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xba_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1839–1844

```
1840 Объявляет — const uint_fast32_t t0 = ~b;
1841 Объявляет — const uint_fast32_t t1 = t0 & a;
1842 Объявляет — const uint_fast32_t t2 = t1 | c;
1843 Возвращает t2
```

<a id="sym-2104539"></a>

## simde_x_ternarylogic_0xbb_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1848 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xbb_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1848–1853

```
1849 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
1849 Операция — ;
1850 Объявляет — const uint_fast32_t t0 = ~b;
1851 Объявляет — const uint_fast32_t t1 = c | t0;
1852 Возвращает t1
```

<a id="sym-2104540"></a>

## simde_x_ternarylogic_0xbc_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1857 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xbc_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1857–1862

```
1858 Объявляет — const uint_fast32_t t0 = a & c;
1859 Объявляет — const uint_fast32_t t1 = a ^ b;
1860 Объявляет — const uint_fast32_t t2 = t0 | t1;
1861 Возвращает t2
```

<a id="sym-2104541"></a>

## simde_x_ternarylogic_0xbd_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1866 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xbd_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1866–1872

```
1867 Объявляет — const uint_fast32_t t0 = a ^ c;
1868 Объявляет — const uint_fast32_t t1 = ~t0;
1869 Объявляет — const uint_fast32_t t2 = a ^ b;
1870 Объявляет — const uint_fast32_t t3 = t1 | t2;
1871 Возвращает t3
```

<a id="sym-2104542"></a>

## simde_x_ternarylogic_0xbe_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1876 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xbe_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1876–1880

```
1877 Объявляет — const uint_fast32_t t0 = b ^ a;
1878 Объявляет — const uint_fast32_t t1 = c | t0;
1879 Возвращает t1
```

<a id="sym-2104543"></a>

## simde_x_ternarylogic_0xbf_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1884 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xbf_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1884–1889

```
1885 Объявляет — const uint_fast32_t t0 = b & a;
1886 Объявляет — const uint_fast32_t t1 = ~t0;
1887 Объявляет — const uint_fast32_t t2 = c | t1;
1888 Возвращает t2
```

<a id="sym-2104544"></a>

## simde_x_ternarylogic_0xc0_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1893 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc0_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1893–1897

```
1894 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
1894 Операция — ;
1895 Объявляет — const uint_fast32_t t0 = b & a;
1896 Возвращает t0
```

<a id="sym-2104545"></a>

## simde_x_ternarylogic_0xc1_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1901 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc1_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1901–1908

```
1902 Объявляет — const uint_fast32_t t0 = a ^ b;
1903 Объявляет — const uint_fast32_t t1 = ~t0;
1904 Объявляет — const uint_fast32_t t2 = ~c;
1905 Объявляет — const uint_fast32_t t3 = t2 | a;
1906 Объявляет — const uint_fast32_t t4 = t1 & t3;
1907 Возвращает t4
```

<a id="sym-2104546"></a>

## simde_x_ternarylogic_0xc2_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1912 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc2_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1912–1918

```
1913 Объявляет — const uint_fast32_t t0 = a ^ b;
1914 Объявляет — const uint_fast32_t t1 = ~t0;
1915 Объявляет — const uint_fast32_t t2 = a | c;
1916 Объявляет — const uint_fast32_t t3 = t1 & t2;
1917 Возвращает t3
```

<a id="sym-2104547"></a>

## simde_x_ternarylogic_0xc3_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1922 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc3_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 1922–1927

```
1923 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
1923 Операция — ;
1924 Объявляет — const uint_fast32_t t0 = b ^ a;
1925 Объявляет — const uint_fast32_t t1 = ~t0;
1926 Возвращает t1
```

<a id="sym-2104548"></a>

## simde_x_ternarylogic_0xc4_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1931 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc4_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1931–1936

```
1932 Объявляет — const uint_fast32_t t0 = ~c;
1933 Объявляет — const uint_fast32_t t1 = t0 | a;
1934 Объявляет — const uint_fast32_t t2 = b & t1;
1935 Возвращает t2
```

<a id="sym-2104549"></a>

## simde_x_ternarylogic_0xc5_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1940 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc5_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1940–1947

```
1941 Объявляет — const uint_fast32_t t0 = ~c;
1942 Объявляет — const uint_fast32_t t1 = t0 | a;
1943 Объявляет — const uint_fast32_t t2 = ~a;
1944 Объявляет — const uint_fast32_t t3 = t2 | b;
1945 Объявляет — const uint_fast32_t t4 = t1 & t3;
1946 Возвращает t4
```

<a id="sym-2104550"></a>

## simde_x_ternarylogic_0xc6_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1951 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc6_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1951–1956

```
1952 Объявляет — const uint_fast32_t t0 = ~a;
1953 Объявляет — const uint_fast32_t t1 = t0 & c;
1954 Объявляет — const uint_fast32_t t2 = t1 ^ b;
1955 Возвращает t2
```

<a id="sym-2104551"></a>

## simde_x_ternarylogic_0xc7_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1960 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc7_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1960–1967

```
1961 Объявляет — const uint_fast32_t t0 = a ^ b;
1962 Объявляет — const uint_fast32_t t1 = ~t0;
1963 Объявляет — const uint_fast32_t t2 = ~c;
1964 Объявляет — const uint_fast32_t t3 = t2 & b;
1965 Объявляет — const uint_fast32_t t4 = t1 | t3;
1966 Возвращает t4
```

<a id="sym-2104552"></a>

## simde_x_ternarylogic_0xc8_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1971 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc8_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1971–1975

```
1972 Объявляет — const uint_fast32_t t0 = a | c;
1973 Объявляет — const uint_fast32_t t1 = b & t0;
1974 Возвращает t1
```

<a id="sym-2104553"></a>

## simde_x_ternarylogic_0xc9_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1979 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xc9_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1979–1984

```
1980 Объявляет — const uint_fast32_t t0 = a | c;
1981 Объявляет — const uint_fast32_t t1 = b ^ t0;
1982 Объявляет — const uint_fast32_t t2 = ~t1;
1983 Возвращает t2
```

<a id="sym-2104554"></a>

## simde_x_ternarylogic_0xca_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1988 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xca_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1988–1994

```
1989 Объявляет — const uint_fast32_t t0 = a & b;
1990 Объявляет — const uint_fast32_t t1 = ~a;
1991 Объявляет — const uint_fast32_t t2 = t1 & c;
1992 Объявляет — const uint_fast32_t t3 = t0 | t2;
1993 Возвращает t3
```

<a id="sym-2104555"></a>

## simde_x_ternarylogic_0xcb_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 1998 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xcb_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 1998–2004

```
1999 Объявляет — const uint_fast32_t t0 = a ^ b;
2000 Объявляет — const uint_fast32_t t1 = ~t0;
2001 Объявляет — const uint_fast32_t t2 = b & c;
2002 Объявляет — const uint_fast32_t t3 = t1 | t2;
2003 Возвращает t3
```

<a id="sym-2104556"></a>

## simde_x_ternarylogic_0xcc_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2008 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xcc_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2008–2012

```
2009 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
2009 Операция — ;
2010 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
2010 Операция — ;
2011 Возвращает b
```

<a id="sym-2104557"></a>

## simde_x_ternarylogic_0xcd_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2016 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xcd_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2016–2021

```
2017 Объявляет — const uint_fast32_t t0 = a | c;
2018 Объявляет — const uint_fast32_t t1 = ~t0;
2019 Объявляет — const uint_fast32_t t2 = b | t1;
2020 Возвращает t2
```

<a id="sym-2104558"></a>

## simde_x_ternarylogic_0xce_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2025 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xce_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2025–2030

```
2026 Объявляет — const uint_fast32_t t0 = ~a;
2027 Объявляет — const uint_fast32_t t1 = t0 & c;
2028 Объявляет — const uint_fast32_t t2 = t1 | b;
2029 Возвращает t2
```

<a id="sym-2104559"></a>

## simde_x_ternarylogic_0xcf_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2034 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xcf_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2034–2039

```
2035 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
2035 Операция — ;
2036 Объявляет — const uint_fast32_t t0 = ~a;
2037 Объявляет — const uint_fast32_t t1 = b | t0;
2038 Возвращает t1
```

<a id="sym-2104560"></a>

## simde_x_ternarylogic_0xd0_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2043 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd0_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2043–2048

```
2044 Объявляет — const uint_fast32_t t0 = ~c;
2045 Объявляет — const uint_fast32_t t1 = b | t0;
2046 Объявляет — const uint_fast32_t t2 = a & t1;
2047 Возвращает t2
```

<a id="sym-2104561"></a>

## simde_x_ternarylogic_0xd1_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2052 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd1_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2052–2058

```
2053 Объявляет — const uint_fast32_t t0 = b | c;
2054 Объявляет — const uint_fast32_t t1 = ~t0;
2055 Объявляет — const uint_fast32_t t2 = a & b;
2056 Объявляет — const uint_fast32_t t3 = t1 | t2;
2057 Возвращает t3
```

<a id="sym-2104562"></a>

## simde_x_ternarylogic_0xd2_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2062 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd2_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2062–2067

```
2063 Объявляет — const uint_fast32_t t0 = ~b;
2064 Объявляет — const uint_fast32_t t1 = t0 & c;
2065 Объявляет — const uint_fast32_t t2 = t1 ^ a;
2066 Возвращает t2
```

<a id="sym-2104563"></a>

## simde_x_ternarylogic_0xd3_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2071 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd3_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2071–2078

```
2072 Объявляет — const uint_fast32_t t0 = a ^ b;
2073 Объявляет — const uint_fast32_t t1 = ~t0;
2074 Объявляет — const uint_fast32_t t2 = ~c;
2075 Объявляет — const uint_fast32_t t3 = t2 & a;
2076 Объявляет — const uint_fast32_t t4 = t1 | t3;
2077 Возвращает t4
```

<a id="sym-2104564"></a>

## simde_x_ternarylogic_0xd4_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2082 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd4_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2082–2090

```
2083 Объявляет — const uint_fast32_t t0 = ~c;
2084 Объявляет — const uint_fast32_t t1 = b & t0;
2085 Объявляет — const uint_fast32_t t2 = b ^ c;
2086 Объявляет — const uint_fast32_t t3 = ~t2;
2087 Объявляет — const uint_fast32_t t4 = a & t3;
2088 Объявляет — const uint_fast32_t t5 = t1 | t4;
2089 Возвращает t5
```

<a id="sym-2104565"></a>

## simde_x_ternarylogic_0xd5_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2094 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd5_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2094–2099

```
2095 Объявляет — const uint_fast32_t t0 = ~c;
2096 Объявляет — const uint_fast32_t t1 = a & b;
2097 Объявляет — const uint_fast32_t t2 = t0 | t1;
2098 Возвращает t2
```

<a id="sym-2104566"></a>

## simde_x_ternarylogic_0xd6_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2103 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd6_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2103–2109

```
2104 Объявляет — const uint_fast32_t t0 = a & b;
2105 Объявляет — const uint_fast32_t t1 = a ^ c;
2106 Объявляет — const uint_fast32_t t2 = b ^ t1;
2107 Объявляет — const uint_fast32_t t3 = t0 | t2;
2108 Возвращает t3
```

<a id="sym-2104567"></a>

## simde_x_ternarylogic_0xd7_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2113 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd7_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2113–2118

```
2114 Объявляет — const uint_fast32_t t0 = b ^ a;
2115 Объявляет — const uint_fast32_t t1 = c & t0;
2116 Объявляет — const uint_fast32_t t2 = ~t1;
2117 Возвращает t2
```

<a id="sym-2104568"></a>

## simde_x_ternarylogic_0xd8_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2122 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd8_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2122–2128

```
2123 Объявляет — const uint_fast32_t t0 = c & b;
2124 Объявляет — const uint_fast32_t t1 = ~c;
2125 Объявляет — const uint_fast32_t t2 = t1 & a;
2126 Объявляет — const uint_fast32_t t3 = t0 | t2;
2127 Возвращает t3
```

<a id="sym-2104569"></a>

## simde_x_ternarylogic_0xd9_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2132 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xd9_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2132–2138

```
2133 Объявляет — const uint_fast32_t t0 = b ^ c;
2134 Объявляет — const uint_fast32_t t1 = ~t0;
2135 Объявляет — const uint_fast32_t t2 = a & b;
2136 Объявляет — const uint_fast32_t t3 = t1 | t2;
2137 Возвращает t3
```

<a id="sym-2104570"></a>

## simde_x_ternarylogic_0xda_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2142 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xda_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2142–2147

```
2143 Объявляет — const uint_fast32_t t0 = a & b;
2144 Объявляет — const uint_fast32_t t1 = a ^ c;
2145 Объявляет — const uint_fast32_t t2 = t0 | t1;
2146 Возвращает t2
```

<a id="sym-2104571"></a>

## simde_x_ternarylogic_0xdb_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2151 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xdb_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2151–2157

```
2152 Объявляет — const uint_fast32_t t0 = a ^ b;
2153 Объявляет — const uint_fast32_t t1 = ~t0;
2154 Объявляет — const uint_fast32_t t2 = a ^ c;
2155 Объявляет — const uint_fast32_t t3 = t1 | t2;
2156 Возвращает t3
```

<a id="sym-2104572"></a>

## simde_x_ternarylogic_0xdc_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2161 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xdc_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2161–2166

```
2162 Объявляет — const uint_fast32_t t0 = ~c;
2163 Объявляет — const uint_fast32_t t1 = t0 & a;
2164 Объявляет — const uint_fast32_t t2 = t1 | b;
2165 Возвращает t2
```

<a id="sym-2104573"></a>

## simde_x_ternarylogic_0xdd_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2170 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xdd_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2170–2175

```
2171 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
2171 Операция — ;
2172 Объявляет — const uint_fast32_t t0 = ~c;
2173 Объявляет — const uint_fast32_t t1 = b | t0;
2174 Возвращает t1
```

<a id="sym-2104574"></a>

## simde_x_ternarylogic_0xde_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2179 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xde_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2179–2183

```
2180 Объявляет — const uint_fast32_t t0 = a ^ c;
2181 Объявляет — const uint_fast32_t t1 = b | t0;
2182 Возвращает t1
```

<a id="sym-2104575"></a>

## simde_x_ternarylogic_0xdf_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2187 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xdf_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2187–2192

```
2188 Объявляет — const uint_fast32_t t0 = a & c;
2189 Объявляет — const uint_fast32_t t1 = ~t0;
2190 Объявляет — const uint_fast32_t t2 = b | t1;
2191 Возвращает t2
```

<a id="sym-2104576"></a>

## simde_x_ternarylogic_0xe0_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2196 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe0_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2196–2200

```
2197 Объявляет — const uint_fast32_t t0 = b | c;
2198 Объявляет — const uint_fast32_t t1 = a & t0;
2199 Возвращает t1
```

<a id="sym-2104577"></a>

## simde_x_ternarylogic_0xe1_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2204 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe1_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2204–2209

```
2205 Объявляет — const uint_fast32_t t0 = b | c;
2206 Объявляет — const uint_fast32_t t1 = a ^ t0;
2207 Объявляет — const uint_fast32_t t2 = ~t1;
2208 Возвращает t2
```

<a id="sym-2104578"></a>

## simde_x_ternarylogic_0xe2_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2213 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe2_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2213–2219

```
2214 Объявляет — const uint_fast32_t t0 = b & a;
2215 Объявляет — const uint_fast32_t t1 = ~b;
2216 Объявляет — const uint_fast32_t t2 = t1 & c;
2217 Объявляет — const uint_fast32_t t3 = t0 | t2;
2218 Возвращает t3
```

<a id="sym-2104579"></a>

## simde_x_ternarylogic_0xe3_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2223 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe3_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2223–2229

```
2224 Объявляет — const uint_fast32_t t0 = a ^ b;
2225 Объявляет — const uint_fast32_t t1 = ~t0;
2226 Объявляет — const uint_fast32_t t2 = a & c;
2227 Объявляет — const uint_fast32_t t3 = t1 | t2;
2228 Возвращает t3
```

<a id="sym-2104580"></a>

## simde_x_ternarylogic_0xe4_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2233 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe4_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2233–2239

```
2234 Объявляет — const uint_fast32_t t0 = c & a;
2235 Объявляет — const uint_fast32_t t1 = ~c;
2236 Объявляет — const uint_fast32_t t2 = t1 & b;
2237 Объявляет — const uint_fast32_t t3 = t0 | t2;
2238 Возвращает t3
```

<a id="sym-2104581"></a>

## simde_x_ternarylogic_0xe5_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2243 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe5_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2243–2249

```
2244 Объявляет — const uint_fast32_t t0 = a ^ c;
2245 Объявляет — const uint_fast32_t t1 = ~t0;
2246 Объявляет — const uint_fast32_t t2 = a & b;
2247 Объявляет — const uint_fast32_t t3 = t1 | t2;
2248 Возвращает t3
```

<a id="sym-2104582"></a>

## simde_x_ternarylogic_0xe6_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2253 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe6_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2253–2258

```
2254 Объявляет — const uint_fast32_t t0 = a & b;
2255 Объявляет — const uint_fast32_t t1 = b ^ c;
2256 Объявляет — const uint_fast32_t t2 = t0 | t1;
2257 Возвращает t2
```

<a id="sym-2104583"></a>

## simde_x_ternarylogic_0xe7_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2262 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe7_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2262–2268

```
2263 Объявляет — const uint_fast32_t t0 = b ^ c;
2264 Объявляет — const uint_fast32_t t1 = ~a;
2265 Объявляет — const uint_fast32_t t2 = t1 ^ c;
2266 Объявляет — const uint_fast32_t t3 = t0 | t2;
2267 Возвращает t3
```

<a id="sym-2104584"></a>

## simde_x_ternarylogic_0xe8_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2272 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe8_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2272–2278

```
2273 Объявляет — const uint_fast32_t t0 = b & c;
2274 Объявляет — const uint_fast32_t t1 = b ^ c;
2275 Объявляет — const uint_fast32_t t2 = a & t1;
2276 Объявляет — const uint_fast32_t t3 = t0 | t2;
2277 Возвращает t3
```

<a id="sym-2104585"></a>

## simde_x_ternarylogic_0xe9_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2282 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xe9_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2282–2289

```
2283 Объявляет — const uint_fast32_t t0 = ~a;
2284 Объявляет — const uint_fast32_t t1 = b ^ c;
2285 Объявляет — const uint_fast32_t t2 = t0 ^ t1;
2286 Объявляет — const uint_fast32_t t3 = a & b;
2287 Объявляет — const uint_fast32_t t4 = t2 | t3;
2288 Возвращает t4
```

<a id="sym-2104586"></a>

## simde_x_ternarylogic_0xea_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2293 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xea_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2293–2297

```
2294 Объявляет — const uint_fast32_t t0 = b & a;
2295 Объявляет — const uint_fast32_t t1 = c | t0;
2296 Возвращает t1
```

<a id="sym-2104587"></a>

## simde_x_ternarylogic_0xeb_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2301 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xeb_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2301–2306

```
2302 Объявляет — const uint_fast32_t t0 = b ^ a;
2303 Объявляет — const uint_fast32_t t1 = ~t0;
2304 Объявляет — const uint_fast32_t t2 = c | t1;
2305 Возвращает t2
```

<a id="sym-2104588"></a>

## simde_x_ternarylogic_0xec_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2310 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xec_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2310–2314

```
2311 Объявляет — const uint_fast32_t t0 = a & c;
2312 Объявляет — const uint_fast32_t t1 = b | t0;
2313 Возвращает t1
```

<a id="sym-2104589"></a>

## simde_x_ternarylogic_0xed_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2318 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xed_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2318–2323

```
2319 Объявляет — const uint_fast32_t t0 = a ^ c;
2320 Объявляет — const uint_fast32_t t1 = ~t0;
2321 Объявляет — const uint_fast32_t t2 = b | t1;
2322 Возвращает t2
```

<a id="sym-2104590"></a>

## simde_x_ternarylogic_0xee_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2327 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xee_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2327–2331

```
2328 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
2328 Операция — ;
2329 Объявляет — const uint_fast32_t t0 = c | b;
2330 Возвращает t0
```

<a id="sym-2104591"></a>

## simde_x_ternarylogic_0xef_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2335 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xef_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2335–2340

```
2336 Объявляет — const uint_fast32_t t0 = ~a;
2337 Объявляет — const uint_fast32_t t1 = b | c;
2338 Объявляет — const uint_fast32_t t2 = t0 | t1;
2339 Возвращает t2
```

<a id="sym-2104592"></a>

## simde_x_ternarylogic_0xf0_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2344 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf0_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2344–2348

```
2345 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
2345 Операция — ;
2346 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
2346 Операция — ;
2347 Возвращает a
```

<a id="sym-2104593"></a>

## simde_x_ternarylogic_0xf1_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2352 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf1_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2352–2357

```
2353 Объявляет — const uint_fast32_t t0 = b | c;
2354 Объявляет — const uint_fast32_t t1 = ~t0;
2355 Объявляет — const uint_fast32_t t2 = a | t1;
2356 Возвращает t2
```

<a id="sym-2104594"></a>

## simde_x_ternarylogic_0xf2_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2361 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf2_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2361–2366

```
2362 Объявляет — const uint_fast32_t t0 = ~b;
2363 Объявляет — const uint_fast32_t t1 = t0 & c;
2364 Объявляет — const uint_fast32_t t2 = t1 | a;
2365 Возвращает t2
```

<a id="sym-2104595"></a>

## simde_x_ternarylogic_0xf3_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2370 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf3_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2370–2375

```
2371 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
2371 Операция — ;
2372 Объявляет — const uint_fast32_t t0 = ~b;
2373 Объявляет — const uint_fast32_t t1 = a | t0;
2374 Возвращает t1
```

<a id="sym-2104596"></a>

## simde_x_ternarylogic_0xf4_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2379 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf4_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2379–2384

```
2380 Объявляет — const uint_fast32_t t0 = ~c;
2381 Объявляет — const uint_fast32_t t1 = t0 & b;
2382 Объявляет — const uint_fast32_t t2 = t1 | a;
2383 Возвращает t2
```

<a id="sym-2104597"></a>

## simde_x_ternarylogic_0xf5_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2388 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf5_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2388–2393

```
2389 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
2389 Операция — ;
2390 Объявляет — const uint_fast32_t t0 = ~c;
2391 Объявляет — const uint_fast32_t t1 = a | t0;
2392 Возвращает t1
```

<a id="sym-2104598"></a>

## simde_x_ternarylogic_0xf6_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2397 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf6_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2397–2401

```
2398 Объявляет — const uint_fast32_t t0 = b ^ c;
2399 Объявляет — const uint_fast32_t t1 = a | t0;
2400 Возвращает t1
```

<a id="sym-2104599"></a>

## simde_x_ternarylogic_0xf7_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2405 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf7_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2405–2410

```
2406 Объявляет — const uint_fast32_t t0 = b & c;
2407 Объявляет — const uint_fast32_t t1 = ~t0;
2408 Объявляет — const uint_fast32_t t2 = a | t1;
2409 Возвращает t2
```

<a id="sym-2104600"></a>

## simde_x_ternarylogic_0xf8_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2414 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf8_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2414–2418

```
2415 Объявляет — const uint_fast32_t t0 = b & c;
2416 Объявляет — const uint_fast32_t t1 = a | t0;
2417 Возвращает t1
```

<a id="sym-2104601"></a>

## simde_x_ternarylogic_0xf9_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2422 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xf9_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2422–2427

```
2423 Объявляет — const uint_fast32_t t0 = b ^ c;
2424 Объявляет — const uint_fast32_t t1 = ~t0;
2425 Объявляет — const uint_fast32_t t2 = a | t1;
2426 Возвращает t2
```

<a id="sym-2104602"></a>

## simde_x_ternarylogic_0xfa_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2431 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xfa_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2431–2435

```
2432 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
2432 Операция — ;
2433 Объявляет — const uint_fast32_t t0 = c | a;
2434 Возвращает t0
```

<a id="sym-2104603"></a>

## simde_x_ternarylogic_0xfb_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2439 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xfb_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2439–2444

```
2440 Объявляет — const uint_fast32_t t0 = ~b;
2441 Объявляет — const uint_fast32_t t1 = t0 | c;
2442 Объявляет — const uint_fast32_t t2 = a | t1;
2443 Возвращает t2
```

<a id="sym-2104604"></a>

## simde_x_ternarylogic_0xfc_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2448 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xfc_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2448–2452

```
2449 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
2449 Операция — ;
2450 Объявляет — const uint_fast32_t t0 = b | a;
2451 Возвращает t0
```

<a id="sym-2104605"></a>

## simde_x_ternarylogic_0xfd_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2456 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xfd_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2456–2461

```
2457 Объявляет — const uint_fast32_t t0 = ~c;
2458 Объявляет — const uint_fast32_t t1 = a | b;
2459 Объявляет — const uint_fast32_t t2 = t0 | t1;
2460 Возвращает t2
```

<a id="sym-2104606"></a>

## simde_x_ternarylogic_0xfe_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2465 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xfe_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST · строки 2465–2469

```
2466 Объявляет — const uint_fast32_t t0 = b | c;
2467 Объявляет — const uint_fast32_t t1 = a | t0;
2468 Возвращает t1
```

<a id="sym-2104607"></a>

## simde_x_ternarylogic_0xff_impl_

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2473 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint_fast32_t simde_x_ternarylogic_0xff_impl_(uint_fast32_t a,uint_fast32_t b,uint_fast32_t c)
```

AST с фрагментами · строки 2473–2479

```
2474 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, a)
2474 Операция — ;
2475 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, b)
2475 Операция — ;
2476 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, c)
2476 Операция — ;
2477 Объявляет — const uint_fast32_t c1 = ~HEDLEY_STATIC_CAST(uint_fast32_t, 0);
2478 Возвращает c1
```

<a id="sym-2104608"></a>

## simde_mm_ternarylogic_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 2754 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_ternarylogic_epi32(simde__m128i a,simde__m128i b,simde__m128i c,int imm8)
```

Границы Ctags с фрагментами · строки 2754–3031

```
2756 Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2762 Ветка препроцессора — #if defined(SIMDE_TERNARYLOGIC_COMPRESSION)
2763   Объявляет — int to_do, mask;
2764   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
2765     Объявляет — simde__m128i_private t_;
2766     Записывает в to_do значение imm8
2768     Записывает в r_.u64 значение a_.u64 ^ a_.u64
2770     Записывает в mask значение 0xFF
2771     Если ((to_do & mask) == mask)
2772       Записывает в r_.u64 значение ~r_.u64
2773       Обновляет to_do операцией &= с ~mask
2776     Записывает в mask значение 0xF0
2777     Если ((to_do & mask) && ((imm8 & mask) == mask))
2778       Записывает в r_.u64 значение a_.u64
2779       Обновляет to_do операцией &= с ~mask
2782     Записывает в mask значение 0xCC
2783     Если ((to_do & mask) && ((imm8 & mask) == mask))
2784       Обновляет r_.u64 операцией |= с b_.u64
2785       Обновляет to_do операцией &= с ~mask
2788     Записывает в mask значение 0xAA
2789     Если ((to_do & mask) && ((imm8 & mask) == mask))
2790       Обновляет r_.u64 операцией |= с c_.u64
2791       Обновляет to_do операцией &= с ~mask
2794     Записывает в mask значение 0x0F
2795     Если ((to_do & mask) && ((imm8 & mask) == mask))
2796       Обновляет r_.u64 операцией |= с ~a_.u64
2797       Обновляет to_do операцией &= с ~mask
2800     Записывает в mask значение 0x33
2801     Если ((to_do & mask) && ((imm8 & mask) == mask))
2802       Обновляет r_.u64 операцией |= с ~b_.u64
2803       Обновляет to_do операцией &= с ~mask
2806     Записывает в mask значение 0x55
2807     Если ((to_do & mask) && ((imm8 & mask) == mask))
2808       Обновляет r_.u64 операцией |= с ~c_.u64
2809       Обновляет to_do операцией &= с ~mask
2812     Записывает в mask значение 0x3C
2813     Если ((to_do & mask) && ((imm8 & mask) == mask))
2814       Обновляет r_.u64 операцией |= с a_.u64 ^ b_.u64
2815       Обновляет to_do операцией &= с ~mask
2818     Записывает в mask значение 0x5A
2819     Если ((to_do & mask) && ((imm8 & mask) == mask))
2820       Обновляет r_.u64 операцией |= с a_.u64 ^ c_.u64
2821       Обновляет to_do операцией &= с ~mask
2824     Записывает в mask значение 0x66
2825     Если ((to_do & mask) && ((imm8 & mask) == mask))
2826       Обновляет r_.u64 операцией |= с b_.u64 ^ c_.u64
2827       Обновляет to_do операцией &= с ~mask
2830     Записывает в mask значение 0xA0
2831     Если ((to_do & mask) && ((imm8 & mask) == mask))
2832       Обновляет r_.u64 операцией |= с a_.u64 & c_.u64
2833       Обновляет to_do операцией &= с ~mask
2836     Записывает в mask значение 0x50
2837     Если ((to_do & mask) && ((imm8 & mask) == mask))
2838       Обновляет r_.u64 операцией |= с ~c_.u64 & a_.u64
2839       Обновляет to_do операцией &= с ~mask
2842     Записывает в mask значение 0x0A
2843     Если ((to_do & mask) && ((imm8 & mask) == mask))
2844       Обновляет r_.u64 операцией |= с ~a_.u64 & c_.u64
2845       Обновляет to_do операцией &= с ~mask
2848     Записывает в mask значение 0x88
2849     Если ((to_do & mask) && ((imm8 & mask) == mask))
2850       Обновляет r_.u64 операцией |= с b_.u64 & c_.u64
2851       Обновляет to_do операцией &= с ~mask
2854     Записывает в mask значение 0x44
2855     Если ((to_do & mask) && ((imm8 & mask) == mask))
2856       Обновляет r_.u64 операцией |= с ~c_.u64 & b_.u64
2857       Обновляет to_do операцией &= с ~mask
2860     Записывает в mask значение 0x22
2861     Если ((to_do & mask) && ((imm8 & mask) == mask))
2862       Обновляет r_.u64 операцией |= с ~b_.u64 & c_.u64
2863       Обновляет to_do операцией &= с ~mask
2866     Если (to_do & 0xc0)
2867       Записывает в t_.u64 значение a_.u64 & b_.u64
2868       Если ((to_do & 0xc0) == 0xc0)
2868         Обновляет r_.u64 операцией |= с t_.u64
2869       Иначе
2869         Если (to_do & 0x80)
2869           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
2870         Иначе
2870           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
2873     Если (to_do & 0x30)
2874       Записывает в t_.u64 значение ~b_.u64 & a_.u64
2875       Если ((to_do & 0x30) == 0x30)
2875         Обновляет r_.u64 операцией |= с t_.u64
2876       Иначе
2876         Если (to_do & 0x20)
2876           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
2877         Иначе
2877           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
2880     Если (to_do & 0x0c)
2881       Записывает в t_.u64 значение ~a_.u64 & b_.u64
2882       Если ((to_do & 0x0c) == 0x0c)
2882         Обновляет r_.u64 операцией |= с t_.u64
2883       Иначе
2883         Если (to_do & 0x08)
2883           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
2884         Иначе
2884           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
2887     Если (to_do & 0x03)
2888       Записывает в t_.u64 значение ~(a_.u64 | b_.u64)
2889       Если ((to_do & 0x03) == 0x03)
2889         Обновляет r_.u64 операцией |= с t_.u64
2890       Иначе
2890         Если (to_do & 0x02)
2890           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
2891         Иначе
2891           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
2893     Ветка препроцессора — #else
2894       Объявляет — uint64_t t;
2896       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2897       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
2897       Фрагмент с неоднозначным синтаксисом — i++)
2898       Записывает в to_do значение imm8
2900       Записывает в mask значение 0xFF
2901       Если ((to_do & mask) == mask)
2902         Записывает в r_.u64[i] значение UINT64_MAX
2903         Обновляет to_do операцией &= с ~mask
2905       Иначе
2905         Записывает в r_.u64[i] значение 0
2907       Записывает в mask значение 0xF0
2908       Если ((to_do & mask) && ((imm8 & mask) == mask))
2909         Записывает в r_.u64[i] значение a_.u64[i]
2910         Обновляет to_do операцией &= с ~mask
2913       Записывает в mask значение 0xCC
2914       Если ((to_do & mask) && ((imm8 & mask) == mask))
2915         Обновляет r_.u64[i] операцией |= с b_.u64[i]
2916         Обновляет to_do операцией &= с ~mask
2919       Записывает в mask значение 0xAA
2920       Если ((to_do & mask) && ((imm8 & mask) == mask))
2921         Обновляет r_.u64[i] операцией |= с c_.u64[i]
2922         Обновляет to_do операцией &= с ~mask
2925       Записывает в mask значение 0x0F
2926       Если ((to_do & mask) && ((imm8 & mask) == mask))
2927         Обновляет r_.u64[i] операцией |= с ~a_.u64[i]
2928         Обновляет to_do операцией &= с ~mask
2931       Записывает в mask значение 0x33
2932       Если ((to_do & mask) && ((imm8 & mask) == mask))
2933         Обновляет r_.u64[i] операцией |= с ~b_.u64[i]
2934         Обновляет to_do операцией &= с ~mask
2937       Записывает в mask значение 0x55
2938       Если ((to_do & mask) && ((imm8 & mask) == mask))
2939         Обновляет r_.u64[i] операцией |= с ~c_.u64[i]
2940         Обновляет to_do операцией &= с ~mask
2943       Записывает в mask значение 0x3C
2944       Если ((to_do & mask) && ((imm8 & mask) == mask))
2945         Обновляет r_.u64[i] операцией |= с a_.u64[i] ^ b_.u64[i]
2946         Обновляет to_do операцией &= с ~mask
2949       Записывает в mask значение 0x5A
2950       Если ((to_do & mask) && ((imm8 & mask) == mask))
2951         Обновляет r_.u64[i] операцией |= с a_.u64[i] ^ c_.u64[i]
2952         Обновляет to_do операцией &= с ~mask
2955       Записывает в mask значение 0x66
2956       Если ((to_do & mask) && ((imm8 & mask) == mask))
2957         Обновляет r_.u64[i] операцией |= с b_.u64[i] ^ c_.u64[i]
2958         Обновляет to_do операцией &= с ~mask
2961       Записывает в mask значение 0xA0
2962       Если ((to_do & mask) && ((imm8 & mask) == mask))
2963         Обновляет r_.u64[i] операцией |= с a_.u64[i] & c_.u64[i]
2964         Обновляет to_do операцией &= с ~mask
2967       Записывает в mask значение 0x50
2968       Если ((to_do & mask) && ((imm8 & mask) == mask))
2969         Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & a_.u64[i]
2970         Обновляет to_do операцией &= с ~mask
2973       Записывает в mask значение 0x0A
2974       Если ((to_do & mask) && ((imm8 & mask) == mask))
2975         Обновляет r_.u64[i] операцией |= с ~a_.u64[i] & c_.u64[i]
2976         Обновляет to_do операцией &= с ~mask
2979       Записывает в mask значение 0x88
2980       Если ((to_do & mask) && ((imm8 & mask) == mask))
2981         Обновляет r_.u64[i] операцией |= с b_.u64[i] & c_.u64[i]
2982         Обновляет to_do операцией &= с ~mask
2985       Записывает в mask значение 0x44
2986       Если ((to_do & mask) && ((imm8 & mask) == mask))
2987         Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & b_.u64[i]
2988         Обновляет to_do операцией &= с ~mask
2991       Записывает в mask значение 0x22
2992       Если ((to_do & mask) && ((imm8 & mask) == mask))
2993         Обновляет r_.u64[i] операцией |= с ~b_.u64[i] & c_.u64[i]
2994         Обновляет to_do операцией &= с ~mask
2997       Если (to_do & 0xc0)
2998         Записывает в t значение a_.u64[i] & b_.u64[i]
2999         Если ((to_do & 0xc0) == 0xc0)
2999           Обновляет r_.u64[i] операцией |= с t
3000         Иначе
3000           Если (to_do & 0x80)
3000             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3001           Иначе
3001             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3004       Если (to_do & 0x30)
3005         Записывает в t значение ~b_.u64[i] & a_.u64[i]
3006         Если ((to_do & 0x30) == 0x30)
3006           Обновляет r_.u64[i] операцией |= с t
3007         Иначе
3007           Если (to_do & 0x20)
3007             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3008           Иначе
3008             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3011       Если (to_do & 0x0c)
3012         Записывает в t значение ~a_.u64[i] & b_.u64[i]
3013         Если ((to_do & 0x0c) == 0x0c)
3013           Обновляет r_.u64[i] операцией |= с t
3014         Иначе
3014           Если (to_do & 0x08)
3014             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3015           Иначе
3015             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3018       Если (to_do & 0x03)
3019         Записывает в t значение ~(a_.u64[i] | b_.u64[i])
3020         Если ((to_do & 0x03) == 0x03)
3020           Обновляет r_.u64[i] операцией |= с t
3021         Иначе
3021           Если (to_do & 0x02)
3021             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3022           Иначе
3022             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3026   Ветка препроцессора — #else
3027     Вызывает SIMDE_X_TERNARYLOGIC_SWITCH(imm8 & 255)
3030 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104609"></a>

## simde_mm256_ternarylogic_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 3063 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_ternarylogic_epi32(simde__m256i a,simde__m256i b,simde__m256i c,int imm8)
```

Границы Ctags с фрагментами · строки 3063–3340

```
3065 Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), c_ = simde__m256i_to_private(c);
3071 Ветка препроцессора — #if defined(SIMDE_TERNARYLOGIC_COMPRESSION)
3072   Объявляет — int to_do, mask;
3073   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
3074     Объявляет — simde__m256i_private t_;
3075     Записывает в to_do значение imm8
3077     Записывает в r_.u64 значение a_.u64 ^ a_.u64
3079     Записывает в mask значение 0xFF
3080     Если ((to_do & mask) == mask)
3081       Записывает в r_.u64 значение ~r_.u64
3082       Обновляет to_do операцией &= с ~mask
3085     Записывает в mask значение 0xF0
3086     Если ((to_do & mask) && ((imm8 & mask) == mask))
3087       Записывает в r_.u64 значение a_.u64
3088       Обновляет to_do операцией &= с ~mask
3091     Записывает в mask значение 0xCC
3092     Если ((to_do & mask) && ((imm8 & mask) == mask))
3093       Обновляет r_.u64 операцией |= с b_.u64
3094       Обновляет to_do операцией &= с ~mask
3097     Записывает в mask значение 0xAA
3098     Если ((to_do & mask) && ((imm8 & mask) == mask))
3099       Обновляет r_.u64 операцией |= с c_.u64
3100       Обновляет to_do операцией &= с ~mask
3103     Записывает в mask значение 0x0F
3104     Если ((to_do & mask) && ((imm8 & mask) == mask))
3105       Обновляет r_.u64 операцией |= с ~a_.u64
3106       Обновляет to_do операцией &= с ~mask
3109     Записывает в mask значение 0x33
3110     Если ((to_do & mask) && ((imm8 & mask) == mask))
3111       Обновляет r_.u64 операцией |= с ~b_.u64
3112       Обновляет to_do операцией &= с ~mask
3115     Записывает в mask значение 0x55
3116     Если ((to_do & mask) && ((imm8 & mask) == mask))
3117       Обновляет r_.u64 операцией |= с ~c_.u64
3118       Обновляет to_do операцией &= с ~mask
3121     Записывает в mask значение 0x3C
3122     Если ((to_do & mask) && ((imm8 & mask) == mask))
3123       Обновляет r_.u64 операцией |= с a_.u64 ^ b_.u64
3124       Обновляет to_do операцией &= с ~mask
3127     Записывает в mask значение 0x5A
3128     Если ((to_do & mask) && ((imm8 & mask) == mask))
3129       Обновляет r_.u64 операцией |= с a_.u64 ^ c_.u64
3130       Обновляет to_do операцией &= с ~mask
3133     Записывает в mask значение 0x66
3134     Если ((to_do & mask) && ((imm8 & mask) == mask))
3135       Обновляет r_.u64 операцией |= с b_.u64 ^ c_.u64
3136       Обновляет to_do операцией &= с ~mask
3139     Записывает в mask значение 0xA0
3140     Если ((to_do & mask) && ((imm8 & mask) == mask))
3141       Обновляет r_.u64 операцией |= с a_.u64 & c_.u64
3142       Обновляет to_do операцией &= с ~mask
3145     Записывает в mask значение 0x50
3146     Если ((to_do & mask) && ((imm8 & mask) == mask))
3147       Обновляет r_.u64 операцией |= с ~c_.u64 & a_.u64
3148       Обновляет to_do операцией &= с ~mask
3151     Записывает в mask значение 0x0A
3152     Если ((to_do & mask) && ((imm8 & mask) == mask))
3153       Обновляет r_.u64 операцией |= с ~a_.u64 & c_.u64
3154       Обновляет to_do операцией &= с ~mask
3157     Записывает в mask значение 0x88
3158     Если ((to_do & mask) && ((imm8 & mask) == mask))
3159       Обновляет r_.u64 операцией |= с b_.u64 & c_.u64
3160       Обновляет to_do операцией &= с ~mask
3163     Записывает в mask значение 0x44
3164     Если ((to_do & mask) && ((imm8 & mask) == mask))
3165       Обновляет r_.u64 операцией |= с ~c_.u64 & b_.u64
3166       Обновляет to_do операцией &= с ~mask
3169     Записывает в mask значение 0x22
3170     Если ((to_do & mask) && ((imm8 & mask) == mask))
3171       Обновляет r_.u64 операцией |= с ~b_.u64 & c_.u64
3172       Обновляет to_do операцией &= с ~mask
3175     Если (to_do & 0xc0)
3176       Записывает в t_.u64 значение a_.u64 & b_.u64
3177       Если ((to_do & 0xc0) == 0xc0)
3177         Обновляет r_.u64 операцией |= с t_.u64
3178       Иначе
3178         Если (to_do & 0x80)
3178           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3179         Иначе
3179           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3182     Если (to_do & 0x30)
3183       Записывает в t_.u64 значение ~b_.u64 & a_.u64
3184       Если ((to_do & 0x30) == 0x30)
3184         Обновляет r_.u64 операцией |= с t_.u64
3185       Иначе
3185         Если (to_do & 0x20)
3185           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3186         Иначе
3186           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3189     Если (to_do & 0x0c)
3190       Записывает в t_.u64 значение ~a_.u64 & b_.u64
3191       Если ((to_do & 0x0c) == 0x0c)
3191         Обновляет r_.u64 операцией |= с t_.u64
3192       Иначе
3192         Если (to_do & 0x08)
3192           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3193         Иначе
3193           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3196     Если (to_do & 0x03)
3197       Записывает в t_.u64 значение ~(a_.u64 | b_.u64)
3198       Если ((to_do & 0x03) == 0x03)
3198         Обновляет r_.u64 операцией |= с t_.u64
3199       Иначе
3199         Если (to_do & 0x02)
3199           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3200         Иначе
3200           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3202     Ветка препроцессора — #else
3203       Объявляет — uint64_t t;
3205       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3206       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
3206       Фрагмент с неоднозначным синтаксисом — i++)
3207       Записывает в to_do значение imm8
3209       Записывает в mask значение 0xFF
3210       Если ((to_do & mask) == mask)
3211         Записывает в r_.u64[i] значение UINT64_MAX
3212         Обновляет to_do операцией &= с ~mask
3214       Иначе
3214         Записывает в r_.u64[i] значение 0
3216       Записывает в mask значение 0xF0
3217       Если ((to_do & mask) && ((imm8 & mask) == mask))
3218         Записывает в r_.u64[i] значение a_.u64[i]
3219         Обновляет to_do операцией &= с ~mask
3222       Записывает в mask значение 0xCC
3223       Если ((to_do & mask) && ((imm8 & mask) == mask))
3224         Обновляет r_.u64[i] операцией |= с b_.u64[i]
3225         Обновляет to_do операцией &= с ~mask
3228       Записывает в mask значение 0xAA
3229       Если ((to_do & mask) && ((imm8 & mask) == mask))
3230         Обновляет r_.u64[i] операцией |= с c_.u64[i]
3231         Обновляет to_do операцией &= с ~mask
3234       Записывает в mask значение 0x0F
3235       Если ((to_do & mask) && ((imm8 & mask) == mask))
3236         Обновляет r_.u64[i] операцией |= с ~a_.u64[i]
3237         Обновляет to_do операцией &= с ~mask
3240       Записывает в mask значение 0x33
3241       Если ((to_do & mask) && ((imm8 & mask) == mask))
3242         Обновляет r_.u64[i] операцией |= с ~b_.u64[i]
3243         Обновляет to_do операцией &= с ~mask
3246       Записывает в mask значение 0x55
3247       Если ((to_do & mask) && ((imm8 & mask) == mask))
3248         Обновляет r_.u64[i] операцией |= с ~c_.u64[i]
3249         Обновляет to_do операцией &= с ~mask
3252       Записывает в mask значение 0x3C
3253       Если ((to_do & mask) && ((imm8 & mask) == mask))
3254         Обновляет r_.u64[i] операцией |= с a_.u64[i] ^ b_.u64[i]
3255         Обновляет to_do операцией &= с ~mask
3258       Записывает в mask значение 0x5A
3259       Если ((to_do & mask) && ((imm8 & mask) == mask))
3260         Обновляет r_.u64[i] операцией |= с a_.u64[i] ^ c_.u64[i]
3261         Обновляет to_do операцией &= с ~mask
3264       Записывает в mask значение 0x66
3265       Если ((to_do & mask) && ((imm8 & mask) == mask))
3266         Обновляет r_.u64[i] операцией |= с b_.u64[i] ^ c_.u64[i]
3267         Обновляет to_do операцией &= с ~mask
3270       Записывает в mask значение 0xA0
3271       Если ((to_do & mask) && ((imm8 & mask) == mask))
3272         Обновляет r_.u64[i] операцией |= с a_.u64[i] & c_.u64[i]
3273         Обновляет to_do операцией &= с ~mask
3276       Записывает в mask значение 0x50
3277       Если ((to_do & mask) && ((imm8 & mask) == mask))
3278         Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & a_.u64[i]
3279         Обновляет to_do операцией &= с ~mask
3282       Записывает в mask значение 0x0A
3283       Если ((to_do & mask) && ((imm8 & mask) == mask))
3284         Обновляет r_.u64[i] операцией |= с ~a_.u64[i] & c_.u64[i]
3285         Обновляет to_do операцией &= с ~mask
3288       Записывает в mask значение 0x88
3289       Если ((to_do & mask) && ((imm8 & mask) == mask))
3290         Обновляет r_.u64[i] операцией |= с b_.u64[i] & c_.u64[i]
3291         Обновляет to_do операцией &= с ~mask
3294       Записывает в mask значение 0x44
3295       Если ((to_do & mask) && ((imm8 & mask) == mask))
3296         Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & b_.u64[i]
3297         Обновляет to_do операцией &= с ~mask
3300       Записывает в mask значение 0x22
3301       Если ((to_do & mask) && ((imm8 & mask) == mask))
3302         Обновляет r_.u64[i] операцией |= с ~b_.u64[i] & c_.u64[i]
3303         Обновляет to_do операцией &= с ~mask
3306       Если (to_do & 0xc0)
3307         Записывает в t значение a_.u64[i] & b_.u64[i]
3308         Если ((to_do & 0xc0) == 0xc0)
3308           Обновляет r_.u64[i] операцией |= с t
3309         Иначе
3309           Если (to_do & 0x80)
3309             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3310           Иначе
3310             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3313       Если (to_do & 0x30)
3314         Записывает в t значение ~b_.u64[i] & a_.u64[i]
3315         Если ((to_do & 0x30) == 0x30)
3315           Обновляет r_.u64[i] операцией |= с t
3316         Иначе
3316           Если (to_do & 0x20)
3316             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3317           Иначе
3317             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3320       Если (to_do & 0x0c)
3321         Записывает в t значение ~a_.u64[i] & b_.u64[i]
3322         Если ((to_do & 0x0c) == 0x0c)
3322           Обновляет r_.u64[i] операцией |= с t
3323         Иначе
3323           Если (to_do & 0x08)
3323             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3324           Иначе
3324             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3327       Если (to_do & 0x03)
3328         Записывает в t значение ~(a_.u64[i] | b_.u64[i])
3329         Если ((to_do & 0x03) == 0x03)
3329           Обновляет r_.u64[i] операцией |= с t
3330         Иначе
3330           Если (to_do & 0x02)
3330             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3331           Иначе
3331             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3335   Ветка препроцессора — #else
3336     Вызывает SIMDE_X_TERNARYLOGIC_SWITCH(imm8 & 255)
3339 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104610"></a>

## simde_mm512_ternarylogic_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/ternarylogic.h, строка 3372 · function

```
SIMDE_HUGE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_ternarylogic_epi32(simde__m512i a,simde__m512i b,simde__m512i c,int imm8)
```

Границы Ctags с фрагментами · строки 3372–3649

```
3374 Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), c_ = simde__m512i_to_private(c);
3380 Ветка препроцессора — #if defined(SIMDE_TERNARYLOGIC_COMPRESSION)
3381   Объявляет — int to_do, mask;
3382   Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
3383     Объявляет — simde__m512i_private t_;
3384     Записывает в to_do значение imm8
3386     Записывает в r_.u64 значение a_.u64 ^ a_.u64
3388     Записывает в mask значение 0xFF
3389     Если ((to_do & mask) == mask)
3390       Записывает в r_.u64 значение ~r_.u64
3391       Обновляет to_do операцией &= с ~mask
3394     Записывает в mask значение 0xF0
3395     Если ((to_do & mask) && ((imm8 & mask) == mask))
3396       Записывает в r_.u64 значение a_.u64
3397       Обновляет to_do операцией &= с ~mask
3400     Записывает в mask значение 0xCC
3401     Если ((to_do & mask) && ((imm8 & mask) == mask))
3402       Обновляет r_.u64 операцией |= с b_.u64
3403       Обновляет to_do операцией &= с ~mask
3406     Записывает в mask значение 0xAA
3407     Если ((to_do & mask) && ((imm8 & mask) == mask))
3408       Обновляет r_.u64 операцией |= с c_.u64
3409       Обновляет to_do операцией &= с ~mask
3412     Записывает в mask значение 0x0F
3413     Если ((to_do & mask) && ((imm8 & mask) == mask))
3414       Обновляет r_.u64 операцией |= с ~a_.u64
3415       Обновляет to_do операцией &= с ~mask
3418     Записывает в mask значение 0x33
3419     Если ((to_do & mask) && ((imm8 & mask) == mask))
3420       Обновляет r_.u64 операцией |= с ~b_.u64
3421       Обновляет to_do операцией &= с ~mask
3424     Записывает в mask значение 0x55
3425     Если ((to_do & mask) && ((imm8 & mask) == mask))
3426       Обновляет r_.u64 операцией |= с ~c_.u64
3427       Обновляет to_do операцией &= с ~mask
3430     Записывает в mask значение 0x3C
3431     Если ((to_do & mask) && ((imm8 & mask) == mask))
3432       Обновляет r_.u64 операцией |= с a_.u64 ^ b_.u64
3433       Обновляет to_do операцией &= с ~mask
3436     Записывает в mask значение 0x5A
3437     Если ((to_do & mask) && ((imm8 & mask) == mask))
3438       Обновляет r_.u64 операцией |= с a_.u64 ^ c_.u64
3439       Обновляет to_do операцией &= с ~mask
3442     Записывает в mask значение 0x66
3443     Если ((to_do & mask) && ((imm8 & mask) == mask))
3444       Обновляет r_.u64 операцией |= с b_.u64 ^ c_.u64
3445       Обновляет to_do операцией &= с ~mask
3448     Записывает в mask значение 0xA0
3449     Если ((to_do & mask) && ((imm8 & mask) == mask))
3450       Обновляет r_.u64 операцией |= с a_.u64 & c_.u64
3451       Обновляет to_do операцией &= с ~mask
3454     Записывает в mask значение 0x50
3455     Если ((to_do & mask) && ((imm8 & mask) == mask))
3456       Обновляет r_.u64 операцией |= с ~c_.u64 & a_.u64
3457       Обновляет to_do операцией &= с ~mask
3460     Записывает в mask значение 0x0A
3461     Если ((to_do & mask) && ((imm8 & mask) == mask))
3462       Обновляет r_.u64 операцией |= с ~a_.u64 & c_.u64
3463       Обновляет to_do операцией &= с ~mask
3466     Записывает в mask значение 0x88
3467     Если ((to_do & mask) && ((imm8 & mask) == mask))
3468       Обновляет r_.u64 операцией |= с b_.u64 & c_.u64
3469       Обновляет to_do операцией &= с ~mask
3472     Записывает в mask значение 0x44
3473     Если ((to_do & mask) && ((imm8 & mask) == mask))
3474       Обновляет r_.u64 операцией |= с ~c_.u64 & b_.u64
3475       Обновляет to_do операцией &= с ~mask
3478     Записывает в mask значение 0x22
3479     Если ((to_do & mask) && ((imm8 & mask) == mask))
3480       Обновляет r_.u64 операцией |= с ~b_.u64 & c_.u64
3481       Обновляет to_do операцией &= с ~mask
3484     Если (to_do & 0xc0)
3485       Записывает в t_.u64 значение a_.u64 & b_.u64
3486       Если ((to_do & 0xc0) == 0xc0)
3486         Обновляет r_.u64 операцией |= с t_.u64
3487       Иначе
3487         Если (to_do & 0x80)
3487           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3488         Иначе
3488           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3491     Если (to_do & 0x30)
3492       Записывает в t_.u64 значение ~b_.u64 & a_.u64
3493       Если ((to_do & 0x30) == 0x30)
3493         Обновляет r_.u64 операцией |= с t_.u64
3494       Иначе
3494         Если (to_do & 0x20)
3494           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3495         Иначе
3495           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3498     Если (to_do & 0x0c)
3499       Записывает в t_.u64 значение ~a_.u64 & b_.u64
3500       Если ((to_do & 0x0c) == 0x0c)
3500         Обновляет r_.u64 операцией |= с t_.u64
3501       Иначе
3501         Если (to_do & 0x08)
3501           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3502         Иначе
3502           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3505     Если (to_do & 0x03)
3506       Записывает в t_.u64 значение ~(a_.u64 | b_.u64)
3507       Если ((to_do & 0x03) == 0x03)
3507         Обновляет r_.u64 операцией |= с t_.u64
3508       Иначе
3508         Если (to_do & 0x02)
3508           Обновляет r_.u64 операцией |= с c_.u64 & t_.u64
3509         Иначе
3509           Обновляет r_.u64 операцией |= с ~c_.u64 & t_.u64
3511     Ветка препроцессора — #else
3512       Объявляет — uint64_t t;
3514       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3515       Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
3515       Фрагмент с неоднозначным синтаксисом — i++)
3516       Записывает в to_do значение imm8
3518       Записывает в mask значение 0xFF
3519       Если ((to_do & mask) == mask)
3520         Записывает в r_.u64[i] значение UINT64_MAX
3521         Обновляет to_do операцией &= с ~mask
3523       Иначе
3523         Записывает в r_.u64[i] значение 0
3525       Записывает в mask значение 0xF0
3526       Если ((to_do & mask) && ((imm8 & mask) == mask))
3527         Записывает в r_.u64[i] значение a_.u64[i]
3528         Обновляет to_do операцией &= с ~mask
3531       Записывает в mask значение 0xCC
3532       Если ((to_do & mask) && ((imm8 & mask) == mask))
3533         Обновляет r_.u64[i] операцией |= с b_.u64[i]
3534         Обновляет to_do операцией &= с ~mask
3537       Записывает в mask значение 0xAA
3538       Если ((to_do & mask) && ((imm8 & mask) == mask))
3539         Обновляет r_.u64[i] операцией |= с c_.u64[i]
3540         Обновляет to_do операцией &= с ~mask
3543       Записывает в mask значение 0x0F
3544       Если ((to_do & mask) && ((imm8 & mask) == mask))
3545         Обновляет r_.u64[i] операцией |= с ~a_.u64[i]
3546         Обновляет to_do операцией &= с ~mask
3549       Записывает в mask значение 0x33
3550       Если ((to_do & mask) && ((imm8 & mask) == mask))
3551         Обновляет r_.u64[i] операцией |= с ~b_.u64[i]
3552         Обновляет to_do операцией &= с ~mask
3555       Записывает в mask значение 0x55
3556       Если ((to_do & mask) && ((imm8 & mask) == mask))
3557         Обновляет r_.u64[i] операцией |= с ~c_.u64[i]
3558         Обновляет to_do операцией &= с ~mask
3561       Записывает в mask значение 0x3C
3562       Если ((to_do & mask) && ((imm8 & mask) == mask))
3563         Обновляет r_.u64[i] операцией |= с a_.u64[i] ^ b_.u64[i]
3564         Обновляет to_do операцией &= с ~mask
3567       Записывает в mask значение 0x5A
3568       Если ((to_do & mask) && ((imm8 & mask) == mask))
3569         Обновляет r_.u64[i] операцией |= с a_.u64[i] ^ c_.u64[i]
3570         Обновляет to_do операцией &= с ~mask
3573       Записывает в mask значение 0x66
3574       Если ((to_do & mask) && ((imm8 & mask) == mask))
3575         Обновляет r_.u64[i] операцией |= с b_.u64[i] ^ c_.u64[i]
3576         Обновляет to_do операцией &= с ~mask
3579       Записывает в mask значение 0xA0
3580       Если ((to_do & mask) && ((imm8 & mask) == mask))
3581         Обновляет r_.u64[i] операцией |= с a_.u64[i] & c_.u64[i]
3582         Обновляет to_do операцией &= с ~mask
3585       Записывает в mask значение 0x50
3586       Если ((to_do & mask) && ((imm8 & mask) == mask))
3587         Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & a_.u64[i]
3588         Обновляет to_do операцией &= с ~mask
3591       Записывает в mask значение 0x0A
3592       Если ((to_do & mask) && ((imm8 & mask) == mask))
3593         Обновляет r_.u64[i] операцией |= с ~a_.u64[i] & c_.u64[i]
3594         Обновляет to_do операцией &= с ~mask
3597       Записывает в mask значение 0x88
3598       Если ((to_do & mask) && ((imm8 & mask) == mask))
3599         Обновляет r_.u64[i] операцией |= с b_.u64[i] & c_.u64[i]
3600         Обновляет to_do операцией &= с ~mask
3603       Записывает в mask значение 0x44
3604       Если ((to_do & mask) && ((imm8 & mask) == mask))
3605         Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & b_.u64[i]
3606         Обновляет to_do операцией &= с ~mask
3609       Записывает в mask значение 0x22
3610       Если ((to_do & mask) && ((imm8 & mask) == mask))
3611         Обновляет r_.u64[i] операцией |= с ~b_.u64[i] & c_.u64[i]
3612         Обновляет to_do операцией &= с ~mask
3615       Если (to_do & 0xc0)
3616         Записывает в t значение a_.u64[i] & b_.u64[i]
3617         Если ((to_do & 0xc0) == 0xc0)
3617           Обновляет r_.u64[i] операцией |= с t
3618         Иначе
3618           Если (to_do & 0x80)
3618             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3619           Иначе
3619             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3622       Если (to_do & 0x30)
3623         Записывает в t значение ~b_.u64[i] & a_.u64[i]
3624         Если ((to_do & 0x30) == 0x30)
3624           Обновляет r_.u64[i] операцией |= с t
3625         Иначе
3625           Если (to_do & 0x20)
3625             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3626           Иначе
3626             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3629       Если (to_do & 0x0c)
3630         Записывает в t значение ~a_.u64[i] & b_.u64[i]
3631         Если ((to_do & 0x0c) == 0x0c)
3631           Обновляет r_.u64[i] операцией |= с t
3632         Иначе
3632           Если (to_do & 0x08)
3632             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3633           Иначе
3633             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3636       Если (to_do & 0x03)
3637         Записывает в t значение ~(a_.u64[i] | b_.u64[i])
3638         Если ((to_do & 0x03) == 0x03)
3638           Обновляет r_.u64[i] операцией |= с t
3639         Иначе
3639           Если (to_do & 0x02)
3639             Обновляет r_.u64[i] операцией |= с c_.u64[i] & t
3640           Иначе
3640             Обновляет r_.u64[i] операцией |= с ~c_.u64[i] & t
3644   Ветка препроцессора — #else
3645     Вызывает SIMDE_X_TERNARYLOGIC_SWITCH(imm8 & 255)
3648 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104611"></a>

## simde_mm256_test_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 41 · function

```
simde_mm256_test_epi32_mask(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 41–57

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
43   Возвращает _mm256_test_epi32_mask(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
48     Объявляет — simde__mmask8 r = 0;
50     Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
51     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; i++)
52       Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask16, !!(a_.i32[i] & b_.i32[i]) << i)
55     Возвращает r
```

<a id="sym-2104612"></a>

## simde_mm256_mask_test_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm256_mask_test_epi32_mask(simde__mmask8 k1,simde__m256i a,simde__m256i b)
```

AST · строки 65–71

```
66 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
67   Возвращает _mm256_mask_test_epi32_mask(k1, a, b)
68   Ветка препроцессора — #else
69     Возвращает simde_mm256_test_epi32_mask(a, b) & k1
```

<a id="sym-2104613"></a>

## simde_mm512_test_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_test_epi16_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 79–95

```
80 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
81   Возвращает _mm512_test_epi16_mask(a, b)
82   Ветка препроцессора — #else
83     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
86     Объявляет — simde__mmask32 r = 0;
88     Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
89     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i16) / sizeof(a_.i16[0])) ; i++)
90       Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask32, !!(a_.i16[i] & b_.i16[i]) << i)
93     Возвращает r
```

<a id="sym-2104614"></a>

## simde_mm512_test_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_test_epi32_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 103–119

```
104 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
105   Возвращает _mm512_test_epi32_mask(a, b)
106   Ветка препроцессора — #else
107     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
110     Объявляет — simde__mmask16 r = 0;
112     Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
113     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i32) / sizeof(a_.i32[0])) ; i++)
114       Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask16, !!(a_.i32[i] & b_.i32[i]) << i)
117     Возвращает r
```

<a id="sym-2104615"></a>

## simde_mm512_test_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_test_epi64_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 127–143

```
128 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
129   Возвращает _mm512_test_epi64_mask(a, b)
130   Ветка препроцессора — #else
131     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
134     Объявляет — simde__mmask8 r = 0;
136     Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
137     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; i++)
138       Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask8, !!(a_.i64[i] & b_.i64[i]) << i)
141     Возвращает r
```

<a id="sym-2104616"></a>

## simde_mm512_test_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_test_epi8_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 151–167

```
152 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
153   Возвращает _mm512_test_epi8_mask(a, b)
154   Ветка препроцессора — #else
155     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
158     Объявляет — simde__mmask64 r = 0;
160     Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
161     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i8) / sizeof(a_.i8[0])) ; i++)
162       Обновляет r операцией |= с HEDLEY_STATIC_CAST(simde__mmask64, HEDLEY_STATIC_CAST(uint64_t, !!(a_.i8[i] & b_.i8[i])) << i)
165     Возвращает r
```

<a id="sym-2104617"></a>

## simde_mm512_mask_test_epi16_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask32 simde_mm512_mask_test_epi16_mask(simde__mmask32 k1,simde__m512i a,simde__m512i b)
```

AST · строки 175–181

```
176 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
177   Возвращает _mm512_mask_test_epi16_mask(k1, a, b)
178   Ветка препроцессора — #else
179     Возвращает simde_mm512_test_epi16_mask(a, b) & k1
```

<a id="sym-2104618"></a>

## simde_mm512_mask_test_epi32_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask16 simde_mm512_mask_test_epi32_mask(simde__mmask16 k1,simde__m512i a,simde__m512i b)
```

AST · строки 189–195

```
190 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
191   Возвращает _mm512_mask_test_epi32_mask(k1, a, b)
192   Ветка препроцессора — #else
193     Возвращает simde_mm512_test_epi32_mask(a, b) & k1
```

<a id="sym-2104619"></a>

## simde_mm512_mask_test_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask8 simde_mm512_mask_test_epi64_mask(simde__mmask8 k1,simde__m512i a,simde__m512i b)
```

AST · строки 203–209

```
204 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
205   Возвращает _mm512_mask_test_epi64_mask(k1, a, b)
206   Ветка препроцессора — #else
207     Возвращает simde_mm512_test_epi64_mask(a, b) & k1
```

<a id="sym-2104620"></a>

## simde_mm512_mask_test_epi8_mask

Source/ThirdParty/simde/include/simde/x86/avx512/test.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__mmask64 simde_mm512_mask_test_epi8_mask(simde__mmask64 k1,simde__m512i a,simde__m512i b)
```

AST · строки 217–223

```
218 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
219   Возвращает _mm512_mask_test_epi8_mask(k1, a, b)
220   Ветка препроцессора — #else
221     Возвращает simde_mm512_test_epi8_mask(a, b) & k1
```

<a id="sym-2104621"></a>

## simde_mm512_testn_epi64_mask

Source/ThirdParty/simde/include/simde/x86/avx512/testn.h, строка 38 · function

```
simde_mm512_testn_epi64_mask(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 38–54

```
39 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
40   Возвращает _mm512_testn_epi64_mask(a, b)
41   Ветка препроцессора — #else
42     Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
45     Объявляет — simde__mmask8 r = 0;
47     Вызывает SIMDE_VECTORIZE_REDUCTION(|:r)
48     Цикл — for (size_t i = 0 ; i < (sizeof(a_.i64) / sizeof(a_.i64[0])) ; i++)
49       Обновляет r операцией |= с (!(a_.i64[i] & b_.i64[i])) << i
52     Возвращает r
```

<a id="sym-2104622"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 126 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104623"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 127 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104624"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 128 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104625"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 129 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104626"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 130 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104627"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 131 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104628"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 132 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104629"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 134 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104630"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 135 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104631"></a>

## __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 136 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa010a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104632"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 184 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104633"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 185 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104634"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 186 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104635"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 187 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104636"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 188 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104637"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 189 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104638"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 190 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104639"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 192 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104640"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 193 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104641"></a>

## __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 194 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa020a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104642"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 244 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104643"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 245 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104644"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 246 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104645"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 247 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104646"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 248 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104647"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 249 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104648"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 250 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104649"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 252 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104650"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 253 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104651"></a>

## __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 254 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa030a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104652"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 304 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104653"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 305 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104654"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 306 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104655"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 307 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104656"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 308 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104657"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 309 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104658"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 310 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104659"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 312 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104660"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 313 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104661"></a>

## __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 314 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa040a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104662"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 364 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104663"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 365 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104664"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 366 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104665"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 367 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104666"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 368 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104667"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 369 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104668"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 370 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104669"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 372 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104670"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 373 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104671"></a>

## __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 374 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa050a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104672"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 430 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104673"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 431 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104674"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 432 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104675"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 433 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104676"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 434 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104677"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 435 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104678"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 436 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104679"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 438 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104680"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 439 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104681"></a>

## __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 440 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa060a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104682"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 491 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104683"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 492 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104684"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 493 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104685"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 494 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104686"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 495 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104687"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 496 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104688"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 497 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104689"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 499 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104690"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 500 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104691"></a>

## __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 501 · prototype

```
SIMDE_ALIGN_TO_16 __anon7e40bbaa070a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104692"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 669 · prototype

```
HEDLEY_STATIC_ASSERT (==16,"simde__m128bh is not 16-byte aligned") SIMDE_ALIGN_OF(simde__m128bh)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104693"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 670 · prototype

```
HEDLEY_STATIC_ASSERT (==16,"simde__m128bh_private is not 16-byte aligned") SIMDE_ALIGN_OF(simde__m128bh_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104694"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 671 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m256bh is not 16-byte aligned") SIMDE_ALIGN_OF(simde__m256bh)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104695"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 672 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m256bh_private is not 16-byte aligned") SIMDE_ALIGN_OF(simde__m256bh_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104696"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 673 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512bh is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512bh)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104697"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 674 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512bh_private is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512bh_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104698"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 675 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512 is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104699"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 676 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512_private is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104700"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 677 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512i is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512i)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104701"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 678 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512i_private is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512i_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104702"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 679 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512d is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512d)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104703"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 680 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512d_private is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512d_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104704"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 681 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512h is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512h)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104705"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 682 · prototype

```
HEDLEY_STATIC_ASSERT (==32,"simde__m512h_private is not 32-byte aligned") SIMDE_ALIGN_OF(simde__m512h_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104706"></a>

## simde__m128bh_from_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 706 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128bh simde__m128bh_from_private(simde__m128bh_private v)
```

AST · строки 706–710

```
707 Объявляет — simde__m128bh r;
708 Вызывает simde_memcpy(&r, &v, sizeof(r))
709 Возвращает r
```

<a id="sym-2104707"></a>

## simde__m128bh_to_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 714 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128bh_private simde__m128bh_to_private(simde__m128bh v)
```

AST · строки 714–718

```
715 Объявляет — simde__m128bh_private r;
716 Вызывает simde_memcpy(&r, &v, sizeof(r))
717 Возвращает r
```

<a id="sym-2104708"></a>

## simde__m256bh_from_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 722 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256bh simde__m256bh_from_private(simde__m256bh_private v)
```

AST · строки 722–726

```
723 Объявляет — simde__m256bh r;
724 Вызывает simde_memcpy(&r, &v, sizeof(r))
725 Возвращает r
```

<a id="sym-2104709"></a>

## simde__m256bh_to_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 730 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256bh_private simde__m256bh_to_private(simde__m256bh v)
```

AST · строки 730–734

```
731 Объявляет — simde__m256bh_private r;
732 Вызывает simde_memcpy(&r, &v, sizeof(r))
733 Возвращает r
```

<a id="sym-2104710"></a>

## simde__m512bh_from_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 738 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512bh simde__m512bh_from_private(simde__m512bh_private v)
```

AST · строки 738–742

```
739 Объявляет — simde__m512bh r;
740 Вызывает simde_memcpy(&r, &v, sizeof(r))
741 Возвращает r
```

<a id="sym-2104711"></a>

## simde__m512bh_to_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 746 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512bh_private simde__m512bh_to_private(simde__m512bh v)
```

AST · строки 746–750

```
747 Объявляет — simde__m512bh_private r;
748 Вызывает simde_memcpy(&r, &v, sizeof(r))
749 Возвращает r
```

<a id="sym-2104712"></a>

## simde__m512_from_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 754 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde__m512_from_private(simde__m512_private v)
```

AST · строки 754–758

```
755 Объявляет — simde__m512 r;
756 Вызывает simde_memcpy(&r, &v, sizeof(r))
757 Возвращает r
```

<a id="sym-2104713"></a>

## simde__m512_to_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 762 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512_private simde__m512_to_private(simde__m512 v)
```

AST · строки 762–766

```
763 Объявляет — simde__m512_private r;
764 Вызывает simde_memcpy(&r, &v, sizeof(r))
765 Возвращает r
```

<a id="sym-2104714"></a>

## simde__m512i_from_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 770 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde__m512i_from_private(simde__m512i_private v)
```

AST · строки 770–774

```
771 Объявляет — simde__m512i r;
772 Вызывает simde_memcpy(&r, &v, sizeof(r))
773 Возвращает r
```

<a id="sym-2104715"></a>

## simde__m512i_to_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 778 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i_private simde__m512i_to_private(simde__m512i v)
```

AST · строки 778–782

```
779 Объявляет — simde__m512i_private r;
780 Вызывает simde_memcpy(&r, &v, sizeof(r))
781 Возвращает r
```

<a id="sym-2104716"></a>

## simde__m512d_from_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 786 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde__m512d_from_private(simde__m512d_private v)
```

AST · строки 786–790

```
787 Объявляет — simde__m512d r;
788 Вызывает simde_memcpy(&r, &v, sizeof(r))
789 Возвращает r
```

<a id="sym-2104717"></a>

## simde__m512d_to_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 794 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d_private simde__m512d_to_private(simde__m512d v)
```

AST · строки 794–798

```
795 Объявляет — simde__m512d_private r;
796 Вызывает simde_memcpy(&r, &v, sizeof(r))
797 Возвращает r
```

<a id="sym-2104718"></a>

## simde__m512h_from_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 802 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h simde__m512h_from_private(simde__m512h_private v)
```

AST · строки 802–806

```
803 Объявляет — simde__m512h r;
804 Вызывает simde_memcpy(&r, &v, sizeof(r))
805 Возвращает r
```

<a id="sym-2104719"></a>

## simde__m512h_to_private

Source/ThirdParty/simde/include/simde/x86/avx512/types.h, строка 810 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512h_private simde__m512h_to_private(simde__m512h v)
```

AST · строки 810–814

```
811 Объявляет — simde__m512h_private r;
812 Вызывает simde_memcpy(&r, &v, sizeof(r))
813 Возвращает r
```

<a id="sym-2104720"></a>

## simde_mm512_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 41 · function

```
simde_mm512_unpackhi_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–73

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_unpackhi_epi8(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
51       Записывает в r_.i8 значение SIMDE_SHUFFLE_VECTOR_(8, 64, a_.i8, b_.i8, 8, 72, 9, 73, 10, 74, 11, 75, 12, 76, 13, 77, 14, 78, 15, 79, 24, 88, 25, 89, 26, 90, 27, 91, 28, 92, 29, 93, 30, 94, 31, 95, 40, 104, 41, 105, 42, 106, 43, 107, 44, 108, 45, 109, 46, 110, 47, 111, 56, 120, 57, 121, 58, 122, 59, 123, 60, 124, 61, 125, 62, 126, 63, 127)
60       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
61         Записывает в r_.m256i[0] значение simde_mm256_unpackhi_epi8(a_.m256i[0], b_.m256i[0])
62         Записывает в r_.m256i[1] значение simde_mm256_unpackhi_epi8(a_.m256i[1], b_.m256i[1])
63         Ветка препроцессора — #else
64           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
65           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]) / 2)
65           Фрагмент с неоднозначным синтаксисом — i++)
66           Записывает в r_.i8[2 * i] значение a_.i8[i + 8 + ~(~i | 7)]
67           Записывает в r_.i8[2 * i + 1] значение b_.i8[i + 8 + ~(~i | 7)]
71     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104721"></a>

## simde_mm512_mask_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpackhi_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
83   Возвращает _mm512_mask_unpackhi_epi8(src, k, a, b)
84   Ветка препроцессора — #else
85     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_unpackhi_epi8(a, b))
```

<a id="sym-2104722"></a>

## simde_mm512_maskz_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpackhi_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 95–101

```
96 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
97   Возвращает _mm512_maskz_unpackhi_epi8(k, a, b)
98   Ветка препроцессора — #else
99     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_unpackhi_epi8(a, b))
```

<a id="sym-2104723"></a>

## simde_mm256_mask_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpackhi_epi8(simde__m256i src,simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
111   Возвращает _mm256_mask_unpackhi_epi8(src, k, a, b)
112   Ветка препроцессора — #else
113     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_unpackhi_epi8(a, b))
```

<a id="sym-2104724"></a>

## simde_mm256_maskz_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpackhi_epi8(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 123–129

```
124 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
125   Возвращает _mm256_maskz_unpackhi_epi8(k, a, b)
126   Ветка препроцессора — #else
127     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_unpackhi_epi8(a, b))
```

<a id="sym-2104725"></a>

## simde_mm_mask_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpackhi_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 137–143

```
138 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
139   Возвращает _mm_mask_unpackhi_epi8(src, k, a, b)
140   Ветка препроцессора — #else
141     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_unpackhi_epi8(a, b))
```

<a id="sym-2104726"></a>

## simde_mm_maskz_unpackhi_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpackhi_epi8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 151–157

```
152 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
153   Возвращает _mm_maskz_unpackhi_epi8(k, a, b)
154   Ветка препроцессора — #else
155     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_unpackhi_epi8(a, b))
```

<a id="sym-2104727"></a>

## simde_mm512_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_unpackhi_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 165–191

```
166 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
167   Возвращает _mm512_unpackhi_epi16(a, b)
168   Ветка препроцессора — #else
169     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
174     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
175       Записывает в r_.i16 значение SIMDE_SHUFFLE_VECTOR_(16, 64, a_.i16, b_.i16, 4, 36, 5, 37, 6, 38, 7, 39, 12, 44, 13, 45, 14, 46, 15, 47, 20, 52, 21, 53, 22, 54, 23, 55, 28, 60, 29, 61, 30, 62, 31, 63)
178       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
179         Записывает в r_.m256i[0] значение simde_mm256_unpackhi_epi16(a_.m256i[0], b_.m256i[0])
180         Записывает в r_.m256i[1] значение simde_mm256_unpackhi_epi16(a_.m256i[1], b_.m256i[1])
181         Ветка препроцессора — #else
182           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
183           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]) / 2)
183           Фрагмент с неоднозначным синтаксисом — i++)
184           Записывает в r_.i16[2 * i] значение a_.i16[i + 4 + ~(~i | 3)]
185           Записывает в r_.i16[2 * i + 1] значение b_.i16[i + 4 + ~(~i | 3)]
189     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104728"></a>

## simde_mm512_mask_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpackhi_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 199–205

```
200 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
201   Возвращает _mm512_mask_unpackhi_epi16(src, k, a, b)
202   Ветка препроцессора — #else
203     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_unpackhi_epi16(a, b))
```

<a id="sym-2104729"></a>

## simde_mm512_maskz_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpackhi_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 213–219

```
214 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
215   Возвращает _mm512_maskz_unpackhi_epi16(k, a, b)
216   Ветка препроцессора — #else
217     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_unpackhi_epi16(a, b))
```

<a id="sym-2104730"></a>

## simde_mm256_mask_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 227 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpackhi_epi16(simde__m256i src,simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 227–233

```
228 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
229   Возвращает _mm256_mask_unpackhi_epi16(src, k, a, b)
230   Ветка препроцессора — #else
231     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_unpackhi_epi16(a, b))
```

<a id="sym-2104731"></a>

## simde_mm256_maskz_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpackhi_epi16(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 241–247

```
242 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
243   Возвращает _mm256_maskz_unpackhi_epi16(k, a, b)
244   Ветка препроцессора — #else
245     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_unpackhi_epi16(a, b))
```

<a id="sym-2104732"></a>

## simde_mm_mask_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpackhi_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 255–261

```
256 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
257   Возвращает _mm_mask_unpackhi_epi16(src, k, a, b)
258   Ветка препроцессора — #else
259     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_unpackhi_epi16(a, b))
```

<a id="sym-2104733"></a>

## simde_mm_maskz_unpackhi_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpackhi_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 269–275

```
270 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
271   Возвращает _mm_maskz_unpackhi_epi16(k, a, b)
272   Ветка препроцессора — #else
273     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_unpackhi_epi16(a, b))
```

<a id="sym-2104734"></a>

## simde_mm512_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_unpackhi_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 283–309

```
284 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
285   Возвращает _mm512_unpackhi_epi32(a, b)
286   Ветка препроцессора — #else
287     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
292     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
293       Записывает в r_.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 64, a_.i32, b_.i32, 2, 18, 3 , 19, 6, 22, 7, 23, 10, 26, 11, 27, 14, 30, 15, 31)
296       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
297         Записывает в r_.m256i[0] значение simde_mm256_unpackhi_epi32(a_.m256i[0], b_.m256i[0])
298         Записывает в r_.m256i[1] значение simde_mm256_unpackhi_epi32(a_.m256i[1], b_.m256i[1])
299         Ветка препроцессора — #else
300           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
301           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]) / 2)
301           Фрагмент с неоднозначным синтаксисом — i++)
302           Записывает в r_.i32[2 * i] значение a_.i32[i + 2 + ~(~i | 1)]
303           Записывает в r_.i32[2 * i + 1] значение b_.i32[i + 2 + ~(~i | 1)]
307     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104735"></a>

## simde_mm512_mask_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpackhi_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 317–323

```
318 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
319   Возвращает _mm512_mask_unpackhi_epi32(src, k, a, b)
320   Ветка препроцессора — #else
321     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_unpackhi_epi32(a, b))
```

<a id="sym-2104736"></a>

## simde_mm512_maskz_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpackhi_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 331–337

```
332 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
333   Возвращает _mm512_maskz_unpackhi_epi32(k, a, b)
334   Ветка препроцессора — #else
335     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_unpackhi_epi32(a, b))
```

<a id="sym-2104737"></a>

## simde_mm256_mask_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpackhi_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 345–351

```
346 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
347   Возвращает _mm256_mask_unpackhi_epi32(src, k, a, b)
348   Ветка препроцессора — #else
349     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_unpackhi_epi32(a, b))
```

<a id="sym-2104738"></a>

## simde_mm256_maskz_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 360 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpackhi_epi32(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 360–366

```
361 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
362   Возвращает _mm256_maskz_unpackhi_epi32(k, a, b)
363   Ветка препроцессора — #else
364     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_unpackhi_epi32(a, b))
```

<a id="sym-2104739"></a>

## simde_mm_mask_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 374 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpackhi_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 374–380

```
375 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
376   Возвращает _mm_mask_unpackhi_epi32(src, k, a, b)
377   Ветка препроцессора — #else
378     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_unpackhi_epi32(a, b))
```

<a id="sym-2104740"></a>

## simde_mm_maskz_unpackhi_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 388 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpackhi_epi32(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 388–394

```
389 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
390   Возвращает _mm_maskz_unpackhi_epi32(k, a, b)
391   Ветка препроцессора — #else
392     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_unpackhi_epi32(a, b))
```

<a id="sym-2104741"></a>

## simde_mm512_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 402 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_unpackhi_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 402–426

```
403 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
404   Возвращает _mm512_unpackhi_epi64(a, b)
405   Ветка препроцессора — #else
406     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
411     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
412       Записывает в r_.i64 значение SIMDE_SHUFFLE_VECTOR_(64, 64, a_.i64, b_.i64, 1, 9, 3, 11, 5, 13, 7, 15)
413       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
414         Записывает в r_.m256i[0] значение simde_mm256_unpackhi_epi64(a_.m256i[0], b_.m256i[0])
415         Записывает в r_.m256i[1] значение simde_mm256_unpackhi_epi64(a_.m256i[1], b_.m256i[1])
416         Ветка препроцессора — #else
417           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
418           Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]) / 2)
418           Фрагмент с неоднозначным синтаксисом — i++)
419           Записывает в r_.i64[2 * i] значение a_.i64[2 * i + 1]
420           Записывает в r_.i64[2 * i + 1] значение b_.i64[2 * i + 1]
424     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104742"></a>

## simde_mm512_mask_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 434 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpackhi_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 434–440

```
435 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
436   Возвращает _mm512_mask_unpackhi_epi64(src, k, a, b)
437   Ветка препроцессора — #else
438     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_unpackhi_epi64(a, b))
```

<a id="sym-2104743"></a>

## simde_mm512_maskz_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 448 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpackhi_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 448–454

```
449 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
450   Возвращает _mm512_maskz_unpackhi_epi64(k, a, b)
451   Ветка препроцессора — #else
452     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_unpackhi_epi64(a, b))
```

<a id="sym-2104744"></a>

## simde_mm256_mask_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 462 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpackhi_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 462–468

```
463 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
464   Возвращает _mm256_mask_unpackhi_epi64(src, k, a, b)
465   Ветка препроцессора — #else
466     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_unpackhi_epi64(a, b))
```

<a id="sym-2104745"></a>

## simde_mm256_maskz_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 476 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpackhi_epi64(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 476–482

```
477 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
478   Возвращает _mm256_maskz_unpackhi_epi64(k, a, b)
479   Ветка препроцессора — #else
480     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_unpackhi_epi64(a, b))
```

<a id="sym-2104746"></a>

## simde_mm_mask_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 490 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpackhi_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 490–496

```
491 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
492   Возвращает _mm_mask_unpackhi_epi64(src, k, a, b)
493   Ветка препроцессора — #else
494     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_unpackhi_epi64(a, b))
```

<a id="sym-2104747"></a>

## simde_mm_maskz_unpackhi_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 504 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpackhi_epi64(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 504–510

```
505 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
506   Возвращает _mm_maskz_unpackhi_epi64(k, a, b)
507   Ветка препроцессора — #else
508     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_unpackhi_epi64(a, b))
```

<a id="sym-2104748"></a>

## simde_mm512_unpackhi_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 518 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_unpackhi_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 518–544

```
519 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
520   Возвращает _mm512_unpackhi_ps(a, b)
521   Ветка препроцессора — #else
522     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
527     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
528       Записывает в r_.f32 значение SIMDE_SHUFFLE_VECTOR_(32, 64, a_.f32, b_.f32, 2, 18, 3 , 19, 6, 22, 7, 23, 10, 26, 11, 27, 14, 30, 15, 31)
531       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
532         Записывает в r_.m256[0] значение simde_mm256_unpackhi_ps(a_.m256[0], b_.m256[0])
533         Записывает в r_.m256[1] значение simde_mm256_unpackhi_ps(a_.m256[1], b_.m256[1])
534         Ветка препроцессора — #else
535           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
536           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]) / 2)
536           Фрагмент с неоднозначным синтаксисом — i++)
537           Записывает в r_.f32[2 * i] значение a_.f32[i + 2 + ~(~i | 1)]
538           Записывает в r_.f32[2 * i + 1] значение b_.f32[i + 2 + ~(~i | 1)]
542     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104749"></a>

## simde_mm512_mask_unpackhi_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 552 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_unpackhi_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 552–558

```
553 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
554   Возвращает _mm512_mask_unpackhi_ps(src, k, a, b)
555   Ветка препроцессора — #else
556     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_unpackhi_ps(a, b))
```

<a id="sym-2104750"></a>

## simde_mm512_maskz_unpackhi_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 566 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_unpackhi_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 566–572

```
567 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
568   Возвращает _mm512_maskz_unpackhi_ps(k, a, b)
569   Ветка препроцессора — #else
570     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_unpackhi_ps(a, b))
```

<a id="sym-2104751"></a>

## simde_mm256_mask_unpackhi_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 580 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_unpackhi_ps(simde__m256 src,simde__mmask8 k,simde__m256 a,simde__m256 b)
```

AST · строки 580–586

```
581 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
582   Возвращает _mm256_mask_unpackhi_ps(src, k, a, b)
583   Ветка препроцессора — #else
584     Возвращает simde_mm256_mask_mov_ps(src, k, simde_mm256_unpackhi_ps(a, b))
```

<a id="sym-2104752"></a>

## simde_mm256_maskz_unpackhi_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 594 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_unpackhi_ps(simde__mmask8 k,simde__m256 a,simde__m256 b)
```

AST · строки 594–600

```
595 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
596   Возвращает _mm256_maskz_unpackhi_ps(k, a, b)
597   Ветка препроцессора — #else
598     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_unpackhi_ps(a, b))
```

<a id="sym-2104753"></a>

## simde_mm_mask_unpackhi_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 608 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_unpackhi_ps(simde__m128 src,simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 608–614

```
609 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
610   Возвращает _mm_mask_unpackhi_ps(src, k, a, b)
611   Ветка препроцессора — #else
612     Возвращает simde_mm_mask_mov_ps(src, k, simde_mm_unpackhi_ps(a, b))
```

<a id="sym-2104754"></a>

## simde_mm_maskz_unpackhi_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 622 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_unpackhi_ps(simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 622–628

```
623 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
624   Возвращает _mm_maskz_unpackhi_ps(k, a, b)
625   Ветка препроцессора — #else
626     Возвращает simde_mm_maskz_mov_ps(k, simde_mm_unpackhi_ps(a, b))
```

<a id="sym-2104755"></a>

## simde_mm512_unpackhi_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 636 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_unpackhi_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 636–660

```
637 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
638   Возвращает _mm512_unpackhi_pd(a, b)
639   Ветка препроцессора — #else
640     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
645     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
646       Записывает в r_.f64 значение SIMDE_SHUFFLE_VECTOR_(64, 64, a_.f64, b_.f64, 1, 9, 3, 11, 5, 13, 7, 15)
647       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
648         Записывает в r_.m256d[0] значение simde_mm256_unpackhi_pd(a_.m256d[0], b_.m256d[0])
649         Записывает в r_.m256d[1] значение simde_mm256_unpackhi_pd(a_.m256d[1], b_.m256d[1])
650         Ветка препроцессора — #else
651           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
652           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]) / 2)
652           Фрагмент с неоднозначным синтаксисом — i++)
653           Записывает в r_.f64[2 * i] значение a_.f64[2 * i + 1]
654           Записывает в r_.f64[2 * i + 1] значение b_.f64[2 * i + 1]
658     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104756"></a>

## simde_mm512_mask_unpackhi_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 668 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_unpackhi_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 668–674

```
669 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
670   Возвращает _mm512_mask_unpackhi_pd(src, k, a, b)
671   Ветка препроцессора — #else
672     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_unpackhi_pd(a, b))
```

<a id="sym-2104757"></a>

## simde_mm512_maskz_unpackhi_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 682 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_unpackhi_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 682–688

```
683 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
684   Возвращает _mm512_maskz_unpackhi_pd(k, a, b)
685   Ветка препроцессора — #else
686     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_unpackhi_pd(a, b))
```

<a id="sym-2104758"></a>

## simde_mm256_mask_unpackhi_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 696 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_unpackhi_pd(simde__m256d src,simde__mmask8 k,simde__m256d a,simde__m256d b)
```

AST · строки 696–702

```
697 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
698   Возвращает _mm256_mask_unpackhi_pd(src, k, a, b)
699   Ветка препроцессора — #else
700     Возвращает simde_mm256_mask_mov_pd(src, k, simde_mm256_unpackhi_pd(a, b))
```

<a id="sym-2104759"></a>

## simde_mm256_maskz_unpackhi_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 710 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_unpackhi_pd(simde__mmask8 k,simde__m256d a,simde__m256d b)
```

AST · строки 710–716

```
711 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
712   Возвращает _mm256_maskz_unpackhi_pd(k, a, b)
713   Ветка препроцессора — #else
714     Возвращает simde_mm256_maskz_mov_pd(k, simde_mm256_unpackhi_pd(a, b))
```

<a id="sym-2104760"></a>

## simde_mm_mask_unpackhi_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 724 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_unpackhi_pd(simde__m128d src,simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 724–730

```
725 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
726   Возвращает _mm_mask_unpackhi_pd(src, k, a, b)
727   Ветка препроцессора — #else
728     Возвращает simde_mm_mask_mov_pd(src, k, simde_mm_unpackhi_pd(a, b))
```

<a id="sym-2104761"></a>

## simde_mm_maskz_unpackhi_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpackhi.h, строка 738 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_unpackhi_pd(simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 738–744

```
739 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
740   Возвращает _mm_maskz_unpackhi_pd(k, a, b)
741   Ветка препроцессора — #else
742     Возвращает simde_mm_maskz_mov_pd(k, simde_mm_unpackhi_pd(a, b))
```

<a id="sym-2104762"></a>

## simde_mm512_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 41 · function

```
simde_mm512_unpacklo_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 41–73

```
42 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
43   Возвращает _mm512_unpacklo_epi8(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
50     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
51       Записывает в r_.i8 значение SIMDE_SHUFFLE_VECTOR_(8, 64, a_.i8, b_.i8, 0, 64, 1, 65, 2, 66, 3, 67, 4, 68, 5, 69, 6, 70, 7, 71, 16, 80, 17, 81, 18, 82, 19, 83, 20, 84, 21, 85, 22, 86, 23, 87, 32, 96, 33, 97, 34, 98, 35, 99, 36, 100, 37, 101, 38, 102, 39, 103, 48, 112, 49, 113, 50, 114, 51, 115, 52, 116, 53, 117, 54, 118, 55, 119)
60       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
61         Записывает в r_.m256i[0] значение simde_mm256_unpacklo_epi8(a_.m256i[0], b_.m256i[0])
62         Записывает в r_.m256i[1] значение simde_mm256_unpacklo_epi8(a_.m256i[1], b_.m256i[1])
63         Ветка препроцессора — #else
64           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
65           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]) / 2)
65           Фрагмент с неоднозначным синтаксисом — i++)
66           Записывает в r_.i8[2 * i] значение a_.i8[i + ~(~i | 7)]
67           Записывает в r_.i8[2 * i + 1] значение b_.i8[i + ~(~i | 7)]
71     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104763"></a>

## simde_mm512_mask_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpacklo_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
83   Возвращает _mm512_mask_unpacklo_epi8(src, k, a, b)
84   Ветка препроцессора — #else
85     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_unpacklo_epi8(a, b))
```

<a id="sym-2104764"></a>

## simde_mm512_maskz_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpacklo_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 95–101

```
96 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
97   Возвращает _mm512_maskz_unpacklo_epi8(k, a, b)
98   Ветка препроцессора — #else
99     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_unpacklo_epi8(a, b))
```

<a id="sym-2104765"></a>

## simde_mm256_mask_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpacklo_epi8(simde__m256i src,simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
111   Возвращает _mm256_mask_unpacklo_epi8(src, k, a, b)
112   Ветка препроцессора — #else
113     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_unpacklo_epi8(a, b))
```

<a id="sym-2104766"></a>

## simde_mm256_maskz_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpacklo_epi8(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 123–129

```
124 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
125   Возвращает _mm256_maskz_unpacklo_epi8(k, a, b)
126   Ветка препроцессора — #else
127     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_unpacklo_epi8(a, b))
```

<a id="sym-2104767"></a>

## simde_mm_mask_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpacklo_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 137–143

```
138 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
139   Возвращает _mm_mask_unpacklo_epi8(src, k, a, b)
140   Ветка препроцессора — #else
141     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_unpacklo_epi8(a, b))
```

<a id="sym-2104768"></a>

## simde_mm_maskz_unpacklo_epi8

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpacklo_epi8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 151–157

```
152 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
153   Возвращает _mm_maskz_unpacklo_epi8(k, a, b)
154   Ветка препроцессора — #else
155     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_unpacklo_epi8(a, b))
```

<a id="sym-2104769"></a>

## simde_mm512_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_unpacklo_epi16(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 165–191

```
166 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
167   Возвращает _mm512_unpacklo_epi16(a, b)
168   Ветка препроцессора — #else
169     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
174     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
175       Записывает в r_.i16 значение SIMDE_SHUFFLE_VECTOR_(16, 64, a_.i16, b_.i16, 0, 32, 1, 33, 2, 34, 3, 35, 8, 40, 9, 41, 10, 42, 11, 43, 16, 48, 17, 49, 18, 50, 19, 51, 24, 56, 25, 57, 26, 58, 27, 59)
178       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
179         Записывает в r_.m256i[0] значение simde_mm256_unpacklo_epi16(a_.m256i[0], b_.m256i[0])
180         Записывает в r_.m256i[1] значение simde_mm256_unpacklo_epi16(a_.m256i[1], b_.m256i[1])
181         Ветка препроцессора — #else
182           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
183           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]) / 2)
183           Фрагмент с неоднозначным синтаксисом — i++)
184           Записывает в r_.i16[2 * i] значение a_.i16[i + ~(~i | 3)]
185           Записывает в r_.i16[2 * i + 1] значение b_.i16[i + ~(~i | 3)]
189     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104770"></a>

## simde_mm512_mask_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpacklo_epi16(simde__m512i src,simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 199–205

```
200 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
201   Возвращает _mm512_mask_unpacklo_epi16(src, k, a, b)
202   Ветка препроцессора — #else
203     Возвращает simde_mm512_mask_mov_epi16(src, k, simde_mm512_unpacklo_epi16(a, b))
```

<a id="sym-2104771"></a>

## simde_mm512_maskz_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpacklo_epi16(simde__mmask32 k,simde__m512i a,simde__m512i b)
```

AST · строки 213–219

```
214 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
215   Возвращает _mm512_maskz_unpacklo_epi16(k, a, b)
216   Ветка препроцессора — #else
217     Возвращает simde_mm512_maskz_mov_epi16(k, simde_mm512_unpacklo_epi16(a, b))
```

<a id="sym-2104772"></a>

## simde_mm256_mask_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 227 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpacklo_epi16(simde__m256i src,simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 227–233

```
228 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
229   Возвращает _mm256_mask_unpacklo_epi16(src, k, a, b)
230   Ветка препроцессора — #else
231     Возвращает simde_mm256_mask_mov_epi16(src, k, simde_mm256_unpacklo_epi16(a, b))
```

<a id="sym-2104773"></a>

## simde_mm256_maskz_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpacklo_epi16(simde__mmask16 k,simde__m256i a,simde__m256i b)
```

AST · строки 241–247

```
242 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
243   Возвращает _mm256_maskz_unpacklo_epi16(k, a, b)
244   Ветка препроцессора — #else
245     Возвращает simde_mm256_maskz_mov_epi16(k, simde_mm256_unpacklo_epi16(a, b))
```

<a id="sym-2104774"></a>

## simde_mm_mask_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpacklo_epi16(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 255–261

```
256 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
257   Возвращает _mm_mask_unpacklo_epi16(src, k, a, b)
258   Ветка препроцессора — #else
259     Возвращает simde_mm_mask_mov_epi16(src, k, simde_mm_unpacklo_epi16(a, b))
```

<a id="sym-2104775"></a>

## simde_mm_maskz_unpacklo_epi16

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpacklo_epi16(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 269–275

```
270 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
271   Возвращает _mm_maskz_unpacklo_epi16(k, a, b)
272   Ветка препроцессора — #else
273     Возвращает simde_mm_maskz_mov_epi16(k, simde_mm_unpacklo_epi16(a, b))
```

<a id="sym-2104776"></a>

## simde_mm512_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_unpacklo_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 283–309

```
284 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
285   Возвращает _mm512_unpacklo_epi32(a, b)
286   Ветка препроцессора — #else
287     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
292     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
293       Записывает в r_.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 64, a_.i32, b_.i32, 0, 16, 1, 17, 4, 20, 5, 21, 8, 24, 9, 25, 12, 28, 13, 29)
296       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
297         Записывает в r_.m256i[0] значение simde_mm256_unpacklo_epi32(a_.m256i[0], b_.m256i[0])
298         Записывает в r_.m256i[1] значение simde_mm256_unpacklo_epi32(a_.m256i[1], b_.m256i[1])
299         Ветка препроцессора — #else
300           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
301           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]) / 2)
301           Фрагмент с неоднозначным синтаксисом — i++)
302           Записывает в r_.i32[2 * i] значение a_.i32[i + ~(~i | 1)]
303           Записывает в r_.i32[2 * i + 1] значение b_.i32[i + ~(~i | 1)]
307     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104777"></a>

## simde_mm512_mask_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpacklo_epi32(simde__m512i src,simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 317–323

```
318 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
319   Возвращает _mm512_mask_unpacklo_epi32(src, k, a, b)
320   Ветка препроцессора — #else
321     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_unpacklo_epi32(a, b))
```

<a id="sym-2104778"></a>

## simde_mm512_maskz_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpacklo_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 331–337

```
332 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
333   Возвращает _mm512_maskz_unpacklo_epi32(k, a, b)
334   Ветка препроцессора — #else
335     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_unpacklo_epi32(a, b))
```

<a id="sym-2104779"></a>

## simde_mm256_mask_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpacklo_epi32(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 345–351

```
346 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
347   Возвращает _mm256_mask_unpacklo_epi32(src, k, a, b)
348   Ветка препроцессора — #else
349     Возвращает simde_mm256_mask_mov_epi32(src, k, simde_mm256_unpacklo_epi32(a, b))
```

<a id="sym-2104780"></a>

## simde_mm256_maskz_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 359 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpacklo_epi32(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 359–365

```
360 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
361   Возвращает _mm256_maskz_unpacklo_epi32(k, a, b)
362   Ветка препроцессора — #else
363     Возвращает simde_mm256_maskz_mov_epi32(k, simde_mm256_unpacklo_epi32(a, b))
```

<a id="sym-2104781"></a>

## simde_mm_mask_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpacklo_epi32(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 373–379

```
374 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
375   Возвращает _mm_mask_unpacklo_epi32(src, k, a, b)
376   Ветка препроцессора — #else
377     Возвращает simde_mm_mask_mov_epi32(src, k, simde_mm_unpacklo_epi32(a, b))
```

<a id="sym-2104782"></a>

## simde_mm_maskz_unpacklo_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 387 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpacklo_epi32(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 387–393

```
388 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
389   Возвращает _mm_maskz_unpacklo_epi32(k, a, b)
390   Ветка препроцессора — #else
391     Возвращает simde_mm_maskz_mov_epi32(k, simde_mm_unpacklo_epi32(a, b))
```

<a id="sym-2104783"></a>

## simde_mm512_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 401 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_unpacklo_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 401–425

```
402 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
403   Возвращает _mm512_unpacklo_epi64(a, b)
404   Ветка препроцессора — #else
405     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
410     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
411       Записывает в r_.i64 значение SIMDE_SHUFFLE_VECTOR_(64, 64, a_.i64, b_.i64, 0, 8, 2, 10, 4, 12, 6, 14)
412       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
413         Записывает в r_.m256i[0] значение simde_mm256_unpacklo_epi64(a_.m256i[0], b_.m256i[0])
414         Записывает в r_.m256i[1] значение simde_mm256_unpacklo_epi64(a_.m256i[1], b_.m256i[1])
415         Ветка препроцессора — #else
416           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
417           Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]) / 2)
417           Фрагмент с неоднозначным синтаксисом — i++)
418           Записывает в r_.i64[2 * i] значение a_.i64[2 * i]
419           Записывает в r_.i64[2 * i + 1] значение b_.i64[2 * i]
423     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104784"></a>

## simde_mm512_mask_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 433 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_unpacklo_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 433–439

```
434 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
435   Возвращает _mm512_mask_unpacklo_epi64(src, k, a, b)
436   Ветка препроцессора — #else
437     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_unpacklo_epi64(a, b))
```

<a id="sym-2104785"></a>

## simde_mm512_maskz_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_unpacklo_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 447–453

```
448 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
449   Возвращает _mm512_maskz_unpacklo_epi64(k, a, b)
450   Ветка препроцессора — #else
451     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_unpacklo_epi64(a, b))
```

<a id="sym-2104786"></a>

## simde_mm256_mask_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 461 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_unpacklo_epi64(simde__m256i src,simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 461–467

```
462 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
463   Возвращает _mm256_mask_unpacklo_epi64(src, k, a, b)
464   Ветка препроцессора — #else
465     Возвращает simde_mm256_mask_mov_epi64(src, k, simde_mm256_unpacklo_epi64(a, b))
```

<a id="sym-2104787"></a>

## simde_mm256_maskz_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 475 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_unpacklo_epi64(simde__mmask8 k,simde__m256i a,simde__m256i b)
```

AST · строки 475–481

```
476 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
477   Возвращает _mm256_maskz_unpacklo_epi64(k, a, b)
478   Ветка препроцессора — #else
479     Возвращает simde_mm256_maskz_mov_epi64(k, simde_mm256_unpacklo_epi64(a, b))
```

<a id="sym-2104788"></a>

## simde_mm_mask_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 489 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_unpacklo_epi64(simde__m128i src,simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 489–495

```
490 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
491   Возвращает _mm_mask_unpacklo_epi64(src, k, a, b)
492   Ветка препроцессора — #else
493     Возвращает simde_mm_mask_mov_epi64(src, k, simde_mm_unpacklo_epi64(a, b))
```

<a id="sym-2104789"></a>

## simde_mm_maskz_unpacklo_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 503 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_unpacklo_epi64(simde__mmask8 k,simde__m128i a,simde__m128i b)
```

AST · строки 503–509

```
504 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
505   Возвращает _mm_maskz_unpacklo_epi64(k, a, b)
506   Ветка препроцессора — #else
507     Возвращает simde_mm_maskz_mov_epi64(k, simde_mm_unpacklo_epi64(a, b))
```

<a id="sym-2104790"></a>

## simde_mm512_unpacklo_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 517 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_unpacklo_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 517–543

```
518 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
519   Возвращает _mm512_unpacklo_ps(a, b)
520   Ветка препроцессора — #else
521     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
526     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
527       Записывает в r_.f32 значение SIMDE_SHUFFLE_VECTOR_(32, 64, a_.f32, b_.f32, 0, 16, 1, 17, 4, 20, 5, 21, 8, 24, 9, 25, 12, 28, 13, 29)
530       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
531         Записывает в r_.m256[0] значение simde_mm256_unpacklo_ps(a_.m256[0], b_.m256[0])
532         Записывает в r_.m256[1] значение simde_mm256_unpacklo_ps(a_.m256[1], b_.m256[1])
533         Ветка препроцессора — #else
534           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
535           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]) / 2)
535           Фрагмент с неоднозначным синтаксисом — i++)
536           Записывает в r_.f32[2 * i] значение a_.f32[i + ~(~i | 1)]
537           Записывает в r_.f32[2 * i + 1] значение b_.f32[i + ~(~i | 1)]
541     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104791"></a>

## simde_mm512_mask_unpacklo_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 551 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_unpacklo_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 551–557

```
552 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
553   Возвращает _mm512_mask_unpacklo_ps(src, k, a, b)
554   Ветка препроцессора — #else
555     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_unpacklo_ps(a, b))
```

<a id="sym-2104792"></a>

## simde_mm512_maskz_unpacklo_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 565 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_unpacklo_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 565–571

```
566 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
567   Возвращает _mm512_maskz_unpacklo_ps(k, a, b)
568   Ветка препроцессора — #else
569     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_unpacklo_ps(a, b))
```

<a id="sym-2104793"></a>

## simde_mm256_mask_unpacklo_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 579 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_mask_unpacklo_ps(simde__m256 src,simde__mmask8 k,simde__m256 a,simde__m256 b)
```

AST · строки 579–585

```
580 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
581   Возвращает _mm256_mask_unpacklo_ps(src, k, a, b)
582   Ветка препроцессора — #else
583     Возвращает simde_mm256_mask_mov_ps(src, k, simde_mm256_unpacklo_ps(a, b))
```

<a id="sym-2104794"></a>

## simde_mm256_maskz_unpacklo_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 593 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_maskz_unpacklo_ps(simde__mmask8 k,simde__m256 a,simde__m256 b)
```

AST · строки 593–599

```
594 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
595   Возвращает _mm256_maskz_unpacklo_ps(k, a, b)
596   Ветка препроцессора — #else
597     Возвращает simde_mm256_maskz_mov_ps(k, simde_mm256_unpacklo_ps(a, b))
```

<a id="sym-2104795"></a>

## simde_mm_mask_unpacklo_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 607 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_mask_unpacklo_ps(simde__m128 src,simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 607–613

```
608 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
609   Возвращает _mm_mask_unpacklo_ps(src, k, a, b)
610   Ветка препроцессора — #else
611     Возвращает simde_mm_mask_mov_ps(src, k, simde_mm_unpacklo_ps(a, b))
```

<a id="sym-2104796"></a>

## simde_mm_maskz_unpacklo_ps

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 621 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_maskz_unpacklo_ps(simde__mmask8 k,simde__m128 a,simde__m128 b)
```

AST · строки 621–627

```
622 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
623   Возвращает _mm_maskz_unpacklo_ps(k, a, b)
624   Ветка препроцессора — #else
625     Возвращает simde_mm_maskz_mov_ps(k, simde_mm_unpacklo_ps(a, b))
```

<a id="sym-2104797"></a>

## simde_mm512_unpacklo_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 635 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_unpacklo_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 635–659

```
636 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
637   Возвращает _mm512_unpacklo_pd(a, b)
638   Ветка препроцессора — #else
639     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
644     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
645       Записывает в r_.f64 значение SIMDE_SHUFFLE_VECTOR_(64, 64, a_.f64, b_.f64, 0, 8, 2, 10, 4, 12, 6, 14)
646       Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(256)
647         Записывает в r_.m256d[0] значение simde_mm256_unpacklo_pd(a_.m256d[0], b_.m256d[0])
648         Записывает в r_.m256d[1] значение simde_mm256_unpacklo_pd(a_.m256d[1], b_.m256d[1])
649         Ветка препроцессора — #else
650           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
651           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]) / 2)
651           Фрагмент с неоднозначным синтаксисом — i++)
652           Записывает в r_.f64[2 * i] значение a_.f64[2 * i]
653           Записывает в r_.f64[2 * i + 1] значение b_.f64[2 * i]
657     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104798"></a>

## simde_mm512_mask_unpacklo_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 667 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_unpacklo_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 667–673

```
668 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
669   Возвращает _mm512_mask_unpacklo_pd(src, k, a, b)
670   Ветка препроцессора — #else
671     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_unpacklo_pd(a, b))
```

<a id="sym-2104799"></a>

## simde_mm512_maskz_unpacklo_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 681 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_unpacklo_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 681–687

```
682 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
683   Возвращает _mm512_maskz_unpacklo_pd(k, a, b)
684   Ветка препроцессора — #else
685     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_unpacklo_pd(a, b))
```

<a id="sym-2104800"></a>

## simde_mm256_mask_unpacklo_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 695 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_mask_unpacklo_pd(simde__m256d src,simde__mmask8 k,simde__m256d a,simde__m256d b)
```

AST · строки 695–701

```
696 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
697   Возвращает _mm256_mask_unpacklo_pd(src, k, a, b)
698   Ветка препроцессора — #else
699     Возвращает simde_mm256_mask_mov_pd(src, k, simde_mm256_unpacklo_pd(a, b))
```

<a id="sym-2104801"></a>

## simde_mm256_maskz_unpacklo_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 709 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_maskz_unpacklo_pd(simde__mmask8 k,simde__m256d a,simde__m256d b)
```

AST · строки 709–715

```
710 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
711   Возвращает _mm256_maskz_unpacklo_pd(k, a, b)
712   Ветка препроцессора — #else
713     Возвращает simde_mm256_maskz_mov_pd(k, simde_mm256_unpacklo_pd(a, b))
```

<a id="sym-2104802"></a>

## simde_mm_mask_unpacklo_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 723 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_mask_unpacklo_pd(simde__m128d src,simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 723–729

```
724 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
725   Возвращает _mm_mask_unpacklo_pd(src, k, a, b)
726   Ветка препроцессора — #else
727     Возвращает simde_mm_mask_mov_pd(src, k, simde_mm_unpacklo_pd(a, b))
```

<a id="sym-2104803"></a>

## simde_mm_maskz_unpacklo_pd

Source/ThirdParty/simde/include/simde/x86/avx512/unpacklo.h, строка 737 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_maskz_unpacklo_pd(simde__mmask8 k,simde__m128d a,simde__m128d b)
```

AST · строки 737–743

```
738 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
739   Возвращает _mm_maskz_unpacklo_pd(k, a, b)
740   Ветка препроцессора — #else
741     Возвращает simde_mm_maskz_mov_pd(k, simde_mm_unpacklo_pd(a, b))
```

<a id="sym-2104804"></a>

## simde_mm512_xor_ps

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 42 · function

```
simde_mm512_xor_ps(simde__m512 a,simde__m512 b)
```

AST с фрагментами · строки 42–67

```
43 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
44   Возвращает _mm512_xor_ps(a, b)
45   Ветка препроцессора — #else
46     Объявляет — simde__m512_private r_, a_ = simde__m512_to_private(a), b_ = simde__m512_to_private(b);
52     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256) && !defined(HEDLEY_INTEL_VERSION)
53       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256) / sizeof(r_.m256[0])) ; i++)
54         Записывает в r_.m256[i] значение simde_mm256_xor_ps(a_.m256[i], b_.m256[i])
56       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
57         Записывает в r_.i32f значение a_.i32f ^ b_.i32f
58         Ветка препроцессора — #else
59           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
60           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
60           Фрагмент с неоднозначным синтаксисом — i++)
61           Записывает в r_.i32f[i] значение a_.i32f[i] ^ b_.i32f[i]
65     Возвращает simde__m512_from_private(r_)
```

<a id="sym-2104805"></a>

## simde_mm512_mask_xor_ps

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_mask_xor_ps(simde__m512 src,simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 75–81

```
76 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
77   Возвращает _mm512_mask_xor_ps(src, k, a, b)
78   Ветка препроцессора — #else
79     Возвращает simde_mm512_mask_mov_ps(src, k, simde_mm512_xor_ps(a, b))
```

<a id="sym-2104806"></a>

## simde_mm512_maskz_xor_ps

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512 simde_mm512_maskz_xor_ps(simde__mmask16 k,simde__m512 a,simde__m512 b)
```

AST · строки 89–95

```
90 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
91   Возвращает _mm512_maskz_xor_ps(k, a, b)
92   Ветка препроцессора — #else
93     Возвращает simde_mm512_maskz_mov_ps(k, simde_mm512_xor_ps(a, b))
```

<a id="sym-2104807"></a>

## simde_mm512_xor_pd

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_xor_pd(simde__m512d a,simde__m512d b)
```

AST с фрагментами · строки 103–126

```
104 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
105   Возвращает _mm512_xor_pd(a, b)
106   Ветка препроцессора — #else
107     Объявляет — simde__m512d_private r_, a_ = simde__m512d_to_private(a), b_ = simde__m512d_to_private(b);
112     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
113       Записывает в r_.m256d[0] значение simde_mm256_xor_pd(a_.m256d[0], b_.m256d[0])
114       Записывает в r_.m256d[1] значение simde_mm256_xor_pd(a_.m256d[1], b_.m256d[1])
115       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
116         Записывает в r_.i32f значение a_.i32f ^ b_.i32f
117         Ветка препроцессора — #else
118           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
119           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
119           Фрагмент с неоднозначным синтаксисом — i++)
120           Записывает в r_.i32f[i] значение a_.i32f[i] ^ b_.i32f[i]
124     Возвращает simde__m512d_from_private(r_)
```

<a id="sym-2104808"></a>

## simde_mm512_mask_xor_pd

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 134 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_mask_xor_pd(simde__m512d src,simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 134–140

```
135 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
136   Возвращает _mm512_mask_xor_pd(src, k, a, b)
137   Ветка препроцессора — #else
138     Возвращает simde_mm512_mask_mov_pd(src, k, simde_mm512_xor_pd(a, b))
```

<a id="sym-2104809"></a>

## simde_mm512_maskz_xor_pd

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 148 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_mm512_maskz_xor_pd(simde__mmask8 k,simde__m512d a,simde__m512d b)
```

AST · строки 148–154

```
149 Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE)
150   Возвращает _mm512_maskz_xor_pd(k, a, b)
151   Ветка препроцессора — #else
152     Возвращает simde_mm512_maskz_mov_pd(k, simde_mm512_xor_pd(a, b))
```

<a id="sym-2104810"></a>

## simde_mm512_xor_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_xor_epi32(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 162–186

```
163 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
164   Возвращает _mm512_xor_epi32(a, b)
165   Ветка препроцессора — #else
166     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
171     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
172       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
173         Записывает в r_.m256i[i] значение simde_mm256_xor_si256(a_.m256i[i], b_.m256i[i])
175       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
176         Записывает в r_.i32 значение a_.i32 ^ b_.i32
177         Ветка препроцессора — #else
178           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
179           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
179           Фрагмент с неоднозначным синтаксисом — i++)
180           Записывает в r_.i32[i] значение a_.i32[i] ^ b_.i32[i]
184     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104811"></a>

## simde_mm512_mask_xor_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 194 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_xor_epi32(simde__m512i src,simde__mmask16 k,simde__m512i v2,simde__m512i v3)
```

AST · строки 194–200

```
195 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
196   Возвращает _mm512_mask_xor_epi32(src, k, v2, v3)
197   Ветка препроцессора — #else
198     Возвращает simde_mm512_mask_mov_epi32(src, k, simde_mm512_xor_epi32(v2, v3))
```

<a id="sym-2104812"></a>

## simde_mm512_maskz_xor_epi32

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 208 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_xor_epi32(simde__mmask16 k,simde__m512i a,simde__m512i b)
```

AST · строки 208–214

```
209 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
210   Возвращает _mm512_maskz_xor_epi32(k, a, b)
211   Ветка препроцессора — #else
212     Возвращает simde_mm512_maskz_mov_epi32(k, simde_mm512_xor_epi32(a, b))
```

<a id="sym-2104813"></a>

## simde_mm512_xor_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_xor_epi64(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 222–246

```
223 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
224   Возвращает _mm512_xor_epi64(a, b)
225   Ветка препроцессора — #else
226     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
231     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
232       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
233         Записывает в r_.m256i[i] значение simde_mm256_xor_si256(a_.m256i[i], b_.m256i[i])
235       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_CLANG_BAD_VI64_OPS)
236         Записывает в r_.i32f значение a_.i32f ^ b_.i32f
237         Ветка препроцессора — #else
238           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
239           Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
239           Фрагмент с неоднозначным синтаксисом — i++)
240           Записывает в r_.i32f[i] значение a_.i32f[i] ^ b_.i32f[i]
244     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104814"></a>

## simde_mm512_mask_xor_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 254 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_xor_epi64(simde__m512i src,simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 254–260

```
255 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
256   Возвращает _mm512_mask_xor_epi64(src, k, a, b)
257   Ветка препроцессора — #else
258     Возвращает simde_mm512_mask_mov_epi64(src, k, simde_mm512_xor_epi64(a, b))
```

<a id="sym-2104815"></a>

## simde_mm512_maskz_xor_epi64

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 268 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_xor_epi64(simde__mmask8 k,simde__m512i a,simde__m512i b)
```

AST · строки 268–274

```
269 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
270   Возвращает _mm512_maskz_xor_epi64(k, a, b)
271   Ветка препроцессора — #else
272     Возвращает simde_mm512_maskz_mov_epi64(k, simde_mm512_xor_epi64(a, b))
```

<a id="sym-2104816"></a>

## simde_mm512_xor_si512

Source/ThirdParty/simde/include/simde/x86/avx512/xor.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_xor_si512(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 282–310

```
283 Ветка препроцессора — #if defined(SIMDE_X86_AVX512F_NATIVE)
284   Возвращает _mm512_xor_si512(a, b)
285   Ветка препроцессора — #else
286     Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
291     Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
292       Записывает в r_.m256i[0] значение simde_mm256_xor_si256(a_.m256i[0], b_.m256i[0])
293       Записывает в r_.m256i[1] значение simde_mm256_xor_si256(a_.m256i[1], b_.m256i[1])
294       Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
295         Записывает в r_.m128i[0] значение simde_mm_xor_si128(a_.m128i[0], b_.m128i[0])
296         Записывает в r_.m128i[1] значение simde_mm_xor_si128(a_.m128i[1], b_.m128i[1])
297         Записывает в r_.m128i[2] значение simde_mm_xor_si128(a_.m128i[2], b_.m128i[2])
298         Записывает в r_.m128i[3] значение simde_mm_xor_si128(a_.m128i[3], b_.m128i[3])
299         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
300           Записывает в r_.i32f значение a_.i32f ^ b_.i32f
301           Ветка препроцессора — #else
302             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
303             Операция — i < (sizeof(r_.i32f) / sizeof(r_.i32f[0]))
303             Фрагмент с неоднозначным синтаксисом — i++)
304             Записывает в r_.i32f[i] значение a_.i32f[i] ^ b_.i32f[i]
308     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104817"></a>

## simde_x_mm512_xorsign_ps

Source/ThirdParty/simde/include/simde/x86/avx512/xorsign.h, строка 59 · function

```
simde_x_mm512_xorsign_ps(simde__m512 dest,simde__m512 src)
```

AST · строки 59–61

```
60 Возвращает simde_mm512_xor_ps(simde_mm512_and_ps(simde_mm512_set1_ps(-0.0f), src), dest)
```

<a id="sym-2104818"></a>

## simde_x_mm512_xorsign_pd

Source/ThirdParty/simde/include/simde/x86/avx512/xorsign.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512d simde_x_mm512_xorsign_pd(simde__m512d dest,simde__m512d src)
```

AST · строки 65–67

```
66 Возвращает simde_mm512_xor_pd(simde_mm512_and_pd(simde_mm512_set1_pd(-0.0), src), dest)
```

<a id="sym-2104819"></a>

## simde_x_clmul_u64

Source/ThirdParty/simde/include/simde/x86/clmul.h, строка 49 · function

```
simde_x_clmul_u64(uint64_t x,uint64_t y)
```

AST · строки 49–74

```
50 Объявляет — uint64_t x0, x1, x2, x3;
51 Объявляет — uint64_t y0, y1, y2, y3;
52 Объявляет — uint64_t z0, z1, z2, z3;
54 Записывает в x0 значение x & UINT64_C(0x1111111111111111)
55 Записывает в x1 значение x & UINT64_C(0x2222222222222222)
56 Записывает в x2 значение x & UINT64_C(0x4444444444444444)
57 Записывает в x3 значение x & UINT64_C(0x8888888888888888)
58 Записывает в y0 значение y & UINT64_C(0x1111111111111111)
59 Записывает в y1 значение y & UINT64_C(0x2222222222222222)
60 Записывает в y2 значение y & UINT64_C(0x4444444444444444)
61 Записывает в y3 значение y & UINT64_C(0x8888888888888888)
63 Записывает в z0 значение (x0 * y0) ^ (x1 * y3) ^ (x2 * y2) ^ (x3 * y1)
64 Записывает в z1 значение (x0 * y1) ^ (x1 * y0) ^ (x2 * y3) ^ (x3 * y2)
65 Записывает в z2 значение (x0 * y2) ^ (x1 * y1) ^ (x2 * y0) ^ (x3 * y3)
66 Записывает в z3 значение (x0 * y3) ^ (x1 * y2) ^ (x2 * y1) ^ (x3 * y0)
68 Обновляет z0 операцией &= с UINT64_C(0x1111111111111111)
69 Обновляет z1 операцией &= с UINT64_C(0x2222222222222222)
70 Обновляет z2 операцией &= с UINT64_C(0x4444444444444444)
71 Обновляет z3 операцией &= с UINT64_C(0x8888888888888888)
73 Возвращает z0 | z1 | z2 | z3
```

<a id="sym-2104820"></a>

## simde_x_bitreverse_u64

Source/ThirdParty/simde/include/simde/x86/clmul.h, строка 77 · function

```
uint64_t simde_x_bitreverse_u64(uint64_t v)
```

AST с фрагментами · строки 77–112

```
78 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
79   Объявляет — uint8x8_t bytes = vreinterpret_u8_u64(vmov_n_u64(v));
80   Записывает в bytes значение vrbit_u8(bytes)
81   Записывает в bytes значение vrev64_u8(bytes)
82   Возвращает vget_lane_u64(vreinterpret_u64_u8(bytes), 0)
83   Ветка препроцессора — #elif defined(SIMDE_X86_GFNI_NATIVE)
87     Объявляет — __m128i vec = _mm_cvtsi64_si128(HEDLEY_STATIC_CAST(int64_t, v));
90     Записывает в vec значение _mm_gf2p8affine_epi64_epi8(vec, _mm_cvtsi64_si128(HEDLEY_STATIC_CAST(int64_t, UINT64_C(0x8040201008040201))), 0)
93     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
94       Записывает в vec значение _mm_shuffle_epi8(vec, _mm_set_epi8(0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7))
95       Ветка препроцессора — #else
96         Записывает в vec значение _mm_or_si128(_mm_slli_epi16(vec, 8), _mm_srli_epi16(vec, 8))
97         Записывает в vec значение _mm_shufflelo_epi16(vec, _MM_SHUFFLE(0, 1, 2, 3))
98         Записывает в vec значение _mm_shufflehi_epi16(vec, _MM_SHUFFLE(0, 1, 2, 3))
101     Возвращает HEDLEY_STATIC_CAST(uint64_t, _mm_cvtsi128_si64(vec))
102     Ветка препроцессора — #elif HEDLEY_HAS_BUILTIN(__builtin_bitreverse64)
103       Возвращает __builtin_bitreverse64(v)
104       Ветка препроцессора — #else
105         Записывает в v значение ((v >> 1) & UINT64_C(0x5555555555555555)) | ((v & UINT64_C(0x5555555555555555)) << 1)
106         Записывает в v значение ((v >> 2) & UINT64_C(0x3333333333333333)) | ((v & UINT64_C(0x3333333333333333)) << 2)
107         Записывает в v значение ((v >> 4) & UINT64_C(0x0F0F0F0F0F0F0F0F)) | ((v & UINT64_C(0x0F0F0F0F0F0F0F0F)) << 4)
108         Записывает в v значение ((v >> 8) & UINT64_C(0x00FF00FF00FF00FF)) | ((v & UINT64_C(0x00FF00FF00FF00FF)) << 8)
109         Записывает в v значение ((v >> 16) & UINT64_C(0x0000FFFF0000FFFF)) | ((v & UINT64_C(0x0000FFFF0000FFFF)) << 16)
110         Возвращает (v >> 32) | (v << 32)
```

<a id="sym-2104821"></a>

## simde_mm_clmulepi64_si128

Source/ThirdParty/simde/include/simde/x86/clmul.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_clmulepi64_si128(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags с фрагментами · строки 116–191

```
118 Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), r_;
123 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_GE(128)
124   Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
125     Выбор ветви — switch (imm8 & 0x11)
126       Ветка 0x00
127         Записывает в b_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, b_.u64, b_.u64, 0, 0)
128         Записывает в a_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.u64, a_.u64, 0, 0)
129         Выходит из ближайшего цикла или switch — break;
130       Ветка 0x01
131         Записывает в b_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, b_.u64, b_.u64, 0, 0)
132         Записывает в a_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.u64, a_.u64, 1, 1)
133         Выходит из ближайшего цикла или switch — break;
134       Ветка 0x10
135         Записывает в b_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, b_.u64, b_.u64, 1, 1)
136         Записывает в a_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.u64, a_.u64, 0, 0)
137         Выходит из ближайшего цикла или switch — break;
138       Ветка 0x11
139         Записывает в b_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, b_.u64, b_.u64, 1, 1)
140         Записывает в a_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.u64, a_.u64, 1, 1)
141         Выходит из ближайшего цикла или switch — break;
143     Ветка препроцессора — #else
145       Объявляет — const uint64_t A = a_.u64[(imm8 ) & 1];
146       Объявляет — const uint64_t B = b_.u64[(imm8 >> 4) & 1];
148       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
149       Операция — i < (sizeof(a_.u64) / sizeof(a_.u64[0]))
149       Фрагмент с неоднозначным синтаксисом — i++)
150       Записывает в a_.u64[i] значение A
151       Записывает в b_.u64[i] значение B
156   Объявляет — simde__m128i_private reversed_;
158   Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
159     Записывает в reversed_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.u64, b_.u64, 1, 3)
160     Ветка препроцессора — #else
161       Записывает в reversed_.u64[0] значение a_.u64[1]
162       Записывает в reversed_.u64[1] значение b_.u64[1]
165   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
166   Операция — i < (sizeof(reversed_.u64) / sizeof(reversed_.u64[0]))
166   Фрагмент с неоднозначным синтаксисом — i++)
167   Записывает в reversed_.u64[i] значение simde_x_bitreverse_u64(reversed_.u64[i])
171   Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
172     Записывает в a_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.u64, reversed_.u64, 0, 2)
173     Записывает в b_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 16, b_.u64, reversed_.u64, 1, 3)
174     Ветка препроцессора — #else
175       Записывает в a_.u64[1] значение reversed_.u64[0]
176       Записывает в b_.u64[1] значение reversed_.u64[1]
179   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
180   Операция — i < (sizeof(reversed_.u64) / sizeof(reversed_.u64[0]))
180   Фрагмент с неоднозначным синтаксисом — i++)
181   Записывает в r_.u64[i] значение simde_x_clmul_u64(a_.u64[i], b_.u64[i])
184   Записывает в r_.u64[1] значение simde_x_bitreverse_u64(r_.u64[1]) >> 1
185   Ветка препроцессора — #else
186     Записывает в r_.u64[0] значение simde_x_clmul_u64( a_.u64[imm8 & 1], b_.u64[(imm8 >> 4) & 1])
187     Записывает в r_.u64[1] значение simde_x_bitreverse_u64(simde_x_clmul_u64(simde_x_bitreverse_u64(a_.u64[imm8 & 1]), simde_x_bitreverse_u64(b_.u64[(imm8 >> 4) & 1]))) >> 1
190 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104822"></a>

## simde_mm256_clmulepi64_epi128

Source/ThirdParty/simde/include/simde/x86/clmul.h, строка 220 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_clmulepi64_epi128(simde__m256i a,simde__m256i b,const int imm8)
```

Границы Ctags с фрагментами · строки 220–300

```
222 Объявляет — simde__m256i_private a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b), r_;
227 Ветка препроцессора — #if defined(SIMDE_X86_PCLMUL_NATIVE)
228   Объявляет — SIMDE_LCC_DISABLE_DEPRECATED_WARNINGS switch (imm8 & 0x11)
230   Ветка 0x00
231     Записывает в r_.m128i[0] значение _mm_clmulepi64_si128(a_.m128i[0], b_.m128i[0], 0x00)
232     Записывает в r_.m128i[1] значение _mm_clmulepi64_si128(a_.m128i[1], b_.m128i[1], 0x00)
233     Выходит из ближайшего цикла или switch — break;
234   Ветка 0x01
235     Записывает в r_.m128i[0] значение _mm_clmulepi64_si128(a_.m128i[0], b_.m128i[0], 0x01)
236     Записывает в r_.m128i[1] значение _mm_clmulepi64_si128(a_.m128i[1], b_.m128i[1], 0x01)
237     Выходит из ближайшего цикла или switch — break;
238   Ветка 0x10
239     Записывает в r_.m128i[0] значение _mm_clmulepi64_si128(a_.m128i[0], b_.m128i[0], 0x10)
240     Записывает в r_.m128i[1] значение _mm_clmulepi64_si128(a_.m128i[1], b_.m128i[1], 0x10)
241     Выходит из ближайшего цикла или switch — break;
242   Ветка 0x11
243     Записывает в r_.m128i[0] значение _mm_clmulepi64_si128(a_.m128i[0], b_.m128i[0], 0x11)
244     Записывает в r_.m128i[1] значение _mm_clmulepi64_si128(a_.m128i[1], b_.m128i[1], 0x11)
245     Выходит из ближайшего цикла или switch — break;
247   Операция — SIMDE_LCC_REVERT_DEPRECATED_WARNINGS
248   Ветка препроцессора — #else
249     Объявляет — simde__m128i_private a_lo_, b_lo_, r_lo_, a_hi_, b_hi_, r_hi_;
251     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && !defined(HEDLEY_IBM_VERSION)
252       Выбор ветви — switch (imm8 & 0x01)
253         Ветка 0x00
254           Записывает в a_lo_.u64 значение __builtin_shufflevector(a_.u64, a_.u64, 0, 2)
255           Выходит из ближайшего цикла или switch — break;
256         Ветка 0x01
257           Записывает в a_lo_.u64 значение __builtin_shufflevector(a_.u64, a_.u64, 1, 3)
258           Выходит из ближайшего цикла или switch — break;
260       Выбор ветви — switch (imm8 & 0x10)
261         Ветка 0x00
262           Записывает в b_lo_.u64 значение __builtin_shufflevector(b_.u64, b_.u64, 0, 2)
263           Выходит из ближайшего цикла или switch — break;
264         Ветка 0x10
265           Записывает в b_lo_.u64 значение __builtin_shufflevector(b_.u64, b_.u64, 1, 3)
266           Выходит из ближайшего цикла или switch — break;
268       Ветка препроцессора — #else
269         Записывает в a_lo_.u64[0] значение a_.u64[((imm8 >> 0) & 1) + 0]
270         Записывает в a_lo_.u64[1] значение a_.u64[((imm8 >> 0) & 1) + 2]
271         Записывает в b_lo_.u64[0] значение b_.u64[((imm8 >> 4) & 1) + 0]
272         Записывает в b_lo_.u64[1] значение b_.u64[((imm8 >> 4) & 1) + 2]
275     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
276     Операция — i < (sizeof(r_hi_.u64) / sizeof(r_hi_.u64[0]))
276     Фрагмент с неоднозначным синтаксисом — i++)
277     Записывает в a_hi_.u64[i] значение simde_x_bitreverse_u64(a_lo_.u64[i])
278     Записывает в b_hi_.u64[i] значение simde_x_bitreverse_u64(b_lo_.u64[i])
280     Записывает в r_lo_.u64[i] значение simde_x_clmul_u64(a_lo_.u64[i], b_lo_.u64[i])
281     Записывает в r_hi_.u64[i] значение simde_x_clmul_u64(a_hi_.u64[i], b_hi_.u64[i])
283     Записывает в r_hi_.u64[i] значение simde_x_bitreverse_u64(r_hi_.u64[i]) >> 1
286     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && !defined(HEDLEY_IBM_VERSION)
287       Записывает в r_.u64 значение __builtin_shufflevector(r_lo_.u64, r_hi_.u64, 0, 2, 1, 3)
288       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
289         Записывает в r_ значение simde__m256i_to_private(simde_mm256_set_m128i(simde__m128i_from_private(r_hi_), simde__m128i_from_private(r_lo_)))
290         Записывает в r_.u64 значение SIMDE_SHUFFLE_VECTOR_(64, 32, r_.u64, r_.u64, 0, 2, 1, 3)
291         Ветка препроцессора — #else
292           Записывает в r_.u64[0] значение r_lo_.u64[0]
293           Записывает в r_.u64[1] значение r_hi_.u64[0]
294           Записывает в r_.u64[2] значение r_lo_.u64[1]
295           Записывает в r_.u64[3] значение r_hi_.u64[1]
299 Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104823"></a>

## simde_mm512_clmulepi64_epi128

Source/ThirdParty/simde/include/simde/x86/clmul.h, строка 311 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_clmulepi64_epi128(simde__m512i a,simde__m512i b,const int imm8)
```

Границы Ctags с фрагментами · строки 311–397

```
313 Объявляет — simde__m512i_private a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b), r_;
318 Ветка препроцессора — #if defined(HEDLEY_MSVC_VERSION)
319   Записывает в r_ значение simde__m512i_to_private(simde_mm512_setzero_si512())
321 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(256)
322   Выбор ветви — switch (imm8 & 0x11)
323     Ветка 0x00
324       Записывает в r_.m256i[0] значение simde_mm256_clmulepi64_epi128(a_.m256i[0], b_.m256i[0], 0x00)
325       Записывает в r_.m256i[1] значение simde_mm256_clmulepi64_epi128(a_.m256i[1], b_.m256i[1], 0x00)
326       Выходит из ближайшего цикла или switch — break;
327     Ветка 0x01
328       Записывает в r_.m256i[0] значение simde_mm256_clmulepi64_epi128(a_.m256i[0], b_.m256i[0], 0x01)
329       Записывает в r_.m256i[1] значение simde_mm256_clmulepi64_epi128(a_.m256i[1], b_.m256i[1], 0x01)
330       Выходит из ближайшего цикла или switch — break;
331     Ветка 0x10
332       Записывает в r_.m256i[0] значение simde_mm256_clmulepi64_epi128(a_.m256i[0], b_.m256i[0], 0x10)
333       Записывает в r_.m256i[1] значение simde_mm256_clmulepi64_epi128(a_.m256i[1], b_.m256i[1], 0x10)
334       Выходит из ближайшего цикла или switch — break;
335     Ветка 0x11
336       Записывает в r_.m256i[0] значение simde_mm256_clmulepi64_epi128(a_.m256i[0], b_.m256i[0], 0x11)
337       Записывает в r_.m256i[1] значение simde_mm256_clmulepi64_epi128(a_.m256i[1], b_.m256i[1], 0x11)
338       Выходит из ближайшего цикла или switch — break;
340   Ветка препроцессора — #else
341     Объявляет — simde__m256i_private a_lo_, b_lo_, r_lo_, a_hi_, b_hi_, r_hi_;
343     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && !defined(HEDLEY_IBM_VERSION)
344       Выбор ветви — switch (imm8 & 0x01)
345         Ветка 0x00
346           Записывает в a_lo_.u64 значение __builtin_shufflevector(a_.u64, a_.u64, 0, 2, 4, 6)
347           Выходит из ближайшего цикла или switch — break;
348         Ветка 0x01
349           Записывает в a_lo_.u64 значение __builtin_shufflevector(a_.u64, a_.u64, 1, 3, 5, 7)
350           Выходит из ближайшего цикла или switch — break;
352       Выбор ветви — switch (imm8 & 0x10)
353         Ветка 0x00
354           Записывает в b_lo_.u64 значение __builtin_shufflevector(b_.u64, b_.u64, 0, 2, 4, 6)
355           Выходит из ближайшего цикла или switch — break;
356         Ветка 0x10
357           Записывает в b_lo_.u64 значение __builtin_shufflevector(b_.u64, b_.u64, 1, 3, 5, 7)
358           Выходит из ближайшего цикла или switch — break;
360       Ветка препроцессора — #else
361         Записывает в a_lo_.u64[0] значение a_.u64[((imm8 >> 0) & 1) + 0]
362         Записывает в a_lo_.u64[1] значение a_.u64[((imm8 >> 0) & 1) + 2]
363         Записывает в a_lo_.u64[2] значение a_.u64[((imm8 >> 0) & 1) + 4]
364         Записывает в a_lo_.u64[3] значение a_.u64[((imm8 >> 0) & 1) + 6]
365         Записывает в b_lo_.u64[0] значение b_.u64[((imm8 >> 4) & 1) + 0]
366         Записывает в b_lo_.u64[1] значение b_.u64[((imm8 >> 4) & 1) + 2]
367         Записывает в b_lo_.u64[2] значение b_.u64[((imm8 >> 4) & 1) + 4]
368         Записывает в b_lo_.u64[3] значение b_.u64[((imm8 >> 4) & 1) + 6]
371     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
372     Операция — i < (sizeof(r_hi_.u64) / sizeof(r_hi_.u64[0]))
372     Фрагмент с неоднозначным синтаксисом — i++)
373     Записывает в a_hi_.u64[i] значение simde_x_bitreverse_u64(a_lo_.u64[i])
374     Записывает в b_hi_.u64[i] значение simde_x_bitreverse_u64(b_lo_.u64[i])
376     Записывает в r_lo_.u64[i] значение simde_x_clmul_u64(a_lo_.u64[i], b_lo_.u64[i])
377     Записывает в r_hi_.u64[i] значение simde_x_clmul_u64(a_hi_.u64[i], b_hi_.u64[i])
379     Записывает в r_hi_.u64[i] значение simde_x_bitreverse_u64(r_hi_.u64[i]) >> 1
382     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector) && !defined(HEDLEY_IBM_VERSION)
383       Записывает в r_.u64 значение __builtin_shufflevector(r_lo_.u64, r_hi_.u64, 0, 4, 1, 5, 2, 6, 3, 7)
384       Ветка препроцессора — #else
385         Записывает в r_.u64[0] значение r_lo_.u64[0]
386         Записывает в r_.u64[1] значение r_hi_.u64[0]
387         Записывает в r_.u64[2] значение r_lo_.u64[1]
388         Записывает в r_.u64[3] значение r_hi_.u64[1]
389         Записывает в r_.u64[4] значение r_lo_.u64[2]
390         Записывает в r_.u64[5] значение r_hi_.u64[2]
391         Записывает в r_.u64[6] значение r_lo_.u64[3]
392         Записывает в r_.u64[7] значение r_hi_.u64[3]
396 Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104824"></a>

## simde_mm_cvtps_ph

Source/ThirdParty/simde/include/simde/x86/f16c.h, строка 46 · function

```
simde_mm_cvtps_ph(simde__m128 a,const int imm8)
```

AST с фрагментами · строки 46–67

```
47 Объявляет — simde__m128_private a_ = simde__m128_to_private(a);
48 Объявляет — simde__m128i_private r_ = simde__m128i_to_private(simde_mm_setzero_si128());
50 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
50 Операция — ;
52 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(__ARM_FEATURE_FP16_VECTOR_ARITHMETIC)
53   Записывает в r_.neon_f16 значение vcombine_f16(vcvt_f16_f32(a_.neon_f32), vdup_n_f16(SIMDE_FLOAT16_C(0.0)))
54   Ветка препроцессора — #elif defined(SIMDE_FLOAT16_VECTOR)
55     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56     Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
56     Фрагмент с неоднозначным синтаксисом — i++)
57     Записывает в r_.f16[i] значение simde_float16_from_float32(a_.f32[i])
59     Ветка препроцессора — #else
60       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
61       Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
61       Фрагмент с неоднозначным синтаксисом — i++)
62       Записывает в r_.u16[i] значение simde_float16_as_uint16(simde_float16_from_float32(a_.f32[i]))
66 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104825"></a>

## simde_mm_cvtph_ps

Source/ThirdParty/simde/include/simde/x86/f16c.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_cvtph_ps(simde__m128i a)
```

AST с фрагментами · строки 77–100

```
78 Ветка препроцессора — #if defined(SIMDE_X86_F16C_NATIVE)
79   Возвращает _mm_cvtph_ps(a)
80   Ветка препроцессора — #else
81     Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
82     Объявляет — simde__m128_private r_;
84     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(__ARM_FEATURE_FP16_VECTOR_ARITHMETIC)
85       Записывает в r_.neon_f32 значение vcvt_f32_f16(vget_low_f16(a_.neon_f16))
86       Ветка препроцессора — #elif defined(SIMDE_FLOAT16_VECTOR)
87         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
88         Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
88         Фрагмент с неоднозначным синтаксисом — i++)
89         Записывает в r_.f32[i] значение simde_float16_to_float32(a_.f16[i])
91         Ветка препроцессора — #else
92           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
93           Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
93           Фрагмент с неоднозначным синтаксисом — i++)
94           Записывает в r_.f32[i] значение simde_float16_to_float32(simde_uint16_as_float16(a_.u16[i]))
98     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104826"></a>

## simde_mm256_cvtps_ph

Source/ThirdParty/simde/include/simde/x86/f16c.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm256_cvtps_ph(simde__m256 a,const int imm8)
```

AST с фрагментами · строки 107–127

```
108 Объявляет — simde__m256_private a_ = simde__m256_to_private(a);
109 Объявляет — simde__m128i_private r_;
111 Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, imm8)
111 Операция — ;
113 Ветка препроцессора — #if defined(SIMDE_FLOAT16_VECTOR)
114   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
115   Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
115   Фрагмент с неоднозначным синтаксисом — i++)
116   Записывает в r_.f16[i] значение simde_float16_from_float32(a_.f32[i])
118   Ветка препроцессора — #else
119     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
120     Операция — i < (sizeof(a_.f32) / sizeof(a_.f32[0]))
120     Фрагмент с неоднозначным синтаксисом — i++)
121     Записывает в r_.u16[i] значение simde_float16_as_uint16(simde_float16_from_float32(a_.f32[i]))
126 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104827"></a>

## simde_mm256_cvtph_ps

Source/ThirdParty/simde/include/simde/x86/f16c.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_cvtph_ps(simde__m128i a)
```

AST с фрагментами · строки 137–163

```
138 Ветка препроцессора — #if defined(SIMDE_X86_F16C_NATIVE) && defined(SIMDE_X86_AVX_NATIVE)
139   Возвращает _mm256_cvtph_ps(a)
140   Ветка препроцессора — #elif defined(SIMDE_X86_F16C_NATIVE)
141     Возвращает _mm256_setr_m128( _mm_cvtph_ps(a), _mm_cvtph_ps(_mm_castps_si128(_mm_permute_ps(_mm_castsi128_ps(a), 0xee))) )
145     Ветка препроцессора — #else
146       Объявляет — simde__m128i_private a_ = simde__m128i_to_private(a);
147       Объявляет — simde__m256_private r_;
149       Ветка препроцессора — #if defined(SIMDE_FLOAT16_VECTOR)
150         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
151         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
151         Фрагмент с неоднозначным синтаксисом — i++)
152         Записывает в r_.f32[i] значение simde_float16_to_float32(a_.f16[i])
154         Ветка препроцессора — #else
155           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
156           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
156           Фрагмент с неоднозначным синтаксисом — i++)
157           Записывает в r_.f32[i] значение simde_float16_to_float32(simde_uint16_as_float16(a_.u16[i]))
161       Возвращает simde__m256_from_private(r_)
```

<a id="sym-2104828"></a>

## simde_mm_fmadd_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 42 · function

```
simde_mm_fmadd_pd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST с фрагментами · строки 42–70

```
43 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
44   Возвращает _mm_fmadd_pd(a, b, c)
45   Ветка препроцессора — #else
46     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), c_ = simde__m128d_to_private(c), r_;
52     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
53       Записывает в r_.altivec_f64 значение vec_madd(a_.altivec_f64, b_.altivec_f64, c_.altivec_f64)
54       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
55         Записывает в r_.neon_f64 значение vfmaq_f64(c_.neon_f64, b_.neon_f64, a_.neon_f64)
56         Ветка препроцессора — #elif defined(simde_math_fma) && (defined(__FP_FAST_FMA) || defined(FP_FAST_FMA))
57           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
58           Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
58           Фрагмент с неоднозначным синтаксисом — i++)
59           Записывает в r_.f64[i] значение simde_math_fma(a_.f64[i], b_.f64[i], c_.f64[i])
61           Ветка препроцессора — #else
62             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
63             Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
63             Фрагмент с неоднозначным синтаксисом — i++)
64             Записывает в r_.f64[i] значение (a_.f64[i] * b_.f64[i]) + c_.f64[i]
68     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104829"></a>

## simde_mm256_fmadd_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_fmadd_pd(simde__m256d a,simde__m256d b,simde__m256d c)
```

AST · строки 78–84

```
79 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
80   Возвращает _mm256_fmadd_pd(a, b, c)
81   Ветка препроцессора — #else
82     Возвращает simde_mm256_add_pd(simde_mm256_mul_pd(a, b), c)
```

<a id="sym-2104830"></a>

## simde_mm_fmadd_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fmadd_ps(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST с фрагментами · строки 92–122

```
93 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
94   Возвращает _mm_fmadd_ps(a, b, c)
95   Ветка препроцессора — #else
96     Объявляет — simde__m128_private a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), c_ = simde__m128_to_private(c), r_;
102     Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
103       Записывает в r_.altivec_f32 значение vec_madd(a_.altivec_f32, b_.altivec_f32, c_.altivec_f32)
104       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(__ARM_FEATURE_FMA)
105         Записывает в r_.neon_f32 значение vfmaq_f32(c_.neon_f32, b_.neon_f32, a_.neon_f32)
106         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
107           Записывает в r_.neon_f32 значение vmlaq_f32(c_.neon_f32, b_.neon_f32, a_.neon_f32)
108           Ветка препроцессора — #elif defined(simde_math_fmaf) && (defined(__FP_FAST_FMAF) || defined(FP_FAST_FMAF))
109             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
110             Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
110             Фрагмент с неоднозначным синтаксисом — i++)
111             Записывает в r_.f32[i] значение simde_math_fmaf(a_.f32[i], b_.f32[i], c_.f32[i])
113             Ветка препроцессора — #else
114               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
115               Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
115               Фрагмент с неоднозначным синтаксисом — i++)
116               Записывает в r_.f32[i] значение (a_.f32[i] * b_.f32[i]) + c_.f32[i]
120     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104831"></a>

## simde_mm256_fmadd_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_fmadd_ps(simde__m256 a,simde__m256 b,simde__m256 c)
```

AST · строки 130–148

```
131 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
132   Возвращает _mm256_fmadd_ps(a, b, c)
133   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_LE(128)
134     Объявляет — simde__m256_private a_ = simde__m256_to_private(a), b_ = simde__m256_to_private(b), c_ = simde__m256_to_private(c), r_;
140     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128) / sizeof(r_.m128[0])) ; i++)
141       Записывает в r_.m128[i] значение simde_mm_fmadd_ps(a_.m128[i], b_.m128[i], c_.m128[i])
144     Возвращает simde__m256_from_private(r_)
145     Ветка препроцессора — #else
146       Возвращает simde_mm256_add_ps(simde_mm256_mul_ps(a, b), c)
```

<a id="sym-2104832"></a>

## simde_mm_fmadd_sd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 156 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fmadd_sd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST · строки 156–162

```
157 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
158   Возвращает _mm_fmadd_sd(a, b, c)
159   Ветка препроцессора — #else
160     Возвращает simde_mm_add_sd(simde_mm_mul_sd(a, b), c)
```

<a id="sym-2104833"></a>

## simde_mm_fmadd_ss

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 170 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fmadd_ss(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST · строки 170–176

```
171 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
172   Возвращает _mm_fmadd_ss(a, b, c)
173   Ветка препроцессора — #else
174     Возвращает simde_mm_add_ss(simde_mm_mul_ss(a, b), c)
```

<a id="sym-2104834"></a>

## simde_mm_fmaddsub_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fmaddsub_pd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST · строки 184–190

```
185 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
186   Возвращает _mm_fmaddsub_pd(a, b, c)
187   Ветка препроцессора — #else
188     Возвращает simde_mm_addsub_pd(simde_mm_mul_pd(a, b), c)
```

<a id="sym-2104835"></a>

## simde_mm256_fmaddsub_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_fmaddsub_pd(simde__m256d a,simde__m256d b,simde__m256d c)
```

AST · строки 198–204

```
199 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
200   Возвращает _mm256_fmaddsub_pd(a, b, c)
201   Ветка препроцессора — #else
202     Возвращает simde_mm256_addsub_pd(simde_mm256_mul_pd(a, b), c)
```

<a id="sym-2104836"></a>

## simde_mm_fmaddsub_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fmaddsub_ps(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST · строки 212–218

```
213 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
214   Возвращает _mm_fmaddsub_ps(a, b, c)
215   Ветка препроцессора — #else
216     Возвращает simde_mm_addsub_ps(simde_mm_mul_ps(a, b), c)
```

<a id="sym-2104837"></a>

## simde_mm256_fmaddsub_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 226 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_fmaddsub_ps(simde__m256 a,simde__m256 b,simde__m256 c)
```

AST · строки 226–232

```
227 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
228   Возвращает _mm256_fmaddsub_ps(a, b, c)
229   Ветка препроцессора — #else
230     Возвращает simde_mm256_addsub_ps(simde_mm256_mul_ps(a, b), c)
```

<a id="sym-2104838"></a>

## simde_mm_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 240 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fmsub_pd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST · строки 240–246

```
241 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
242   Возвращает _mm_fmsub_pd(a, b, c)
243   Ветка препроцессора — #else
244     Возвращает simde_mm_sub_pd(simde_mm_mul_pd(a, b), c)
```

<a id="sym-2104839"></a>

## simde_mm256_fmsub_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 254 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_fmsub_pd(simde__m256d a,simde__m256d b,simde__m256d c)
```

AST · строки 254–260

```
255 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
256   Возвращает _mm256_fmsub_pd(a, b, c)
257   Ветка препроцессора — #else
258     Возвращает simde_mm256_sub_pd(simde_mm256_mul_pd(a, b), c)
```

<a id="sym-2104840"></a>

## simde_mm_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 268 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fmsub_ps(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST · строки 268–274

```
269 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
270   Возвращает _mm_fmsub_ps(a, b, c)
271   Ветка препроцессора — #else
272     Возвращает simde_mm_sub_ps(simde_mm_mul_ps(a, b), c)
```

<a id="sym-2104841"></a>

## simde_mm256_fmsub_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_fmsub_ps(simde__m256 a,simde__m256 b,simde__m256 c)
```

AST · строки 282–288

```
283 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
284   Возвращает _mm256_fmsub_ps(a, b, c)
285   Ветка препроцессора — #else
286     Возвращает simde_mm256_sub_ps(simde_mm256_mul_ps(a, b), c)
```

<a id="sym-2104842"></a>

## simde_mm_fmsub_sd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fmsub_sd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST · строки 296–302

```
297 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
298   Возвращает _mm_fmsub_sd(a, b, c)
299   Ветка препроцессора — #else
300     Возвращает simde_mm_sub_sd(simde_mm_mul_sd(a, b), c)
```

<a id="sym-2104843"></a>

## simde_mm_fmsub_ss

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fmsub_ss(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST · строки 310–316

```
311 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
312   Возвращает _mm_fmsub_ss(a, b, c)
313   Ветка препроцессора — #else
314     Возвращает simde_mm_sub_ss(simde_mm_mul_ss(a, b), c)
```

<a id="sym-2104844"></a>

## simde_mm_fmsubadd_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 324 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fmsubadd_pd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST с фрагментами · строки 324–342

```
325 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
326   Возвращает _mm_fmsubadd_pd(a, b, c)
327   Ветка препроцессора — #else
328     Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), c_ = simde__m128d_to_private(c);
334     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
335     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
335     Фрагмент с неоднозначным синтаксисом — i += 2)
336     Записывает в r_.f64[ i ] значение (a_.f64[ i ] * b_.f64[ i ]) + c_.f64[ i ]
337     Записывает в r_.f64[i + 1] значение (a_.f64[i + 1] * b_.f64[i + 1]) - c_.f64[i + 1]
340     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104845"></a>

## simde_mm256_fmsubadd_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 350 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_fmsubadd_pd(simde__m256d a,simde__m256d b,simde__m256d c)
```

AST с фрагментами · строки 350–368

```
351 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
352   Возвращает _mm256_fmsubadd_pd(a, b, c)
353   Ветка препроцессора — #else
354     Объявляет — simde__m256d_private r_, a_ = simde__m256d_to_private(a), b_ = simde__m256d_to_private(b), c_ = simde__m256d_to_private(c);
360     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
361     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
361     Фрагмент с неоднозначным синтаксисом — i += 2)
362     Записывает в r_.f64[ i ] значение (a_.f64[ i ] * b_.f64[ i ]) + c_.f64[ i ]
363     Записывает в r_.f64[i + 1] значение (a_.f64[i + 1] * b_.f64[i + 1]) - c_.f64[i + 1]
366     Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2104846"></a>

## simde_mm_fmsubadd_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 376 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fmsubadd_ps(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST с фрагментами · строки 376–394

```
377 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
378   Возвращает _mm_fmsubadd_ps(a, b, c)
379   Ветка препроцессора — #else
380     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), c_ = simde__m128_to_private(c);
386     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
387     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
387     Фрагмент с неоднозначным синтаксисом — i += 2)
388     Записывает в r_.f32[ i ] значение (a_.f32[ i ] * b_.f32[ i ]) + c_.f32[ i ]
389     Записывает в r_.f32[i + 1] значение (a_.f32[i + 1] * b_.f32[i + 1]) - c_.f32[i + 1]
392     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104847"></a>

## simde_mm256_fmsubadd_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 402 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_fmsubadd_ps(simde__m256 a,simde__m256 b,simde__m256 c)
```

AST с фрагментами · строки 402–420

```
403 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
404   Возвращает _mm256_fmsubadd_ps(a, b, c)
405   Ветка препроцессора — #else
406     Объявляет — simde__m256_private r_, a_ = simde__m256_to_private(a), b_ = simde__m256_to_private(b), c_ = simde__m256_to_private(c);
412     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
413     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
413     Фрагмент с неоднозначным синтаксисом — i += 2)
414     Записывает в r_.f32[ i ] значение (a_.f32[ i ] * b_.f32[ i ]) + c_.f32[ i ]
415     Записывает в r_.f32[i + 1] значение (a_.f32[i + 1] * b_.f32[i + 1]) - c_.f32[i + 1]
418     Возвращает simde__m256_from_private(r_)
```

<a id="sym-2104848"></a>

## simde_mm_fnmadd_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 428 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fnmadd_pd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST с фрагментами · строки 428–449

```
429 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
430   Возвращает _mm_fnmadd_pd(a, b, c)
431   Ветка препроцессора — #else
432     Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), c_ = simde__m128d_to_private(c);
438     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
439       Записывает в r_.neon_f64 значение vfmsq_f64(c_.neon_f64, a_.neon_f64, b_.neon_f64)
440       Ветка препроцессора — #else
441         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
442         Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
442         Фрагмент с неоднозначным синтаксисом — i++)
443         Записывает в r_.f64[i] значение -(a_.f64[i] * b_.f64[i]) + c_.f64[i]
447     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104849"></a>

## simde_mm256_fnmadd_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 457 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_fnmadd_pd(simde__m256d a,simde__m256d b,simde__m256d c)
```

AST с фрагментами · строки 457–474

```
458 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
459   Возвращает _mm256_fnmadd_pd(a, b, c)
460   Ветка препроцессора — #else
461     Объявляет — simde__m256d_private r_, a_ = simde__m256d_to_private(a), b_ = simde__m256d_to_private(b), c_ = simde__m256d_to_private(c);
467     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
468     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
468     Фрагмент с неоднозначным синтаксисом — i++)
469     Записывает в r_.f64[i] значение -(a_.f64[i] * b_.f64[i]) + c_.f64[i]
472     Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2104850"></a>

## simde_mm_fnmadd_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 482 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fnmadd_ps(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST с фрагментами · строки 482–505

```
483 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
484   Возвращает _mm_fnmadd_ps(a, b, c)
485   Ветка препроцессора — #else
486     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), c_ = simde__m128_to_private(c);
492     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(__ARM_FEATURE_FMA)
493       Записывает в r_.neon_f32 значение vfmsq_f32(c_.neon_f32, a_.neon_f32, b_.neon_f32)
494       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
495         Записывает в r_.neon_f32 значение vmlsq_f32(c_.neon_f32, a_.neon_f32, b_.neon_f32)
496         Ветка препроцессора — #else
497           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
498           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
498           Фрагмент с неоднозначным синтаксисом — i++)
499           Записывает в r_.f32[i] значение -(a_.f32[i] * b_.f32[i]) + c_.f32[i]
503     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104851"></a>

## simde_mm256_fnmadd_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 513 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_fnmadd_ps(simde__m256 a,simde__m256 b,simde__m256 c)
```

AST с фрагментами · строки 513–530

```
514 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
515   Возвращает _mm256_fnmadd_ps(a, b, c)
516   Ветка препроцессора — #else
517     Объявляет — simde__m256_private r_, a_ = simde__m256_to_private(a), b_ = simde__m256_to_private(b), c_ = simde__m256_to_private(c);
523     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
524     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
524     Фрагмент с неоднозначным синтаксисом — i++)
525     Записывает в r_.f32[i] значение -(a_.f32[i] * b_.f32[i]) + c_.f32[i]
528     Возвращает simde__m256_from_private(r_)
```

<a id="sym-2104852"></a>

## simde_mm_fnmadd_sd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 538 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fnmadd_sd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST · строки 538–553

```
539 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
540   Возвращает _mm_fnmadd_sd(a, b, c)
541   Ветка препроцессора — #else
542     Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), c_ = simde__m128d_to_private(c);
548     Записывает в r_ значение a_
549     Записывает в r_.f64[0] значение -(a_.f64[0] * b_.f64[0]) + c_.f64[0]
551     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104853"></a>

## simde_mm_fnmadd_ss

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 561 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fnmadd_ss(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST · строки 561–576

```
562 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
563   Возвращает _mm_fnmadd_ss(a, b, c)
564   Ветка препроцессора — #else
565     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), c_ = simde__m128_to_private(c);
571     Записывает в r_ значение a_
572     Записывает в r_.f32[0] значение -(a_.f32[0] * b_.f32[0]) + c_.f32[0]
574     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104854"></a>

## simde_mm_fnmsub_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 584 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fnmsub_pd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST с фрагментами · строки 584–601

```
585 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
586   Возвращает _mm_fnmsub_pd(a, b, c)
587   Ветка препроцессора — #else
588     Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), c_ = simde__m128d_to_private(c);
594     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
595     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
595     Фрагмент с неоднозначным синтаксисом — i++)
596     Записывает в r_.f64[i] значение -(a_.f64[i] * b_.f64[i]) - c_.f64[i]
599     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104855"></a>

## simde_mm256_fnmsub_pd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 609 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_fnmsub_pd(simde__m256d a,simde__m256d b,simde__m256d c)
```

AST с фрагментами · строки 609–626

```
610 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
611   Возвращает _mm256_fnmsub_pd(a, b, c)
612   Ветка препроцессора — #else
613     Объявляет — simde__m256d_private r_, a_ = simde__m256d_to_private(a), b_ = simde__m256d_to_private(b), c_ = simde__m256d_to_private(c);
619     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
620     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
620     Фрагмент с неоднозначным синтаксисом — i++)
621     Записывает в r_.f64[i] значение -(a_.f64[i] * b_.f64[i]) - c_.f64[i]
624     Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2104856"></a>

## simde_mm_fnmsub_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 634 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fnmsub_ps(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST с фрагментами · строки 634–651

```
635 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
636   Возвращает _mm_fnmsub_ps(a, b, c)
637   Ветка препроцессора — #else
638     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), c_ = simde__m128_to_private(c);
644     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
645     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
645     Фрагмент с неоднозначным синтаксисом — i++)
646     Записывает в r_.f32[i] значение -(a_.f32[i] * b_.f32[i]) - c_.f32[i]
649     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104857"></a>

## simde_mm256_fnmsub_ps

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 659 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_fnmsub_ps(simde__m256 a,simde__m256 b,simde__m256 c)
```

AST с фрагментами · строки 659–676

```
660 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
661   Возвращает _mm256_fnmsub_ps(a, b, c)
662   Ветка препроцессора — #else
663     Объявляет — simde__m256_private r_, a_ = simde__m256_to_private(a), b_ = simde__m256_to_private(b), c_ = simde__m256_to_private(c);
669     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
670     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
670     Фрагмент с неоднозначным синтаксисом — i++)
671     Записывает в r_.f32[i] значение -(a_.f32[i] * b_.f32[i]) - c_.f32[i]
674     Возвращает simde__m256_from_private(r_)
```

<a id="sym-2104858"></a>

## simde_mm_fnmsub_sd

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 684 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_fnmsub_sd(simde__m128d a,simde__m128d b,simde__m128d c)
```

AST · строки 684–699

```
685 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
686   Возвращает _mm_fnmsub_sd(a, b, c)
687   Ветка препроцессора — #else
688     Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b), c_ = simde__m128d_to_private(c);
694     Записывает в r_ значение a_
695     Записывает в r_.f64[0] значение -(a_.f64[0] * b_.f64[0]) - c_.f64[0]
697     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2104859"></a>

## simde_mm_fnmsub_ss

Source/ThirdParty/simde/include/simde/x86/fma.h, строка 707 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_fnmsub_ss(simde__m128 a,simde__m128 b,simde__m128 c)
```

AST · строки 707–722

```
708 Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE) && !defined(SIMDE_BUG_MCST_LCC_FMA_WRONG_RESULT)
709   Возвращает _mm_fnmsub_ss(a, b, c)
710   Ветка препроцессора — #else
711     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), c_ = simde__m128_to_private(c);
717     Записывает в r_ значение simde__m128_to_private(a)
718     Записывает в r_.f32[0] значение -(a_.f32[0] * b_.f32[0]) - c_.f32[0]
720     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104860"></a>

## simde_x_mm_gf2p8matrix_multiply_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_gf2p8matrix_multiply_epi64_epi8(simde__m128i x,simde__m128i A)
```

Текст тела в диапазоне Ctags · строки 90–369

```
91 Директива препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
92 Строка реализации — const __m128i byte_select = _mm_setr_epi8(0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1);
93 Строка реализации — const __m128i zero = _mm_setzero_si128();
94 Строка реализации — __m128i r, a, p, X;
96 Строка реализации — a = _mm_shuffle_epi8(A, _mm_setr_epi8(7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8));
97 Строка реализации — X = x;
98 Строка реализации — r = zero;
100 Директива препроцессора — #if !defined(__INTEL_COMPILER)
101 Строка реализации — SIMDE_VECTORIZE
102 Директива препроцессора — #endif
103 Цикл — for (int i = 0 ; i < 8 ; i++) {
104 Строка реализации — p = _mm_insert_epi16(zero, _mm_movemask_epi8(a), 0);
105 Строка реализации — p = _mm_shuffle_epi8(p, byte_select);
106 Строка реализации — p = _mm_and_si128(p, _mm_cmpgt_epi8(zero, X));
107 Строка реализации — r = _mm_xor_si128(r, p);
108 Строка реализации — a = _mm_add_epi8(a, a);
109 Строка реализации — X = _mm_add_epi8(X, X);
112 Возвращает — return r;
113 Директива препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
114 Строка реализации — const __m128i zero = _mm_setzero_si128();
115 Строка реализации — __m128i r, a, p, X;
117 Строка реализации — a = _mm_shufflehi_epi16(A, (0 << 6) + (1 << 4) + (2 << 2) + (3 << 0));
118 Строка реализации — a = _mm_shufflelo_epi16(a, (0 << 6) + (1 << 4) + (2 << 2) + (3 << 0));
119 Строка реализации — a = _mm_or_si128(_mm_slli_epi16(a, 8), _mm_srli_epi16(a, 8));
120 Строка реализации — X = _mm_unpacklo_epi8(x, _mm_unpackhi_epi64(x, x));
121 Строка реализации — r = zero;
123 Директива препроцессора — #if !defined(__INTEL_COMPILER)
124 Строка реализации — SIMDE_VECTORIZE
125 Директива препроцессора — #endif
126 Цикл — for (int i = 0 ; i < 8 ; i++) {
127 Строка реализации — p = _mm_set1_epi16(HEDLEY_STATIC_CAST(short, _mm_movemask_epi8(a)));
128 Строка реализации — p = _mm_and_si128(p, _mm_cmpgt_epi8(zero, X));
129 Строка реализации — r = _mm_xor_si128(r, p);
130 Строка реализации — a = _mm_add_epi8(a, a);
131 Строка реализации — X = _mm_add_epi8(X, X);
134 Возвращает — return _mm_packus_epi16(_mm_srli_epi16(_mm_slli_epi16(r, 8), 8), _mm_srli_epi16(r, 8));
135 Директива препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
136 Строка реализации — static const uint8_t byte_interleave[16] = {0, 8, 1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15};
137 Строка реализации — static const uint8_t byte_deinterleave[16] = {0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15};
138 Строка реализации — static const uint8_t mask_d[16] = {128, 128, 64, 64, 32, 32, 16, 16, 8, 8, 4, 4, 2, 2, 1, 1};
139 Строка реализации — const int8x16_t mask = vreinterpretq_s8_u8(vld1q_u8(mask_d));
140 Строка реализации — int8x16_t r, a, t, X;
142 Строка реализации — t = simde__m128i_to_neon_i8(A);
143 Строка реализации — a = vqtbl1q_s8(t, vld1q_u8(byte_interleave));
144 Строка реализации — t = simde__m128i_to_neon_i8(x);
145 Строка реализации — X = vqtbl1q_s8(t, vld1q_u8(byte_interleave));
146 Строка реализации — r = vdupq_n_s8(0);
148 Директива препроцессора — #if !defined(__INTEL_COMPILER)
149 Строка реализации — SIMDE_VECTORIZE
150 Директива препроцессора — #endif
151 Цикл — for (int i = 0 ; i < 8 ; i++) {
152 Строка реализации — t = vshrq_n_s8(a, 7);
153 Строка реализации — t = vandq_s8(t, mask);
154 Строка реализации — t = vreinterpretq_s8_u16(vdupq_n_u16(vaddvq_u16(vreinterpretq_u16_s8(t))));
155 Строка реализации — t = vandq_s8(t, vshrq_n_s8(X, 7));
156 Строка реализации — r = veorq_s8(r, t);
157 Строка реализации — a = vshlq_n_s8(a, 1);
158 Строка реализации — X = vshlq_n_s8(X, 1);
161 Строка реализации — r = vqtbl1q_s8(r, vld1q_u8(byte_deinterleave));
162 Возвращает — return simde__m128i_from_neon_i8(r);
163 Директива препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
164 Строка реализации — static const uint8_t mask_d[16] = {128, 64, 32, 16, 8, 4, 2, 1, 128, 64, 32, 16, 8, 4, 2, 1};
165 Строка реализации — const int8x16_t mask = vreinterpretq_s8_u8(vld1q_u8(mask_d));
166 Строка реализации — int8x16_t r, a, t, X;
167 Строка реализации — int16x8_t t16;
168 Строка реализации — int32x4_t t32;
170 Строка реализации — a = simde__m128i_to_neon_i8(A);
171 Строка реализации — X = simde__m128i_to_neon_i8(x);
172 Строка реализации — r = vdupq_n_s8(0);
174 Директива препроцессора — #if !defined(__INTEL_COMPILER)
175 Строка реализации — SIMDE_VECTORIZE
176 Директива препроцессора — #endif
177 Цикл — for (int i = 0 ; i < 8 ; i++) {
178 Строка реализации — t = vshrq_n_s8(a, 7);
179 Строка реализации — t = vandq_s8(t, mask);
180 Строка реализации — t16 = vreinterpretq_s16_s8 (vorrq_s8 (t  , vrev64q_s8 (t  )));
181 Строка реализации — t32 = vreinterpretq_s32_s16(vorrq_s16(t16, vrev64q_s16(t16)));
182 Строка реализации — t   = vreinterpretq_s8_s32 (vorrq_s32(t32, vrev64q_s32(t32)));
183 Строка реализации — t = vandq_s8(t, vshrq_n_s8(X, 7));
184 Строка реализации — r = veorq_s8(r, t);
185 Строка реализации — a = vshlq_n_s8(a, 1);
186 Строка реализации — X = vshlq_n_s8(X, 1);
189 Возвращает — return simde__m128i_from_neon_i8(r);
190 Директива препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
191 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) byte_interleave = {0, 8, 1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15};
192 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) byte_deinterleave= {0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15};
193 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) bit_select = {0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120};
194 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(signed char) zero = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
195 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) a, p, r;
196 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(signed char) X;
198 Строка реализации — X = simde__m128i_to_altivec_i8(x);
199 Строка реализации — a = simde__m128i_to_altivec_u8(A);
200 Строка реализации — X = vec_perm(X, X, byte_interleave);
201 Строка реализации — r = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), zero);
203 Директива препроцессора — #if !defined(__INTEL_COMPILER)
204 Строка реализации — SIMDE_VECTORIZE
205 Директива препроцессора — #endif
206 Цикл — for (int i = 0 ; i < 8 ; i++) {
207 Директива препроцессора — #if defined(SIMDE_BUG_CLANG_50932)
208 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char),
209 Строка реализации — vec_bperm(HEDLEY_STATIC_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned __int128), a), bit_select));
210 Директива препроцессора — #else
211 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_bperm_u128(a, bit_select));
212 Директива препроцессора — #endif
213 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char),
214 Строка реализации — vec_splat(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), p), 3));
215 Строка реализации — p &= X < zero;
216 Строка реализации — r ^= p;
217 Строка реализации — a += a;
218 Строка реализации — X += X;
221 Строка реализации — r = vec_perm(r, r, byte_deinterleave);
222 Возвращает — return simde__m128i_from_altivec_u8(r);
223 Директива препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
224 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) mask = {128, 64, 32, 16, 8, 4, 2, 1, 128, 64, 32, 16, 8, 4, 2, 1};
225 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) byte_select = {7, 7, 7, 7, 7, 7, 7, 7, 15, 15, 15, 15, 15, 15, 15, 15};
226 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(signed char) zero = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
227 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) p, r;
228 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(signed char) a, X;
230 Строка реализации — X = simde__m128i_to_altivec_i8(x);
231 Строка реализации — a = simde__m128i_to_altivec_i8(A);
232 Строка реализации — r = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), zero);
234 Директива препроцессора — #if !defined(__INTEL_COMPILER)
235 Строка реализации — SIMDE_VECTORIZE
236 Директива препроцессора — #endif
237 Цикл — for (int i = 0 ; i < 8 ; i++) {
238 Строка реализации — p = a < zero;
239 Строка реализации — p &= mask;
240 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char),
241 Строка реализации — vec_sum2(vec_sum4(p, HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), zero)),
242 Строка реализации — HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), zero)));
243 Строка реализации — p = vec_perm(p, p, byte_select);
244 Строка реализации — p &= X < zero;
245 Строка реализации — r ^= p;
246 Строка реализации — a += a;
247 Строка реализации — X += X;
250 Возвращает — return simde__m128i_from_altivec_u8(r);
251 Директива препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
252 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) byte_interleave = {0, 8, 1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15};
253 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) byte_deinterleave= {0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15};
254 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) bit_select = {64, 72, 80, 88, 96, 104, 112, 120, 0, 8, 16, 24, 32, 40, 48, 56};
255 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(signed char) zero = vec_splats(HEDLEY_STATIC_CAST(signed char, 0));
256 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(signed char) X;
257 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) a, p, r;
259 Строка реализации — X = simde__m128i_to_altivec_i8(x);
260 Строка реализации — a = simde__m128i_to_altivec_u8(A);
261 Строка реализации — X = vec_perm(X, X, byte_interleave);
262 Строка реализации — r = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), zero);
264 Директива препроцессора — #if !defined(__INTEL_COMPILER)
265 Строка реализации — SIMDE_VECTORIZE
266 Директива препроцессора — #endif
267 Цикл — for (int i = 0 ; i < 8 ; i++) {
268 Директива препроцессора — #if defined(SIMDE_BUG_CLANG_50932)
269 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char),
270 Строка реализации — vec_bperm(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned __int128), a), bit_select));
271 Директива препроцессора — #else
272 Строка реализации — p = vec_bperm(a, bit_select);
273 Директива препроцессора — #endif
274 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char),
275 Строка реализации — vec_splat(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), p), 4));
276 Строка реализации — p = vec_and(p, vec_cmplt(X, zero));
277 Строка реализации — r = vec_xor(r, p);
278 Строка реализации — a = vec_add(a, a);
279 Строка реализации — X = vec_add(X, X);
282 Строка реализации — r = vec_perm(r, r, byte_deinterleave);
283 Возвращает — return simde__m128i_from_altivec_u8(r);
284 Директива препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
285 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) mask = {128, 64, 32, 16, 8, 4, 2, 1, 128, 64, 32, 16, 8, 4, 2, 1};
286 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) byte_select = {4, 4, 4, 4, 4, 4, 4, 4, 12, 12, 12, 12, 12, 12, 12, 12};
287 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) sevens = vec_splats(HEDLEY_STATIC_CAST(unsigned char, 7));
288 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(signed char) zero = vec_splats(HEDLEY_STATIC_CAST(signed char, 0));
289 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(signed char) X;
290 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) a, p, r;
292 Строка реализации — X = simde__m128i_to_altivec_i8(x);
293 Строка реализации — a = simde__m128i_to_altivec_u8(A);
294 Строка реализации — r = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), zero);
296 Директива препроцессора — #if !defined(__INTEL_COMPILER)
297 Строка реализации — SIMDE_VECTORIZE
298 Директива препроцессора — #endif
299 Цикл — for (int i = 0 ; i < 8 ; i++) {
300 Строка реализации — p = vec_sr(a, sevens);
301 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char),
302 Строка реализации — vec_msum(p,
303 Строка реализации — mask,
304 Строка реализации — HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), zero)));
305 Строка реализации — p = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char),
306 Строка реализации — vec_sum2s(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), p),
307 Строка реализации — HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed int), zero)));
308 Строка реализации — p = vec_perm(p, p, byte_select);
309 Строка реализации — p = vec_and(p, vec_cmplt(X, zero));
310 Строка реализации — r = vec_xor(r, p);
311 Строка реализации — a = vec_add(a, a);
312 Строка реализации — X = vec_add(X, X);
315 Возвращает — return simde__m128i_from_altivec_u8(r);
316 Директива препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
317 Строка реализации — const v128_t zero = wasm_i8x16_splat(0);
318 Строка реализации — v128_t a, p, r, X;
320 Строка реализации — X = simde__m128i_to_wasm_v128(x);
321 Строка реализации — a = simde__m128i_to_wasm_v128(A);
322 Строка реализации — a = wasm_i8x16_shuffle(a, a, 7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10, 9, 8);
323 Строка реализации — X = wasm_i8x16_shuffle(X, X, 0, 8, 1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15);
324 Строка реализации — r = zero;
326 Директива препроцессора — #if !defined(__INTEL_COMPILER)
327 Строка реализации — SIMDE_VECTORIZE
328 Директива препроцессора — #endif
329 Цикл — for (int i = 0 ; i < 8 ; i++) {
330 Строка реализации — p = wasm_i16x8_splat(HEDLEY_STATIC_CAST(int16_t, wasm_i8x16_bitmask(a)));
331 Строка реализации — p = wasm_v128_and(p, wasm_i8x16_lt(X, zero));
332 Строка реализации — r = wasm_v128_xor(r, p);
333 Строка реализации — a = wasm_i8x16_add(a, a);
334 Строка реализации — X = wasm_i8x16_add(X, X);
337 Строка реализации — r = wasm_i8x16_shuffle(r, r, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15);
338 Возвращает — return simde__m128i_from_wasm_v128(r);
339 Директива препроцессора — #else
340 Строка реализации — simde__m128i_private
341 Строка реализации — r_,
342 Строка реализации — x_ = simde__m128i_to_private(x),
343 Строка реализации — A_ = simde__m128i_to_private(A);
345 Строка реализации — const uint64_t ones = UINT64_C(0x0101010101010101);
346 Строка реализации — const uint64_t mask = UINT64_C(0x0102040810204080);
347 Строка реализации — uint64_t q;
349 Директива препроцессора — #if !defined(__INTEL_COMPILER)
350 Строка реализации — SIMDE_VECTORIZE
351 Директива препроцессора — #endif
352 Цикл — for (size_t i = 0 ; i < (sizeof(r_.u8) / sizeof(r_.u8[0])) ; i++) {
353 Строка реализации — q = simde_endian_bswap64_le(A_.u64[i / 8]);
354 Строка реализации — q &= HEDLEY_STATIC_CAST(uint64_t, x_.u8[i]) * ones;
355 Строка реализации — q ^= q >> 4;
356 Строка реализации — q ^= q >> 2;
357 Строка реализации — q ^= q >> 1;
358 Строка реализации — q &= ones;
359 Строка реализации — q *= 255;
360 Строка реализации — q &= mask;
361 Строка реализации — q |= q >> 32;
362 Строка реализации — q |= q >> 16;
363 Строка реализации — q |= q >> 8;
364 Строка реализации — r_.u8[i] = HEDLEY_STATIC_CAST(uint8_t, q);
367 Возвращает — return simde__m128i_from_private(r_);
368 Директива препроцессора — #endif
```

<a id="sym-2104861"></a>

## simde_x_mm256_gf2p8matrix_multiply_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_gf2p8matrix_multiply_epi64_epi8(simde__m256i x,simde__m256i A)
```

AST с фрагментами · строки 373–409

```
374 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
375   Объявляет — simde__m256i r, a, p;
376   Объявляет — const simde__m256i byte_select = simde_x_mm256_set_epu64x(UINT64_C(0x0303030303030303), UINT64_C(0x0202020202020202), UINT64_C(0x0101010101010101), UINT64_C(0x0000000000000000));
378   Записывает в a значение simde_mm256_shuffle_epi8(A, simde_mm256_broadcastsi128_si256(simde_x_mm_set_epu64x(UINT64_C(0x08090A0B0C0D0E0F), UINT64_C(0x0001020304050607))))
379   Записывает в r значение simde_mm256_setzero_si256()
381   Ветка препроцессора — #if !defined(__INTEL_COMPILER)
382     Операция — SIMDE_VECTORIZE
384   Цикл — for (int i = 0 ; i < 8 ; i++)
385     Записывает в p значение simde_mm256_set1_epi32(simde_mm256_movemask_epi8(a))
386     Записывает в p значение simde_mm256_shuffle_epi8(p, byte_select)
387     Записывает в p значение simde_mm256_xor_si256(r, p)
388     Записывает в r значение simde_mm256_blendv_epi8(r, p, x)
389     Записывает в a значение simde_mm256_add_epi8(a, a)
390     Записывает в x значение simde_mm256_add_epi8(x, x)
393   Возвращает r
394   Ветка препроцессора — #else
395     Объявляет — simde__m256i_private r_, x_ = simde__m256i_to_private(x), A_ = simde__m256i_to_private(A);
400     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
401       Операция — SIMDE_VECTORIZE
403     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
404       Записывает в r_.m128i[i] значение simde_x_mm_gf2p8matrix_multiply_epi64_epi8(x_.m128i[i], A_.m128i[i])
407     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104862"></a>

## simde_x_mm512_gf2p8matrix_multiply_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 413 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_gf2p8matrix_multiply_epi64_epi8(simde__m512i x,simde__m512i A)
```

AST с фрагментами · строки 413–448

```
414 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
415   Объявляет — simde__m512i r, a, p;
416   Объявляет — const simde__m512i byte_select = simde_x_mm512_set_epu64(UINT64_C(0x0707070707070707), UINT64_C(0x0606060606060606), UINT64_C(0x0505050505050505), UINT64_C(0x0404040404040404), UINT64_C(0x0303030303030303), UINT64_C(0x0202020202020202), UINT64_C(0x0101010101010101), UINT64_C(0X0000000000000000));
418   Записывает в a значение simde_mm512_shuffle_epi8(A, simde_mm512_broadcast_i32x4(simde_x_mm_set_epu64x(UINT64_C(0x08090A0B0C0D0E0F), UINT64_C(0x0001020304050607))))
419   Записывает в r значение simde_mm512_setzero_si512()
421   Ветка препроцессора — #if !defined(__INTEL_COMPILER)
422     Операция — SIMDE_VECTORIZE
424   Цикл — for (int i = 0 ; i < 8 ; i++)
425     Записывает в p значение simde_mm512_set1_epi64(HEDLEY_STATIC_CAST(int64_t, simde_mm512_movepi8_mask(a)))
426     Записывает в p значение simde_mm512_maskz_shuffle_epi8(simde_mm512_movepi8_mask(x), p, byte_select)
427     Записывает в r значение simde_mm512_xor_si512(r, p)
428     Записывает в a значение simde_mm512_add_epi8(a, a)
429     Записывает в x значение simde_mm512_add_epi8(x, x)
432   Возвращает r
433   Ветка препроцессора — #else
434     Объявляет — simde__m512i_private r_, x_ = simde__m512i_to_private(x), A_ = simde__m512i_to_private(A);
439     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
440       Операция — SIMDE_VECTORIZE
442     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
443       Записывает в r_.m256i[i] значение simde_x_mm256_gf2p8matrix_multiply_epi64_epi8(x_.m256i[i], A_.m256i[i])
446     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104863"></a>

## simde_x_mm_gf2p8inverse_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 452 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_x_mm_gf2p8inverse_epi8(simde__m128i x)
```

AST с фрагментами · строки 452–488

```
453 Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
455   Объявляет — simde__m128i r, u, t, test;
456   Объявляет — const simde__m128i sixteens = simde_mm_set1_epi8(16);
457   Объявляет — const simde__m128i masked_x = simde_mm_and_si128(x, simde_mm_set1_epi8(0x0F));
459   Записывает в test значение simde_mm_set1_epi8(INT8_MIN /* 0x80 */)
460   Записывает в x значение simde_mm_xor_si128(x, test)
461   Записывает в r значение simde_mm_shuffle_epi8(simde_x_gf2p8inverse_lut.m128i[0], masked_x)
463   Ветка препроцессора — #if !defined(__INTEL_COMPILER)
464     Операция — SIMDE_VECTORIZE
466   Цикл — for (int i = 1 ; i < 16 ; i++)
467     Записывает в t значение simde_mm_shuffle_epi8(simde_x_gf2p8inverse_lut.m128i[i], masked_x)
468     Записывает в test значение simde_mm_add_epi8(test, sixteens)
469     Записывает в u значение simde_mm_cmplt_epi8(x, test)
470     Записывает в r значение simde_mm_blendv_epi8(t, r, u)
473   Возвращает r
474   Ветка препроцессора — #else
475     Объявляет — simde__m128i_private r_, x_ = simde__m128i_to_private(x);
479     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
480       Операция — SIMDE_VECTORIZE
482     Цикл — for (size_t i = 0 ; i < (sizeof(r_.u8) / sizeof(r_.u8[0])) ; i++)
483       Записывает в r_.u8[i] значение simde_x_gf2p8inverse_lut.u8[x_.u8[i]]
486     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2104864"></a>

## simde_x_mm256_gf2p8inverse_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 492 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_x_mm256_gf2p8inverse_epi8(simde__m256i x)
```

AST с фрагментами · строки 492–528

```
493 Ветка препроцессора — #if defined(SIMDE_X86_AVX2_NATIVE)
495   Объявляет — simde__m256i r, u, t, test;
496   Объявляет — const simde__m256i sixteens = simde_mm256_set1_epi8(16);
497   Объявляет — const simde__m256i masked_x = simde_mm256_and_si256(x, simde_mm256_set1_epi8(0x0F));
499   Записывает в test значение simde_mm256_set1_epi8(INT8_MIN /* 0x80 */)
500   Записывает в x значение simde_mm256_xor_si256(x, test)
501   Записывает в r значение simde_mm256_shuffle_epi8(simde_mm256_broadcastsi128_si256(simde_x_gf2p8inverse_lut.m128i[0]), masked_x)
503   Ветка препроцессора — #if !defined(__INTEL_COMPILER)
504     Операция — SIMDE_VECTORIZE
506   Цикл — for (int i = 1 ; i < 16 ; i++)
507     Записывает в t значение simde_mm256_shuffle_epi8(simde_mm256_broadcastsi128_si256(simde_x_gf2p8inverse_lut.m128i[i]), masked_x)
508     Записывает в test значение simde_mm256_add_epi8(test, sixteens)
509     Записывает в u значение simde_mm256_cmpgt_epi8(test, x)
510     Записывает в r значение simde_mm256_blendv_epi8(t, r, u)
513   Возвращает r
514   Ветка препроцессора — #else
515     Объявляет — simde__m256i_private r_, x_ = simde__m256i_to_private(x);
519     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
520       Операция — SIMDE_VECTORIZE
522     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
523       Записывает в r_.m128i[i] значение simde_x_mm_gf2p8inverse_epi8(x_.m128i[i])
526     Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104865"></a>

## simde_x_mm512_gf2p8inverse_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 532 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_x_mm512_gf2p8inverse_epi8(simde__m512i x)
```

AST с фрагментами · строки 532–567

```
535 Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE)
537   Объявляет — simde__m512i r, test;
538   Объявляет — const simde__m512i sixteens = simde_mm512_set1_epi8(16);
539   Объявляет — const simde__m512i masked_x = simde_mm512_and_si512(x, simde_mm512_set1_epi8(0x0F));
541   Записывает в r значение simde_mm512_shuffle_epi8(simde_mm512_broadcast_i32x4(simde_x_gf2p8inverse_lut.m128i[0]), masked_x)
542   Записывает в test значение sixteens
544   Ветка препроцессора — #if !defined(__INTEL_COMPILER)
545     Операция — SIMDE_VECTORIZE
547   Цикл — for (int i = 1 ; i < 16 ; i++)
548     Записывает в r значение simde_mm512_mask_shuffle_epi8(r, simde_mm512_cmpge_epu8_mask(x, test), simde_mm512_broadcast_i32x4(simde_x_gf2p8inverse_lut.m128i[i]), masked_x)
549     Записывает в test значение simde_mm512_add_epi8(test, sixteens)
552   Возвращает r
553   Ветка препроцессора — #else
554     Объявляет — simde__m512i_private r_, x_ = simde__m512i_to_private(x);
558     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
559       Операция — SIMDE_VECTORIZE
561     Цикл — for (size_t i = 0 ; i < (sizeof(r_.m256i) / sizeof(r_.m256i[0])) ; i++)
562       Записывает в r_.m256i[i] значение simde_x_mm256_gf2p8inverse_epi8(x_.m256i[i])
565     Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104866"></a>

## simde_mm_gf2p8affine_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 575 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_gf2p8affine_epi64_epi8(simde__m128i x,simde__m128i A,int b)
```

Границы Ctags с фрагментами · строки 575–578

```
577 Возвращает simde_mm_xor_si128(simde_x_mm_gf2p8matrix_multiply_epi64_epi8(x, A), simde_mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, b)))
```

<a id="sym-2104867"></a>

## simde_mm256_gf2p8affine_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 589 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_gf2p8affine_epi64_epi8(simde__m256i x,simde__m256i A,int b)
```

Границы Ctags с фрагментами · строки 589–592

```
591 Возвращает simde_mm256_xor_si256(simde_x_mm256_gf2p8matrix_multiply_epi64_epi8(x, A), simde_mm256_set1_epi8(HEDLEY_STATIC_CAST(int8_t, b)))
```

<a id="sym-2104868"></a>

## simde_mm512_gf2p8affine_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 603 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_gf2p8affine_epi64_epi8(simde__m512i x,simde__m512i A,int b)
```

Границы Ctags с фрагментами · строки 603–606

```
605 Возвращает simde_mm512_xor_si512(simde_x_mm512_gf2p8matrix_multiply_epi64_epi8(x, A), simde_mm512_set1_epi8(HEDLEY_STATIC_CAST(int8_t, b)))
```

<a id="sym-2104869"></a>

## simde_mm_gf2p8affineinv_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 677 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_gf2p8affineinv_epi64_epi8(simde__m128i x,simde__m128i A,int b)
```

Границы Ctags с фрагментами · строки 677–680

```
679 Возвращает simde_mm_xor_si128(simde_x_mm_gf2p8matrix_multiply_inverse_epi64_epi8(x, A), simde_mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, b)))
```

<a id="sym-2104870"></a>

## simde_mm256_gf2p8affineinv_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 691 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_gf2p8affineinv_epi64_epi8(simde__m256i x,simde__m256i A,int b)
```

Границы Ctags с фрагментами · строки 691–694

```
693 Возвращает simde_mm256_xor_si256(simde_x_mm256_gf2p8matrix_multiply_inverse_epi64_epi8(x, A), simde_mm256_set1_epi8(HEDLEY_STATIC_CAST(int8_t, b)))
```

<a id="sym-2104871"></a>

## simde_mm512_gf2p8affineinv_epi64_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 705 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_gf2p8affineinv_epi64_epi8(simde__m512i x,simde__m512i A,int b)
```

Границы Ctags с фрагментами · строки 705–708

```
707 Возвращает simde_mm512_xor_si512(simde_x_mm512_gf2p8matrix_multiply_inverse_epi64_epi8(x, A), simde_mm512_set1_epi8(HEDLEY_STATIC_CAST(int8_t, b)))
```

<a id="sym-2104872"></a>

## simde_mm_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 778 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_gf2p8mul_epi8(simde__m128i a,simde__m128i b)
```

Текст тела в диапазоне Ctags · строки 778–1055

```
779 Директива препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && (defined(SIMDE_X86_AVX512VL_NATIVE) || !defined(SIMDE_X86_AVX512F_NATIVE))
780 Возвращает — return _mm_gf2p8mul_epi8(a, b);
781 Директива препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
782 Строка реализации — const poly8x16_t pa = vreinterpretq_p8_u8(simde__m128i_to_neon_u8(a));
783 Строка реализации — const poly8x16_t pb = vreinterpretq_p8_u8(simde__m128i_to_neon_u8(b));
784 Строка реализации — const uint8x16_t lo = vreinterpretq_u8_p16(vmull_p8(vget_low_p8(pa), vget_low_p8(pb)));
785 Директива препроцессора — #if defined (SIMDE_ARM_NEON_A64V8_NATIVE)
786 Строка реализации — uint8x16_t hi = vreinterpretq_u8_p16(vmull_high_p8(pa, pb));
787 Директива препроцессора — #else
788 Строка реализации — uint8x16_t hi = vreinterpretq_u8_p16(vmull_p8(vget_high_p8(pa), vget_high_p8(pb)));
789 Директива препроцессора — #endif
790 Строка реализации — uint8x16x2_t hilo = vuzpq_u8(lo, hi);
791 Строка реализации — uint8x16_t r = hilo.val[0];
792 Строка реализации — hi = hilo.val[1];
793 Строка реализации — const uint8x16_t idxHi = vshrq_n_u8(hi, 4);
794 Строка реализации — const uint8x16_t idxLo = vandq_u8(hi, vdupq_n_u8(0xF));
796 Директива препроцессора — #if defined (SIMDE_ARM_NEON_A64V8_NATIVE)
797 Строка реализации — static const uint8_t reduceLutHiData[] = {
798 Строка реализации — 0x00, 0xab, 0x4d, 0xe6, 0x9a, 0x31, 0xd7, 0x7c,
799 Строка реализации — 0x2f, 0x84, 0x62, 0xc9, 0xb5, 0x1e, 0xf8, 0x53
801 Строка реализации — static const uint8_t reduceLutLoData[] = {
802 Строка реализации — 0x00, 0x1b, 0x36, 0x2d, 0x6c, 0x77, 0x5a, 0x41,
803 Строка реализации — 0xd8, 0xc3, 0xee, 0xf5, 0xb4, 0xaf, 0x82, 0x99
805 Строка реализации — const uint8x16_t reduceLutHi = vld1q_u8(reduceLutHiData);
806 Строка реализации — const uint8x16_t reduceLutLo = vld1q_u8(reduceLutLoData);
807 Строка реализации — r = veorq_u8(r, vqtbl1q_u8(reduceLutHi, idxHi));
808 Строка реализации — r = veorq_u8(r, vqtbl1q_u8(reduceLutLo, idxLo));
809 Директива препроцессора — #else
810 Строка реализации — static const uint8_t reduceLutHiData[] = {
811 Строка реализации — 0x00, 0x2f,
812 Строка реализации — 0xab, 0x84,
813 Строка реализации — 0x4d, 0x62,
814 Строка реализации — 0xe6, 0xc9,
815 Строка реализации — 0x9a, 0xb5,
816 Строка реализации — 0x31, 0x1e,
817 Строка реализации — 0xd7, 0xf8,
818 Строка реализации — 0x7c, 0x53
820 Строка реализации — static const uint8_t reduceLutLoData[] = {
821 Строка реализации — 0x00, 0xd8,
822 Строка реализации — 0x1b, 0xc3,
823 Строка реализации — 0x36, 0xee,
824 Строка реализации — 0x2d, 0xf5,
825 Строка реализации — 0x6c, 0xb4,
826 Строка реализации — 0x77, 0xaf,
827 Строка реализации — 0x5a, 0x82,
828 Строка реализации — 0x41, 0x99
830 Строка реализации — const uint8x8x2_t reduceLutHi = vld2_u8(reduceLutHiData);
831 Строка реализации — const uint8x8x2_t reduceLutLo = vld2_u8(reduceLutLoData);
832 Строка реализации — r = veorq_u8(r, vcombine_u8(vtbl2_u8(reduceLutHi, vget_low_u8(idxHi)), vtbl2_u8(reduceLutHi, vget_high_u8(idxHi))));
833 Строка реализации — r = veorq_u8(r, vcombine_u8(vtbl2_u8(reduceLutLo, vget_low_u8(idxLo)), vtbl2_u8(reduceLutLo, vget_high_u8(idxLo))));
834 Директива препроцессора — #endif
835 Возвращает — return simde__m128i_from_neon_u8(r);
836 Директива препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
837 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) x, y, lo, hi;
838 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short) even, odd, mask0x00FF;
839 Строка реализации — x = simde__m128i_to_altivec_u8(a);
840 Строка реализации — y = simde__m128i_to_altivec_u8(b);
841 Строка реализации — mask0x00FF = vec_splats(HEDLEY_STATIC_CAST(unsigned short, 0x00FF));
842 Строка реализации — lo = y & HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), mask0x00FF);
843 Строка реализации — hi = y ^ lo;
844 Строка реализации — even = vec_gfmsum(x, lo);
845 Строка реализации — odd  = vec_gfmsum(x, hi);
846 Строка реализации — lo = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_sel(vec_rli(odd, 8), even, mask0x00FF));
847 Строка реализации — hi = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_sel(odd, vec_rli(even, 8), mask0x00FF));
848 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) reduceLutHi = {0x00, 0xab, 0x4d, 0xe6, 0x9a, 0x31, 0xd7, 0x7c, 0x2f, 0x84, 0x62, 0xc9, 0xb5, 0x1e, 0xf8, 0x53};
849 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) reduceLutLo = {0x00, 0x1b, 0x36, 0x2d, 0x6c, 0x77, 0x5a, 0x41, 0xd8, 0xc3, 0xee, 0xf5, 0xb4, 0xaf, 0x82, 0x99};
850 Строка реализации — lo = lo ^ vec_perm(reduceLutHi, reduceLutHi, vec_rli(hi, 4));
851 Строка реализации — lo = lo ^ vec_perm(reduceLutLo, reduceLutLo, hi);
852 Возвращает — return simde__m128i_from_altivec_u8(lo);
853 Директива препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
854 Строка реализации — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) x, y, r, t, m;
855 Строка реализации — x = simde__m128i_to_altivec_u8(a);
856 Строка реализации — y = simde__m128i_to_altivec_u8(b);
858 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(signed char) zero = vec_splat_s8(0);
860 Строка реализации — m = vec_splat_u8(0x01);
862 Строка реализации — const SIMDE_POWER_ALTIVEC_VECTOR(unsigned char) fgp = vec_splats(HEDLEY_STATIC_CAST(unsigned char, SIMDE_X86_GFNI_FGP));
863 Строка реализации — t = vec_and(y, m);
864 Строка реализации — t = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpeq(t, m));
865 Строка реализации — r = vec_and(x, t);
867 Директива препроцессора — #if !defined(__INTEL_COMPILER)
868 Строка реализации — SIMDE_VECTORIZE
869 Директива препроцессора — #endif
870 Цикл — for (int i = 0 ; i < 7 ; i++) {
871 Строка реализации — t = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmplt(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), x), zero));
872 Строка реализации — x = vec_add(x, x);
873 Строка реализации — t = vec_and(fgp, t);
874 Строка реализации — x = vec_xor(x, t);
875 Строка реализации — m = vec_add(m, m);
876 Строка реализации — t = vec_and(y, m);
877 Строка реализации — t = HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpeq(t, m));
878 Строка реализации — t = vec_and(x, t);
879 Строка реализации — r = vec_xor(r, t);
882 Возвращает — return simde__m128i_from_altivec_u8(r);
883 Директива препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
884 Строка реализации — v128_t x, y, r, t, m;
885 Строка реализации — x = simde__m128i_to_wasm_v128(a);
886 Строка реализации — y = simde__m128i_to_wasm_v128(b);
888 Строка реализации — m = wasm_i8x16_splat(0x01);
890 Строка реализации — const v128_t fgp = wasm_i8x16_splat(SIMDE_X86_GFNI_FGP);
892 Строка реализации — t = wasm_v128_and(y, m);
893 Строка реализации — t = wasm_i8x16_eq(t, m);
894 Строка реализации — r = wasm_v128_and(x, t);
896 Директива препроцессора — #if !defined(__INTEL_COMPILER)
897 Строка реализации — SIMDE_VECTORIZE
898 Директива препроцессора — #endif
899 Цикл — for (int i = 0 ; i < 7 ; i++) {
900 Строка реализации — t = wasm_i8x16_shr(x, 7);
901 Строка реализации — x = wasm_i8x16_add(x, x);
902 Строка реализации — t = wasm_v128_and(fgp, t);
903 Строка реализации — x = wasm_v128_xor(x, t);
904 Строка реализации — m = wasm_i8x16_add(m, m);
905 Строка реализации — t = wasm_v128_and(y, m);
906 Строка реализации — t = wasm_i8x16_eq(t, m);
907 Строка реализации — t = wasm_v128_and(x, t);
908 Строка реализации — r = wasm_v128_xor(r, t);
911 Возвращает — return simde__m128i_from_wasm_v128(r);
912 Директива препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE)
913 Строка реализации — simde__m512i r4, t4, u4;
914 Строка реализации — simde__mmask64 ma, mb;
916 Строка реализации — simde__m512i a4 = simde_mm512_broadcast_i32x4(a);
917 Строка реализации — const simde__m512i zero = simde_mm512_setzero_si512();
918 Строка реализации — simde__mmask16 m8 = simde_mm512_cmpeq_epi32_mask(zero, zero);
920 Строка реализации — const simde__m512i b4 = simde_mm512_broadcast_i32x4(b);
922 Строка реализации — simde__m512i bits = simde_mm512_set_epi64(0x4040404040404040,
923 Строка реализации — 0x4040404040404040,
924 Строка реализации — 0x1010101010101010,
925 Строка реализации — 0x1010101010101010,
926 Строка реализации — 0x0404040404040404,
927 Строка реализации — 0x0404040404040404,
928 Строка реализации — 0x0101010101010101,
929 Строка реализации — 0x0101010101010101);
931 Строка реализации — const simde__m512i fgp = simde_mm512_set1_epi8(SIMDE_X86_GFNI_FGP);
933 Цикл — for (int i = 0 ; i < 3 ; i++) {
934 Строка реализации — m8 = simde_kshiftli_mask16(m8, 4);
936 Строка реализации — ma = simde_mm512_cmplt_epi8_mask(a4, zero);
937 Строка реализации — u4 = simde_mm512_add_epi8(a4, a4);
938 Строка реализации — t4 = simde_mm512_maskz_mov_epi8(ma, fgp);
939 Строка реализации — u4 = simde_mm512_xor_epi32(u4, t4);
941 Строка реализации — ma = simde_mm512_cmplt_epi8_mask(u4, zero);
942 Строка реализации — u4 = simde_mm512_add_epi8(u4, u4);
943 Строка реализации — t4 = simde_mm512_maskz_mov_epi8(ma, fgp);
944 Строка реализации — a4 = simde_mm512_mask_xor_epi32(a4, m8, u4, t4);
947 Строка реализации — mb = simde_mm512_test_epi8_mask(b4, bits);
948 Строка реализации — bits = simde_mm512_add_epi8(bits, bits);
949 Строка реализации — ma = simde_mm512_cmplt_epi8_mask(a4, zero);
950 Строка реализации — r4 = simde_mm512_maskz_mov_epi8(mb, a4);
951 Строка реализации — mb = simde_mm512_test_epi8_mask(b4, bits);
952 Строка реализации — a4 = simde_mm512_add_epi8(a4, a4);
953 Строка реализации — t4 = simde_mm512_maskz_mov_epi8(ma, fgp);
954 Строка реализации — a4 = simde_mm512_xor_si512(a4, t4);
955 Строка реализации — t4 = simde_mm512_maskz_mov_epi8(mb, a4);
956 Строка реализации — r4 = simde_mm512_xor_si512(r4, t4);
958 Строка реализации — r4 = simde_mm512_xor_si512(r4, simde_mm512_shuffle_i32x4(r4, r4, (1 << 6) + (0 << 4) + (3 << 2) + 2));
959 Строка реализации — r4 = simde_mm512_xor_si512(r4, simde_mm512_shuffle_i32x4(r4, r4, (0 << 6) + (3 << 4) + (2 << 2) + 1));
961 Возвращает — return simde_mm512_extracti32x4_epi32(r4, 0);
962 Директива препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
963 Строка реализации — simde__m256i r2, t2;
964 Строка реализации — simde__m256i a2 = simde_mm256_broadcastsi128_si256(a);
965 Строка реализации — const simde__m256i zero = simde_mm256_setzero_si256();
966 Строка реализации — const simde__m256i fgp = simde_mm256_set1_epi8(SIMDE_X86_GFNI_FGP);
967 Строка реализации — const simde__m256i ones = simde_mm256_set1_epi8(0x01);
968 Строка реализации — simde__m256i b2 = simde_mm256_set_m128i(simde_mm_srli_epi64(b, 4), b);
970 Цикл — for (int i = 0 ; i < 4 ; i++) {
971 Строка реализации — t2 = simde_mm256_cmpgt_epi8(zero, a2);
972 Строка реализации — t2 = simde_mm256_and_si256(fgp, t2);
973 Строка реализации — a2 = simde_mm256_add_epi8(a2, a2);
974 Строка реализации — a2 = simde_mm256_xor_si256(a2, t2);
977 Строка реализации — a2 = simde_mm256_inserti128_si256(a2, a, 0);
979 Строка реализации — t2 = simde_mm256_and_si256(b2, ones);
980 Строка реализации — t2 = simde_mm256_cmpeq_epi8(t2, ones);
981 Строка реализации — r2 = simde_mm256_and_si256(a2, t2);
983 Директива препроцессора — #if !defined(__INTEL_COMPILER)
984 Строка реализации — SIMDE_VECTORIZE
985 Директива препроцессора — #endif
986 Цикл — for (int i = 0 ; i < 3 ; i++) {
987 Строка реализации — t2 = simde_mm256_cmpgt_epi8(zero, a2);
988 Строка реализации — t2 = simde_mm256_and_si256(fgp, t2);
989 Строка реализации — a2 = simde_mm256_add_epi8(a2, a2);
990 Строка реализации — a2 = simde_mm256_xor_si256(a2, t2);
991 Строка реализации — b2 = simde_mm256_srli_epi64(b2, 1);
992 Строка реализации — t2 = simde_mm256_and_si256(b2, ones);
993 Строка реализации — t2 = simde_mm256_cmpeq_epi8(t2, ones);
994 Строка реализации — t2 = simde_mm256_and_si256(a2, t2);
995 Строка реализации — r2 = simde_mm256_xor_si256(r2, t2);
998 Возвращает — return simde_mm_xor_si128(simde_mm256_extracti128_si256(r2, 1),
999 Строка реализации — simde_mm256_extracti128_si256(r2, 0));
1000 Директива препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
1001 Строка реализации — simde__m128i r, t;
1002 Строка реализации — const simde__m128i zero = simde_mm_setzero_si128();
1003 Строка реализации — const simde__m128i ones = simde_mm_set1_epi8(0x01);
1005 Строка реализации — const simde__m128i fgp = simde_mm_set1_epi8(SIMDE_X86_GFNI_FGP);
1007 Строка реализации — t = simde_mm_and_si128(b, ones);
1008 Строка реализации — t = simde_mm_cmpeq_epi8(t, ones);
1009 Строка реализации — r = simde_mm_and_si128(a, t);
1011 Директива препроцессора — #if !defined(__INTEL_COMPILER)
1012 Строка реализации — SIMDE_VECTORIZE
1013 Директива препроцессора — #endif
1014 Цикл — for (int i = 0 ; i < 7 ; i++) {
1015 Строка реализации — t = simde_mm_cmpgt_epi8(zero, a);
1016 Строка реализации — t = simde_mm_and_si128(fgp, t);
1017 Строка реализации — a = simde_mm_add_epi8(a, a);
1018 Строка реализации — a = simde_mm_xor_si128(a, t);
1019 Строка реализации — b = simde_mm_srli_epi64(b, 1);
1020 Строка реализации — t = simde_mm_and_si128(b, ones);
1021 Строка реализации — t = simde_mm_cmpeq_epi8(t, ones);
1022 Строка реализации — t = simde_mm_and_si128(a, t);
1023 Строка реализации — r = simde_mm_xor_si128(r, t);
1026 Возвращает — return r;
1027 Директива препроцессора — #else
1028 Строка реализации — simde__m128i_private
1029 Строка реализации — r_,
1030 Строка реализации — a_ = simde__m128i_to_private(a),
1031 Строка реализации — b_ = simde__m128i_to_private(b);
1033 Строка реализации — const uint8_t fgp = SIMDE_X86_GFNI_FGP;
1035 Директива препроцессора — #if !defined(__INTEL_COMPILER)
1036 Строка реализации — SIMDE_VECTORIZE
1037 Директива препроцессора — #endif
1038 Цикл — for (size_t i = 0 ; i < (sizeof(r_.u8) / sizeof(r_.u8[0])) ; i++) {
1039 Строка реализации — r_.u8[i] = 0;
1040 Условие цикла — while ((a_.u8[i] != 0) && (b_.u8[i] != 0)) {
1041 Условие в исходнике — if (b_.u8[i] & 1)
1042 Строка реализации — r_.u8[i] ^= a_.u8[i];
1044 Условие в исходнике — if (a_.u8[i] & 0x80)
1045 Строка реализации — a_.u8[i] = HEDLEY_STATIC_CAST(uint8_t, (a_.u8[i] << 1) ^ fgp);
1046 Альтернативная ветвь — else
1047 Строка реализации — a_.u8[i] <<= 1;
1049 Строка реализации — b_.u8[i] >>= 1;
1053 Возвращает — return simde__m128i_from_private(r_);
1054 Директива препроцессора — #endif
```

<a id="sym-2104873"></a>

## simde_mm256_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1063 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_gf2p8mul_epi8(simde__m256i a,simde__m256i b)
```

AST с фрагментами · строки 1063–1148

```
1064 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && (defined(SIMDE_X86_AVX512VL_NATIVE) || (defined(SIMDE_X86_AVX_NATIVE) && !defined(SIMDE_X86_AVX512F_NATIVE)))
1065   Возвращает _mm256_gf2p8mul_epi8(a, b)
1066   Ветка препроцессора — #elif !defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
1067     Объявляет — simde__mmask64 ma, mb;
1068     Объявляет — simde__m512i r, t, s;
1069     Объявляет — simde__m512i a2 = simde_mm512_broadcast_i64x4(a);
1070     Объявляет — const simde__m512i zero = simde_mm512_setzero_si512();
1072     Объявляет — const simde__m512i fgp = simde_mm512_set1_epi8(SIMDE_X86_GFNI_FGP);
1074     Записывает в s значение simde_mm512_set1_epi8(0x01)
1076     Цикл — for (int i = 0 ; i < 4 ; i++)
1077       Записывает в ma значение simde_mm512_cmplt_epi8_mask(a2, zero)
1078       Записывает в a2 значение simde_mm512_add_epi8(a2, a2)
1079       Записывает в t значение simde_mm512_xor_si512(a2, fgp)
1080       Записывает в a2 значение simde_mm512_mask_mov_epi8(a2, ma, t)
1083     Объявляет — simde__m512i b2 = simde_mm512_inserti64x4(zero, simde_mm256_srli_epi64(b, 4), 1);
1084     Записывает в b2 значение simde_mm512_inserti64x4(b2, b, 0)
1085     Записывает в a2 значение simde_mm512_inserti64x4(a2, a, 0)
1087     Записывает в mb значение simde_mm512_test_epi8_mask(b2, s)
1088     Записывает в r значение simde_mm512_maskz_mov_epi8(mb, a2)
1090     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
1091       Операция — SIMDE_VECTORIZE
1093     Цикл — for (int i = 0 ; i < 3 ; i++)
1094       Записывает в ma значение simde_mm512_cmplt_epi8_mask(a2, zero)
1095       Записывает в s значение simde_mm512_add_epi8(s, s)
1096       Записывает в mb значение simde_mm512_test_epi8_mask(b2, s)
1097       Записывает в a2 значение simde_mm512_add_epi8(a2, a2)
1098       Записывает в t значение simde_mm512_maskz_mov_epi8(ma, fgp)
1099       Записывает в a2 значение simde_mm512_xor_si512(a2, t)
1100       Записывает в t значение simde_mm512_maskz_mov_epi8(mb, a2)
1101       Записывает в r значение simde_mm512_xor_si512(r, t)
1104     Возвращает simde_mm256_xor_si256(simde_mm512_extracti64x4_epi64(r, 1), simde_mm512_extracti64x4_epi64(r, 0))
1106     Ветка препроцессора — #elif !defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX2_NATIVE)
1107       Объявляет — simde__m256i r, t;
1108       Объявляет — const simde__m256i zero = simde_mm256_setzero_si256();
1109       Объявляет — const simde__m256i ones = simde_mm256_set1_epi8(0x01);
1111       Объявляет — const simde__m256i fgp = simde_mm256_set1_epi8(SIMDE_X86_GFNI_FGP);
1113       Записывает в t значение simde_mm256_and_si256(b, ones)
1114       Записывает в t значение simde_mm256_cmpeq_epi8(t, ones)
1115       Записывает в r значение simde_mm256_and_si256(a, t)
1117       Ветка препроцессора — #if !defined(__INTEL_COMPILER)
1118         Операция — SIMDE_VECTORIZE
1120       Цикл — for (int i = 0 ; i < 7 ; i++)
1121         Записывает в t значение simde_mm256_cmpgt_epi8(zero, a)
1122         Записывает в t значение simde_mm256_and_si256(fgp, t)
1123         Записывает в a значение simde_mm256_add_epi8(a, a)
1124         Записывает в a значение simde_mm256_xor_si256(a, t)
1125         Записывает в b значение simde_mm256_srli_epi64(b, 1)
1126         Записывает в t значение simde_mm256_and_si256(b, ones)
1127         Записывает в t значение simde_mm256_cmpeq_epi8(t, ones)
1128         Записывает в t значение simde_mm256_and_si256(a, t)
1129         Записывает в r значение simde_mm256_xor_si256(r, t)
1132       Возвращает r
1133       Ветка препроцессора — #else
1134         Объявляет — simde__m256i_private r_, a_ = simde__m256i_to_private(a), b_ = simde__m256i_to_private(b);
1139         Ветка препроцессора — #if !defined(__INTEL_COMPILER)
1140           Операция — SIMDE_VECTORIZE
1142         Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1143           Записывает в r_.m128i[i] значение simde_mm_gf2p8mul_epi8(a_.m128i[i], b_.m128i[i])
1146         Возвращает simde__m256i_from_private(r_)
```

<a id="sym-2104874"></a>

## simde_mm512_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1156 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_gf2p8mul_epi8(simde__m512i a,simde__m512i b)
```

AST с фрагментами · строки 1156–1201

```
1157 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
1158   Возвращает _mm512_gf2p8mul_epi8(a, b)
1159   Ветка препроцессора — #elif !defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
1160     Объявляет — simde__m512i r, s, t;
1161     Объявляет — simde__mmask64 ma, mb;
1162     Объявляет — const simde__m512i zero = simde_mm512_setzero_si512();
1164     Объявляет — const simde__m512i fgp = simde_mm512_set1_epi8(SIMDE_X86_GFNI_FGP);
1166     Записывает в s значение simde_mm512_set1_epi8(0x01)
1168     Записывает в mb значение simde_mm512_test_epi8_mask(b, s)
1169     Записывает в r значение simde_mm512_maskz_mov_epi8(mb, a)
1171     Ветка препроцессора — #if !defined(__INTEL_COMPILER)
1172       Операция — SIMDE_VECTORIZE
1174     Цикл — for (int i = 0 ; i < 7 ; i++)
1175       Записывает в ma значение simde_mm512_cmplt_epi8_mask(a, zero)
1176       Записывает в s значение simde_mm512_add_epi8(s, s)
1177       Записывает в mb значение simde_mm512_test_epi8_mask(b, s)
1178       Записывает в a значение simde_mm512_add_epi8(a, a)
1179       Записывает в t значение simde_mm512_maskz_mov_epi8(ma, fgp)
1180       Записывает в a значение simde_mm512_xor_si512(a, t)
1181       Записывает в t значение simde_mm512_maskz_mov_epi8(mb, a)
1182       Записывает в r значение simde_mm512_xor_si512(r, t)
1185     Возвращает r
1186     Ветка препроцессора — #else
1187       Объявляет — simde__m512i_private r_, a_ = simde__m512i_to_private(a), b_ = simde__m512i_to_private(b);
1192       Ветка препроцессора — #if !defined(__INTEL_COMPILER)
1193         Операция — SIMDE_VECTORIZE
1195       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128i) / sizeof(r_.m128i[0])) ; i++)
1196         Записывает в r_.m128i[i] значение simde_mm_gf2p8mul_epi8(a_.m128i[i], b_.m128i[i])
1199       Возвращает simde__m512i_from_private(r_)
```

<a id="sym-2104875"></a>

## simde_mm_mask_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_mask_gf2p8mul_epi8(simde__m128i src,simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 1209–1215

```
1210 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1211   Возвращает _mm_mask_gf2p8mul_epi8(src, k, a, b)
1212   Ветка препроцессора — #else
1213     Возвращает simde_mm_mask_mov_epi8(src, k, simde_mm_gf2p8mul_epi8(a, b))
```

<a id="sym-2104876"></a>

## simde_mm256_mask_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_mask_gf2p8mul_epi8(simde__m256i src,simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 1223–1229

```
1224 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1225   Возвращает _mm256_mask_gf2p8mul_epi8(src, k, a, b)
1226   Ветка препроцессора — #else
1227     Возвращает simde_mm256_mask_mov_epi8(src, k, simde_mm256_gf2p8mul_epi8(a, b))
```

<a id="sym-2104877"></a>

## simde_mm512_mask_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_mask_gf2p8mul_epi8(simde__m512i src,simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 1237–1243

```
1238 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
1239   Возвращает _mm512_mask_gf2p8mul_epi8(src, k, a, b)
1240   Ветка препроцессора — #else
1241     Возвращает simde_mm512_mask_mov_epi8(src, k, simde_mm512_gf2p8mul_epi8(a, b))
```

<a id="sym-2104878"></a>

## simde_mm_maskz_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maskz_gf2p8mul_epi8(simde__mmask16 k,simde__m128i a,simde__m128i b)
```

AST · строки 1251–1257

```
1252 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1253   Возвращает _mm_maskz_gf2p8mul_epi8(k, a, b)
1254   Ветка препроцессора — #else
1255     Возвращает simde_mm_maskz_mov_epi8(k, simde_mm_gf2p8mul_epi8(a, b))
```

<a id="sym-2104879"></a>

## simde_mm256_maskz_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1265 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256i simde_mm256_maskz_gf2p8mul_epi8(simde__mmask32 k,simde__m256i a,simde__m256i b)
```

AST · строки 1265–1271

```
1266 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1267   Возвращает _mm256_maskz_gf2p8mul_epi8(k, a, b)
1268   Ветка препроцессора — #else
1269     Возвращает simde_mm256_maskz_mov_epi8(k, simde_mm256_gf2p8mul_epi8(a, b))
```

<a id="sym-2104880"></a>

## simde_mm512_maskz_gf2p8mul_epi8

Source/ThirdParty/simde/include/simde/x86/gfni.h, строка 1279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m512i simde_mm512_maskz_gf2p8mul_epi8(simde__mmask64 k,simde__m512i a,simde__m512i b)
```

AST · строки 1279–1285

```
1280 Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE) && defined(SIMDE_X86_AVX512F_NATIVE)
1281   Возвращает _mm512_maskz_gf2p8mul_epi8(k, a, b)
1282   Ветка препроцессора — #else
1283     Возвращает simde_mm512_maskz_mov_epi8(k, simde_mm512_gf2p8mul_epi8(a, b))
```

<a id="sym-2104881"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 127 · prototype

```
HEDLEY_STATIC_ASSERT (==8,"simde__m64 is not 8-byte aligned") SIMDE_ALIGN_OF(simde__m64)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104882"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 128 · prototype

```
HEDLEY_STATIC_ASSERT (==8,"simde__m64_private is not 8-byte aligned") SIMDE_ALIGN_OF(simde__m64_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104883"></a>

## simde__m64_from_private

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde__m64_from_private(simde__m64_private v)
```

AST · строки 133–137

```
134 Объявляет — simde__m64 r;
135 Вызывает simde_memcpy(&r, &v, sizeof(r))
136 Возвращает r
```

<a id="sym-2104884"></a>

## simde__m64_to_private

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64_private simde__m64_to_private(simde__m64 v)
```

AST · строки 141–145

```
142 Объявляет — simde__m64_private r;
143 Вызывает simde_memcpy(&r, &v, sizeof(r))
144 Возвращает r
```

<a id="sym-2104885"></a>

## SIMDE_X86_GENERATE_CONVERSION_FUNCTION

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 164 · function

```
SIMDE_X86_GENERATE_CONVERSION_FUNCTION(m64,int8x8_t,neon,i8)
```

Границы Ctags с фрагментами · строки 164–211

```
189 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
190   Возвращает _mm_add_pi8(a, b)
191   Ветка препроцессора — #else
192     Объявляет — simde__m64_private r_;
193     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
194     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
196     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197       Записывает в r_.neon_i8 значение vadd_s8(a_.neon_i8, b_.neon_i8)
198       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
199         Записывает в r_.mmi_i8 значение paddb_s(a_.mmi_i8, b_.mmi_i8)
200         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
201           Записывает в r_.i8 значение a_.i8 + b_.i8
202           Ветка препроцессора — #else
203             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
204             Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
204             Фрагмент с неоднозначным синтаксисом — i++)
205             Записывает в r_.i8[i] значение a_.i8[i] + b_.i8[i]
209     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104886"></a>

## simde_mm_add_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 220 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_add_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 220–243

```
221 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
222   Возвращает _mm_add_pi16(a, b)
223   Ветка препроцессора — #else
224     Объявляет — simde__m64_private r_;
225     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
226     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
228     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
229       Записывает в r_.neon_i16 значение vadd_s16(a_.neon_i16, b_.neon_i16)
230       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
231         Записывает в r_.mmi_i16 значение paddh_s(a_.mmi_i16, b_.mmi_i16)
232         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
233           Записывает в r_.i16 значение a_.i16 + b_.i16
234           Ветка препроцессора — #else
235             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
236             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
236             Фрагмент с неоднозначным синтаксисом — i++)
237             Записывает в r_.i16[i] значение a_.i16[i] + b_.i16[i]
241     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104887"></a>

## simde_mm_add_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_add_pi32(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 252–275

```
253 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
254   Возвращает _mm_add_pi32(a, b)
255   Ветка препроцессора — #else
256     Объявляет — simde__m64_private r_;
257     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
258     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
260     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
261       Записывает в r_.neon_i32 значение vadd_s32(a_.neon_i32, b_.neon_i32)
262       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
263         Записывает в r_.mmi_i32 значение paddw_s(a_.mmi_i32, b_.mmi_i32)
264         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
265           Записывает в r_.i32 значение a_.i32 + b_.i32
266           Ветка препроцессора — #else
267             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
268             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
268             Фрагмент с неоднозначным синтаксисом — i++)
269             Записывает в r_.i32[i] значение a_.i32[i] + b_.i32[i]
273     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104888"></a>

## simde_mm_adds_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_adds_pi8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 284–312

```
285 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
286   Возвращает _mm_adds_pi8(a, b)
287   Ветка препроцессора — #else
288     Объявляет — simde__m64_private r_, a_ = simde__m64_to_private(a), b_ = simde__m64_to_private(b);
293     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
294       Записывает в r_.neon_i8 значение vqadd_s8(a_.neon_i8, b_.neon_i8)
295       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
296         Записывает в r_.mmi_i8 значение paddsb(a_.mmi_i8, b_.mmi_i8)
297         Ветка препроцессора — #else
298           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
299           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
299           Фрагмент с неоднозначным синтаксисом — i++)
300           Если ((((b_.i8[i]) > 0) && ((a_.i8[i]) > (INT8_MAX - (b_.i8[i])))))
301             Записывает в r_.i8[i] значение INT8_MAX
302           Иначе
302             Если ((((b_.i8[i]) < 0) && ((a_.i8[i]) < (INT8_MIN - (b_.i8[i])))))
303               Записывает в r_.i8[i] значение INT8_MIN
304             Иначе
305               Записывает в r_.i8[i] значение (a_.i8[i]) + (b_.i8[i])
310     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104889"></a>

## simde_mm_adds_pu8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 321 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_adds_pu8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 321–346

```
322 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
323   Возвращает _mm_adds_pu8(a, b)
324   Ветка препроцессора — #else
325     Объявляет — simde__m64_private r_;
326     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
327     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
329     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
330       Записывает в r_.neon_u8 значение vqadd_u8(a_.neon_u8, b_.neon_u8)
331       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
332         Записывает в r_.mmi_u8 значение paddusb(a_.mmi_u8, b_.mmi_u8)
333         Ветка препроцессора — #else
334           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
335           Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
335           Фрагмент с неоднозначным синтаксисом — i++)
336           Объявляет — const uint_fast16_t x = HEDLEY_STATIC_CAST(uint_fast16_t, a_.u8[i]) + HEDLEY_STATIC_CAST(uint_fast16_t, b_.u8[i]);
337           Если (x > UINT8_MAX)
338             Записывает в r_.u8[i] значение UINT8_MAX
339           Иначе
340             Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, x)
344     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104890"></a>

## simde_mm_adds_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 355 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_adds_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 355–382

```
356 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
357   Возвращает _mm_adds_pi16(a, b)
358   Ветка препроцессора — #else
359     Объявляет — simde__m64_private r_;
360     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
361     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
363     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
364       Записывает в r_.neon_i16 значение vqadd_s16(a_.neon_i16, b_.neon_i16)
365       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
366         Записывает в r_.mmi_i16 значение paddsh(a_.mmi_i16, b_.mmi_i16)
367         Ветка препроцессора — #else
368           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
369           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
369           Фрагмент с неоднозначным синтаксисом — i++)
370           Если ((((b_.i16[i]) > 0) && ((a_.i16[i]) > (INT16_MAX - (b_.i16[i])))))
371             Записывает в r_.i16[i] значение INT16_MAX
372           Иначе
372             Если ((((b_.i16[i]) < 0) && ((a_.i16[i]) < (SHRT_MIN - (b_.i16[i])))))
373               Записывает в r_.i16[i] значение SHRT_MIN
374             Иначе
375               Записывает в r_.i16[i] значение (a_.i16[i]) + (b_.i16[i])
380     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104891"></a>

## simde_mm_adds_pu16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_adds_pu16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 391–416

```
392 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
393   Возвращает _mm_adds_pu16(a, b)
394   Ветка препроцессора — #else
395     Объявляет — simde__m64_private r_;
396     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
397     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
399     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
400       Записывает в r_.neon_u16 значение vqadd_u16(a_.neon_u16, b_.neon_u16)
401       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
402         Записывает в r_.mmi_u16 значение paddush(a_.mmi_u16, b_.mmi_u16)
403         Ветка препроцессора — #else
404           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
405           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
405           Фрагмент с неоднозначным синтаксисом — i++)
406           Объявляет — const uint32_t x = a_.u16[i] + b_.u16[i];
407           Если (x > UINT16_MAX)
408             Записывает в r_.u16[i] значение UINT16_MAX
409           Иначе
410             Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, x)
414     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104892"></a>

## simde_mm_and_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 425 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_and_si64(simde__m64 a,simde__m64 b)
```

AST · строки 425–443

```
426 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
427   Возвращает _mm_and_si64(a, b)
428   Ветка препроцессора — #else
429     Объявляет — simde__m64_private r_;
430     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
431     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
433     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
434       Записывает в r_.neon_i32 значение vand_s32(a_.neon_i32, b_.neon_i32)
435       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
436         Записывает в r_.i64 значение a_.i64 & b_.i64
437         Ветка препроцессора — #else
438           Записывает в r_.i64[0] значение a_.i64[0] & b_.i64[0]
441     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104893"></a>

## simde_mm_andnot_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 452 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_andnot_si64(simde__m64 a,simde__m64 b)
```

AST · строки 452–472

```
453 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
454   Возвращает _mm_andnot_si64(a, b)
455   Ветка препроцессора — #else
456     Объявляет — simde__m64_private r_;
457     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
458     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
460     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
461       Записывает в r_.neon_i32 значение vbic_s32(b_.neon_i32, a_.neon_i32)
462       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
463         Записывает в r_.mmi_i32 значение pandn_sw(a_.mmi_i32, b_.mmi_i32)
464         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
465           Записывает в r_.i32f значение ~a_.i32f & b_.i32f
466           Ветка препроцессора — #else
467             Записывает в r_.u64[0] значение (~(a_.u64[0])) & (b_.u64[0])
470     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104894"></a>

## simde_mm_cmpeq_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 481 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cmpeq_pi8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 481–502

```
482 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
483   Возвращает _mm_cmpeq_pi8(a, b)
484   Ветка препроцессора — #else
485     Объявляет — simde__m64_private r_;
486     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
487     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
489     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
490       Записывает в r_.neon_u8 значение vceq_s8(a_.neon_i8, b_.neon_i8)
491       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
492         Записывает в r_.mmi_i8 значение pcmpeqb_s(a_.mmi_i8, b_.mmi_i8)
493         Ветка препроцессора — #else
494           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
495           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
495           Фрагмент с неоднозначным синтаксисом — i++)
496           Записывает в r_.i8[i] значение (a_.i8[i] == b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
500     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104895"></a>

## simde_mm_cmpeq_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 511 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cmpeq_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 511–532

```
512 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
513   Возвращает _mm_cmpeq_pi16(a, b)
514   Ветка препроцессора — #else
515     Объявляет — simde__m64_private r_;
516     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
517     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
519     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
520       Записывает в r_.neon_u16 значение vceq_s16(a_.neon_i16, b_.neon_i16)
521       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
522         Записывает в r_.mmi_i16 значение pcmpeqh_s(a_.mmi_i16, b_.mmi_i16)
523         Ветка препроцессора — #else
524           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
525           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
525           Фрагмент с неоднозначным синтаксисом — i++)
526           Записывает в r_.i16[i] значение (a_.i16[i] == b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
530     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104896"></a>

## simde_mm_cmpeq_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 541 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cmpeq_pi32(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 541–562

```
542 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
543   Возвращает _mm_cmpeq_pi32(a, b)
544   Ветка препроцессора — #else
545     Объявляет — simde__m64_private r_;
546     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
547     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
549     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
550       Записывает в r_.neon_u32 значение vceq_s32(a_.neon_i32, b_.neon_i32)
551       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
552         Записывает в r_.mmi_i32 значение pcmpeqw_s(a_.mmi_i32, b_.mmi_i32)
553         Ветка препроцессора — #else
554           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
555           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
555           Фрагмент с неоднозначным синтаксисом — i++)
556           Записывает в r_.i32[i] значение (a_.i32[i] == b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
560     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104897"></a>

## simde_mm_cmpgt_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 571 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cmpgt_pi8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 571–592

```
572 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
573   Возвращает _mm_cmpgt_pi8(a, b)
574   Ветка препроцессора — #else
575     Объявляет — simde__m64_private r_;
576     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
577     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
579     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
580       Записывает в r_.neon_u8 значение vcgt_s8(a_.neon_i8, b_.neon_i8)
581       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
582         Записывает в r_.mmi_i8 значение pcmpgtb_s(a_.mmi_i8, b_.mmi_i8)
583         Ветка препроцессора — #else
584           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
585           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
585           Фрагмент с неоднозначным синтаксисом — i++)
586           Записывает в r_.i8[i] значение (a_.i8[i] > b_.i8[i]) ? ~INT8_C(0) : INT8_C(0)
590     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104898"></a>

## simde_mm_cmpgt_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 601 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cmpgt_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 601–622

```
602 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
603   Возвращает _mm_cmpgt_pi16(a, b)
604   Ветка препроцессора — #else
605     Объявляет — simde__m64_private r_;
606     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
607     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
609     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
610       Записывает в r_.neon_u16 значение vcgt_s16(a_.neon_i16, b_.neon_i16)
611       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
612         Записывает в r_.mmi_i16 значение pcmpgth_s(a_.mmi_i16, b_.mmi_i16)
613         Ветка препроцессора — #else
614           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
615           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
615           Фрагмент с неоднозначным синтаксисом — i++)
616           Записывает в r_.i16[i] значение (a_.i16[i] > b_.i16[i]) ? ~INT16_C(0) : INT16_C(0)
620     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104899"></a>

## simde_mm_cmpgt_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 631 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cmpgt_pi32(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 631–652

```
632 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
633   Возвращает _mm_cmpgt_pi32(a, b)
634   Ветка препроцессора — #else
635     Объявляет — simde__m64_private r_;
636     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
637     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
639     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
640       Записывает в r_.neon_u32 значение vcgt_s32(a_.neon_i32, b_.neon_i32)
641       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
642         Записывает в r_.mmi_i32 значение pcmpgtw_s(a_.mmi_i32, b_.mmi_i32)
643         Ветка препроцессора — #else
644           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
645           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
645           Фрагмент с неоднозначным синтаксисом — i++)
646           Записывает в r_.i32[i] значение (a_.i32[i] > b_.i32[i]) ? ~INT32_C(0) : INT32_C(0)
650     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104900"></a>

## simde_mm_cvtm64_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 661 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_mm_cvtm64_si64(simde__m64 a)
```

AST с фрагментами · строки 661–678

```
662 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && defined(SIMDE_ARCH_AMD64) && !defined(__PGI)
663   Возвращает _mm_cvtm64_si64(a)
664   Ветка препроцессора — #else
665     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
667     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
668       Объявляет — HEDLEY_DIAGNOSTIC_PUSH #if HEDLEY_HAS_WARNING("-Wvector-conversion") && SIMDE_DETECT_CLANG_VERSION_NOT(10,0,0)
670       Операция — #pragma clang diagnostic ignored "-Wvector-conversion"
672     Возвращает vget_lane_s64(a_.neon_i64, 0)
673     Фрагмент с неоднозначным синтаксисом — HEDLEY_DIAGNOSTIC_POP #else
675     Возвращает a_.i64[0]
677 Операция — #endif
```

<a id="sym-2104901"></a>

## simde_mm_cvtsi32_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 687 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cvtsi32_si64(int32_t a)
```

AST · строки 687–703

```
688 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
689   Возвращает _mm_cvtsi32_si64(a)
690   Ветка препроцессора — #else
691     Объявляет — simde__m64_private r_;
693     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
694       Объявляет — const int32_t av[2] = { a, 0 };
695       Записывает в r_.neon_i32 значение vld1_s32(av)
696       Ветка препроцессора — #else
697         Записывает в r_.i32[0] значение a
698         Записывает в r_.i32[1] значение 0
701     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104902"></a>

## simde_mm_cvtsi64_m64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 712 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_cvtsi64_m64(int64_t a)
```

AST · строки 712–726

```
713 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && defined(SIMDE_ARCH_AMD64) && !defined(__PGI)
714   Возвращает _mm_cvtsi64_m64(a)
715   Ветка препроцессора — #else
716     Объявляет — simde__m64_private r_;
718     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
719       Записывает в r_.neon_i64 значение vld1_s64(&a)
720       Ветка препроцессора — #else
721         Записывает в r_.i64[0] значение a
724     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104903"></a>

## simde_mm_cvtsi64_si32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 735 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_mm_cvtsi64_si32(simde__m64 a)
```

AST с фрагментами · строки 735–752

```
736 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
737   Возвращает _mm_cvtsi64_si32(a)
738   Ветка препроцессора — #else
739     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
741     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
742       Объявляет — HEDLEY_DIAGNOSTIC_PUSH #if HEDLEY_HAS_WARNING("-Wvector-conversion") && SIMDE_DETECT_CLANG_VERSION_NOT(10,0,0)
744       Операция — #pragma clang diagnostic ignored "-Wvector-conversion"
746     Возвращает vget_lane_s32(a_.neon_i32, 0)
747     Фрагмент с неоднозначным синтаксисом — HEDLEY_DIAGNOSTIC_POP #else
749     Возвращает a_.i32[0]
751 Операция — #endif
```

<a id="sym-2104904"></a>

## simde_mm_empty

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 759 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm_empty(void)
```

AST · строки 759–765

```
760 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
761   Вызывает _mm_empty()
762   Ветка препроцессора — #else
```

<a id="sym-2104905"></a>

## simde_mm_madd_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 774 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_madd_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 774–796

```
775 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
776   Возвращает _mm_madd_pi16(a, b)
777   Ветка препроцессора — #else
778     Объявляет — simde__m64_private r_;
779     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
780     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
782     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
783       Объявляет — int32x4_t i1 = vmull_s16(a_.neon_i16, b_.neon_i16);
784       Записывает в r_.neon_i32 значение vpadd_s32(vget_low_s32(i1), vget_high_s32(i1))
785       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
786         Записывает в r_.mmi_i32 значение pmaddhw(a_.mmi_i16, b_.mmi_i16)
787         Ветка препроцессора — #else
788           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
789           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
789           Фрагмент с неоднозначным синтаксисом — i += 2)
790           Записывает в r_.i32[i / 2] значение (a_.i16[i] * b_.i16[i]) + (a_.i16[i + 1] * b_.i16[i + 1])
794     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104906"></a>

## simde_mm_mulhi_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 805 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_mulhi_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 805–829

```
806 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
807   Возвращает _mm_mulhi_pi16(a, b)
808   Ветка препроцессора — #else
809     Объявляет — simde__m64_private r_;
810     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
811     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
813     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
814       Объявляет — const int32x4_t t1 = vmull_s16(a_.neon_i16, b_.neon_i16);
815       Объявляет — const uint32x4_t t2 = vshrq_n_u32(vreinterpretq_u32_s32(t1), 16);
816       Объявляет — const uint16x4_t t3 = vmovn_u32(t2);
817       Записывает в r_.neon_u16 значение t3
818       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
819         Записывает в r_.mmi_i16 значение pmulhh(a_.mmi_i16, b_.mmi_i16)
820         Ветка препроцессора — #else
821           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
822           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
822           Фрагмент с неоднозначным синтаксисом — i++)
823           Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, ((a_.i16[i] * b_.i16[i]) >> 16))
827     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104907"></a>

## simde_mm_mullo_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 838 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_mullo_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 838–861

```
839 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
840   Возвращает _mm_mullo_pi16(a, b)
841   Ветка препроцессора — #else
842     Объявляет — simde__m64_private r_;
843     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
844     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
846     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
847       Объявляет — const int32x4_t t1 = vmull_s16(a_.neon_i16, b_.neon_i16);
848       Объявляет — const uint16x4_t t2 = vmovn_u32(vreinterpretq_u32_s32(t1));
849       Записывает в r_.neon_u16 значение t2
850       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
851         Записывает в r_.mmi_i16 значение pmullh(a_.mmi_i16, b_.mmi_i16)
852         Ветка препроцессора — #else
853           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
854           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
854           Фрагмент с неоднозначным синтаксисом — i++)
855           Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, ((a_.i16[i] * b_.i16[i]) & 0xffff))
859     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104908"></a>

## simde_mm_or_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 870 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_or_si64(simde__m64 a,simde__m64 b)
```

AST · строки 870–888

```
871 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
872   Возвращает _mm_or_si64(a, b)
873   Ветка препроцессора — #else
874     Объявляет — simde__m64_private r_;
875     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
876     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
878     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
879       Записывает в r_.neon_i32 значение vorr_s32(a_.neon_i32, b_.neon_i32)
880       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
881         Записывает в r_.i64 значение a_.i64 | b_.i64
882         Ветка препроцессора — #else
883           Записывает в r_.i64[0] значение a_.i64[0] | b_.i64[0]
886     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104909"></a>

## simde_mm_packs_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 897 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_packs_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 897–935

```
898 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
899   Возвращает _mm_packs_pi16(a, b)
900   Ветка препроцессора — #else
901     Объявляет — simde__m64_private r_;
902     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
903     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
905     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
906       Записывает в r_.neon_i8 значение vqmovn_s16(vcombine_s16(a_.neon_i16, b_.neon_i16))
907       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
908         Записывает в r_.mmi_i8 значение packsshb(a_.mmi_i16, b_.mmi_i16)
909         Ветка препроцессора — #else
910           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
911           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
911           Фрагмент с неоднозначным синтаксисом — i++)
912           Если (a_.i16[i] < INT8_MIN)
913             Записывает в r_.i8[i] значение INT8_MIN
914           Иначе
914             Если (a_.i16[i] > INT8_MAX)
915               Записывает в r_.i8[i] значение INT8_MAX
916             Иначе
917               Записывает в r_.i8[i] значение HEDLEY_STATIC_CAST(int8_t, a_.i16[i])
921           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
922           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
922           Фрагмент с неоднозначным синтаксисом — i++)
923           Если (b_.i16[i] < INT8_MIN)
924             Записывает в r_.i8[i + 4] значение INT8_MIN
925           Иначе
925             Если (b_.i16[i] > INT8_MAX)
926               Записывает в r_.i8[i + 4] значение INT8_MAX
927             Иначе
928               Записывает в r_.i8[i + 4] значение HEDLEY_STATIC_CAST(int8_t, b_.i16[i])
933     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104910"></a>

## simde_mm_packs_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 944 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_packs_pi32(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 944–982

```
945 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
946   Возвращает _mm_packs_pi32(a, b)
947   Ветка препроцессора — #else
948     Объявляет — simde__m64_private r_;
949     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
950     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
952     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
953       Записывает в r_.neon_i16 значение vqmovn_s32(vcombine_s32(a_.neon_i32, b_.neon_i32))
954       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
955         Записывает в r_.mmi_i16 значение packsswh(a_.mmi_i32, b_.mmi_i32)
956         Ветка препроцессора — #else
957           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
958           Операция — i < (8 / sizeof(a_.i32[0]))
958           Фрагмент с неоднозначным синтаксисом — i++)
959           Если (a_.i32[i] < SHRT_MIN)
960             Записывает в r_.i16[i] значение SHRT_MIN
961           Иначе
961             Если (a_.i32[i] > INT16_MAX)
962               Записывает в r_.i16[i] значение INT16_MAX
963             Иначе
964               Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i32[i])
968           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
969           Операция — i < (8 / sizeof(b_.i32[0]))
969           Фрагмент с неоднозначным синтаксисом — i++)
970           Если (b_.i32[i] < SHRT_MIN)
971             Записывает в r_.i16[i + 2] значение SHRT_MIN
972           Иначе
972             Если (b_.i32[i] > INT16_MAX)
973               Записывает в r_.i16[i + 2] значение INT16_MAX
974             Иначе
975               Записывает в r_.i16[i + 2] значение HEDLEY_STATIC_CAST(int16_t, b_.i32[i])
980     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104911"></a>

## simde_mm_packs_pu16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 991 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_packs_pu16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 991–1044

```
992 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
993   Возвращает _mm_packs_pu16(a, b)
994   Ветка препроцессора — #else
995     Объявляет — simde__m64_private r_;
996     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
997     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
999     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1000       Объявляет — const int16x8_t t1 = vcombine_s16(a_.neon_i16, b_.neon_i16);
1003       Объявляет — const int16x8_t t2 = vandq_s16(t1, vreinterpretq_s16_u16(vcgezq_s16(t1)));
1006       Объявляет — const int16x8_t vmax = vmovq_n_s16(HEDLEY_STATIC_CAST(int16_t, UINT8_MAX));
1009       Объявляет — const int16x8_t le_max = vandq_s16(t2, vreinterpretq_s16_u16(vcleq_s16(t2, vmax)));
1010       Объявляет — const int16x8_t gt_max = vandq_s16(vmax, vreinterpretq_s16_u16(vcgtq_s16(t2, vmax)));
1013       Объявляет — const int16x8_t values = vorrq_s16(le_max, gt_max);
1015       Записывает в r_.neon_u8 значение vmovn_u16(vreinterpretq_u16_s16(values))
1016       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1017         Записывает в r_.mmi_u8 значение packushb(a_.mmi_u16, b_.mmi_u16)
1018         Ветка препроцессора — #else
1019           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1020           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1020           Фрагмент с неоднозначным синтаксисом — i++)
1021           Если (a_.i16[i] > UINT8_MAX)
1022             Записывает в r_.u8[i] значение UINT8_MAX
1023           Иначе
1023             Если (a_.i16[i] < 0)
1024               Записывает в r_.u8[i] значение 0
1025             Иначе
1026               Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.i16[i])
1030           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1031           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1031           Фрагмент с неоднозначным синтаксисом — i++)
1032           Если (b_.i16[i] > UINT8_MAX)
1033             Записывает в r_.u8[i + 4] значение UINT8_MAX
1034           Иначе
1034             Если (b_.i16[i] < 0)
1035               Записывает в r_.u8[i + 4] значение 0
1036             Иначе
1037               Записывает в r_.u8[i + 4] значение HEDLEY_STATIC_CAST(uint8_t, b_.i16[i])
1042     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104912"></a>

## simde_mm_set_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1053 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_set_pi8(int8_t e7,int8_t e6,int8_t e5,int8_t e4,int8_t e3,int8_t e2,int8_t e1,int8_t e0)
```

AST · строки 1053–1075

```
1054 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1055   Возвращает _mm_set_pi8(e7, e6, e5, e4, e3, e2, e1, e0)
1056   Ветка препроцессора — #else
1057     Объявляет — simde__m64_private r_;
1059     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1060       Объявляет — const int8_t v[sizeof(r_.i8) / sizeof(r_.i8[0])] = { e0, e1, e2, e3, e4, e5, e6, e7 };
1061       Записывает в r_.neon_i8 значение vld1_s8(v)
1062       Ветка препроцессора — #else
1063         Записывает в r_.i8[0] значение e0
1064         Записывает в r_.i8[1] значение e1
1065         Записывает в r_.i8[2] значение e2
1066         Записывает в r_.i8[3] значение e3
1067         Записывает в r_.i8[4] значение e4
1068         Записывает в r_.i8[5] значение e5
1069         Записывает в r_.i8[6] значение e6
1070         Записывает в r_.i8[7] значение e7
1073     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104913"></a>

## simde_x_mm_set_pu8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1082 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_set_pu8(uint8_t e7,uint8_t e6,uint8_t e5,uint8_t e4,uint8_t e3,uint8_t e2,uint8_t e1,uint8_t e0)
```

AST с фрагментами · строки 1082–1110

```
1083 Объявляет — simde__m64_private r_;
1085 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1086   Записывает в r_.n значение _mm_set_pi8( HEDLEY_STATIC_CAST(int8_t, e7), HEDLEY_STATIC_CAST(int8_t, e6), HEDLEY_STATIC_CAST(int8_t, e5), HEDLEY_STATIC_CAST(int8_t, e4), HEDLEY_STATIC_CAST(int8_t, e3), HEDLEY_STATIC_CAST(int8_t, e2), HEDLEY_STATIC_CAST(int8_t, e1), HEDLEY_STATIC_CAST(int8_t, e0))
1095   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1096     Объявляет — const uint8_t v[sizeof(r_.u8) / sizeof(r_.u8[0])] = { e0, e1, e2, e3, e4, e5, e6, e7 };
1097     Записывает в r_.neon_u8 значение vld1_u8(v)
1098     Ветка препроцессора — #else
1099       Записывает в r_.u8[0] значение e0
1100       Записывает в r_.u8[1] значение e1
1101       Записывает в r_.u8[2] значение e2
1102       Записывает в r_.u8[3] значение e3
1103       Записывает в r_.u8[4] значение e4
1104       Записывает в r_.u8[5] значение e5
1105       Записывает в r_.u8[6] значение e6
1106       Записывает в r_.u8[7] значение e7
1109 Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104914"></a>

## simde_mm_set_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_set_pi16(int16_t e3,int16_t e2,int16_t e1,int16_t e0)
```

AST · строки 1114–1132

```
1115 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1116   Возвращает _mm_set_pi16(e3, e2, e1, e0)
1117   Ветка препроцессора — #else
1118     Объявляет — simde__m64_private r_;
1120     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1121       Объявляет — const int16_t v[sizeof(r_.i16) / sizeof(r_.i16[0])] = { e0, e1, e2, e3 };
1122       Записывает в r_.neon_i16 значение vld1_s16(v)
1123       Ветка препроцессора — #else
1124         Записывает в r_.i16[0] значение e0
1125         Записывает в r_.i16[1] значение e1
1126         Записывает в r_.i16[2] значение e2
1127         Записывает в r_.i16[3] значение e3
1130     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104915"></a>

## simde_x_mm_set_pu16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_set_pu16(uint16_t e3,uint16_t e2,uint16_t e1,uint16_t e0)
```

AST с фрагментами · строки 1139–1160

```
1140 Объявляет — simde__m64_private r_;
1142 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1143   Записывает в r_.n значение _mm_set_pi16( HEDLEY_STATIC_CAST(int16_t, e3), HEDLEY_STATIC_CAST(int16_t, e2), HEDLEY_STATIC_CAST(int16_t, e1), HEDLEY_STATIC_CAST(int16_t, e0) )
1149   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1150     Объявляет — const uint16_t v[sizeof(r_.u16) / sizeof(r_.u16[0])] = { e0, e1, e2, e3 };
1151     Записывает в r_.neon_u16 значение vld1_u16(v)
1152     Ветка препроцессора — #else
1153       Записывает в r_.u16[0] значение e0
1154       Записывает в r_.u16[1] значение e1
1155       Записывает в r_.u16[2] значение e2
1156       Записывает в r_.u16[3] значение e3
1159 Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104916"></a>

## simde_x_mm_set_pu32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_set_pu32(uint32_t e1,uint32_t e0)
```

AST с фрагментами · строки 1164–1180

```
1165 Объявляет — simde__m64_private r_;
1167 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1168   Записывает в r_.n значение _mm_set_pi32( HEDLEY_STATIC_CAST(int32_t, e1), HEDLEY_STATIC_CAST(int32_t, e0))
1171   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1172     Объявляет — const uint32_t v[sizeof(r_.u32) / sizeof(r_.u32[0])] = { e0, e1 };
1173     Записывает в r_.neon_u32 значение vld1_u32(v)
1174     Ветка препроцессора — #else
1175       Записывает в r_.u32[0] значение e0
1176       Записывает в r_.u32[1] значение e1
1179 Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104917"></a>

## simde_mm_set_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_set_pi32(int32_t e1,int32_t e0)
```

AST · строки 1184–1198

```
1185 Объявляет — simde__m64_private r_;
1187 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1188   Записывает в r_.n значение _mm_set_pi32(e1, e0)
1189   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1190     Объявляет — const int32_t v[sizeof(r_.i32) / sizeof(r_.i32[0])] = { e0, e1 };
1191     Записывает в r_.neon_i32 значение vld1_s32(v)
1192     Ветка препроцессора — #else
1193       Записывает в r_.i32[0] значение e0
1194       Записывает в r_.i32[1] значение e1
1197 Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104918"></a>

## simde_x_mm_set_pi64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1205 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_set_pi64(int64_t e0)
```

AST · строки 1205–1216

```
1206 Объявляет — simde__m64_private r_;
1208 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1209   Объявляет — const int64_t v[sizeof(r_.i64) / sizeof(r_.i64[0])] = { e0 };
1210   Записывает в r_.neon_i64 значение vld1_s64(v)
1211   Ветка препроцессора — #else
1212     Записывает в r_.i64[0] значение e0
1215 Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104919"></a>

## simde_x_mm_set_f32x2

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_set_f32x2(simde_float32 e1,simde_float32 e0)
```

AST · строки 1221–1233

```
1222 Объявляет — simde__m64_private r_;
1224 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1225   Объявляет — const simde_float32 v[sizeof(r_.f32) / sizeof(r_.f32[0])] = { e0, e1 };
1226   Записывает в r_.neon_f32 значение vld1_f32(v)
1227   Ветка препроцессора — #else
1228     Записывает в r_.f32[0] значение e0
1229     Записывает в r_.f32[1] значение e1
1232 Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104920"></a>

## simde_mm_set1_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_set1_pi8(int8_t a)
```

AST · строки 1237–1247

```
1238 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1239   Возвращает _mm_set1_pi8(a)
1240   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1241     Объявляет — simde__m64_private r_;
1242     Записывает в r_.neon_i8 значение vmov_n_s8(a)
1243     Возвращает simde__m64_from_private(r_)
1244     Ветка препроцессора — #else
1245       Возвращает simde_mm_set_pi8(a, a, a, a, a, a, a, a)
```

<a id="sym-2104921"></a>

## simde_mm_set1_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1254 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_set1_pi16(int16_t a)
```

AST · строки 1254–1264

```
1255 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1256   Возвращает _mm_set1_pi16(a)
1257   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1258     Объявляет — simde__m64_private r_;
1259     Записывает в r_.neon_i16 значение vmov_n_s16(a)
1260     Возвращает simde__m64_from_private(r_)
1261     Ветка препроцессора — #else
1262       Возвращает simde_mm_set_pi16(a, a, a, a)
```

<a id="sym-2104922"></a>

## simde_mm_set1_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1271 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_set1_pi32(int32_t a)
```

AST · строки 1271–1281

```
1272 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1273   Возвращает _mm_set1_pi32(a)
1274   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1275     Объявляет — simde__m64_private r_;
1276     Записывает в r_.neon_i32 значение vmov_n_s32(a)
1277     Возвращает simde__m64_from_private(r_)
1278     Ветка препроцессора — #else
1279       Возвращает simde_mm_set_pi32(a, a)
```

<a id="sym-2104923"></a>

## simde_mm_setr_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_setr_pi8(int8_t e7,int8_t e6,int8_t e5,int8_t e4,int8_t e3,int8_t e2,int8_t e1,int8_t e0)
```

AST · строки 1288–1294

```
1289 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1290   Возвращает _mm_setr_pi8(e7, e6, e5, e4, e3, e2, e1, e0)
1291   Ветка препроцессора — #else
1292     Возвращает simde_mm_set_pi8(e0, e1, e2, e3, e4, e5, e6, e7)
```

<a id="sym-2104924"></a>

## simde_mm_setr_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_setr_pi16(int16_t e3,int16_t e2,int16_t e1,int16_t e0)
```

AST · строки 1301–1307

```
1302 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1303   Возвращает _mm_setr_pi16(e3, e2, e1, e0)
1304   Ветка препроцессора — #else
1305     Возвращает simde_mm_set_pi16(e0, e1, e2, e3)
```

<a id="sym-2104925"></a>

## simde_mm_setr_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1314 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_setr_pi32(int32_t e1,int32_t e0)
```

AST · строки 1314–1320

```
1315 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1316   Возвращает _mm_setr_pi32(e1, e0)
1317   Ветка препроцессора — #else
1318     Возвращает simde_mm_set_pi32(e0, e1)
```

<a id="sym-2104926"></a>

## simde_mm_setzero_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1327 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_setzero_si64(void)
```

AST · строки 1327–1337

```
1328 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1329   Возвращает _mm_setzero_si64()
1330   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1331     Объявляет — simde__m64_private r_;
1332     Записывает в r_.neon_u32 значение vmov_n_u32(0)
1333     Возвращает simde__m64_from_private(r_)
1334     Ветка препроцессора — #else
1335       Возвращает simde_mm_set_pi32(0, 0)
```

<a id="sym-2104927"></a>

## simde_x_mm_load_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1344 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_load_si64(const void * mem_addr)
```

AST · строки 1344–1348

```
1345 Объявляет — simde__m64 r;
1346 Вызывает simde_memcpy(&r, SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m64), sizeof(r))
1347 Возвращает r
```

<a id="sym-2104928"></a>

## simde_x_mm_loadu_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1352 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_loadu_si64(const void * mem_addr)
```

AST · строки 1352–1356

```
1353 Объявляет — simde__m64 r;
1354 Вызывает simde_memcpy(&r, mem_addr, sizeof(r))
1355 Возвращает r
```

<a id="sym-2104929"></a>

## simde_x_mm_store_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1360 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_x_mm_store_si64(void * mem_addr,simde__m64 value)
```

AST · строки 1360–1362

```
1361 Вызывает simde_memcpy(SIMDE_ALIGN_ASSUME_LIKE(mem_addr, simde__m64), &value, sizeof(value))
```

<a id="sym-2104930"></a>

## simde_x_mm_storeu_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1366 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_x_mm_storeu_si64(void * mem_addr,simde__m64 value)
```

AST · строки 1366–1368

```
1367 Вызывает simde_memcpy(mem_addr, &value, sizeof(value))
```

<a id="sym-2104931"></a>

## simde_x_mm_setone_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1372 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_x_mm_setone_si64(void)
```

AST · строки 1372–1374

```
1373 Возвращает simde_mm_set1_pi32(~INT32_C(0))
```

<a id="sym-2104932"></a>

## simde_mm_sll_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1378 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sll_pi16(simde__m64 a,simde__m64 count)
```

AST с фрагментами · строки 1378–1414

```
1379 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1380   Возвращает _mm_sll_pi16(a, count)
1381   Ветка препроцессора — #else
1382     Объявляет — simde__m64_private r_;
1383     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1384     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1386     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1387       Объявляет — HEDLEY_DIAGNOSTIC_PUSH #if HEDLEY_HAS_WARNING("-Wvector-conversion") && SIMDE_DETECT_CLANG_VERSION_NOT(10,0,0)
1389       Операция — #pragma clang diagnostic ignored "-Wvector-conversion"
1391     Записывает в r_.neon_i16 значение vshl_s16(a_.neon_i16, vmov_n_s16(HEDLEY_STATIC_CAST(int16_t, vget_lane_u64(count_.neon_u64, 0))))
1392     Объявляет — HEDLEY_DIAGNOSTIC_POP #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_BUG_CLANG_POWER9_16x4_BAD_SHIFT)
1394     Если (HEDLEY_UNLIKELY(count_.u64[0] > 15))
1395       Возвращает simde_mm_setzero_si64()
1397     Записывает в r_.i16 значение a_.i16 << HEDLEY_STATIC_CAST(int16_t, count_.u64[0])
1398     Операция — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1399     Записывает в r_.i16 значение a_.i16 << count_.u64[0]
1400     Операция — #else
1401     Если (HEDLEY_UNLIKELY(count_.u64[0] > 15))
1402       Вызывает simde_memset(&r_, 0, sizeof(r_))
1403       Возвращает simde__m64_from_private(r_)
1406     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1407     Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1407     Фрагмент с неоднозначным синтаксисом — i++)
1408     Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.u16[i] << count_.u64[0])
1412 Возвращает simde__m64_from_private(r_)
1413 Операция — #endif
```

<a id="sym-2104933"></a>

## simde_mm_sll_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1423 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sll_pi32(simde__m64 a,simde__m64 count)
```

AST с фрагментами · строки 1423–1454

```
1424 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1425   Возвращает _mm_sll_pi32(a, count)
1426   Ветка препроцессора — #else
1427     Объявляет — simde__m64_private r_;
1428     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1429     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1431     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1432       Объявляет — HEDLEY_DIAGNOSTIC_PUSH #if HEDLEY_HAS_WARNING("-Wvector-conversion") && SIMDE_DETECT_CLANG_VERSION_NOT(10,0,0)
1434       Операция — #pragma clang diagnostic ignored "-Wvector-conversion"
1436     Записывает в r_.neon_i32 значение vshl_s32(a_.neon_i32, vmov_n_s32(HEDLEY_STATIC_CAST(int32_t, vget_lane_u64(count_.neon_u64, 0))))
1437     Объявляет — HEDLEY_DIAGNOSTIC_POP #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) r_.i32 = a_.i32 << count_.u64[0];
1440     Операция — #else
1441     Если (HEDLEY_UNLIKELY(count_.u64[0] > 31))
1442       Вызывает simde_memset(&r_, 0, sizeof(r_))
1443       Возвращает simde__m64_from_private(r_)
1446     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1447     Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1447     Фрагмент с неоднозначным синтаксисом — i++)
1448     Записывает в r_.u32[i] значение a_.u32[i] << count_.u64[0]
1452 Возвращает simde__m64_from_private(r_)
1453 Операция — #endif
```

<a id="sym-2104934"></a>

## simde_mm_slli_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1463 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_slli_pi16(simde__m64 a,int count)
```

AST с фрагментами · строки 1463–1490

```
1464 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && !defined(__PGI)
1465   Возвращает _mm_slli_pi16(a, count)
1466   Ветка препроцессора — #else
1467     Объявляет — simde__m64_private r_;
1468     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1470     Ветка препроцессора — #if defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1471       Записывает в r_.mmi_i16 значение psllh_s(a_.mmi_i16, count)
1472       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_BUG_CLANG_POWER9_16x4_BAD_SHIFT)
1473         Если (HEDLEY_UNLIKELY(count > 15))
1474           Возвращает simde_mm_setzero_si64()
1476         Записывает в r_.i16 значение a_.i16 << HEDLEY_STATIC_CAST(int16_t, count)
1477         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1478           Записывает в r_.i16 значение a_.i16 << count
1479           Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1480             Записывает в r_.neon_i16 значение vshl_s16(a_.neon_i16, vmov_n_s16((int16_t) count))
1481             Ветка препроцессора — #else
1482               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1483               Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1483               Фрагмент с неоднозначным синтаксисом — i++)
1484               Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.u16[i] << count)
1488     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104935"></a>

## simde_mm_slli_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1499 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_slli_pi32(simde__m64 a,int count)
```

AST с фрагментами · строки 1499–1521

```
1500 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && !defined(__PGI)
1501   Возвращает _mm_slli_pi32(a, count)
1502   Ветка препроцессора — #else
1503     Объявляет — simde__m64_private r_;
1504     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1506     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1507       Записывает в r_.i32 значение a_.i32 << count
1508       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1509         Записывает в r_.neon_i32 значение vshl_s32(a_.neon_i32, vmov_n_s32((int32_t) count))
1510         Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1511           Записывает в r_.mmi_i32 значение psllw_s(a_.mmi_i32, b_.mmi_i32)
1512           Ветка препроцессора — #else
1513             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1514             Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1514             Фрагмент с неоднозначным синтаксисом — i++)
1515             Записывает в r_.u32[i] значение a_.u32[i] << count
1519     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104936"></a>

## simde_mm_slli_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1530 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_slli_si64(simde__m64 a,int count)
```

AST · строки 1530–1547

```
1531 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1532   Возвращает _mm_slli_si64(a, count)
1533   Ветка препроцессора — #else
1534     Объявляет — simde__m64_private r_;
1535     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1537     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1538       Записывает в r_.i64 значение a_.i64 << count
1539       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1540         Записывает в r_.neon_i64 значение vshl_s64(a_.neon_i64, vmov_n_s64((int64_t) count))
1541         Ветка препроцессора — #else
1542           Записывает в r_.u64[0] значение a_.u64[0] << count
1545     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104937"></a>

## simde_mm_sll_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1556 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sll_si64(simde__m64 a,simde__m64 count)
```

AST · строки 1556–1579

```
1557 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1558   Возвращает _mm_sll_si64(a, count)
1559   Ветка препроцессора — #else
1560     Объявляет — simde__m64_private r_;
1561     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1562     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1564     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1565       Записывает в r_.neon_i64 значение vshl_s64(a_.neon_i64, count_.neon_i64)
1566       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1567         Записывает в r_.i64 значение a_.i64 << count_.i64
1568         Ветка препроцессора — #else
1569           Если (HEDLEY_UNLIKELY(count_.u64[0] > 63))
1570             Вызывает simde_memset(&r_, 0, sizeof(r_))
1571             Возвращает simde__m64_from_private(r_)
1574           Записывает в r_.u64[0] значение a_.u64[0] << count_.u64[0]
1577     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104938"></a>

## simde_mm_srl_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1588 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srl_pi16(simde__m64 a,simde__m64 count)
```

AST с фрагментами · строки 1588–1619

```
1589 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1590   Возвращает _mm_srl_pi16(a, count)
1591   Ветка препроцессора — #else
1592     Объявляет — simde__m64_private r_;
1593     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1594     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1596     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_BUG_CLANG_POWER9_16x4_BAD_SHIFT)
1597       Если (HEDLEY_UNLIKELY(count_.u64[0] > 15))
1598         Возвращает simde_mm_setzero_si64()
1600       Записывает в r_.u16 значение a_.u16 >> HEDLEY_STATIC_CAST(uint16_t, count_.u64[0])
1601       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1602         Записывает в r_.u16 значение a_.u16 >> count_.u64[0]
1603         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1604           Записывает в r_.neon_u16 значение vshl_u16(a_.neon_u16, vmov_n_s16(-((int16_t) vget_lane_u64(count_.neon_u64, 0))))
1605           Ветка препроцессора — #else
1606             Если (HEDLEY_UNLIKELY(count_.u64[0] > 15))
1607               Вызывает simde_memset(&r_, 0, sizeof(r_))
1608               Возвращает simde__m64_from_private(r_)
1611             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1612             Операция — i < sizeof(r_.u16) / sizeof(r_.u16[0])
1612             Фрагмент с неоднозначным синтаксисом — i++)
1613             Записывает в r_.u16[i] значение a_.u16[i] >> count_.u64[0]
1617     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104939"></a>

## simde_mm_srl_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1628 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srl_pi32(simde__m64 a,simde__m64 count)
```

AST с фрагментами · строки 1628–1654

```
1629 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1630   Возвращает _mm_srl_pi32(a, count)
1631   Ветка препроцессора — #else
1632     Объявляет — simde__m64_private r_;
1633     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1634     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1636     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1637       Записывает в r_.u32 значение a_.u32 >> count_.u64[0]
1638       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1639         Записывает в r_.neon_u32 значение vshl_u32(a_.neon_u32, vmov_n_s32(-((int32_t) vget_lane_u64(count_.neon_u64, 0))))
1640         Ветка препроцессора — #else
1641           Если (HEDLEY_UNLIKELY(count_.u64[0] > 31))
1642             Вызывает simde_memset(&r_, 0, sizeof(r_))
1643             Возвращает simde__m64_from_private(r_)
1646           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1647           Операция — i < sizeof(r_.u32) / sizeof(r_.u32[0])
1647           Фрагмент с неоднозначным синтаксисом — i++)
1648           Записывает в r_.u32[i] значение a_.u32[i] >> count_.u64[0]
1652     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104940"></a>

## simde_mm_srli_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1663 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srli_pi16(simde__m64 a,int count)
```

AST с фрагментами · строки 1663–1685

```
1664 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && !defined(__PGI)
1665   Возвращает _mm_srli_pi16(a, count)
1666   Ветка препроцессора — #else
1667     Объявляет — simde__m64_private r_;
1668     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1670     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1671       Записывает в r_.u16 значение a_.u16 >> count
1672       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1673         Записывает в r_.neon_u16 значение vshl_u16(a_.neon_u16, vmov_n_s16(-((int16_t) count)))
1674         Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1675           Записывает в r_.mmi_i16 значение psrlh_s(a_.mmi_i16, b_.mmi_i16)
1676           Ветка препроцессора — #else
1677             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1678             Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1678             Фрагмент с неоднозначным синтаксисом — i++)
1679             Записывает в r_.u16[i] значение a_.u16[i] >> count
1683     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104941"></a>

## simde_mm_srli_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1694 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srli_pi32(simde__m64 a,int count)
```

AST с фрагментами · строки 1694–1716

```
1695 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && !defined(__PGI)
1696   Возвращает _mm_srli_pi32(a, count)
1697   Ветка препроцессора — #else
1698     Объявляет — simde__m64_private r_;
1699     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1701     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1702       Записывает в r_.u32 значение a_.u32 >> count
1703       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1704         Записывает в r_.neon_u32 значение vshl_u32(a_.neon_u32, vmov_n_s32(-((int32_t) count)))
1705         Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1706           Записывает в r_.mmi_i32 значение psrlw_s(a_.mmi_i32, b_.mmi_i32)
1707           Ветка препроцессора — #else
1708             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1709             Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1709             Фрагмент с неоднозначным синтаксисом — i++)
1710             Записывает в r_.u32[i] значение a_.u32[i] >> count
1714     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104942"></a>

## simde_mm_srli_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1725 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srli_si64(simde__m64 a,int count)
```

AST · строки 1725–1742

```
1726 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && !defined(__PGI)
1727   Возвращает _mm_srli_si64(a, count)
1728   Ветка препроцессора — #else
1729     Объявляет — simde__m64_private r_;
1730     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1732     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1733       Записывает в r_.neon_u64 значение vshl_u64(a_.neon_u64, vmov_n_s64(-count))
1734       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1735         Записывает в r_.u64 значение a_.u64 >> count
1736         Ветка препроцессора — #else
1737           Записывает в r_.u64[0] значение a_.u64[0] >> count
1740     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104943"></a>

## simde_mm_srl_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1751 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srl_si64(simde__m64 a,simde__m64 count)
```

AST · строки 1751–1774

```
1752 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1753   Возвращает _mm_srl_si64(a, count)
1754   Ветка препроцессора — #else
1755     Объявляет — simde__m64_private r_;
1756     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1757     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1759     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1760       Записывает в r_.neon_u64 значение vshl_u64(a_.neon_u64, vneg_s64(count_.neon_i64))
1761       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1762         Записывает в r_.u64 значение a_.u64 >> count_.u64
1763         Ветка препроцессора — #else
1764           Если (HEDLEY_UNLIKELY(count_.u64[0] > 63))
1765             Вызывает simde_memset(&r_, 0, sizeof(r_))
1766             Возвращает simde__m64_from_private(r_)
1769           Записывает в r_.u64[0] значение a_.u64[0] >> count_.u64[0]
1772     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104944"></a>

## simde_mm_srai_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1783 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srai_pi16(simde__m64 a,int count)
```

AST с фрагментами · строки 1783–1805

```
1784 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && !defined(__PGI)
1785   Возвращает _mm_srai_pi16(a, count)
1786   Ветка препроцессора — #else
1787     Объявляет — simde__m64_private r_;
1788     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1790     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1791       Записывает в r_.i16 значение a_.i16 >> (count & 0xff)
1792       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1793         Записывает в r_.neon_i16 значение vshl_s16(a_.neon_i16, vmov_n_s16(-HEDLEY_STATIC_CAST(int16_t, count)))
1794         Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1795           Записывает в r_.mmi_i16 значение psrah_s(a_.mmi_i16, count)
1796           Ветка препроцессора — #else
1797             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1798             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1798             Фрагмент с неоднозначным синтаксисом — i++)
1799             Записывает в r_.i16[i] значение a_.i16[i] >> (count & 0xff)
1803     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104945"></a>

## simde_mm_srai_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1814 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_srai_pi32(simde__m64 a,int count)
```

AST с фрагментами · строки 1814–1836

```
1815 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE) && !defined(__PGI)
1816   Возвращает _mm_srai_pi32(a, count)
1817   Ветка препроцессора — #else
1818     Объявляет — simde__m64_private r_;
1819     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1821     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1822       Записывает в r_.i32 значение a_.i32 >> (count & 0xff)
1823       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1824         Записывает в r_.neon_i32 значение vshl_s32(a_.neon_i32, vmov_n_s32(-HEDLEY_STATIC_CAST(int32_t, count)))
1825         Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1826           Записывает в r_.mmi_i32 значение psraw_s(a_.mmi_i32, count)
1827           Ветка препроцессора — #else
1828             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1829             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1829             Фрагмент с неоднозначным синтаксисом — i++)
1830             Записывает в r_.i32[i] значение a_.i32[i] >> (count & 0xff)
1834     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104946"></a>

## simde_mm_sra_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1845 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sra_pi16(simde__m64 a,simde__m64 count)
```

AST с фрагментами · строки 1845–1867

```
1846 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1847   Возвращает _mm_sra_pi16(a, count)
1848   Ветка препроцессора — #else
1849     Объявляет — simde__m64_private r_;
1850     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1851     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1852     Объявляет — const int cnt = HEDLEY_STATIC_CAST(int, (count_.i64[0] > 15 ? 15 : count_.i64[0]));
1854     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1855       Записывает в r_.i16 значение a_.i16 >> cnt
1856       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1857         Записывает в r_.neon_i16 значение vshl_s16(a_.neon_i16, vmov_n_s16(-HEDLEY_STATIC_CAST(int16_t, vget_lane_u64(count_.neon_u64, 0))))
1858         Ветка препроцессора — #else
1859           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1860           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1860           Фрагмент с неоднозначным синтаксисом — i++)
1861           Записывает в r_.i16[i] значение a_.i16[i] >> cnt
1865     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104947"></a>

## simde_mm_sra_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1876 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sra_pi32(simde__m64 a,simde__m64 count)
```

AST с фрагментами · строки 1876–1898

```
1877 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1878   Возвращает _mm_sra_pi32(a, count)
1879   Ветка препроцессора — #else
1880     Объявляет — simde__m64_private r_;
1881     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1882     Объявляет — simde__m64_private count_ = simde__m64_to_private(count);
1883     Объявляет — const int32_t cnt = (count_.u64[0] > 31) ? 31 : HEDLEY_STATIC_CAST(int32_t, count_.u64[0]);
1885     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
1886       Записывает в r_.i32 значение a_.i32 >> cnt
1887       Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1888         Записывает в r_.neon_i32 значение vshl_s32(a_.neon_i32, vmov_n_s32(-HEDLEY_STATIC_CAST(int32_t, vget_lane_u64(count_.neon_u64, 0))))
1889         Ветка препроцессора — #else
1890           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1891           Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1891           Фрагмент с неоднозначным синтаксисом — i++)
1892           Записывает в r_.i32[i] значение a_.i32[i] >> cnt
1896     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104948"></a>

## simde_mm_sub_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1907 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sub_pi8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 1907–1930

```
1908 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1909   Возвращает _mm_sub_pi8(a, b)
1910   Ветка препроцессора — #else
1911     Объявляет — simde__m64_private r_;
1912     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1913     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
1915     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1916       Записывает в r_.neon_i8 значение vsub_s8(a_.neon_i8, b_.neon_i8)
1917       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1918         Записывает в r_.mmi_i8 значение psubb_s(a_.mmi_i8, b_.mmi_i8)
1919         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1920           Записывает в r_.i8 значение a_.i8 - b_.i8
1921           Ветка препроцессора — #else
1922             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1923             Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
1923             Фрагмент с неоднозначным синтаксисом — i++)
1924             Записывает в r_.i8[i] значение a_.i8[i] - b_.i8[i]
1928     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104949"></a>

## simde_mm_sub_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1939 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sub_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 1939–1962

```
1940 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1941   Возвращает _mm_sub_pi16(a, b)
1942   Ветка препроцессора — #else
1943     Объявляет — simde__m64_private r_;
1944     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1945     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
1947     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1948       Записывает в r_.neon_i16 значение vsub_s16(a_.neon_i16, b_.neon_i16)
1949       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1950         Записывает в r_.mmi_i16 значение psubh_s(a_.mmi_i16, b_.mmi_i16)
1951         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1952           Записывает в r_.i16 значение a_.i16 - b_.i16
1953           Ветка препроцессора — #else
1954             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1955             Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
1955             Фрагмент с неоднозначным синтаксисом — i++)
1956             Записывает в r_.i16[i] значение a_.i16[i] - b_.i16[i]
1960     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104950"></a>

## simde_mm_sub_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 1971 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_sub_pi32(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 1971–1994

```
1972 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
1973   Возвращает _mm_sub_pi32(a, b)
1974   Ветка препроцессора — #else
1975     Объявляет — simde__m64_private r_;
1976     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
1977     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
1979     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1980       Записывает в r_.neon_i32 значение vsub_s32(a_.neon_i32, b_.neon_i32)
1981       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
1982         Записывает в r_.mmi_i32 значение psubw_s(a_.mmi_i32, b_.mmi_i32)
1983         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1984           Записывает в r_.i32 значение a_.i32 - b_.i32
1985           Ветка препроцессора — #else
1986             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1987             Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1987             Фрагмент с неоднозначным синтаксисом — i++)
1988             Записывает в r_.i32[i] значение a_.i32[i] - b_.i32[i]
1992     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104951"></a>

## simde_mm_subs_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2003 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_subs_pi8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 2003–2030

```
2004 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2005   Возвращает _mm_subs_pi8(a, b)
2006   Ветка препроцессора — #else
2007     Объявляет — simde__m64_private r_;
2008     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2009     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2011     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2012       Записывает в r_.neon_i8 значение vqsub_s8(a_.neon_i8, b_.neon_i8)
2013       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2014         Записывает в r_.mmi_i8 значение psubsb(a_.mmi_i8, b_.mmi_i8)
2015         Ветка препроцессора — #else
2016           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2017           Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
2017           Фрагмент с неоднозначным синтаксисом — i++)
2018           Если (((b_.i8[i]) > 0 && (a_.i8[i]) < INT8_MIN + (b_.i8[i])))
2019             Записывает в r_.i8[i] значение INT8_MIN
2020           Иначе
2020             Если ((b_.i8[i]) < 0 && (a_.i8[i]) > INT8_MAX + (b_.i8[i]))
2021               Записывает в r_.i8[i] значение INT8_MAX
2022             Иначе
2023               Записывает в r_.i8[i] значение (a_.i8[i]) - (b_.i8[i])
2028     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104952"></a>

## simde_mm_subs_pu8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2039 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_subs_pu8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 2039–2067

```
2040 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2041   Возвращает _mm_subs_pu8(a, b)
2042   Ветка препроцессора — #else
2043     Объявляет — simde__m64_private r_;
2044     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2045     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2047     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2048       Записывает в r_.neon_u8 значение vqsub_u8(a_.neon_u8, b_.neon_u8)
2049       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2050         Записывает в r_.mmi_u8 значение psubusb(a_.mmi_u8, b_.mmi_u8)
2051         Ветка препроцессора — #else
2052           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2053           Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
2053           Фрагмент с неоднозначным синтаксисом — i++)
2054           Объявляет — const int32_t x = a_.u8[i] - b_.u8[i];
2055           Если (x < 0)
2056             Записывает в r_.u8[i] значение 0
2057           Иначе
2057             Если (x > UINT8_MAX)
2058               Записывает в r_.u8[i] значение UINT8_MAX
2059             Иначе
2060               Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, x)
2065     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104953"></a>

## simde_mm_subs_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2076 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_subs_pi16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 2076–2103

```
2077 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2078   Возвращает _mm_subs_pi16(a, b)
2079   Ветка препроцессора — #else
2080     Объявляет — simde__m64_private r_;
2081     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2082     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2084     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2085       Записывает в r_.neon_i16 значение vqsub_s16(a_.neon_i16, b_.neon_i16)
2086       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2087         Записывает в r_.mmi_i16 значение psubsh(a_.mmi_i16, b_.mmi_i16)
2088         Ветка препроцессора — #else
2089           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2090           Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
2090           Фрагмент с неоднозначным синтаксисом — i++)
2091           Если (((b_.i16[i]) > 0 && (a_.i16[i]) < SHRT_MIN + (b_.i16[i])))
2092             Записывает в r_.i16[i] значение SHRT_MIN
2093           Иначе
2093             Если ((b_.i16[i]) < 0 && (a_.i16[i]) > INT16_MAX + (b_.i16[i]))
2094               Записывает в r_.i16[i] значение INT16_MAX
2095             Иначе
2096               Записывает в r_.i16[i] значение (a_.i16[i]) - (b_.i16[i])
2101     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104954"></a>

## simde_mm_subs_pu16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_subs_pu16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 2112–2140

```
2113 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2114   Возвращает _mm_subs_pu16(a, b)
2115   Ветка препроцессора — #else
2116     Объявляет — simde__m64_private r_;
2117     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2118     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2120     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2121       Записывает в r_.neon_u16 значение vqsub_u16(a_.neon_u16, b_.neon_u16)
2122       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2123         Записывает в r_.mmi_u16 значение psubush(a_.mmi_u16, b_.mmi_u16)
2124         Ветка препроцессора — #else
2125           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2126           Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
2126           Фрагмент с неоднозначным синтаксисом — i++)
2127           Объявляет — const int x = a_.u16[i] - b_.u16[i];
2128           Если (x < 0)
2129             Записывает в r_.u16[i] значение 0
2130           Иначе
2130             Если (x > UINT16_MAX)
2131               Записывает в r_.u16[i] значение UINT16_MAX
2132             Иначе
2133               Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, x)
2138     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104955"></a>

## simde_mm_unpackhi_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2149 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_unpackhi_pi8(simde__m64 a,simde__m64 b)
```

AST · строки 2149–2176

```
2150 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2151   Возвращает _mm_unpackhi_pi8(a, b)
2152   Ветка препроцессора — #else
2153     Объявляет — simde__m64_private r_;
2154     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2155     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2157     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2158       Записывает в r_.neon_i8 значение vzip2_s8(a_.neon_i8, b_.neon_i8)
2159       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2160         Записывает в r_.mmi_i8 значение punpckhbh_s(a_.mmi_i8, b_.mmi_i8)
2161         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
2162           Записывает в r_.i8 значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.i8, b_.i8, 4, 12, 5, 13, 6, 14, 7, 15)
2163           Ветка препроцессора — #else
2164             Записывает в r_.i8[0] значение a_.i8[4]
2165             Записывает в r_.i8[1] значение b_.i8[4]
2166             Записывает в r_.i8[2] значение a_.i8[5]
2167             Записывает в r_.i8[3] значение b_.i8[5]
2168             Записывает в r_.i8[4] значение a_.i8[6]
2169             Записывает в r_.i8[5] значение b_.i8[6]
2170             Записывает в r_.i8[6] значение a_.i8[7]
2171             Записывает в r_.i8[7] значение b_.i8[7]
2174     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104956"></a>

## simde_mm_unpackhi_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_unpackhi_pi16(simde__m64 a,simde__m64 b)
```

AST · строки 2185–2208

```
2186 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2187   Возвращает _mm_unpackhi_pi16(a, b)
2188   Ветка препроцессора — #else
2189     Объявляет — simde__m64_private r_;
2190     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2191     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2193     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2194       Записывает в r_.neon_i16 значение vzip2_s16(a_.neon_i16, b_.neon_i16)
2195       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2196         Записывает в r_.mmi_i16 значение punpckhhw_s(a_.mmi_i16, b_.mmi_i16)
2197         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
2198           Записывает в r_.i16 значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.i16, b_.i16, 2, 6, 3, 7)
2199           Ветка препроцессора — #else
2200             Записывает в r_.i16[0] значение a_.i16[2]
2201             Записывает в r_.i16[1] значение b_.i16[2]
2202             Записывает в r_.i16[2] значение a_.i16[3]
2203             Записывает в r_.i16[3] значение b_.i16[3]
2206     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104957"></a>

## simde_mm_unpackhi_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_unpackhi_pi32(simde__m64 a,simde__m64 b)
```

AST · строки 2217–2238

```
2218 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2219   Возвращает _mm_unpackhi_pi32(a, b)
2220   Ветка препроцессора — #else
2221     Объявляет — simde__m64_private r_;
2222     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2223     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2225     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2226       Записывает в r_.neon_i32 значение vzip2_s32(a_.neon_i32, b_.neon_i32)
2227       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2228         Записывает в r_.mmi_i32 значение punpckhwd_s(a_.mmi_i32, b_.mmi_i32)
2229         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
2230           Записывает в r_.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.i32, b_.i32, 1, 3)
2231           Ветка препроцессора — #else
2232             Записывает в r_.i32[0] значение a_.i32[1]
2233             Записывает в r_.i32[1] значение b_.i32[1]
2236     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104958"></a>

## simde_mm_unpacklo_pi8

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_unpacklo_pi8(simde__m64 a,simde__m64 b)
```

AST · строки 2247–2274

```
2248 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2249   Возвращает _mm_unpacklo_pi8(a, b)
2250   Ветка препроцессора — #else
2251     Объявляет — simde__m64_private r_;
2252     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2253     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2255     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2256       Записывает в r_.neon_i8 значение vzip1_s8(a_.neon_i8, b_.neon_i8)
2257       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2258         Записывает в r_.mmi_i8 значение punpcklbh_s(a_.mmi_i8, b_.mmi_i8)
2259         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
2260           Записывает в r_.i8 значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.i8, b_.i8, 0, 8, 1, 9, 2, 10, 3, 11)
2261           Ветка препроцессора — #else
2262             Записывает в r_.i8[0] значение a_.i8[0]
2263             Записывает в r_.i8[1] значение b_.i8[0]
2264             Записывает в r_.i8[2] значение a_.i8[1]
2265             Записывает в r_.i8[3] значение b_.i8[1]
2266             Записывает в r_.i8[4] значение a_.i8[2]
2267             Записывает в r_.i8[5] значение b_.i8[2]
2268             Записывает в r_.i8[6] значение a_.i8[3]
2269             Записывает в r_.i8[7] значение b_.i8[3]
2272     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104959"></a>

## simde_mm_unpacklo_pi16

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_unpacklo_pi16(simde__m64 a,simde__m64 b)
```

AST · строки 2283–2306

```
2284 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2285   Возвращает _mm_unpacklo_pi16(a, b)
2286   Ветка препроцессора — #else
2287     Объявляет — simde__m64_private r_;
2288     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2289     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2291     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2292       Записывает в r_.neon_i16 значение vzip1_s16(a_.neon_i16, b_.neon_i16)
2293       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2294         Записывает в r_.mmi_i16 значение punpcklhw_s(a_.mmi_i16, b_.mmi_i16)
2295         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
2296           Записывает в r_.i16 значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.i16, b_.i16, 0, 4, 1, 5)
2297           Ветка препроцессора — #else
2298             Записывает в r_.i16[0] значение a_.i16[0]
2299             Записывает в r_.i16[1] значение b_.i16[0]
2300             Записывает в r_.i16[2] значение a_.i16[1]
2301             Записывает в r_.i16[3] значение b_.i16[1]
2304     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104960"></a>

## simde_mm_unpacklo_pi32

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_unpacklo_pi32(simde__m64 a,simde__m64 b)
```

AST · строки 2315–2336

```
2316 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2317   Возвращает _mm_unpacklo_pi32(a, b)
2318   Ветка препроцессора — #else
2319     Объявляет — simde__m64_private r_;
2320     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2321     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2323     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2324       Записывает в r_.neon_i32 значение vzip1_s32(a_.neon_i32, b_.neon_i32)
2325       Ветка препроцессора — #elif defined(SIMDE_MIPS_LOONGSON_MMI_NATIVE)
2326         Записывает в r_.mmi_i32 значение punpcklwd_s(a_.mmi_i32, b_.mmi_i32)
2327         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
2328           Записывает в r_.i32 значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.i32, b_.i32, 0, 2)
2329           Ветка препроцессора — #else
2330             Записывает в r_.i32[0] значение a_.i32[0]
2331             Записывает в r_.i32[1] значение b_.i32[0]
2334     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104961"></a>

## simde_mm_xor_si64

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_xor_si64(simde__m64 a,simde__m64 b)
```

AST · строки 2345–2363

```
2346 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2347   Возвращает _mm_xor_si64(a, b)
2348   Ветка препроцессора — #else
2349     Объявляет — simde__m64_private r_;
2350     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2351     Объявляет — simde__m64_private b_ = simde__m64_to_private(b);
2353     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2354       Записывает в r_.neon_i32 значение veor_s32(a_.neon_i32, b_.neon_i32)
2355       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
2356         Записывает в r_.i32f значение a_.i32f ^ b_.i32f
2357         Ветка препроцессора — #else
2358           Записывает в r_.u64[0] значение a_.u64[0] ^ b_.u64[0]
2361     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104962"></a>

## simde_m_to_int

Source/ThirdParty/simde/include/simde/x86/mmx.h, строка 2372 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_m_to_int(simde__m64 a)
```

AST с фрагментами · строки 2372–2389

```
2373 Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
2374   Возвращает _m_to_int(a)
2375   Ветка препроцессора — #else
2376     Объявляет — simde__m64_private a_ = simde__m64_to_private(a);
2378     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2379       Объявляет — HEDLEY_DIAGNOSTIC_PUSH #if HEDLEY_HAS_WARNING("-Wvector-conversion") && SIMDE_DETECT_CLANG_VERSION_NOT(10,0,0)
2381       Операция — #pragma clang diagnostic ignored "-Wvector-conversion"
2383     Возвращает vget_lane_s32(a_.neon_i32, 0)
2384     Фрагмент с неоднозначным синтаксисом — HEDLEY_DIAGNOSTIC_POP #else
2386     Возвращает a_.i32[0]
2388 Операция — #endif
```

<a id="sym-2104963"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 120 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104964"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 121 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104965"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 122 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104966"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 123 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(signed char)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104967"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 124 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(signed short)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104968"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 125 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(signed int)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104969"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 126 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(float)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104970"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 128 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104971"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 129 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(signed long long)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104972"></a>

## __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 130 · prototype

```
SIMDE_ALIGN_TO_16 __anonfbdf7f0a010a::SIMDE_POWER_ALTIVEC_VECTOR(double)
```

[Одноимённые определения макроса](macros.md#macro-1799)

<a id="sym-2104973"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 169 · prototype

```
HEDLEY_STATIC_ASSERT (==16,"simde__m128 is not 16-byte aligned") SIMDE_ALIGN_OF(simde__m128)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104974"></a>

## SIMDE_ALIGN_OF

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 170 · prototype

```
HEDLEY_STATIC_ASSERT (==16,"simde__m128_private is not 16-byte aligned") SIMDE_ALIGN_OF(simde__m128_private)
```

[Одноимённые определения макроса](macros.md#macro-1798)

<a id="sym-2104975"></a>

## simde__m128_from_private

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde__m128_from_private(simde__m128_private v)
```

AST · строки 175–179

```
176 Объявляет — simde__m128 r;
177 Вызывает simde_memcpy(&r, &v, sizeof(r))
178 Возвращает r
```

<a id="sym-2104976"></a>

## simde__m128_to_private

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128_private simde__m128_to_private(simde__m128 v)
```

AST · строки 183–187

```
184 Объявляет — simde__m128_private r;
185 Вызывает simde_memcpy(&r, &v, sizeof(r))
186 Возвращает r
```

<a id="sym-2104977"></a>

## SIMDE_X86_GENERATE_CONVERSION_FUNCTION

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 190 · function

```
SIMDE_X86_GENERATE_CONVERSION_FUNCTION(m128,int8x16_t,neon,i8)
```

Границы Ctags · строки 190–218

```
216 Объявляет — simde__m128_private r_ = simde__m128_to_private(value);
217 Возвращает r_.altivec_f32
```

<a id="sym-2104978"></a>

## simde__m128_from_altivec_f32

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde__m128_from_altivec_f32(SIMDE_POWER_ALTIVEC_VECTOR (float)value)
```

AST · строки 222–226

```
223 Объявляет — simde__m128_private r_;
224 Записывает в r_.altivec_f32 значение value
225 Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104979"></a>

## SIMDE_MM_GET_ROUNDING_MODE

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 433 · function

```
SIMDE_FUNCTION_ATTRIBUTES unsigned int SIMDE_MM_GET_ROUNDING_MODE(void)
```

AST · строки 433–473

```
434 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
435   Возвращает _MM_GET_ROUNDING_MODE()
436   Ветка препроцессора — #elif defined(SIMDE_HAVE_FENV_H)
437     Объявляет — unsigned int vfe_mode;
439     Выбор ветви — switch (fegetround())
440       Ветка препроцессора — #if defined(FE_TONEAREST)
441         Ветка FE_TONEAREST
442           Записывает в vfe_mode значение SIMDE_MM_ROUND_NEAREST
443           Выходит из ближайшего цикла или switch — break;
446       Ветка препроцессора — #if defined(FE_TOWARDZERO)
447         Ветка FE_TOWARDZERO
448           Записывает в vfe_mode значение SIMDE_MM_ROUND_DOWN
449           Выходит из ближайшего цикла или switch — break;
452       Ветка препроцессора — #if defined(FE_UPWARD)
453         Ветка FE_UPWARD
454           Записывает в vfe_mode значение SIMDE_MM_ROUND_UP
455           Выходит из ближайшего цикла или switch — break;
458       Ветка препроцессора — #if defined(FE_DOWNWARD)
459         Ветка FE_DOWNWARD
460           Записывает в vfe_mode значение SIMDE_MM_ROUND_TOWARD_ZERO
461           Выходит из ближайшего цикла или switch — break;
464       Ветка default
465         Записывает в vfe_mode значение SIMDE_MM_ROUND_NEAREST
466         Выходит из ближайшего цикла или switch — break;
469     Возвращает vfe_mode
470     Ветка препроцессора — #else
471       Возвращает SIMDE_MM_ROUND_NEAREST
```

<a id="sym-2104980"></a>

## SIMDE_MM_SET_ROUNDING_MODE

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 480 · function

```
SIMDE_FUNCTION_ATTRIBUTES void SIMDE_MM_SET_ROUNDING_MODE(unsigned int a)
```

AST · строки 480–519

```
481 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
482   Вызывает _MM_SET_ROUNDING_MODE(a)
483   Ветка препроцессора — #elif defined(SIMDE_HAVE_FENV_H)
484     Объявляет — int fe_mode = FE_TONEAREST;
486     Выбор ветви — switch (a)
487       Ветка препроцессора — #if defined(FE_TONEAREST)
488         Ветка SIMDE_MM_ROUND_NEAREST
489           Записывает в fe_mode значение FE_TONEAREST
490           Выходит из ближайшего цикла или switch — break;
493       Ветка препроцессора — #if defined(FE_TOWARDZERO)
494         Ветка SIMDE_MM_ROUND_TOWARD_ZERO
495           Записывает в fe_mode значение FE_TOWARDZERO
496           Выходит из ближайшего цикла или switch — break;
499       Ветка препроцессора — #if defined(FE_DOWNWARD)
500         Ветка SIMDE_MM_ROUND_DOWN
501           Записывает в fe_mode значение FE_DOWNWARD
502           Выходит из ближайшего цикла или switch — break;
505       Ветка препроцессора — #if defined(FE_UPWARD)
506         Ветка SIMDE_MM_ROUND_UP
507           Записывает в fe_mode значение FE_UPWARD
508           Выходит из ближайшего цикла или switch — break;
511       Ветка default
512         Завершает вызов без значения
515     Вызывает fesetround(fe_mode)
516     Ветка препроцессора — #else
517       Операция — (void) a
```

<a id="sym-2104981"></a>

## SIMDE_MM_GET_FLUSH_ZERO_MODE

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 526 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t SIMDE_MM_GET_FLUSH_ZERO_MODE(void)
```

AST · строки 526–532

```
527 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
528   Возвращает _mm_getcsr() & _MM_FLUSH_ZERO_MASK
529   Ветка препроцессора — #else
530     Возвращает SIMDE_MM_FLUSH_ZERO_OFF
```

<a id="sym-2104982"></a>

## SIMDE_MM_SET_FLUSH_ZERO_MODE

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 539 · function

```
SIMDE_FUNCTION_ATTRIBUTES void SIMDE_MM_SET_FLUSH_ZERO_MODE(uint32_t a)
```

AST · строки 539–545

```
540 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
541   Вызывает _MM_SET_FLUSH_ZERO_MODE(a)
542   Ветка препроцессора — #else
543     Операция — (void) a
```

<a id="sym-2104983"></a>

## simde_mm_getcsr

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 552 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_mm_getcsr(void)
```

AST · строки 552–558

```
553 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
554   Возвращает _mm_getcsr()
555   Ветка препроцессора — #else
556     Возвращает SIMDE_MM_GET_ROUNDING_MODE()
```

<a id="sym-2104984"></a>

## simde_mm_setcsr

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 565 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_mm_setcsr(uint32_t a)
```

AST · строки 565–571

```
566 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
567   Вызывает _mm_setcsr(a)
568   Ветка препроцессора — #else
569     Объявляет — SIMDE_MM_SET_ROUNDING_MODE(HEDLEY_STATIC_CAST(unsigned int, a));
```

<a id="sym-2104985"></a>

## simde_x_mm_round_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 578 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_x_mm_round_ps(simde__m128 a,int rounding,int lax_rounding)
```

Границы Ctags с фрагментами · строки 578–699

```
581 Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a);
585 Операция — (void) lax_rounding
593 Ветка препроцессора — #if \
594   Операция — defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || \ defined(SIMDE_ARM_NEON_A32V8)
596   Если ((rounding & 7) == SIMDE_MM_FROUND_CUR_DIRECTION)
597     Записывает в rounding значение HEDLEY_STATIC_CAST(int, SIMDE_MM_GET_ROUNDING_MODE()) << 13
600 Выбор ветви — switch (rounding & ~SIMDE_MM_FROUND_NO_EXC)
601   Ветка SIMDE_MM_FROUND_CUR_DIRECTION
602   Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
603     Записывает в r_.altivec_f32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(float), vec_round(a_.altivec_f32))
604     Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V8_NATIVE) && !defined(SIMDE_BUG_GCC_95399)
605       Записывает в r_.neon_f32 значение vrndiq_f32(a_.neon_f32)
606       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
607         Записывает в r_.wasm_v128 значение wasm_f32x4_nearest(a_.wasm_v128)
608         Ветка препроцессора — #elif defined(simde_math_nearbyintf)
609           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
610           Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
610           Фрагмент с неоднозначным синтаксисом — i++)
611           Записывает в r_.f32[i] значение simde_math_nearbyintf(a_.f32[i])
613           Ветка препроцессора — #else
614             Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_undefined_pd())
616   Выходит из ближайшего цикла или switch — break;
618   Ветка SIMDE_MM_FROUND_TO_NEAREST_INT
619   Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
620     Записывает в r_.altivec_f32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(float), vec_rint(a_.altivec_f32))
621     Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V8_NATIVE)
622       Записывает в r_.neon_f32 значение vrndnq_f32(a_.neon_f32)
623       Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
624         Записывает в r_.lsx_i64 значение __lsx_vfrintrne_s(a_.lsx_f32)
625         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
626           Записывает в r_.wasm_v128 значение wasm_f32x4_nearest(a_.wasm_v128)
627           Ветка препроцессора — #elif defined(simde_math_roundevenf)
628             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
629             Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
629             Фрагмент с неоднозначным синтаксисом — i++)
630             Записывает в r_.f32[i] значение simde_math_roundevenf(a_.f32[i])
632             Ветка препроцессора — #else
633               Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_undefined_pd())
635   Выходит из ближайшего цикла или switch — break;
637   Ветка SIMDE_MM_FROUND_TO_NEG_INF
638   Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
639     Записывает в r_.altivec_f32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(float), vec_floor(a_.altivec_f32))
640     Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V8_NATIVE)
641       Записывает в r_.neon_f32 значение vrndmq_f32(a_.neon_f32)
642       Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
643         Записывает в r_.lsx_i64 значение __lsx_vfrintrm_s(a_.lsx_f32)
644         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
645           Записывает в r_.wasm_v128 значение wasm_f32x4_floor(a_.wasm_v128)
646           Ветка препроцессора — #elif defined(simde_math_floorf)
647             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
648             Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
648             Фрагмент с неоднозначным синтаксисом — i++)
649             Записывает в r_.f32[i] значение simde_math_floorf(a_.f32[i])
651             Ветка препроцессора — #else
652               Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_undefined_pd())
654   Выходит из ближайшего цикла или switch — break;
656   Ветка SIMDE_MM_FROUND_TO_POS_INF
657   Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
658     Записывает в r_.altivec_f32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(float), vec_ceil(a_.altivec_f32))
659     Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V8_NATIVE)
660       Записывает в r_.neon_f32 значение vrndpq_f32(a_.neon_f32)
661       Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
662         Записывает в r_.lsx_i64 значение __lsx_vfrintrp_s(a_.lsx_f32)
663         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
664           Записывает в r_.wasm_v128 значение wasm_f32x4_ceil(a_.wasm_v128)
665           Ветка препроцессора — #elif defined(simde_math_ceilf)
666             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
667             Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
667             Фрагмент с неоднозначным синтаксисом — i++)
668             Записывает в r_.f32[i] значение simde_math_ceilf(a_.f32[i])
670             Ветка препроцессора — #else
671               Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_undefined_pd())
673   Выходит из ближайшего цикла или switch — break;
675   Ветка SIMDE_MM_FROUND_TO_ZERO
676   Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
677     Записывает в r_.altivec_f32 значение HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(float), vec_trunc(a_.altivec_f32))
678     Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V8_NATIVE)
679       Записывает в r_.neon_f32 значение vrndq_f32(a_.neon_f32)
680       Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
681         Записывает в r_.lsx_i64 значение __lsx_vfrintrz_s(a_.lsx_f32)
682         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
683           Записывает в r_.wasm_v128 значение wasm_f32x4_trunc(a_.wasm_v128)
684           Ветка препроцессора — #elif defined(simde_math_truncf)
685             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
686             Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
686             Фрагмент с неоднозначным синтаксисом — i++)
687             Записывает в r_.f32[i] значение simde_math_truncf(a_.f32[i])
689             Ветка препроцессора — #else
690               Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_undefined_pd())
692   Выходит из ближайшего цикла или switch — break;
694   Ветка default
695     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_undefined_pd())
698 Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104986"></a>

## simde_mm_set_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 711 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_set_ps(simde_float32 e3,simde_float32 e2,simde_float32 e1,simde_float32 e0)
```

AST с фрагментами · строки 711–731

```
712 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
713   Возвращает _mm_set_ps(e3, e2, e1, e0)
714   Ветка препроцессора — #else
715     Объявляет — simde__m128_private r_;
717     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
718       Объявляет — SIMDE_ALIGN_TO_16 simde_float32 data[4] = { e0, e1, e2, e3 };
719       Записывает в r_.neon_f32 значение vld1q_f32(data)
720       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
721         Записывает в r_.wasm_v128 значение wasm_f32x4_make(e0, e1, e2, e3)
722         Ветка препроцессора — #else
723           Записывает в r_.f32[0] значение e0
724           Записывает в r_.f32[1] значение e1
725           Записывает в r_.f32[2] значение e2
726           Записывает в r_.f32[3] значение e3
729     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104987"></a>

## simde_mm_set_ps1

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 738 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_set_ps1(simde_float32 a)
```

AST · строки 738–753

```
739 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
740   Возвращает _mm_set_ps1(a)
741   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
742     Возвращает vdupq_n_f32(a)
743     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
744       Операция — (void) a
745       Возвращает vec_splats(a)
746       Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
747         Возвращает (simde__m128)__lsx_vldrepl_w(&a, 0)
748         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
749           Возвращает wasm_f32x4_splat(a)
750           Ветка препроцессора — #else
751             Возвращает simde_mm_set_ps(a, a, a, a)
```

<a id="sym-2104988"></a>

## simde_mm_move_ss

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 762 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_move_ss(simde__m128 a,simde__m128 b)
```

Текст тела в диапазоне Ctags · строки 762–791

```
763 Директива препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
764 Возвращает — return _mm_move_ss(a, b);
765 Директива препроцессора — #else
766 Строка реализации — simde__m128_private
767 Строка реализации — r_,
768 Строка реализации — a_ = simde__m128_to_private(a),
769 Строка реализации — b_ = simde__m128_to_private(b);
771 Директива препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
772 Строка реализации — r_.neon_f32 = vsetq_lane_f32(vgetq_lane_f32(b_.neon_f32, 0), a_.neon_f32, 0);
773 Директива препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
774 Строка реализации — static const SIMDE_POWER_ALTIVEC_VECTOR(unsigned int) m = { ~0U, 0U, 0U, 0U };
775 Строка реализации — r_.altivec_f32 = vec_sel(a_.altivec_f32, b_.altivec_f32, m);
776 Директива препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
777 Строка реализации — r_.wasm_v128 = wasm_i8x16_shuffle(b_.wasm_v128, a_.wasm_v128, 0, 1, 2, 3, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31);
778 Директива препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
779 Строка реализации — r_.lsx_i64 = __lsx_vextrins_w(a_.lsx_i64, b_.lsx_i64, 0);
780 Директива препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
781 Строка реализации — r_.f32 = SIMDE_SHUFFLE_VECTOR_(32, 16, a_.f32, b_.f32, 4, 1, 2, 3);
782 Директива препроцессора — #else
783 Строка реализации — r_.f32[0] = b_.f32[0];
784 Строка реализации — r_.f32[1] = a_.f32[1];
785 Строка реализации — r_.f32[2] = a_.f32[2];
786 Строка реализации — r_.f32[3] = a_.f32[3];
787 Директива препроцессора — #endif
789 Возвращает — return simde__m128_from_private(r_);
790 Директива препроцессора — #endif
```

<a id="sym-2104989"></a>

## simde_x_mm_broadcastlow_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 798 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_x_mm_broadcastlow_ps(simde__m128 a)
```

AST с фрагментами · строки 798–829

```
803 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
804   Возвращает _mm_shuffle_ps(a, a, 0)
805   Ветка препроцессора — #else
806     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a);
810     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
811       Записывает в r_.neon_f32 значение vdupq_laneq_f32(a_.neon_f32, 0)
812       Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
813         Записывает в r_.altivec_f32 значение vec_splat(a_.altivec_f32, 0)
814         Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
815           Записывает в r_.lsx_i64 значение __lsx_vreplvei_w(a_.lsx_i64, 0)
816           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
817             Записывает в r_.wasm_v128 значение wasm_f32x4_splat(a_.f32[0])
818             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
819               Записывает в r_.f32 значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.f32, a_.f32, 0, 0, 0, 0)
820               Ветка препроцессора — #else
821                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
822                 Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
822                 Фрагмент с неоднозначным синтаксисом — i++)
823                 Записывает в r_.f32[i] значение a_.f32[0]
827     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104990"></a>

## simde_mm_add_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 833 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_add_ps(simde__m128 a,simde__m128 b)
```

AST с фрагментами · строки 833–861

```
834 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
835   Возвращает _mm_add_ps(a, b)
836   Ветка препроцессора — #else
837     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
842     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
843       Записывает в r_.neon_f32 значение vaddq_f32(a_.neon_f32, b_.neon_f32)
844       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
845         Записывает в r_.wasm_v128 значение wasm_f32x4_add(a_.wasm_v128, b_.wasm_v128)
846         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
847           Записывает в r_.altivec_f32 значение vec_add(a_.altivec_f32, b_.altivec_f32)
848           Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
849             Записывает в r_.lsx_f32 значение __lsx_vfadd_s(a_.lsx_f32, b_.lsx_f32)
850             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
851               Записывает в r_.f32 значение a_.f32 + b_.f32
852               Ветка препроцессора — #else
853                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
854                 Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
854                 Фрагмент с неоднозначным синтаксисом — i++)
855                 Записывает в r_.f32[i] значение a_.f32[i] + b_.f32[i]
859     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104991"></a>

## simde_mm_add_ss

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 868 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_add_ss(simde__m128 a,simde__m128 b)
```

AST · строки 868–895

```
869 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
870   Возвращает _mm_add_ss(a, b)
871   Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_FAST_EXCEPTIONS)
872     Возвращает simde_mm_move_ss(a, simde_mm_add_ps(a, b))
873     Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0)
874       Возвращает simde_mm_move_ss(a, simde_mm_add_ps(simde_x_mm_broadcastlow_ps(a), simde_x_mm_broadcastlow_ps(b)))
875       Ветка препроцессора — #else
876         Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
881         Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
882           Объявляет — float32_t b0 = vgetq_lane_f32(b_.neon_f32, 0);
883           Объявляет — float32x4_t value = vsetq_lane_f32(b0, vdupq_n_f32(0), 0);
885           Записывает в r_.neon_f32 значение vaddq_f32(a_.neon_f32, value)
886           Ветка препроцессора — #else
887             Записывает в r_.f32[0] значение a_.f32[0] + b_.f32[0]
888             Записывает в r_.f32[1] значение a_.f32[1]
889             Записывает в r_.f32[2] значение a_.f32[2]
890             Записывает в r_.f32[3] значение a_.f32[3]
893         Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104992"></a>

## simde_mm_and_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 902 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_and_ps(simde__m128 a,simde__m128 b)
```

AST с фрагментами · строки 902–930

```
903 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
904   Возвращает _mm_and_ps(a, b)
905   Ветка препроцессора — #else
906     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
911     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
912       Записывает в r_.neon_i32 значение vandq_s32(a_.neon_i32, b_.neon_i32)
913       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
914         Записывает в r_.wasm_v128 значение wasm_v128_and(a_.wasm_v128, b_.wasm_v128)
915         Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
916           Записывает в r_.lsx_i64 значение __lsx_vand_v(a_.lsx_i64, b_.lsx_i64)
917           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
918             Записывает в r_.i32 значение a_.i32 & b_.i32
919             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
920               Записывает в r_.altivec_f32 значение vec_and(a_.altivec_f32, b_.altivec_f32)
921               Ветка препроцессора — #else
922                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
923                 Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
923                 Фрагмент с неоднозначным синтаксисом — i++)
924                 Записывает в r_.i32[i] значение a_.i32[i] & b_.i32[i]
928     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104993"></a>

## simde_mm_andnot_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 937 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_andnot_ps(simde__m128 a,simde__m128 b)
```

AST с фрагментами · строки 937–965

```
938 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
939   Возвращает _mm_andnot_ps(a, b)
940   Ветка препроцессора — #else
941     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
946     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
947       Записывает в r_.neon_i32 значение vbicq_s32(b_.neon_i32, a_.neon_i32)
948       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
949         Записывает в r_.wasm_v128 значение wasm_v128_andnot(b_.wasm_v128, a_.wasm_v128)
950         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
951           Записывает в r_.altivec_f32 значение vec_andc(b_.altivec_f32, a_.altivec_f32)
952           Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
953             Записывает в r_.lsx_i64 значение __lsx_vandn_v(a_.lsx_i64, b_.lsx_i64)
954             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
955               Записывает в r_.i32 значение ~a_.i32 & b_.i32
956               Ветка препроцессора — #else
957                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
958                 Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
958                 Фрагмент с неоднозначным синтаксисом — i++)
959                 Записывает в r_.i32[i] значение ~(a_.i32[i]) & b_.i32[i]
963     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104994"></a>

## simde_mm_xor_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 972 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_xor_ps(simde__m128 a,simde__m128 b)
```

AST с фрагментами · строки 972–1000

```
973 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
974   Возвращает _mm_xor_ps(a, b)
975   Ветка препроцессора — #else
976     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
981     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
982       Записывает в r_.neon_i32 значение veorq_s32(a_.neon_i32, b_.neon_i32)
983       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
984         Записывает в r_.wasm_v128 значение wasm_v128_xor(a_.wasm_v128, b_.wasm_v128)
985         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
986           Записывает в r_.altivec_i32 значение vec_xor(a_.altivec_i32, b_.altivec_i32)
987           Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
988             Записывает в r_.lsx_i64 значение __lsx_vxor_v(a_.lsx_i64, b_.lsx_i64)
989             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
990               Записывает в r_.i32f значение a_.i32f ^ b_.i32f
991               Ветка препроцессора — #else
992                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
993                 Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
993                 Фрагмент с неоднозначным синтаксисом — i++)
994                 Записывает в r_.u32[i] значение a_.u32[i] ^ b_.u32[i]
998     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104995"></a>

## simde_mm_or_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 1007 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_or_ps(simde__m128 a,simde__m128 b)
```

AST с фрагментами · строки 1007–1035

```
1008 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
1009   Возвращает _mm_or_ps(a, b)
1010   Ветка препроцессора — #else
1011     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
1016     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1017       Записывает в r_.neon_i32 значение vorrq_s32(a_.neon_i32, b_.neon_i32)
1018       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1019         Записывает в r_.wasm_v128 значение wasm_v128_or(a_.wasm_v128, b_.wasm_v128)
1020         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
1021           Записывает в r_.altivec_i32 значение vec_or(a_.altivec_i32, b_.altivec_i32)
1022           Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
1023             Записывает в r_.lsx_i64 значение __lsx_vor_v(a_.lsx_i64, b_.lsx_i64)
1024             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1025               Записывает в r_.i32f значение a_.i32f | b_.i32f
1026               Ветка препроцессора — #else
1027                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1028                 Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
1028                 Фрагмент с неоднозначным синтаксисом — i++)
1029                 Записывает в r_.u32[i] значение a_.u32[i] | b_.u32[i]
1033     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104996"></a>

## simde_x_mm_not_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 1042 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_x_mm_not_ps(simde__m128 a)
```

AST с фрагментами · строки 1042–1075

```
1043 Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
1044   Объявляет — __m128i ai = _mm_castps_si128(a);
1045   Возвращает _mm_castsi128_ps(_mm_ternarylogic_epi32(ai, ai, ai, 0x55))
1046   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
1049     Объявляет — __m128i ai = _mm_castps_si128(a);
1050     Возвращает _mm_castsi128_ps(_mm_andnot_si128(ai, _mm_cmpeq_epi32(ai, ai)))
1051     Ветка препроцессора — #else
1052       Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a);
1056       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1057         Записывает в r_.neon_i32 значение vmvnq_s32(a_.neon_i32)
1058         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
1059           Записывает в r_.altivec_i32 значение vec_nor(a_.altivec_i32, a_.altivec_i32)
1060           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1061             Записывает в r_.wasm_v128 значение wasm_v128_not(a_.wasm_v128)
1062             Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
1063               Записывает в r_.lsx_i64 значение __lsx_vnor_v(a_.lsx_i64, a_.lsx_i64)
1064               Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1065                 Записывает в r_.i32 значение ~a_.i32
1066                 Ветка препроцессора — #else
1067                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1068                   Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1068                   Фрагмент с неоднозначным синтаксисом — i++)
1069                   Записывает в r_.i32[i] значение ~(a_.i32[i])
1073       Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104997"></a>

## simde_x_mm_select_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 1079 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_x_mm_select_ps(simde__m128 a,simde__m128 b,simde__m128 mask)
```

AST с фрагментами · строки 1079–1116

```
1088 Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
1089   Возвращает _mm_blendv_ps(a, b, mask)
1090   Ветка препроцессора — #else
1091     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b), mask_ = simde__m128_to_private(mask);
1097     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1098       Записывает в r_.neon_i32 значение vbslq_s32(mask_.neon_u32, b_.neon_i32, a_.neon_i32)
1099       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1100         Записывает в r_.wasm_v128 значение wasm_v128_bitselect(b_.wasm_v128, a_.wasm_v128, mask_.wasm_v128)
1101         Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
1102           Записывает в r_.altivec_i32 значение vec_sel(a_.altivec_i32, b_.altivec_i32, mask_.altivec_u32)
1103           Ветка препроцессора — #elif defined(SIMDE_LOONGARCH_LSX_NATIVE)
1104             Записывает в r_.lsx_i64 значение __lsx_vbitsel_v(a_.lsx_i64, b_.lsx_i64, mask_.lsx_i64)
1105             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1106               Записывает в r_.i32 значение a_.i32 ^ ((a_.i32 ^ b_.i32) & mask_.i32)
1107               Ветка препроцессора — #else
1108                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1109                 Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
1109                 Фрагмент с неоднозначным синтаксисом — i++)
1110                 Записывает в r_.i32[i] значение a_.i32[i] ^ ((a_.i32[i] ^ b_.i32[i]) & mask_.i32[i])
1114     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2104998"></a>

## simde_mm_avg_pu16

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 1120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_avg_pu16(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 1120–1148

```
1121 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
1122   Возвращает _mm_avg_pu16(a, b)
1123   Ветка препроцессора — #else
1124     Объявляет — simde__m64_private r_, a_ = simde__m64_to_private(a), b_ = simde__m64_to_private(b);
1129     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1130       Записывает в r_.neon_u16 значение vrhadd_u16(b_.neon_u16, a_.neon_u16)
1131       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_CONVERT_VECTOR_) && !defined(SIMDE_BUG_GCC_100761)
1132         Объявляет — uint32_t wa SIMDE_VECTOR(16);
1133         Объявляет — uint32_t wb SIMDE_VECTOR(16);
1134         Объявляет — uint32_t wr SIMDE_VECTOR(16);
1135         Вызывает SIMDE_CONVERT_VECTOR_(wa, a_.u16)
1136         Вызывает SIMDE_CONVERT_VECTOR_(wb, b_.u16)
1137         Записывает в wr значение (wa + wb + 1) >> 1
1138         Вызывает SIMDE_CONVERT_VECTOR_(r_.u16, wr)
1139         Ветка препроцессора — #else
1140           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1141           Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
1141           Фрагмент с неоднозначным синтаксисом — i++)
1142           Записывает в r_.u16[i] значение (a_.u16[i] + b_.u16[i] + 1) >> 1
1146     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2104999"></a>

## simde_mm_avg_pu8

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 1157 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m64 simde_mm_avg_pu8(simde__m64 a,simde__m64 b)
```

AST с фрагментами · строки 1157–1185

```
1158 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
1159   Возвращает _mm_avg_pu8(a, b)
1160   Ветка препроцессора — #else
1161     Объявляет — simde__m64_private r_, a_ = simde__m64_to_private(a), b_ = simde__m64_to_private(b);
1166     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1167       Записывает в r_.neon_u8 значение vrhadd_u8(b_.neon_u8, a_.neon_u8)
1168       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && defined(SIMDE_CONVERT_VECTOR_) && !defined(SIMDE_BUG_GCC_100761)
1169         Объявляет — uint16_t wa SIMDE_VECTOR(16);
1170         Объявляет — uint16_t wb SIMDE_VECTOR(16);
1171         Объявляет — uint16_t wr SIMDE_VECTOR(16);
1172         Вызывает SIMDE_CONVERT_VECTOR_(wa, a_.u8)
1173         Вызывает SIMDE_CONVERT_VECTOR_(wb, b_.u8)
1174         Записывает в wr значение (wa + wb + 1) >> 1
1175         Вызывает SIMDE_CONVERT_VECTOR_(r_.u8, wr)
1176         Ветка препроцессора — #else
1177           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1178           Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
1178           Фрагмент с неоднозначным синтаксисом — i++)
1179           Записывает в r_.u8[i] значение (a_.u8[i] + b_.u8[i] + 1) >> 1
1183     Возвращает simde__m64_from_private(r_)
```

<a id="sym-2105000"></a>

## simde_x_mm_abs_ps

Source/ThirdParty/simde/include/simde/x86/sse.h, строка 1194 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_x_mm_abs_ps(simde__m128 a)
```

AST с фрагментами · строки 1194–1220

```
1195 Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
1196   Объявляет — simde_float32 mask_;
1197   Объявляет — uint32_t u32_ = UINT32_C(0x7FFFFFFF);
1198   Вызывает simde_memcpy(&mask_, &u32_, sizeof(u32_))
1199   Возвращает _mm_and_ps(_mm_set1_ps(mask_), a)
1200   Ветка препроцессора — #else
1201     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a);
1205     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1206       Записывает в r_.neon_f32 значение vabsq_f32(a_.neon_f32)
1207       Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
1208         Записывает в r_.altivec_f32 значение vec_abs(a_.altivec_f32)
1209         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1210           Записывает в r_.wasm_v128 значение wasm_f32x4_abs(a_.wasm_v128)
1211           Ветка препроцессора — #else
1212             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1213             Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
1213             Фрагмент с неоднозначным синтаксисом — i++)
1214             Записывает в r_.f32[i] значение simde_math_fabsf(a_.f32[i])
1218     Возвращает simde__m128_from_private(r_)
```

